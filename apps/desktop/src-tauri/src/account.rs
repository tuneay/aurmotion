//! Signing in from the desktop (A8.2, ADR 0079). The app is a public client: it opens AuthKit's
//! hosted page in the system browser with a PKCE challenge (RFC 7636, S256) and listens on the
//! loopback interface for the redirect (RFC 8252 §7.3, [`callback`]); the code and the verifier
//! go straight to WorkOS for the tokens. The refresh token goes to the keychain and nowhere else;
//! the access token lives in memory. Our API answers who the person is (`GET /me`) and ends the
//! session on sign out (`POST /auth/logout`), which also empties the keychain.
//!
//! The app opens and works without any of this: signing in only turns the cloud on. Offline, a
//! kept session stays in the keychain and is tried again; a refused one is forgotten.
//!
//! This module is the flow itself, over three seams the tests replace: [`Http`] (the system's
//! `NSURLSession` on macOS), [`Vault`] (the keychain) and [`Browser`]. Nothing here logs a token
//! or a code; durations go to the telemetry log.

pub mod callback;
#[cfg(test)]
mod fake;
#[cfg(target_os = "macos")]
pub mod http;
#[cfg(target_os = "macos")]
pub mod keychain;
#[cfg(target_os = "macos")]
pub mod worker;

use std::fmt::Write as _;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest as _, Sha256};

use crate::bridge::{AccountView, OrganizationView, ProblemView};

/// The keychain item's service: the app's identifier (ADR 0067 §8).
pub const KEYCHAIN_SERVICE: &str = "com.aurmotion.desktop";
/// The keychain item's account.
pub const KEYCHAIN_ACCOUNT: &str = "workos-refresh-token";
/// How long the app waits for the browser's answer.
pub const SIGN_IN_WAIT: Duration = Duration::from_secs(300);
/// An access token this close to its expiry is refreshed before use, in seconds.
const REFRESH_AHEAD_S: i64 = 60;

/// Where signing in goes. Read from the environment; without a client id signing in is off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// The WorkOS environment's client id (`client_…`): public, not a secret.
    pub client_id: String,
    /// The WorkOS API: `https://api.workos.com`, or a fake one in the tests.
    pub auth_url: String,
    /// Our API.
    pub api_url: String,
    /// The loopback port the redirect URI names: 0, any free port (the WorkOS environment
    /// registers `http://127.0.0.1:*/callback`); a fixed one if it registers only that.
    pub port: u16,
}

impl Config {
    /// The configuration in the environment: `WORKOS_CLIENT_ID` and `ATELIER_API_URL` are
    /// needed; `ATELIER_AUTH_URL` and `ATELIER_AUTH_PORT` change the WorkOS API and the port.
    #[must_use]
    pub fn from_env() -> Option<Config> {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        Some(Config {
            client_id: var("WORKOS_CLIENT_ID")?,
            api_url: var("ATELIER_API_URL")?,
            auth_url: var("ATELIER_AUTH_URL").unwrap_or_else(|| "https://api.workos.com".into()),
            port: var("ATELIER_AUTH_PORT")
                .and_then(|p| p.parse().ok())
                .unwrap_or(0),
        })
    }
}

/// An HTTP request: JSON in, JSON out.
#[derive(Debug)]
pub struct HttpRequest<'a> {
    /// `GET` or `POST`.
    pub method: &'a str,
    /// The full URL.
    pub url: &'a str,
    /// The access token, sent as `Authorization: Bearer`.
    pub bearer: Option<&'a str>,
    /// The JSON body.
    pub json: Option<&'a [u8]>,
}

/// An HTTP response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    /// The status code.
    pub status: u16,
    /// The body.
    pub body: Vec<u8>,
}

