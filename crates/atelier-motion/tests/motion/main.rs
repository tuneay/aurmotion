//! The motion library against `docs/mimari.md` §3.2 and `spec/02` §7; the contracts against
//! `spec/ornekler/` and every rejection code.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

mod contracts;
mod tables;

/// A file of the repository, by its path from the root.
pub(crate) fn repo_file(path: &str) -> String {
    let full = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}
