//! The accept pipeline as the engine wires it (`spec/04` §4): the published primitive
//! contracts (ADR 0028) and the time solver (ADR 0027) fill the two hooks `atelier-doc` leaves
//! open. The wiring lives in `atelier-core` so the brain's WebAssembly build runs the same code
//! (ADR 0074); this module keeps the path the desktop, the sync server and `atelier-doc-apply`
//! use, and the SDK's roundtrip test goes through it (ADR 0059).

pub use atelier_core::accept::{birth, hooks};
