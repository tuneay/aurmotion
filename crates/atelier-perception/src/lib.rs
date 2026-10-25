//! Motion telemetry, the analyzer, the quality linters, the look metrics and the agent output
//! schemas (A3.2, ADR 0081–0083).
//!
//! - [`telemetry`]: what every element does on every frame, without rendering; filled by
//!   [`sample`] (the `eval` feature: the evaluator, natively, ADR 0082). [`report`] is the
//!   brain's fourth return as one JSON call, `atelier-telemetry` its process.
//! - [`analyze`]: speed, acceleration and jerk; the measured motions with their curve class,
//!   their peak and their window (`docs/cozumler.md` Y1.2).
//! - [`rules`]: the L1 rules and the analyzer's checks on telemetry, as critiques
//!   (`docs/mimari.md` §3.5).
//! - [`spec`]: the measured motion spec of a shot and the text every spec reads as
//!   (`docs/cozumler.md` Y1.3).
//! - [`lint`]: the rules a document alone decides: the frameworks' default spring (`HRK-10`),
//!   tokens that claim the library but differ from it (`spec/02` §7), and the L1 package's
//!   document rules.
//! - [`look`]: P6's look measurements on a picture (ADR 0048–0049): clipped highlights,
//!   plastic gradients and the grain's σ, depth separation.
//! - [`agent`]: the agent output schemas (A4.1, ADR 0065): the motion spec that the director
//!   plans with, the analyzer measures with and the critic critiques with, its [`agent::diff`],
//!   claims, routes, the judge's verdict and what the judge sees, the calibration pair.
//!   [`json_schema`] bundles them for `packages/types` (ADR 0016).
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/mimari.md` §3.5,
//! `docs/direktif-mimarisi.md`.

pub mod agent;
pub mod analyze;
pub mod color;
pub mod lint;
pub mod look;
#[cfg(feature = "eval")]
pub mod report;
pub mod rules;
#[cfg(feature = "eval")]
pub mod sample;
mod schema;
pub mod spec;
pub mod telemetry;

pub use lint::{FRAMEWORK_SPRING, Finding, Level, lint};
pub use schema::json_schema;
