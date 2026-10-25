//! The account's tests' world: a fake WorkOS and a fake API in one ([`FakeCloud`]), a vault in
//! memory and a browser that follows the redirect at once. WorkOS's side checks the PKCE pair
//! (S256), spends each code and each refresh token once, scopes a refresh to an organization
//! and refuses the session after a sign out; the API's side answers `/me` with the contract
//! the TypeScript service is tested against (`services/api-brain/test/api/me.json`).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::{Arc, Mutex, MutexGuard};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::{Browser, Http, HttpRequest, HttpResponse, Vault, callback, now_s};

/// The `/me` contract, shared with the API's tests.
pub(super) const ME: &str = include_str!("../../../../../services/api-brain/test/api/me.json");
/// The client id the fake expects.
pub(super) const CLIENT_ID: &str = "client_01JBZ3Q4K7M9N2P5R8S1T4V7W0";
/// The organization a refresh may scope to.
pub(super) const ORG: &str = "org_01JBZ3Q4K7M9N2P5R8S1T4V7W0";

/// A refresh token's grant.
#[derive(Clone)]
struct Grant {
    sid: String,
    org: Option<String>,
    spent: bool,
}

#[derive(Default)]
struct State {
    codes: BTreeMap<String, String>,
    refresh: BTreeMap<String, Grant>,
    access: BTreeMap<String, (String, Option<String>)>,
    ended: BTreeSet<String>,
    next: u64,
    /// Seconds the next access token lives.
    lifetime: i64,
    offline: bool,
    /// Every token and code handed out: none may show up in a view or an error.
    issued: Vec<String>,
    /// Requests by method and path, without queries or bodies.
    requests: Vec<String>,
}

/// WorkOS and our API, faked.
pub(super) struct FakeCloud {
    state: Mutex<State>,
}

impl FakeCloud {
    /// A cloud whose access tokens live five minutes.
    #[must_use]
    pub(super) fn new() -> Arc<FakeCloud> {
        Arc::new(FakeCloud {
            state: Mutex::new(State {
                lifetime: 300,
                ..State::default()
            }),
        })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// No answer from now on (or answers again).
    pub(super) fn set_offline(&self, offline: bool) {
        self.state().offline = offline;
    }

    /// How long the next access tokens live.
    pub(super) fn set_lifetime(&self, seconds: i64) {
        self.state().lifetime = seconds;
    }

    /// The requests so far, as `METHOD /path`.
    pub(super) fn requests(&self) -> Vec<String> {
        self.state().requests.clone()
    }

    /// Every secret handed out so far.
    pub(super) fn issued(&self) -> Vec<String> {
        self.state().issued.clone()
    }

    /// A refresh token for a session that is not yet signed in through the browser, as if a
    /// previous launch had kept it.
    pub(super) fn kept_token(&self) -> String {
        let mut s = self.state();
        let sid = s.id("session");
        let token = s.id("refresh");
        s.refresh.insert(
            token.clone(),
            Grant {
                sid,
                org: Some(ORG.into()),
                spent: false,
            },
        );
        token
    }

    /// What the page does when the person signs in: a code bound to `challenge`.
    pub(super) fn issue_code(&self, challenge: &str) -> String {
        let mut s = self.state();
        let code = s.id("code");
        s.codes.insert(code.clone(), challenge.to_owned());
        code
    }

    /// Answers one request.
    pub(super) fn handle(
        &self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: &[u8],
    ) -> Result<HttpResponse, String> {
        let mut s = self.state();
        if s.offline {
            return Err("bağlantı reddedildi".into());
        }
        let path = url
            .split_once("://")
            .and_then(|(_, rest)| rest.find('/').map(|i| &rest[i..]))
            .unwrap_or(url);
        let path = path.split('?').next().unwrap_or(path).to_owned();
        s.requests.push(format!("{method} {path}"));
        let request: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let (status, answer) = match (method, path.as_str()) {
            ("POST", "/user_management/authenticate") => s.authenticate(&request),
            ("GET", "/me") => s.me(bearer),
            ("POST", "/auth/logout") => match bearer.and_then(|b| s.access.get(b).cloned()) {
                Some((sid, _)) => {
                    s.ended.insert(sid);
                    (204, Value::Null)
                }
                None => (401, json!({ "error": { "code": "unauthenticated" } })),
            },
            _ => (404, json!({ "error": { "code": "not_found" } })),
        };
        let body = if answer.is_null() {
            Vec::new()
        } else {
            serde_json::to_vec(&answer).unwrap()
        };
        Ok(HttpResponse { status, body })
    }
}

impl State {
    fn id(&mut self, kind: &str) -> String {
        self.next += 1;
        let id = format!("{kind}_{:026}", self.next);
        if kind != "session" {
            self.issued.push(id.clone());
        }
        id
    }

