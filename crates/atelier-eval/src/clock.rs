//! When a frame is evaluated: at the frame itself, or at an instant between frames for motion
//! blur (ADR 0070).
//!
//! The solution places every anchor on the film's frame grid. An instant `num / den` of a frame
//! past frame `n` is evaluated on a grid `den` times finer: every anchor's frame and `n` are
//! multiplied by `den`, the frame rate too, and the instant is `n · den + num` on it. The curves
//! see the same exact ratios they see on the film's grid, so at `num = 0` the values are the
//! frame's own, bit for bit, and between frames they are the same curve's.

use atelier_doc::Fps;
use atelier_solver::Solution;

/// An instant between frames: `num / den` of a frame from the frame, `den > 0` and
/// `|num| ≤ den / 2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Offset {
    /// Numerator, negative before the frame.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

impl Offset {
    /// The frame itself.
    pub const ZERO: Offset = Offset { num: 0, den: 1 };

    /// Whether the offset lies within half a frame of its frame.
    #[must_use]
    pub fn is_valid(self) -> bool {
        self.den > 0 && self.num.checked_mul(2).is_some_and(|n| n.abs() <= self.den)
    }
}

/// The solution read at one instant.
pub(crate) struct Clock<'a> {
    pub(crate) solution: &'a Solution,
    fps: Fps,
    scale: i64,
    now: i64,
    frame: i64,
}

impl<'a> Clock<'a> {
    /// Frame `frame` plus `offset`, on the film whose rate is `fps`.
    pub(crate) fn new(solution: &'a Solution, fps: Fps, frame: i64, offset: Offset) -> Clock<'a> {
        Clock {
            solution,
            fps,
            scale: offset.den,
            now: frame.saturating_mul(offset.den).saturating_add(offset.num),
            frame,
        }
    }

    /// An anchor's frame on this clock's grid.
    pub(crate) fn frame(&self, anchor: &str) -> Option<i64> {
        self.solution
            .frame(anchor, self.fps)?
            .checked_mul(self.scale)
    }

    /// The frame an exact instant falls on, on this clock's grid: a repeated slot's later
    /// occurrence is its anchors shifted by whole periods, quantized like an anchor
    /// (`spec/01` §6.4).
    pub(crate) fn frame_of_ticks(&self, ticks: i128) -> Option<i64> {
        atelier_solver::frame(ticks, self.solution.ticks_per_ms(), self.fps)?
            .checked_mul(self.scale)
    }

    /// A keyframe's frame on this clock's grid.
    pub(crate) fn keyframe_frame(&self, layer: &str, keyframe: &str) -> Option<i64> {
        self.solution
            .keyframe_frame(layer, keyframe, self.fps)?
            .checked_mul(self.scale)
    }

    /// The grid's rate: the film's, `scale` times.
    pub(crate) fn fps(&self) -> Fps {
        Fps {
            num: self.fps.num.saturating_mul(self.scale),
            den: self.fps.den,
        }
    }

    /// How many times finer than the film's this grid is.
    pub(crate) fn scale(&self) -> i64 {
        self.scale
    }

    /// The film's own rate.
    pub(crate) fn film_fps(&self) -> Fps {
        self.fps
    }

    /// The instant, on the grid.
    pub(crate) fn now(&self) -> i64 {
        self.now
    }

    /// The frame the instant belongs to, on the film's grid: the one being exposed.
    pub(crate) fn film_frame(&self) -> i64 {
        self.frame
    }
}
