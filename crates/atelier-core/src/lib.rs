//! The engine core without rendering (A4.2, ADR 0074): what the brain runs as WebAssembly
//! beside the model (ADR 0051 §8), and what the desktop, the sync server and
//! `atelier-doc-apply` run natively. One wiring for every host (ADR 0059 §1).
//!
//! - [`accept`]: the accept pipeline's hooks, a document's birth, a branch's log.
//! - [`timeline`]: the solved time of every anchor; the animatic's timing and the edit
//!   experiment's measure.
//! - [`lint`]: the document linters as JSON findings.
//! - [`agent`]: an agent output read with its Rust type and its gate; the spec diff and claims.
//! - [`call`]: one JSON entry point for all of the above; the WebAssembly exports wrap it.
//!
//! Every function is pure: no clock, no I/O, no randomness, no unordered iteration. The bytes
//! out depend on the bytes in, on every host. Telemetry (`atelier-eval`) is not here yet: it
//! runs code-backed primitives in `QuickJS`, whose C source has no WebAssembly libc in this
//! toolchain (ADR 0074).

pub mod accept;
pub mod agent;
pub mod call;
pub mod lint;
pub mod timeline;
#[cfg(target_arch = "wasm32")]
pub mod wasm;

pub use call::{FUNCTIONS, call};
