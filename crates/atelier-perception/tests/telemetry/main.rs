//! Telemetry, the analyzer, the L1 rules and the measured motion spec against synthetic films
//! whose motion is known: a known speed, a known curve, a known collision (A3.2, ADR 0081,
//! ADR 0083).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

mod camera;
mod common;
mod measure;
mod report;
mod rules;
mod spec;
