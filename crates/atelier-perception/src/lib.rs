//! Motion telemetry and quality linters.
//!
//! - [`lint`]: document linters. Today the two of A1.4 (ADR 0028): the frameworks' default
//!   spring (`HRK-10`) and tokens that claim the motion library but differ from it
//!   (`spec/02` §7). The L1 package and motion telemetry are A3.2's.
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/mimari.md` §3.5.

pub mod lint;

pub use lint::{FRAMEWORK_SPRING, Finding, Level, lint};
