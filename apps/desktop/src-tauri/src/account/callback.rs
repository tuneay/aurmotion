//! The loopback redirect (RFC 8252 §7.3, ADR 0079): the app listens on `127.0.0.1` and the
//! browser comes back to it with the authorization code. One request answers the sign in; a
//! request with another `state` (any page could aim at the port) is refused and the wait goes
//! on; the browser's other requests (`/favicon.ico`) are answered and ignored. Nothing here
//! logs the request: its query carries the code.

use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// The redirect's path.
pub const PATH: &str = "/callback";

/// How long a connection may take to send its request line and headers.
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// The most of a request read: the line and the headers.
const MAX_REQUEST: usize = 16 * 1024;
/// How often the wait looks at the deadline and the cancel flag.
const POLL: Duration = Duration::from_millis(50);

/// Why the browser's answer did not come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallbackError {
    /// The page answered with an OAuth error (the person cancelled, or the sign in failed).
    Denied(String),
    /// No answer before the deadline.
    TimedOut,
    /// The app stopped waiting.
    Cancelled,
    /// The listener failed.
    Io(String),
}

/// What one request was.
#[derive(Debug, PartialEq, Eq)]
enum Request {
    /// The redirect with a code and the expected state.
    Code(String),
    /// The redirect with an OAuth error.
    Denied(String),
    /// The redirect with another state, or without a code.
    Foreign,
    /// Another path.
    Other,
}

/// The listener for a sign in: on `127.0.0.1`, on `port` (0: any free port).
///
/// # Errors
///
/// The port could not be bound.
pub fn listen(port: u16) -> Result<TcpListener, CallbackError> {
    let listener =
        TcpListener::bind(("127.0.0.1", port)).map_err(|e| CallbackError::Io(e.to_string()))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| CallbackError::Io(e.to_string()))?;
    Ok(listener)
}

/// The redirect URI of `listener`.
///
/// # Errors
///
/// The listener has no local address.
pub fn redirect_uri(listener: &TcpListener) -> Result<String, CallbackError> {
    let port = listener
        .local_addr()
        .map_err(|e| CallbackError::Io(e.to_string()))?
        .port();
    Ok(format!("http://127.0.0.1:{port}{PATH}"))
}

/// Waits on `listener` for the redirect carrying `state` and returns its code.
///
/// # Errors
///
/// The page answered with an error, the deadline passed, `cancel` was set, or the listener
/// failed.
pub fn wait(
    listener: &TcpListener,
    state: &str,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Result<String, CallbackError> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(CallbackError::Cancelled);
        }
        if Instant::now() >= deadline {
            return Err(CallbackError::TimedOut);
        }
        match listener.accept() {
            Ok((stream, _)) => match answer(stream, state) {
                Request::Code(code) => return Ok(code),
                Request::Denied(error) => return Err(CallbackError::Denied(error)),
                Request::Foreign | Request::Other => {}
            },
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(POLL),
            Err(e) => return Err(CallbackError::Io(e.to_string())),
        }
    }
}

/// Reads one request from `stream`, answers it and says what it was.
fn answer(mut stream: TcpStream, state: &str) -> Request {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let mut head = Vec::new();
    let mut buf = [0u8; 2048];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") && head.len() < MAX_REQUEST {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => head.extend_from_slice(&buf[..n]),
        }
    }
    let line = String::from_utf8_lossy(&head);
    let target = line
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("GET "))
        .and_then(|l| l.split(' ').next())
        .unwrap_or("");
    let request = classify(target, state);
    let (status, body) = match &request {
        Request::Code(_) => (
            "200 OK",
            page(
                "Giriş tamamlandı",
                "aurmotion'a dönebilirsin; bu sekmeyi kapatabilirsin.",
            ),
        ),
        Request::Denied(_) => (
            "200 OK",
            page(
                "Giriş tamamlanmadı",
                "aurmotion'a dönüp yeniden deneyebilirsin.",
            ),
        ),
        Request::Foreign => (
            "400 Bad Request",
            page(
                "Bu bağlantı bu girişin değil",
                "aurmotion'dan yeniden giriş yap.",
            ),
        ),
        Request::Other => ("404 Not Found", String::new()),
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    request
}

