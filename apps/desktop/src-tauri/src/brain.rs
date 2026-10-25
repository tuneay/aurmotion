//! The director in the brain (ADR 0099): what the desktop asks, what comes back and how it
//! travels. The engine never calls a model (ADR 0008); the desktop sends the brain the current
//! state, where the user pointed and what they asked (their words, or the feel sliders), and
//! the brain answers with the records its agent wrote on that state: a suggestion branch
//! (ADR 0098) for the most likely reading, and one for another reading when the request is
//! ambiguous (`urun-akisi.md` §5). These types are the single source of the brain's own
//! (`packages/types/src/desktop.ts`, ADR 0016).
//!
//! The carrier in this build is a brain process on this machine: `node` runs the brain's
//! `scripts/suggest.ts` with the request on its standard input and the reply on its standard
//! output; the key to the model is the brain's, read from its environment, never the app's.
//! Recorded replies stand in for the brain in scripted runs and tests: they cost nothing. The
//! cloud carrier, signed in, with the credit ledger, is A8's.

use std::collections::VecDeque;
use std::io::{Read as _, Write as _};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// What the desktop asks the director.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BrainRequest {
    /// Its id: the reply carries it back.
    pub id: String,
    /// The current state: the document's canonical JSON (`spec/01`). The brain writes on it.
    pub document: Json,
    /// The state's hash, hex.
    pub state: String,
    /// What is asked.
    pub ask: Ask,
    /// Where the user pointed.
    pub place: Place,
}

/// What is asked: the user's words, or the feel sliders.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Ask {
    /// Click and say: the user's words, in their language.
    Say {
        /// What they wrote.
        words: String,
    },
    /// The feel sliders: each feel and how far, on the whole film or one scene.
    Feel {
        /// The feels moved, each 1–3 steps.
        feels: Vec<FeelStep>,
        /// The scene's id, or `film`.
        scope: String,
    },
}

/// One feel slider moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FeelStep {
    /// Which feel.
    pub feel: Feel,
    /// How far: 1 a little, 2 clearly, 3 much.
    pub steps: u8,
}

/// The feels (`urun-akisi.md` §5). Their meaning is the brain's: the feel lexicon is the
/// directives' (`directives/lexicon/feel.json`, A9); the desktop only says which and how far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Feel {
    /// Daha premium.
    Premium,
    /// Daha enerjik.
    Energetic,
    /// Daha sakin.
    Calm,
}

impl Feel {
    /// Every feel, in the panel's order.
    pub const ALL: [Feel; 3] = [Feel::Premium, Feel::Energetic, Feel::Calm];

    /// The slider's words.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Feel::Premium => "daha premium",
            Feel::Energetic => "daha enerjik",
            Feel::Calm => "daha sakin",
        }
    }
}

/// How far a step goes, in words.
#[must_use]
pub fn steps_words(steps: u8) -> &'static str {
    match steps {
        0 => "hiç",
        1 => "biraz",
        2 => "belirgin",
        _ => "çok",
    }
}

/// Where the user pointed when they asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// The playhead's frame.
    pub frame: i64,
    /// That frame's start in film milliseconds, rounded down.
    pub ms: i64,
    /// The selected layer, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    /// The scene the playhead is in, or `film`.
    pub scene: String,
}

/// What the director answers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BrainReply {
    /// The request's id.
    pub id: String,
    /// The answer.
    pub answer: Answer,
    /// What it cost: every model call of the request (ADR 0075's ledger).
    pub cost: Cost,
}

/// The director's answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answer {
    /// Records on the state sent: the most likely reading first, another beside it if the
    /// request is ambiguous.
    Proposed {
        /// One or two readings.
        proposals: Vec<BrainProposal>,
    },
    /// No change: the director says why (the request asks for nothing it can write, or what it
    /// asks is already so).
    Declined {
        /// Why, in the film's language.
        words: String,
    },
    /// The brain could not answer: a sentence, and the detail behind it.
    Failed {
        /// What happened and what to do, in Turkish.
        words: String,
        /// The brain's own words.
        detail: String,
    },
}

/// One reading of the request and the records written for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BrainProposal {
    /// How the director read the request, in the film's language.
    pub reading: String,
    /// The agent that wrote the records, `role@version`.
    pub actor: String,
    /// Its changes, in order: each is one record; a batch is one change.
    pub changes: Vec<BrainChange>,
}

/// One record the agent wrote.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BrainChange {
    /// What it does, in the film's language.
    pub label: String,
    /// The operation (`spec/04` §2): `type` and `payload`.
    pub op: Json,
}