    fn tokens(&mut self, sid: &str, org: Option<String>) -> Value {
        let now = now_s();
        let claims = json!({ "sub": "user_01", "sid": sid, "org_id": org, "iat": now, "exp": now + self.lifetime });
        let part = |v: &Value| URL_SAFE_NO_PAD.encode(serde_json::to_vec(v).unwrap());
        let signature = self.id("signature");
        let access = format!(
            "{}.{}.{}",
            part(&json!({ "alg": "RS256", "kid": "k1" })),
            part(&claims),
            signature
        );
        self.issued.push(access.clone());
        let refresh = self.id("refresh");
        self.access
            .insert(access.clone(), (sid.to_owned(), org.clone()));
        self.refresh.insert(
            refresh.clone(),
            Grant {
                sid: sid.to_owned(),
                org,
                spent: false,
            },
        );
        json!({ "access_token": access, "refresh_token": refresh, "user": { "id": "user_01", "email": "tuna@example.com" } })
    }

    fn authenticate(&mut self, r: &Value) -> (u16, Value) {
        let refused = |what: &str| {
            (
                400,
                json!({ "error": "invalid_grant", "error_description": what }),
            )
        };
        if r["client_id"] != CLIENT_ID || r.get("client_secret").is_some() {
            return (401, json!({ "error": "invalid_client" }));
        }
        match r["grant_type"].as_str() {
            Some("authorization_code") => {
                let code = r["code"].as_str().unwrap_or("");
                let Some(challenge) = self.codes.remove(code) else {
                    return refused("unknown code");
                };
                let verifier = r["code_verifier"].as_str().unwrap_or("");
                if URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())) != challenge {
                    return refused("code_verifier does not match");
                }
                let sid = self.id("session");
                (200, self.tokens(&sid, None))
            }
            Some("refresh_token") => {
                let token = r["refresh_token"].as_str().unwrap_or("");
                let Some(grant) = self.refresh.get(token).cloned() else {
                    return refused("unknown refresh token");
                };
                if grant.spent || self.ended.contains(&grant.sid) {
                    return refused("refresh token spent or session ended");
                }
                if let Some(g) = self.refresh.get_mut(token) {
                    g.spent = true;
                }
                let org = match r["organization_id"].as_str() {
                    Some(ORG) => Some(ORG.to_owned()),
                    Some(_) => return refused("not a member"),
                    None => grant.org,
                };
                (200, self.tokens(&grant.sid, org))
            }
            _ => (400, json!({ "error": "unsupported_grant_type" })),
        }
    }

    fn me(&self, bearer: Option<&str>) -> (u16, Value) {
        let Some((sid, org)) = bearer.and_then(|b| self.access.get(b)) else {
            return (401, json!({ "error": { "code": "unauthenticated" } }));
        };
        if self.ended.contains(sid) {
            return (401, json!({ "error": { "code": "session_ended" } }));
        }
        let mut me: Value = serde_json::from_str(ME).unwrap();
        if org.is_none() {
            me["organization"] = Value::Null;
        }
        (200, me)
    }
}

impl Http for Arc<FakeCloud> {
    fn send(&self, request: &HttpRequest<'_>) -> Result<HttpResponse, String> {
        self.handle(
            request.method,
            request.url,
            request.bearer,
            request.json.unwrap_or_default(),
        )
    }
}

