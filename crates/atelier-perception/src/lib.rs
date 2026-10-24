//! Motion telemetry and quality linters.
//!
//! - [`lint`]: document linters. Today the two of A1.4 (ADR 0028): the frameworks' default
//!   spring (`HRK-10`) and tokens that claim the motion library but differ from it
//!   (`spec/02` §7). The L1 package and motion telemetry are A3.2's.
//! - [`agent`]: the agent output schemas (A4.1, ADR 0065): the motion spec that the director
//!   plans with, the analyzer measures with and the critic critiques with, its [`agent::diff`],
//!   claims, routes, the judge's verdict and what the judge sees, the calibration pair.
//!   [`json_schema`] bundles them for `packages/types` (ADR 0016).
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/mimari.md` §3.5,
//! `docs/direktif-mimarisi.md`.

pub mod agent;
pub mod lint;
mod schema;

pub use lint::{FRAMEWORK_SPRING, Finding, Level, lint};
pub use schema::json_schema;
