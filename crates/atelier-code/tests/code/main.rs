//! The runtime against hand-written modules: sandbox escapes (file, network, clock,
//! randomness, endless loops, memory), frame purity, the limits, and the output contract.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

mod escape;
mod library;
mod output;
mod purity;

use std::collections::BTreeMap;

use atelier_code::{CodeCode, LIMITS, LogicInput, LogicOutput, run};
use atelier_doc::{Canvas, Fps};

/// A frame of a 1280×720, 30 fps film; `seed` as given.
pub(crate) fn input(frame: i64, seed: Option<i64>) -> LogicInput {
    LogicInput {
        frame,
        fps: Fps { num: 30, den: 1 },
        start: 0,
        end: 60,
        canvas: Canvas {
            width_px: 1280,
            height_px: 720,
        },
        seed,
        props: BTreeMap::new(),
        slots: BTreeMap::new(),
    }
}

/// Runs `js`'s `evaluate` at frame 0 without a seed.
pub(crate) fn eval(js: &str) -> Result<LogicOutput, atelier_code::CodeError> {
    run(js.as_bytes(), "evaluate", &input(0, None), LIMITS)
}

/// The code `js` is refused with.
pub(crate) fn refused(js: &str) -> CodeCode {
    match eval(js) {
        Ok(out) => panic!("accepted: {out:?}\n{js}"),
        Err(e) => e.code,
    }
}
