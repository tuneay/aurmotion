//! The account's own thread (macOS): the blocking steps (the browser's answer, WorkOS, the API)
//! run off the main thread. The shell sends it jobs; each new view comes back over a channel and
//! `notify` asks the main thread to read it, so the panel changes even while the window is
//! behind the browser. Offline, the kept session is tried again every minute.

use std::process::Command as Process;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use serde_json::json;

use super::http::SystemHttp;
use super::keychain::Keychain;
use super::{Account, Browser, Config, KEYCHAIN_ACCOUNT, KEYCHAIN_SERVICE, Screen, Timing};
use crate::bridge::AccountView;
use crate::telemetry;

/// How often an offline session is tried again.
const RETRY: Duration = Duration::from_secs(60);

/// What the thread is asked to do.
enum Job {
    SignIn(Screen),
    SignOut,
}

/// A new view, and whether it ends a sign in (the app comes back to the front).
pub struct Update {
    /// What the panel shows.
    pub view: AccountView,
    /// A sign in just finished.
    pub signed_in: bool,
}

/// The thread and its channels.
pub struct AccountWorker {
    jobs: Sender<Job>,
    updates: Receiver<Update>,
    cancel: Arc<AtomicBool>,
}

/// Opens URLs with `/usr/bin/open`: the system browser, from any thread. The URL carries the
/// PKCE challenge and the state, neither of which is a secret.
struct SystemBrowser;

impl Browser for SystemBrowser {
    fn open(&self, url: &str) -> Result<(), String> {
        let status = Process::new("/usr/bin/open")
            .arg(url)
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("open: {status}"))
        }
    }
}

impl AccountWorker {
    /// Starts the thread; it first resumes a session kept in the keychain.
    #[must_use]
    pub fn start(config: Config, notify: impl Fn() + Send + 'static) -> AccountWorker {
        let (jobs, inbox) = mpsc::channel::<Job>();
        let (outbox, updates) = mpsc::channel::<Update>();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        std::thread::Builder::new()
            .name("account".into())
            .spawn(move || {
                let keychain = Keychain::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT);
                let mut account = Account::new(config, SystemHttp::new(), keychain);
                let send = |view: AccountView, signed_in: bool| {
                    let _ = outbox.send(Update { view, signed_in });
                    notify();
                };
                send(account.resume().clone(), false);
                loop {
                    let offline = matches!(account.view(), AccountView::Offline);
                    let job = if offline {
                        match inbox.recv_timeout(RETRY) {
                            Ok(job) => Some(job),
                            Err(RecvTimeoutError::Timeout) => None,
                            Err(RecvTimeoutError::Disconnected) => return,
                        }
                    } else {
                        match inbox.recv() {
                            Ok(job) => Some(job),
                            Err(_) => return,
                        }
                    };
                    match job {
                        None => send(account.resume().clone(), false),
                        Some(Job::SignIn(screen)) => {
                            send(
                                AccountView::SigningIn {
                                    screen: screen.name().into(),
                                },
                                false,
                            );
                            let mut timing = Timing::default();
                            let view = account
                                .sign_in(screen, &SystemBrowser, &flag, &mut timing)
                                .clone();
                            let ok = matches!(view, AccountView::SignedIn { .. });
                            telemetry::event(
                                "sign_in",
                                json!({
                                    "screen": screen.name(),
                                    "ok": ok,
                                    "open_ms": timing.open_ms,
                                    "page_ms": timing.page_ms,
                                    "exchange_ms": timing.exchange_ms,
                                    "me_ms": timing.me_ms,
                                }),
                            );
                            send(view, ok);
                        }
                        Some(Job::SignOut) => send(account.sign_out().clone(), false),
                    }
                }
            })
            .ok();
        AccountWorker {
            jobs,
            updates,
            cancel,
        }
    }

    /// Opens the browser on `screen`.
    pub fn sign_in(&self, screen: Screen) {
        self.cancel.store(false, Ordering::Relaxed);
        let _ = self.jobs.send(Job::SignIn(screen));
    }

    /// Stops waiting for the browser.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Signs out, ending a wait for the browser first.
    pub fn sign_out(&self) {
        self.cancel();
        let _ = self.jobs.send(Job::SignOut);
    }

    /// The views that came since the last call, oldest first.
    #[must_use]
    pub fn poll(&self) -> Vec<Update> {
        self.updates.try_iter().collect()
    }
}
