//! The evaluator against small films: visibility, paint order, motions, keyframes and the
//! coded errors.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

mod camera;
mod common;
mod errors;
mod instants;
mod keyframes;
mod motions;
mod primitives;
mod scene;
mod shader;
mod space;