/// A vault in memory.
#[derive(Default)]
pub(super) struct MemoryVault(Mutex<Option<String>>);

impl MemoryVault {
    /// An empty vault.
    #[must_use]
    pub(super) fn new() -> Arc<MemoryVault> {
        Arc::new(MemoryVault::default())
    }

    /// What it holds.
    pub(super) fn held(&self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }
}

impl Vault for Arc<MemoryVault> {
    fn load(&self) -> Result<Option<String>, String> {
        Ok(self.held())
    }
    fn store(&self, secret: &str) -> Result<(), String> {
        *self.0.lock().unwrap() = Some(secret.to_owned());
        Ok(())
    }
    fn clear(&self) -> Result<(), String> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

/// A browser on which the person signs in at once (or refuses): the page issues a code bound to
/// the challenge and redirects to the loopback listener.
pub(super) struct InstantBrowser {
    /// The cloud whose page it is.
    pub(super) cloud: Arc<FakeCloud>,
    /// The person refuses.
    pub(super) deny: bool,
    /// The URLs opened.
    pub(super) opened: Mutex<Vec<String>>,
}

impl Browser for InstantBrowser {
    fn open(&self, url: &str) -> Result<(), String> {
        self.opened.lock().unwrap().push(url.to_owned());
        let query = url.split_once('?').map_or("", |(_, q)| q);
        let param = |name: &str| {
            query
                .split('&')
                .find_map(|p| p.strip_prefix(&format!("{name}=")))
                .and_then(callback::decode)
                .unwrap_or_default()
        };
        let (redirect, state) = (param("redirect_uri"), param("state"));
        let target = if self.deny {
            format!("{redirect}?error=access_denied&state={state}")
        } else {
            let code = self.cloud.issue_code(&param("code_challenge"));
            format!("{redirect}?code={code}&state={state}")
        };
        std::thread::spawn(move || {
            let rest = target.strip_prefix("http://").unwrap_or(&target);
            let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
            let mut s = TcpStream::connect(host).unwrap();
            write!(s, "GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
            let mut out = String::new();
            let _ = s.read_to_string(&mut out);
        });
        Ok(())
    }
}

/// Serves `cloud` over HTTP on `127.0.0.1`, for the system's client (macOS); returns its base
/// URL.
#[cfg(target_os = "macos")]
pub(super) fn serve(cloud: Arc<FakeCloud>) -> String {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut data = Vec::new();
            let mut buf = [0u8; 4096];
            let (head, body) = loop {
                let n = stream.read(&mut buf).unwrap_or(0);
                data.extend_from_slice(&buf[..n]);
                if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&data[..end]).into_owned();
                    let length = head
                        .lines()
                        .find_map(|l| {
                            let (k, v) = l.split_once(':')?;
                            k.eq_ignore_ascii_case("content-length")
                                .then(|| v.trim().parse::<usize>().ok())?
                        })
                        .unwrap_or(0);
                    while data.len() < end + 4 + length {
                        let n = stream.read(&mut buf).unwrap_or(0);
                        if n == 0 {
                            break;
                        }
                        data.extend_from_slice(&buf[..n]);
                    }
                    break (head, data[end + 4..].to_vec());
                }
                if n == 0 {
                    break (String::new(), Vec::new());
                }
            };
            let mut words = head.lines().next().unwrap_or("").split(' ');
            let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
            let bearer = head.lines().find_map(|l| {
                let (k, v) = l.split_once(':')?;
                k.eq_ignore_ascii_case("authorization")
                    .then(|| v.trim().strip_prefix("Bearer ").map(str::to_owned))?
            });
            let response = cloud
                .handle(method, target, bearer.as_deref(), &body)
                .unwrap_or(HttpResponse {
                    status: 503,
                    body: Vec::new(),
                });
            let _ = write!(
                stream,
                "HTTP/1.1 {} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                response.status,
                response.body.len()
            );
            let _ = stream.write_all(&response.body);
        }
    });
    format!("http://127.0.0.1:{port}")
}
