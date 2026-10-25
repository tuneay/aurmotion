//! End-to-end tests against `spec/`: the expected solutions of `spec/ornekler/`, the conflict
//! reports, re-solving, the accept pipeline, property tests and fuzzing.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers and proptest bodies run outside #[test] fns; a panic is a test failure"
)]

mod common;
mod conflicts;
mod examples;
mod films;
mod fuzz;
mod oracle;
mod pipeline;
mod props;
mod space;