/// What a request cost (ADR 0075's ledger): list prices; there is no credit ledger yet (A8),
/// so this is a measurement, not a charge.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    /// Model calls.
    pub calls: u32,
    /// Input tokens, uncached.
    pub input_tokens: u64,
    /// Output tokens.
    pub output_tokens: u64,
    /// Input tokens read from the cache.
    pub cache_read_tokens: u64,
    /// Input tokens written to the cache.
    pub cache_write_tokens: u64,
    /// List price, US dollars.
    pub usd: f64,
    /// The brain's time, milliseconds.
    pub ms: f64,
}

/// Why the director could not be reached or did not answer: a sentence and the detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreached {
    /// What happened and what to do, in Turkish.
    pub words: String,
    /// The detail: the program, its exit, its last words.
    pub detail: String,
}

impl Unreached {
    fn new(words: impl Into<String>, detail: impl Into<String>) -> Unreached {
        Unreached {
            words: words.into(),
            detail: detail.into(),
        }
    }
}

/// How the desktop reaches the director.
#[derive(Clone, Debug)]
pub enum Carrier {
    /// The brain as a process on this machine: the program and its arguments.
    Process {
        /// The program, `node`.
        program: PathBuf,
        /// Its arguments: the brain's script.
        args: Vec<String>,
    },
    /// Recorded replies, in order (scripted runs, tests): no model is called.
    Replay(Arc<std::sync::Mutex<VecDeque<BrainReply>>>),
    /// None: the words say why.
    Off(String),
}

/// The longest a request may take: a film edit is at most six model turns (ADR 0075 §6), and
/// a turn of the slowest role is seconds to a minute.
pub const TIMEOUT: Duration = Duration::from_mins(15);

/// The brain's script in this source tree, for a development build.
fn script_in_tree() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../services/api-brain/scripts/suggest.ts")
}

impl Carrier {
    /// The carrier this run uses: `ATELIER_BRAIN_REPLAY=<replies.jsonl>` replays recorded
    /// replies; `ATELIER_BRAIN=<script>` (or the brain's script in the source tree) runs the
    /// brain with `node` (`ATELIER_NODE` names another). Otherwise the director is off and says
    /// why.
    #[must_use]
    pub fn from_env() -> Carrier {
        if let Some(path) = std::env::var_os("ATELIER_BRAIN_REPLAY") {
            return match std::fs::read_to_string(&path) {
                Ok(text) => {
                    let replies: Result<VecDeque<BrainReply>, _> = text
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(serde_json::from_str)
                        .collect();
                    match replies {
                        Ok(r) => Carrier::Replay(Arc::new(std::sync::Mutex::new(r))),
                        Err(e) => Carrier::Off(format!(
                            "Kayıtlı cevaplar okunamadı: {}: {e}",
                            PathBuf::from(&path).display()
                        )),
                    }
                }
                Err(e) => Carrier::Off(format!(
                    "Kayıtlı cevaplar okunamadı: {}: {e}",
                    PathBuf::from(&path).display()
                )),
            };
        }
        let script = std::env::var_os("ATELIER_BRAIN").map_or_else(script_in_tree, PathBuf::from);
        if !script.is_file() {
            return Carrier::Off(
                "Yönetmen bu derlemede bağlı değil: beyin yok. Doğrudan düzenleme çalışır.".into(),
            );
        }
        let program = std::env::var_os("ATELIER_NODE").map_or_else(|| "node".into(), PathBuf::from);
        Carrier::Process {
            program,
            args: vec![script.display().to_string()],
        }
    }

    /// Whether the director can be asked.
    #[must_use]
    pub fn off(&self) -> Option<&str> {
        match self {
            Carrier::Off(why) => Some(why),
            _ => None,
        }
    }

    /// Asks and waits for the reply, at most [`TIMEOUT`]; `stop` turning true kills the brain.
    ///
    /// # Errors
    ///
    /// The brain could not start, did not answer, answered something else, or was stopped.
    pub fn ask(&self, request: &BrainRequest, stop: &AtomicBool) -> Result<BrainReply, Unreached> {
        let reply = match self {
            Carrier::Off(why) => return Err(Unreached::new(why.clone(), "no carrier")),
            Carrier::Replay(replies) => {
                let mut replies = replies
                    .lock()
                    .map_err(|_| Unreached::new("Kayıtlı cevaplar okunamadı.", "poisoned"))?;
                let mut reply = replies.pop_front().ok_or_else(|| {
                    Unreached::new(
                        "Kayıtlı cevap kalmadı.",
                        "ATELIER_BRAIN_REPLAY has no more replies",
                    )
                })?;
                request.id.clone_into(&mut reply.id);
                reply
            }
            Carrier::Process { program, args } => run(program, args, request, stop)?,
        };
        if reply.id != request.id {
            return Err(Unreached::new(
                "Yönetmenin cevabı başka bir isteğin.",
                format!("{} ≠ {}", reply.id, request.id),
            ));
        }
        Ok(reply)
    }
}

