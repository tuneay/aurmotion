//! Applies one proposal to the empty state through the full accept pipeline and reports the
//! outcome (ADR 0059).
//!
//! ```text
//! atelier-doc-apply < proposal.json > outcome.json
//! ```
//!
//! stdin is a proposal (`spec/04` §1: the envelope with `type` and `payload`), normally the
//! birth batch a film script compiled to (`packages/sdk`). stdout is one JSON value:
//! `{"accepted": {"canonical", "hash"}}`, `{"rejected": Rejection}` (its conflict report
//! included), or `{"invalid": [Issue…]}` when the text is not a proposal. The exit code is 0
//! for each of those three; only a usage or I/O error fails the run.

use std::io::{Read as _, Write as _};
use std::process::ExitCode;

const USAGE: &str = "usage: atelier-doc-apply < proposal.json > outcome.json";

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
    if std::env::args_os().len() > 1 {
        return Err(USAGE.into());
    }
    let mut input = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .map_err(|e| format!("stdin: {e}"))?;
    let outcome = match atelier_doc::parse_proposal(&input) {
        Ok(proposal) => {
            atelier_engine::apply::birth(&proposal).map_err(|e| format!("outcome: {e}"))?
        }
        Err(issues) => {
            let issues =
                atelier_doc::to_value(&issues.into_vec()).map_err(|e| format!("outcome: {e}"))?;
            atelier_doc::Value::Object([("invalid".to_owned(), issues)].into_iter().collect())
        }
    };
    std::io::stdout()
        .write_all(atelier_doc::encode_pretty(&outcome).as_bytes())
        .map_err(|e| format!("stdout: {e}"))
}
