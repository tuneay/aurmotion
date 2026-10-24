//! Integration tests against `spec/`: examples, golden bytes and hashes, operations,
//! property tests and fuzzing.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers and proptest bodies run outside #[test] fns; a panic is a test failure"
)]

mod common;
mod examples;
mod fuzz;
mod golden;
mod ops;
mod props;
mod rules;
