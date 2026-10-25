//! HTTP through the system (macOS): `NSURLSession` with an ephemeral configuration, so TLS,
//! proxies and certificate trust are the system's and no response (they carry tokens) is cached
//! on disk or sets a cookie. Called from the account's worker thread; the completion handler
//! runs on the session's queue and hands the answer back over a channel.

use std::sync::mpsc;
use std::time::Duration;

use block2::RcBlock;
use objc2_foundation::{
    NSData, NSError, NSHTTPURLResponse, NSMutableURLRequest, NSString, NSURL, NSURLResponse,
    NSURLSession, NSURLSessionConfiguration,
};

use super::{Http, HttpRequest, HttpResponse};

/// How long a request may take before it is given up, in seconds.
const TIMEOUT_S: f64 = 15.0;

/// The system's HTTP client.
pub struct SystemHttp {
    session: objc2::rc::Retained<NSURLSession>,
}

// SAFETY: `NSURLSession` is documented thread-safe; the session is only used to create tasks.
unsafe impl Send for SystemHttp {}

impl SystemHttp {
    /// A client on an ephemeral session.
    #[must_use]
    pub fn new() -> SystemHttp {
        let configuration = NSURLSessionConfiguration::ephemeralSessionConfiguration();
        SystemHttp {
            session: NSURLSession::sessionWithConfiguration(&configuration),
        }
    }
}

impl Default for SystemHttp {
    fn default() -> Self {
        SystemHttp::new()
    }
}

impl Http for SystemHttp {
    fn send(&self, request: &HttpRequest<'_>) -> Result<HttpResponse, String> {
        let url = NSURL::URLWithString(&NSString::from_str(request.url))
            .ok_or_else(|| "geçersiz adres".to_owned())?;
        let ns = NSMutableURLRequest::requestWithURL(&url);
        ns.setHTTPMethod(&NSString::from_str(request.method));
        ns.setTimeoutInterval(TIMEOUT_S);
        ns.setValue_forHTTPHeaderField(
            Some(&NSString::from_str("application/json")),
            &NSString::from_str("Accept"),
        );
        if let Some(token) = request.bearer {
            ns.setValue_forHTTPHeaderField(
                Some(&NSString::from_str(&format!("Bearer {token}"))),
                &NSString::from_str("Authorization"),
            );
        }
        if let Some(body) = request.json {
            ns.setValue_forHTTPHeaderField(
                Some(&NSString::from_str("application/json")),
                &NSString::from_str("Content-Type"),
            );
            ns.setHTTPBody(Some(&NSData::with_bytes(body)));
        }
        let (tx, rx) = mpsc::channel::<Result<HttpResponse, String>>();
        let done = RcBlock::new(
            move |data: *mut NSData, response: *mut NSURLResponse, error: *mut NSError| {
                // SAFETY: the session passes valid (or null) pointers that live for the call.
                let answer = unsafe {
                    if let Some(error) = error.as_ref() {
                        Err(error.localizedDescription().to_string())
                    } else {
                        let status = response
                            .as_ref()
                            .and_then(|r| r.downcast_ref::<NSHTTPURLResponse>())
                            .map_or(0, |r| u16::try_from(r.statusCode()).unwrap_or(0));
                        let body = data.as_ref().map(NSData::to_vec).unwrap_or_default();
                        Ok(HttpResponse { status, body })
                    }
                };
                let _ = tx.send(answer);
            },
        );
        // SAFETY: the request and the block are valid; the block owns everything it captures.
        let task = unsafe {
            self.session
                .dataTaskWithRequest_completionHandler(&ns, &done)
        };
        task.resume();
        rx.recv_timeout(Duration::from_secs_f64(TIMEOUT_S + 5.0))
            .map_err(|_| "bağlantı zaman aşımına uğradı".to_owned())?
    }
}
