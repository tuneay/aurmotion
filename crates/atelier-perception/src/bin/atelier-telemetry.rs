//! The brain's fourth return as a process (ADR 0082): telemetry, the analyzer, the L1 rules and
//! each shot's measured motion spec, natively, the same evaluator build the render runs.
//!
//! ```text
//! atelier-telemetry < {"document": <document>, "assets": {"<blake3>": "<file>"…}, "shots": ["s1"…]}
//! ```
//!
//! stdout is one JSON value (`atelier_perception::report`). The exit code is 0 for every
//! answer; only a usage or I/O error on stdin or stdout fails the run.

use std::io::{Read as _, Write as _};
use std::process::ExitCode;

use atelier_doc::{encode, parse};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut input = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .map_err(|e| format!("stdin: {e}"))?;
    let answer = match parse(&input) {
        Ok(request) => atelier_perception::report::answer(&request, |path| {
            std::fs::read(path).map_err(|e| format!("{path}: {e}"))
        }),
        Err(issue) => atelier_doc::Value::Object(std::collections::BTreeMap::from([(
            "invalid".to_owned(),
            atelier_doc::to_value(&vec![issue]).map_err(|e| e.to_string())?,
        )])),
    };
    let mut out = encode(&answer);
    out.push(b'\n');
    std::io::stdout()
        .write_all(&out)
        .map_err(|e| format!("stdout: {e}"))
}