/// Runs the brain once: the request on its standard input, the reply on its standard output;
/// its standard error is its log, kept for the detail.
fn run(
    program: &PathBuf,
    args: &[String],
    request: &BrainRequest,
    stop: &AtomicBool,
) -> Result<BrainReply, Unreached> {
    let started = Instant::now();
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            Unreached::new(
                "Yönetmen başlatılamadı: beynin süreci açılmadı.",
                format!("{}: {e}", program.display()),
            )
        })?;
    let body = serde_json::to_vec(request)
        .map_err(|e| Unreached::new("İstek kodlanamadı.", e.to_string()))?;
    if let Some(mut stdin) = child.stdin.take() {
        // A brain that exits before reading says why on its standard error.
        let _ = stdin.write_all(&body);
    }
    let read = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        thread::spawn(move || {
            let mut out = Vec::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut out);
            }
            out
        })
    };
    let out = read(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
    );
    let err = read(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
    );
    let status = loop {
        if let Ok(Some(status)) = child.try_wait() {
            break Some(status);
        }
        if stop.load(Ordering::Relaxed) || started.elapsed() > TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        thread::sleep(Duration::from_millis(50));
    };
    let out = out.join().unwrap_or_default();
    let log = String::from_utf8_lossy(&err.join().unwrap_or_default()).into_owned();
    let tail: String = log
        .lines()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");
    let Some(status) = status else {
        return Err(if stop.load(Ordering::Relaxed) {
            Unreached::new("İstek durduruldu.", tail)
        } else {
            Unreached::new(
                "Yönetmen zamanında cevap vermedi; istek durduruldu.",
                format!("{} sn\n{tail}", TIMEOUT.as_secs()),
            )
        });
    };
    if !status.success() {
        return Err(Unreached::new(
            "Yönetmen cevap veremedi. Ayrıntıyı kopyalayıp bildir.",
            format!("{status}\n{tail}"),
        ));
    }
    serde_json::from_slice(&out).map_err(|e| {
        Unreached::new(
            "Yönetmenin cevabı okunamadı. Ayrıntıyı kopyalayıp bildir.",
            format!("{e}\n{tail}"),
        )
    })
}

/// The director's worker: one request at a time on its own thread; each reply wakes the main
/// thread (ADR 0091 §5).
pub struct Director {
    carrier: Carrier,
    replies: mpsc::Receiver<(BrainRequest, Result<BrainReply, Unreached>, f64)>,
    send: mpsc::Sender<(BrainRequest, Result<BrainReply, Unreached>, f64)>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// The request on its way: its id, when it left and the flag that stops it.
    asking: Option<(String, Instant, Arc<AtomicBool>)>,
}

impl Director {
    /// The director on `carrier`; `wake` is called on the worker after each reply.
    #[must_use]
    pub fn new(carrier: Carrier, wake: impl Fn() + Send + Sync + 'static) -> Director {
        let (send, replies) = mpsc::channel();
        Director {
            carrier,
            replies,
            send,
            wake: Arc::new(wake),
            asking: None,
        }
    }

    /// Why the director cannot be asked, if it cannot.
    #[must_use]
    pub fn off(&self) -> Option<&str> {
        self.carrier.off()
    }

    /// The request on its way and how long it has been, seconds.
    #[must_use]
    pub fn asking(&self) -> Option<(&str, f64)> {
        self.asking
            .as_ref()
            .map(|(id, at, _)| (id.as_str(), at.elapsed().as_secs_f64()))
    }