/// What a request target is, against the expected `state`.
fn classify(target: &str, state: &str) -> Request {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if path != PATH {
        return Request::Other;
    }
    let mut code = None;
    let mut got_state = None;
    let mut error = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = decode(value);
        match key {
            "code" => code = value,
            "state" => got_state = value,
            "error" => error = value,
            _ => {}
        }
    }
    if got_state.as_deref() != Some(state) {
        return Request::Foreign;
    }
    match (code, error) {
        (_, Some(error)) => Request::Denied(error),
        (Some(code), None) if !code.is_empty() => Request::Code(code),
        _ => Request::Foreign,
    }
}

/// A query value, percent-decoded (`+` is a space); `None` if it is not UTF-8 or a `%` is not
/// followed by two hex digits.
pub(crate) fn decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hex = bytes.get(i + 1..i + 3)?;
                let hex = std::str::from_utf8(hex).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// The page the browser shows: a sentence and what to do, in the system font.
fn page(title: &str, text: &str) -> String {
    format!(
        "<!doctype html><html lang=\"tr\"><meta charset=\"utf-8\"><title>{title}</title>\
         <body style=\"font:15px -apple-system,system-ui,sans-serif;margin:20vh auto;max-width:28em;padding:0 16px\">\
         <p><b>{title}</b></p><p>{text}</p></body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(port: u16, target: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn a_request_is_read_for_its_code_and_state() {
        assert_eq!(
            classify("/callback?code=abc&state=s1", "s1"),
            Request::Code("abc".into())
        );
        assert_eq!(
            classify("/callback?state=s1&code=a%2Bb%20c", "s1"),
            Request::Code("a+b c".into())
        );
        assert_eq!(
            classify("/callback?code=abc&state=s2", "s1"),
            Request::Foreign
        );
        assert_eq!(classify("/callback?code=abc", "s1"), Request::Foreign);
        assert_eq!(classify("/callback?state=s1", "s1"), Request::Foreign);
        assert_eq!(classify("/callback?code=&state=s1", "s1"), Request::Foreign);
        assert_eq!(
            classify("/callback?error=access_denied&state=s1", "s1"),
            Request::Denied("access_denied".into())
        );
        assert_eq!(classify("/favicon.ico", "s1"), Request::Other);
        assert_eq!(
            classify("/callback/x?code=a&state=s1", "s1"),
            Request::Other
        );
        assert_eq!(decode("%zz"), None);
        assert_eq!(decode("%e2%9c%93"), Some("✓".into()));
    }

    #[test]
    fn the_wait_ignores_other_requests_and_returns_the_code() {
        let listener = listen(0).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert_eq!(
            redirect_uri(&listener).unwrap(),
            format!("http://127.0.0.1:{port}/callback")
        );
        let browser = std::thread::spawn(move || {
            let other = get(port, "/favicon.ico");
            let foreign = get(port, "/callback?code=evil&state=nope");
            let ok = get(port, "/callback?code=the-code&state=s1");
            (other, foreign, ok)
        });
        let cancel = AtomicBool::new(false);
        let deadline = Instant::now() + Duration::from_secs(10);
        assert_eq!(
            wait(&listener, "s1", deadline, &cancel),
            Ok("the-code".into())
        );
        let (other, foreign, ok) = browser.join().unwrap();
        assert!(other.starts_with("HTTP/1.1 404"), "{other}");
        assert!(foreign.starts_with("HTTP/1.1 400"), "{foreign}");
        assert!(ok.starts_with("HTTP/1.1 200"), "{ok}");
        assert!(ok.contains("Giriş tamamlandı"));
        assert!(ok.contains("Cache-Control: no-store"));
    }

    #[test]
    fn the_wait_ends_on_a_denial_a_deadline_or_a_cancel() {
        let listener = listen(0).unwrap();
        let port = listener.local_addr().unwrap().port();
        let browser =
            std::thread::spawn(move || get(port, "/callback?error=access_denied&state=s1"));
        let cancel = AtomicBool::new(false);
        let deadline = Instant::now() + Duration::from_secs(10);
        assert_eq!(
            wait(&listener, "s1", deadline, &cancel),
            Err(CallbackError::Denied("access_denied".into()))
        );
        assert!(browser.join().unwrap().contains("Giriş tamamlanmadı"));
        assert_eq!(
            wait(&listener, "s1", Instant::now(), &cancel),
            Err(CallbackError::TimedOut)
        );
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(
            wait(
                &listener,
                "s1",
                Instant::now() + Duration::from_secs(10),
                &cancel
            ),
            Err(CallbackError::Cancelled)
        );
    }
}
