//! Append-only JSON Lines telemetry. Every line carries `t`, seconds on the
//! `CACurrentMediaTime` clock, which is the same clock as `NSEvent.timestamp`
//! and `MTLDrawable.presentedTime`.

use std::fs::{self, File};
use std::io::{LineWriter, Write};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use objc2_quartz_core::CACurrentMediaTime;
use serde_json::{Map, Value};

static SINK: OnceLock<Mutex<LineWriter<File>>> = OnceLock::new();

/// Opens `runs/<unix-seconds>.jsonl` next to the manifest and returns its path.
pub fn open() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runs");
    fs::create_dir_all(&dir).expect("create runs/");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let path = dir.join(format!("{stamp}.jsonl"));
    let file = File::create(&path).expect("create run log");
    let _ = SINK.set(Mutex::new(LineWriter::new(file)));
    path
}

/// The shared clock, in seconds.
pub fn now() -> f64 {
    CACurrentMediaTime()
}

/// Writes one event. `fields` must be a JSON object.
pub fn event(kind: &str, fields: Value) {
    let mut line = match fields {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    line.insert("t".into(), now().into());
    line.insert("k".into(), kind.into());
    if let Some(sink) = SINK.get()
        && let Ok(mut sink) = sink.lock()
    {
        let _ = writeln!(sink, "{}", Value::Object(line));
    }
}