/// Sends HTTP requests.
pub trait Http {
    /// Sends `request`; an error is a connection that failed, not a status.
    ///
    /// # Errors
    ///
    /// No answer: offline, refused, timed out.
    fn send(&self, request: &HttpRequest<'_>) -> Result<HttpResponse, String>;
}

/// Keeps the refresh token.
pub trait Vault {
    /// The kept token, if any.
    ///
    /// # Errors
    ///
    /// The store could not be read.
    fn load(&self) -> Result<Option<String>, String>;
    /// Keeps `secret`, replacing what was kept.
    ///
    /// # Errors
    ///
    /// The store could not be written.
    fn store(&self, secret: &str) -> Result<(), String>;
    /// Forgets the token.
    ///
    /// # Errors
    ///
    /// The store could not be written.
    fn clear(&self) -> Result<(), String>;
}

/// Opens a URL in the system browser.
pub trait Browser {
    /// Opens `url`.
    ///
    /// # Errors
    ///
    /// The browser could not be opened.
    fn open(&self, url: &str) -> Result<(), String>;
}

/// A PKCE pair (RFC 7636 §4): the verifier stays here, the challenge goes to the page.
pub struct Pkce {
    /// 43 characters of base64url from 32 random bytes.
    pub verifier: String,
    /// `BASE64URL(SHA256(verifier))`.
    pub challenge: String,
}

impl Pkce {
    /// A fresh pair.
    ///
    /// # Errors
    ///
    /// The system's random source failed.
    pub fn new() -> Result<Pkce, String> {
        Ok(Pkce::of(random(32)?))
    }

    /// The pair of `verifier`.
    #[must_use]
    pub fn of(verifier: String) -> Pkce {
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        Pkce {
            verifier,
            challenge,
        }
    }
}

/// `n` random bytes as base64url.
///
/// # Errors
///
/// The system's random source failed.
pub fn random(n: usize) -> Result<String, String> {
    let mut bytes = vec![0u8; n];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Which hosted page opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Sign in.
    SignIn,
    /// Sign up.
    SignUp,
}

impl Screen {
    /// The name the bridge carries.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Screen::SignIn => "sign_in",
            Screen::SignUp => "sign_up",
        }
    }
}

/// The authorization URL of AuthKit's hosted page.
#[must_use]
pub fn authorize_url(
    config: &Config,
    redirect_uri: &str,
    challenge: &str,
    state: &str,
    screen: Screen,
) -> String {
    let mut url = format!(
        "{}/user_management/authorize?response_type=code&provider=authkit&client_id={}&redirect_uri={}&code_challenge={}&code_challenge_method=S256&state={}",
        config.auth_url.trim_end_matches('/'),
        encode(&config.client_id),
        encode(redirect_uri),
        encode(challenge),
        encode(state),
    );
    if screen == Screen::SignUp {
        url.push_str("&screen_hint=sign-up");
    }
    url
}

/// `value` percent-encoded for a query (RFC 3986 unreserved characters kept).
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// WorkOS's answer to a code or a refresh token.
#[derive(Deserialize)]
struct Authenticated {
    access_token: String,
    refresh_token: String,
}

/// The access token's claims the app reads. The API verifies the signature; the app only
/// needs the expiry, the session and the organization.
#[derive(Deserialize)]
struct Claims {
    exp: i64,
    sid: String,
    #[serde(default)]
    org_id: Option<String>,
}

/// `GET /me` (the API's answer; `services/api-brain/test/api/me.json` is the contract).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Me {
    /// The person.
    pub user: MeUser,
    /// The organization the token acts for, if any.
    pub organization: Option<MeOrganization>,
    /// Every organization the person is an active member of.
    pub organizations: Vec<MeOrganization>,
}

/// The person in [`Me`].
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MeUser {
    /// Our id (a UUID): the `actor` of what they write (`spec/04` §1).
    pub id: String,
    /// Their email.
    pub email: String,
    /// Their name, or their email if they gave none.
    pub name: String,
}

/// An organization in [`Me`].
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MeOrganization {
    /// Our id (a UUID).
    pub id: String,
    /// WorkOS's id (`org_…`): what a refresh scopes the session to.
    pub workos_id: String,
    /// Its name.
    pub name: String,
    /// `owner`, `editor` or `commenter`.
    pub role: String,
}

/// The session in memory.
struct Session {
    access: String,
    refresh: String,
    expires_at: i64,
    id: String,
    organization: Option<String>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("expires_at", &self.expires_at)
            .field("id", &self.id)
            .field("organization", &self.organization)
            .finish_non_exhaustive()
    }
}

/// Why a step failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountError {
    /// No answer from WorkOS or the API.
    Offline(String),
    /// WorkOS refused the code or the refresh token; the API refused the session.
    Refused(String),
    /// The browser's answer did not come.
    Callback(callback::CallbackError),
    /// An answer that is not what the contract says.
    Protocol(String),
    /// The keychain or the random source failed.
    System(String),
}

