//! Motion library and primitive contracts: the data the solver, the accept pipeline and the
//! linter read (ADR 0028).
//!
//! - [`library`]: the engine's motion library `atelier.motion@N` (`spec/02` §7), the tokens a
//!   document copies.
//! - [`contract`]: a primitive's contract (`spec/02` §10): parameters, slots, animatable
//!   properties, reading window, R11 rules, determinism.
//! - [`Contracts`]: the accept pipeline's contract check (`spec/02` §11).
//!
//! Both live as data files in this crate (`library/`, `primitives/`), built into the engine.
//! A published file never changes; a change is a new version.
//!
//! Architecture: `docs/mimari.md` §3.2–§3.3, `docs/cekirdek-mimari.md` §4, §8.1.

mod check;
mod contract;
mod library;
mod registry;

pub use check::{Contracts, READING_MS_PER_CHAR};
pub use contract::*;
pub use library::{LIBRARY, Library, claimed_version, latest, library, read_library, versions};
pub use registry::{contract, contracts, module_file, read_contract};
