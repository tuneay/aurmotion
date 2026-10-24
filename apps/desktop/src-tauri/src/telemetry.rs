//! Append-only JSON Lines telemetry for the measurements (`docs/a2.6-goruntuleyici-raporu.md`):
//! every line carries `t`, seconds on the host's presentation clock, the same clock as
//! `NSEvent.timestamp` and `MTLDrawable.presentedTime` on macOS. Off unless
//! `ATELIER_DESKTOP_LOG` names a file.

use std::fs::File;
use std::io::{LineWriter, Write as _};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use serde_json::{Map, Value};

static SINK: OnceLock<Mutex<LineWriter<File>>> = OnceLock::new();

/// The environment variable naming the log file.
pub const LOG_ENV: &str = "ATELIER_DESKTOP_LOG";

/// Opens the log at `path`; events before this are dropped.
///
/// # Errors
///
/// The file could not be created.
pub fn open(path: &Path) -> std::io::Result<()> {
    let file = File::create(path)?;
    let _ = SINK.set(Mutex::new(LineWriter::new(file)));
    Ok(())
}

/// Opens the log `LOG_ENV` names, if it names one.
///
/// # Errors
///
/// The file could not be created.
pub fn open_from_env() -> std::io::Result<bool> {
    match std::env::var_os(LOG_ENV) {
        Some(path) => open(Path::new(&path)).map(|()| true),
        None => Ok(false),
    }
}

/// Whether a log is open.
#[must_use]
pub fn enabled() -> bool {
    SINK.get().is_some()
}

/// The host's presentation clock, in seconds.
#[must_use]
pub fn now() -> f64 {
    crate::host::now()
}

/// Writes one event; `fields` is a JSON object.
pub fn event(kind: &str, fields: Value) {
    let Some(sink) = SINK.get() else {
        return;
    };
    let mut line = match fields {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    line.insert("t".into(), now().into());
    line.insert("k".into(), kind.into());
    if let Ok(mut sink) = sink.lock() {
        let _ = writeln!(sink, "{}", Value::Object(line));
    }
}