impl AccountError {
    /// The error as the panel says it: a sentence, the detail behind it.
    #[must_use]
    pub fn problem(&self) -> ProblemView {
        use callback::CallbackError as C;
        match self {
            AccountError::Offline(d) => ProblemView::new(
                "Buluta ulaşılamadı; bağlantını denetleyip yeniden dene.",
                d.clone(),
            ),
            AccountError::Refused(d) => {
                ProblemView::new("Oturum kabul edilmedi; yeniden giriş yap.", d.clone())
            }
            AccountError::Callback(C::Denied(d)) => {
                ProblemView::new("Giriş tamamlanmadı.", d.clone())
            }
            AccountError::Callback(C::TimedOut) => {
                ProblemView::said("Tarayıcıdan cevap gelmedi; yeniden dene.")
            }
            AccountError::Callback(C::Cancelled) => ProblemView::said("Giriş iptal edildi."),
            AccountError::Callback(C::Io(d)) => {
                ProblemView::new("Giriş için yerel bağlantı açılamadı.", d.clone())
            }
            AccountError::Protocol(d) => ProblemView::new("Bulutun cevabı okunamadı.", d.clone()),
            AccountError::System(d) => {
                ProblemView::new("Anahtar zincirine erişilemedi.", d.clone())
            }
        }
    }
}

/// How long each step of a sign in took, in milliseconds: the report's measurement.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timing {
    /// From the command to the browser opening.
    pub open_ms: f64,
    /// From the browser opening to its answer: the person on the page.
    pub page_ms: f64,
    /// The code for the tokens.
    pub exchange_ms: f64,
    /// `GET /me`, and scoping the session to an organization if it had none.
    pub me_ms: f64,
}

/// The account: the session, its view, the seams.
pub struct Account<H: Http, V: Vault> {
    config: Config,
    http: H,
    vault: V,
    session: Option<Session>,
    me: Option<Me>,
    view: AccountView,
}

impl<H: Http, V: Vault> Account<H, V> {
    /// A signed-out account.
    pub fn new(config: Config, http: H, vault: V) -> Account<H, V> {
        Account {
            config,
            http,
            vault,
            session: None,
            me: None,
            view: AccountView::SignedOut { problem: None },
        }
    }

    /// What the panel shows.
    #[must_use]
    pub fn view(&self) -> &AccountView {
        &self.view
    }

    /// Who is signed in, if anyone.
    #[must_use]
    pub fn me(&self) -> Option<&Me> {
        self.me.as_ref()
    }

    /// At launch: a session kept in the keychain is refreshed and the person loaded. Offline,
    /// it is kept and the view says so; refused, it is forgotten.
    pub fn resume(&mut self) -> &AccountView {
        let kept = match self.vault.load() {
            Ok(Some(token)) => token,
            Ok(None) => return self.set(AccountView::SignedOut { problem: None }),
            Err(e) => return self.fail(&AccountError::System(e)),
        };
        let result = self
            .authenticate(json!({ "grant_type": "refresh_token", "refresh_token": kept }))
            .and_then(|()| self.load_me());
        self.settle(result)
    }

    /// Signs in through the browser: `screen` opens the sign in or the sign up page. Blocks until
    /// the browser answers, `cancel` is set or the wait ends.
    pub fn sign_in(
        &mut self,
        screen: Screen,
        browser: &dyn Browser,
        cancel: &AtomicBool,
        timing: &mut Timing,
    ) -> &AccountView {
        let result = self.sign_in_steps(screen, browser, cancel, timing);
        self.settle(result)
    }

    fn sign_in_steps(
        &mut self,
        screen: Screen,
        browser: &dyn Browser,
        cancel: &AtomicBool,
        timing: &mut Timing,
    ) -> Result<(), AccountError> {
        let started = Instant::now();
        let listener = callback::listen(self.config.port).map_err(AccountError::Callback)?;
        let redirect = callback::redirect_uri(&listener).map_err(AccountError::Callback)?;
        let pkce = Pkce::new().map_err(AccountError::System)?;
        let state = random(16).map_err(AccountError::System)?;
        let url = authorize_url(&self.config, &redirect, &pkce.challenge, &state, screen);
        self.view = AccountView::SigningIn {
            screen: screen.name().into(),
        };
        browser.open(&url).map_err(AccountError::System)?;
        let opened = Instant::now();
        timing.open_ms = ms(opened - started);
        let code = callback::wait(&listener, &state, Instant::now() + SIGN_IN_WAIT, cancel)
            .map_err(AccountError::Callback)?;
        drop(listener);
        let answered = Instant::now();
        timing.page_ms = ms(answered - opened);
        self.authenticate(json!({
            "grant_type": "authorization_code",
            "code": code,
            "code_verifier": pkce.verifier,
        }))?;
        let exchanged = Instant::now();
        timing.exchange_ms = ms(exchanged - answered);
        self.load_me()?;
        timing.me_ms = ms(exchanged.elapsed());
        Ok(())
    }