    /// Sends `request`; `false` when one is on its way already or the director is off.
    pub fn ask(&mut self, request: BrainRequest) -> bool {
        if self.asking.is_some() || self.off().is_some() {
            return false;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.asking = Some((request.id.clone(), Instant::now(), Arc::clone(&stop)));
        let (carrier, send, wake) = (
            self.carrier.clone(),
            self.send.clone(),
            Arc::clone(&self.wake),
        );
        let spawned = thread::Builder::new()
            .name("atelier-director".into())
            .spawn(move || {
                let started = Instant::now();
                let reply = carrier.ask(&request, &stop);
                let _ = send.send((request, reply, started.elapsed().as_secs_f64() * 1e3));
                wake();
            });
        if spawned.is_err() {
            self.asking = None;
            return false;
        }
        true
    }

    /// Stops the request on its way: its reply, when it comes, says so.
    pub fn stop(&self) {
        if let Some((_, _, stop)) = &self.asking {
            stop.store(true, Ordering::Relaxed);
        }
    }

    /// The replies that came since the last poll: the request, the reply or why there is none,
    /// and the round trip in milliseconds.
    pub fn poll(&mut self) -> Vec<(BrainRequest, Result<BrainReply, Unreached>, f64)> {
        let out: Vec<_> = self.replies.try_iter().collect();
        if let Some((id, _, _)) = &self.asking
            && out.iter().any(|(r, _, _)| &r.id == id)
        {
            self.asking = None;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> BrainRequest {
        BrainRequest {
            id: "r1".into(),
            document: serde_json::json!({}),
            state: "00".into(),
            ask: Ask::Say {
                words: "kart biraz geç girsin".into(),
            },
            place: Place {
                frame: 36,
                ms: 1200,
                layer: Some("mark".into()),
                scene: "film".into(),
            },
        }
    }

    fn reply(id: &str) -> BrainReply {
        BrainReply {
            id: id.into(),
            answer: Answer::Declined {
                words: "zaten öyle".into(),
            },
            cost: Cost {
                calls: 2,
                usd: 0.4,
                ..Cost::default()
            },
        }
    }

    #[test]
    fn the_request_and_the_reply_read_back_as_the_brain_writes_them() {
        let r = request();
        let text = serde_json::to_string(&r).unwrap();
        assert!(text.contains(r#""ask":{"kind":"say","words":"kart biraz geç girsin"}"#));
        assert_eq!(serde_json::from_str::<BrainRequest>(&text).unwrap(), r);
        let feel = Ask::Feel {
            feels: vec![FeelStep {
                feel: Feel::Calm,
                steps: 2,
            }],
            scope: "sh01".into(),
        };
        assert_eq!(
            serde_json::to_string(&feel).unwrap(),
            r#"{"kind":"feel","feels":[{"feel":"calm","steps":2}],"scope":"sh01"}"#
        );
        let back = reply("r1");
        let text = serde_json::to_string(&back).unwrap();
        assert_eq!(serde_json::from_str::<BrainReply>(&text).unwrap(), back);
        assert!(
            serde_json::from_str::<BrainReply>(&text.replace("\"cost\"", "\"extra\":1,\"cost\""))
                .is_err(),
            "unknown fields are refused"
        );
    }

    #[test]
    fn a_replayed_reply_answers_in_order_and_carries_the_requests_id() {
        let carrier = Carrier::Replay(Arc::new(std::sync::Mutex::new(
            [reply("x"), reply("y")].into_iter().collect(),
        )));
        let stop = AtomicBool::new(false);
        let r = request();
        assert_eq!(carrier.ask(&r, &stop).unwrap().id, "r1");
        assert!(carrier.ask(&r, &stop).is_ok());
        let none = carrier.ask(&r, &stop).unwrap_err();
        assert_eq!(none.words, "Kayıtlı cevap kalmadı.");
    }

    #[test]
    fn the_brain_process_gets_the_request_and_its_reply_is_read() {
        // A brain stand-in: it reads the request and answers with the same id.
        let dir = std::env::temp_dir().join(format!("atelier-brain-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("brain.sh");
        let body = serde_json::to_string(&reply("r1")).unwrap();
        std::fs::write(
            &script,
            format!("read -r line\ncase \"$line\" in *'\"id\":\"r1\"'*) printf '%s' '{body}';; *) exit 3;; esac\n"),
        )
        .unwrap();
        let carrier = Carrier::Process {
            program: "/bin/sh".into(),
            args: vec![script.display().to_string()],
        };
        let stop = AtomicBool::new(false);
        let got = carrier.ask(&request(), &stop).unwrap();
        assert_eq!(got, reply("r1"));
        // A brain that fails says so in a sentence, its words behind it.
        std::fs::write(&script, "echo 'no key' >&2\nexit 2\n").unwrap();
        let err = carrier.ask(&request(), &stop).unwrap_err();
        assert!(err.words.starts_with("Yönetmen cevap veremedi"));
        assert!(err.detail.contains("no key"));
        // A brain that is stopped is killed.
        std::fs::write(&script, "sleep 30\n").unwrap();
        stop.store(true, Ordering::Relaxed);
        let err = carrier.ask(&request(), &stop).unwrap_err();
        assert_eq!(err.words, "İstek durduruldu.");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_brain_is_said_and_the_director_does_not_ask() {
        let mut d = Director::new(Carrier::Off("yok".into()), || {});
        assert_eq!(d.off(), Some("yok"));
        assert!(!d.ask(request()));
        assert!(d.asking().is_none());
    }

    #[test]
    fn the_worker_answers_once_and_frees_the_director() {
        let carrier = Carrier::Replay(Arc::new(std::sync::Mutex::new(
            std::iter::once(reply("x")).collect(),
        )));
        let (tx, rx) = mpsc::channel();
        let mut d = Director::new(carrier, move || {
            let _ = tx.send(());
        });
        assert!(d.ask(request()));
        assert!(!d.ask(request()), "one request at a time");
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let replies = d.poll();
        assert_eq!(replies.len(), 1);
        assert!(replies[0].1.is_ok());
        assert!(d.asking().is_none());
    }
}
