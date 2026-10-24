//! Runs one function of a JavaScript module in the sandbox and prints its result (ADR 0074):
//! the brain's film script host, as a process, because `QuickJS` is C and this toolchain has no
//! WebAssembly libc to build it for the brain's own runtime.
//!
//! ```text
//! atelier-code-run < {"module": "<js>", "entry": "compile", "input": <json>}
//! ```
//!
//! stdout is one JSON value: `{"ok": <the entry's result>}` or `{"error": {"code", "message"}}`
//! with the sandbox's code (`exception`, `time_limit`, `import`, …). The exit code is 0 for
//! both; only a usage or I/O error fails the run. The limits are a logic module's (ADR 0045):
//! the largest example film (`03`, 43 layers) compiles inside them, SDK included (ADR 0074).

use std::io::{Read as _, Write as _};
use std::process::ExitCode;

use atelier_code::{LIMITS, run_json};
use serde_json::{Value, json};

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
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| format!("stdin: {e}"))?;
    let request: Value = serde_json::from_str(&text).map_err(|e| format!("stdin: {e}"))?;
    let field = |key: &str| request.get(key).ok_or_else(|| format!("stdin: no `{key}`"));
    let module = field("module")?
        .as_str()
        .ok_or("stdin: `module` is a string")?;
    let entry = field("entry")?
        .as_str()
        .ok_or("stdin: `entry` is a string")?;
    let input = serde_json::to_string(field("input")?).map_err(|e| format!("stdin: {e}"))?;
    let outcome = match run_json(module.as_bytes(), entry, &input, LIMITS) {
        Ok(result) => {
            let result: Value =
                serde_json::from_str(&result).map_err(|e| format!("the result: {e}"))?;
            json!({ "ok": result })
        }
        Err(e) => json!({ "error": { "code": e.code.as_str(), "message": e.message } }),
    };
    let mut out = serde_json::to_string(&outcome).map_err(|e| format!("stdout: {e}"))?;
    out.push('\n');
    std::io::stdout()
        .write_all(out.as_bytes())
        .map_err(|e| format!("stdout: {e}"))
}