    /// Signs out: the API ends the session (best effort; offline, it ends on its own), the
    /// keychain forgets the token, the memory forgets both.
    pub fn sign_out(&mut self) -> &AccountView {
        if let Some(session) = self.session.take() {
            let url = format!("{}/auth/logout", self.config.api_url.trim_end_matches('/'));
            let _ = self.http.send(&HttpRequest {
                method: "POST",
                url: &url,
                bearer: Some(&session.access),
                json: None,
            });
        }
        self.me = None;
        match self.vault.clear() {
            Ok(()) => self.set(AccountView::SignedOut { problem: None }),
            Err(e) => self.fail(&AccountError::System(e)),
        }
    }

    /// The access token for a call to the API, refreshed first if it is about to expire.
    ///
    /// # Errors
    ///
    /// Not signed in, or the refresh failed.
    pub fn access_token(&mut self) -> Result<String, AccountError> {
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| AccountError::Refused("oturum yok".into()))?;
        if session.expires_at - now_s() <= REFRESH_AHEAD_S {
            self.refresh(None)?;
        }
        self.session
            .as_ref()
            .map(|s| s.access.clone())
            .ok_or_else(|| AccountError::Refused("oturum yok".into()))
    }

    /// Exchanges the refresh token for new tokens (WorkOS rotates it: the old one is spent),
    /// scoped to `organization` if given.
    ///
    /// # Errors
    ///
    /// Offline, or WorkOS refused the token.
    pub fn refresh(&mut self, organization: Option<&str>) -> Result<(), AccountError> {
        let token = self
            .session
            .as_ref()
            .map(|s| s.refresh.clone())
            .ok_or_else(|| AccountError::Refused("oturum yok".into()))?;
        let mut body = json!({ "grant_type": "refresh_token", "refresh_token": token });
        if let Some(org) = organization {
            body["organization_id"] = org.into();
        }
        self.authenticate(body)
    }

    /// Posts `body` (with the client id) to WorkOS's authenticate endpoint and keeps the tokens.
    fn authenticate(&mut self, mut body: serde_json::Value) -> Result<(), AccountError> {
        body["client_id"] = self.config.client_id.clone().into();
        let url = format!(
            "{}/user_management/authenticate",
            self.config.auth_url.trim_end_matches('/')
        );
        let bytes = serde_json::to_vec(&body).map_err(|e| AccountError::Protocol(e.to_string()))?;
        let response = self
            .http
            .send(&HttpRequest {
                method: "POST",
                url: &url,
                bearer: None,
                json: Some(&bytes),
            })
            .map_err(AccountError::Offline)?;
        if response.status >= 500 {
            return Err(AccountError::Offline(format!("WorkOS {}", response.status)));
        }
        if response.status != 200 {
            return Err(AccountError::Refused(format!(
                "WorkOS {}: {}",
                response.status,
                oauth_error(&response.body)
            )));
        }
        let tokens: Authenticated = serde_json::from_slice(&response.body)
            .map_err(|e| AccountError::Protocol(format!("authenticate: {e}")))?;
        let claims = claims(&tokens.access_token)?;
        // The new refresh token replaces the spent one before anything else can fail.
        self.vault
            .store(&tokens.refresh_token)
            .map_err(AccountError::System)?;
        self.session = Some(Session {
            access: tokens.access_token,
            refresh: tokens.refresh_token,
            expires_at: claims.exp,
            id: claims.sid,
            organization: claims.org_id,
        });
        Ok(())
    }

    /// `GET /me`; a session without an organization is scoped to the person's first one.
    fn load_me(&mut self) -> Result<(), AccountError> {
        let mut me = self.get_me()?;
        let scoped = self.session.as_ref().and_then(|s| s.organization.clone());
        if scoped.is_none()
            && let Some(first) = me.organizations.first().map(|o| o.workos_id.clone())
        {
            self.refresh(Some(&first))?;
            me = self.get_me()?;
        }
        self.me = Some(me);
        Ok(())
    }

    fn get_me(&mut self) -> Result<Me, AccountError> {
        let token = self.access_token()?;
        let url = format!("{}/me", self.config.api_url.trim_end_matches('/'));
        let response = self
            .http
            .send(&HttpRequest {
                method: "GET",
                url: &url,
                bearer: Some(&token),
                json: None,
            })
            .map_err(AccountError::Offline)?;
        match response.status {
            200 => serde_json::from_slice(&response.body)
                .map_err(|e| AccountError::Protocol(format!("/me: {e}"))),
            401 | 403 => Err(AccountError::Refused(format!(
                "API {}: {}",
                response.status,
                api_error(&response.body)
            ))),
            status => Err(AccountError::Offline(format!("API {status}"))),
        }
    }

    /// The view after a step: signed in, offline (the session kept), or signed out with the
    /// reason (the session forgotten).
    fn settle(&mut self, result: Result<(), AccountError>) -> &AccountView {
        match result {
            Ok(()) => {
                let view =
                    self.me
                        .as_ref()
                        .map_or(AccountView::SignedOut { problem: None }, |me| {
                            AccountView::SignedIn {
                                name: me.user.name.clone(),
                                email: me.user.email.clone(),
                                organization: me.organization.as_ref().map(|o| OrganizationView {
                                    name: o.name.clone(),
                                    role: o.role.clone(),
                                }),
                            }
                        });
                self.set(view)
            }
            Err(AccountError::Offline(_)) if self.has_kept_session() => {
                self.set(AccountView::Offline)
            }
            Err(e) => {
                if matches!(e, AccountError::Refused(_)) {
                    self.session = None;
                    self.me = None;
                    let _ = self.vault.clear();
                }
                self.fail(&e)
            }
        }
    }

    fn has_kept_session(&self) -> bool {
        self.session.is_some() || matches!(self.vault.load(), Ok(Some(_)))
    }

    fn fail(&mut self, e: &AccountError) -> &AccountView {
        self.set(AccountView::SignedOut {
            problem: Some(e.problem()),
        })
    }

    fn set(&mut self, view: AccountView) -> &AccountView {
        self.view = view;
        &self.view
    }
}

