//! Time solver: resolves intents and constraints into frame-quantized keyframes.
//!
//! The binding definition is `spec/03` (the constraint language and its solution) with
//! `spec/01` §6 (ticks and frame quantization); where the code and the spec disagree, the
//! code is wrong. The constraints are difference constraints (ADR 0018):
//!
//! - [`solve`]: the least solution in exact integer ticks, then forward-only snapping, then
//!   the keyframe checks (`spec/03` §5–§6).
//! - On a positive cycle, the conflict report: the fewest-edge cycle, its sources and remedies
//!   (`spec/03` §7). Its type, [`atelier_doc::Conflict`], travels in the rejection.
//! - [`Solver`]: the accept pipeline's solvability hook.
//! - [`frame()`] and [`Curve`]: frame quantization and frame-pure curve evaluation.
//! - Space (schema 2, `spec/03` §10): the same least solution and cycle report over positions,
//!   per axis; [`Solution::px`] gives a layer's resting position.
//!
//! Architecture: `docs/cekirdek-mimari.md` §2, §4, §8.1.

mod curve;
mod cycle;
mod frame;
mod graph;
mod longest;
mod primitive;
mod report;
mod snap;
mod solve;
mod space;

use atelier_doc::{Document, Solvability, Unsolvable};

pub use curve::{Curve, cubic_bezier, exp_in, spring};
pub use frame::{TICKS_PER_BEAT, frame, ms};
pub use solve::{Snapped, Solution, solve, solve_valid};
pub use space::SPACE_TICKS_PER_PX;

/// The solvability hook of the accept pipeline (`spec/04` §4 step 5).
#[derive(Clone, Copy, Debug, Default)]
pub struct Solver;

impl Solvability for Solver {
    fn check(&self, doc: &Document) -> Result<(), Unsolvable> {
        solve_valid(doc).map(|_| ())
    }
}