/// The claims of an access token, read without verifying it: it came from WorkOS over TLS and
/// the API verifies it on every call.
fn claims(token: &str) -> Result<Claims, AccountError> {
    let body = token
        .split('.')
        .nth(1)
        .ok_or_else(|| AccountError::Protocol("erişim belirteci JWT değil".into()))?;
    let bytes = URL_SAFE_NO_PAD
        .decode(body)
        .map_err(|e| AccountError::Protocol(format!("erişim belirteci: {e}")))?;
    serde_json::from_slice(&bytes)
        .map_err(|e| AccountError::Protocol(format!("erişim belirteci: {e}")))
}

/// An OAuth error body's `error` (and description), never the request.
fn oauth_error(body: &[u8]) -> String {
    let value: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
    let code = value["error"]
        .as_str()
        .or_else(|| value["code"].as_str())
        .unwrap_or("");
    let description = value["error_description"]
        .as_str()
        .or_else(|| value["message"].as_str())
        .unwrap_or("");
    format!("{code} {description}").trim().to_owned()
}

/// Our API's error code (`{ "error": { "code": … } }`).
fn api_error(body: &[u8]) -> String {
    let value: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
    value["error"]["code"].as_str().unwrap_or("").to_owned()
}

fn now_s() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::fake::{CLIENT_ID, FakeCloud, InstantBrowser, MemoryVault};
    use super::*;

    fn config(base: &str) -> Config {
        Config {
            client_id: CLIENT_ID.into(),
            auth_url: base.into(),
            api_url: base.into(),
            port: 0,
        }
    }

    fn browser(cloud: &Arc<FakeCloud>, deny: bool) -> InstantBrowser {
        InstantBrowser {
            cloud: Arc::clone(cloud),
            deny,
            opened: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn signed_in_as_owner(view: &AccountView) {
        assert_eq!(
            view,
            &AccountView::SignedIn {
                name: "Tuna Akgün".into(),
                email: "tuna@example.com".into(),
                organization: Some(OrganizationView {
                    name: "Tuna Akgün".into(),
                    role: "owner".into()
                }),
            }
        );
    }

    /// No token, code or verifier in what the panel sees.
    fn no_secret_in(view: &AccountView, cloud: &FakeCloud) {
        let text = serde_json::to_string(view).unwrap();
        for secret in cloud.issued() {
            assert!(!text.contains(&secret), "{text}");
        }
    }

    #[test]
    fn the_pkce_pair_is_rfc_7636s() {
        // RFC 7636, Appendix B.
        let pair = Pkce::of("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into());
        assert_eq!(
            pair.challenge,
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let fresh = Pkce::new().unwrap();
        assert_eq!(fresh.verifier.len(), 43);
        assert_ne!(fresh.verifier, Pkce::new().unwrap().verifier);
    }

    #[test]
    fn the_authorize_url_names_the_page_the_challenge_and_the_loopback() {
        let c = config("https://api.workos.com/");
        let url = authorize_url(
            &c,
            "http://127.0.0.1:5000/callback",
            "abc-_",
            "s t",
            Screen::SignIn,
        );
        assert_eq!(
            url,
            format!(
                "https://api.workos.com/user_management/authorize?response_type=code&provider=authkit&client_id={CLIENT_ID}&redirect_uri=http%3A%2F%2F127.0.0.1%3A5000%2Fcallback&code_challenge=abc-_&code_challenge_method=S256&state=s%20t"
            )
        );
        let up = authorize_url(
            &c,
            "http://127.0.0.1:5000/callback",
            "x",
            "y",
            Screen::SignUp,
        );
        assert!(up.ends_with("&screen_hint=sign-up"));
    }

    #[test]
    fn signing_in_keeps_the_rotated_token_and_scopes_the_session_to_the_organization() {
        let cloud = FakeCloud::new();
        let vault = MemoryVault::new();
        let mut account = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        let mut timing = Timing::default();
        let view = account
            .sign_in(
                Screen::SignIn,
                &browser(&cloud, false),
                &AtomicBool::new(false),
                &mut timing,
            )
            .clone();
        signed_in_as_owner(&view);
        no_secret_in(&view, &cloud);
        // The code, then /me without an organization, the refresh into it, /me again.
        assert_eq!(
            cloud.requests(),
            [
                "POST /user_management/authenticate",
                "GET /me",
                "POST /user_management/authenticate",
                "GET /me"
            ]
        );
        // The vault holds the last refresh token, not the spent one.
        let held = vault.held().unwrap();
        assert_eq!(
            cloud.issued().iter().rfind(|t| t.starts_with("refresh_")),
            Some(&held)
        );
        assert!(timing.page_ms >= 0.0 && timing.exchange_ms > 0.0 && timing.me_ms > 0.0);
        assert_eq!(
            account.me().unwrap().user.id,
            "0b9a5c3e-6a1f-4f8e-9a51-2f4e7c8d9a10"
        );
    }

    #[test]
    fn a_kept_session_resumes_offline_waits_and_a_refused_one_is_forgotten() {
        let cloud = FakeCloud::new();
        let vault = MemoryVault::new();
        vault.store(&cloud.kept_token()).unwrap();
        let mut account = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        signed_in_as_owner(account.resume());
        let rotated = vault.held().unwrap();

        // Offline: the session stays in the vault.
        let mut later = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        cloud.set_offline(true);
        assert_eq!(later.resume(), &AccountView::Offline);
        assert_eq!(vault.held().as_deref(), Some(rotated.as_str()));
        cloud.set_offline(false);
        signed_in_as_owner(later.resume());

        // The first account's token was spent by the second: refused, forgotten.
        let mut stale = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        vault.store(&rotated).unwrap();
        let AccountView::SignedOut {
            problem: Some(problem),
        } = stale.resume().clone()
        else {
            panic!("a spent token must sign out");
        };
        assert_eq!(problem.text, "Oturum kabul edilmedi; yeniden giriş yap.");
        assert!(
            problem.detail.contains("invalid_grant"),
            "{}",
            problem.detail
        );
        assert!(!problem.detail.contains(&rotated));
        assert_eq!(vault.held(), None);
    }

    #[test]
    fn an_expiring_access_token_is_refreshed_before_use() {
        let cloud = FakeCloud::new();
        let vault = MemoryVault::new();
        let mut account = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        cloud.set_lifetime(30);
        account.sign_in(
            Screen::SignIn,
            &browser(&cloud, false),
            &AtomicBool::new(false),
            &mut Timing::default(),
        );
        let before = cloud.requests().len();
        let token = account.access_token().unwrap();
        assert_eq!(
            cloud.requests()[before..],
            ["POST /user_management/authenticate"]
        );
        assert_eq!(
            cloud.issued().iter().rfind(|t| t.starts_with("eyJ")),
            Some(&token)
        );
    }

    #[test]
    fn signing_out_ends_the_session_and_empties_the_vault() {
        let cloud = FakeCloud::new();
        let vault = MemoryVault::new();
        let mut account = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        account.sign_in(
            Screen::SignUp,
            &browser(&cloud, false),
            &AtomicBool::new(false),
            &mut Timing::default(),
        );
        let kept = vault.held().unwrap();
        assert_eq!(
            account.sign_out(),
            &AccountView::SignedOut { problem: None }
        );
        assert_eq!(
            cloud.requests().last().map(String::as_str),
            Some("POST /auth/logout")
        );
        assert_eq!(vault.held(), None);
        assert!(account.me().is_none());
        // The kept token no longer works: the session ended.
        vault.store(&kept).unwrap();
        let mut again = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        assert!(matches!(
            again.resume(),
            AccountView::SignedOut { problem: Some(_) }
        ));
        // Offline, signing out still forgets the token here.
        let mut offline = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        offline.sign_in(
            Screen::SignIn,
            &browser(&cloud, false),
            &AtomicBool::new(false),
            &mut Timing::default(),
        );
        cloud.set_offline(true);
        assert_eq!(
            offline.sign_out(),
            &AccountView::SignedOut { problem: None }
        );
        assert_eq!(vault.held(), None);
    }

    #[test]
    fn a_refused_page_signs_nobody_in() {
        let cloud = FakeCloud::new();
        let vault = MemoryVault::new();
        let mut account = Account::new(
            config("http://cloud"),
            Arc::clone(&cloud),
            Arc::clone(&vault),
        );
        let view = account
            .sign_in(
                Screen::SignIn,
                &browser(&cloud, true),
                &AtomicBool::new(false),
                &mut Timing::default(),
            )
            .clone();
        let AccountView::SignedOut {
            problem: Some(problem),
        } = view
        else {
            panic!("{view:?}");
        };
        assert_eq!(problem.text, "Giriş tamamlanmadı.");
        assert_eq!(vault.held(), None);
        assert_eq!(cloud.requests(), Vec::<String>::new());
        let session = Session {
            access: "eyJsecret".into(),
            refresh: "refresh_secret".into(),
            expires_at: 1,
            id: "session_1".into(),
            organization: None,
        };
        let debug = format!("{session:?}");
        assert!(!debug.contains("secret"), "{debug}");
    }

    /// The system's client and the real keychain against the fake over TCP: the sign in, the
    /// refresh, the sign out, the keychain empty after it. Measures the flow without the person.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_system_client_and_the_keychain_carry_the_whole_flow() {
        let cloud = FakeCloud::new();
        let base = fake::serve(Arc::clone(&cloud));
        let service = format!("com.aurmotion.desktop.test.flow.{}", std::process::id());
        let keychain = keychain::Keychain::new(&service, KEYCHAIN_ACCOUNT);
        keychain.clear().unwrap();
        let mut account = Account::new(config(&base), http::SystemHttp::new(), keychain);
        let started = Instant::now();
        let mut timing = Timing::default();
        let view = account
            .sign_in(
                Screen::SignIn,
                &browser(&cloud, false),
                &AtomicBool::new(false),
                &mut timing,
            )
            .clone();
        let total = started.elapsed();
        signed_in_as_owner(&view);
        let probe = keychain::Keychain::new(&service, KEYCHAIN_ACCOUNT);
        let held = probe.load().unwrap().unwrap();
        assert!(held.starts_with("refresh_"));
        account.refresh(None).unwrap();
        assert_ne!(
            probe.load().unwrap().unwrap(),
            held,
            "the refresh rotates the kept token"
        );
        assert_eq!(
            account.sign_out(),
            &AccountView::SignedOut { problem: None }
        );
        assert_eq!(
            probe.load().unwrap(),
            None,
            "the keychain is empty after signing out"
        );
        println!(
            "sign in without the person: {:.1} ms (open {:.1}, page {:.1}, exchange {:.1}, me {:.1})",
            ms(total),
            timing.open_ms,
            timing.page_ms,
            timing.exchange_ms,
            timing.me_ms
        );
    }
}
