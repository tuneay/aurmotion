//! Hairline flicker (`render-mimarisi.md` §12, ADR 0053): brightness that changes from frame to
//! frame in text that only moves.
//!
//! Text sliding horizontally on a flat ground keeps the light of each of its rows: area
//! coverage moves ink across columns, never between rows. The measure is the largest change of
//! a row's total luminance between consecutive frames, in luminance × px (a fully lit pixel is
//! 1). An exact rasterizer gives 0; a thin horizontal stroke whose coverage pulses as it moves
//! shows up in its rows. Vertical motion is the same measure on columns; other motion needs
//! the motion itself (A3.2's telemetry).

use atelier_render::Frame;
use serde::Serialize;

use crate::reference::Reference;

/// The worst row of a sequence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Flicker {
    /// The largest change of a row's luminance between two consecutive frames, luminance × px.
    pub worst: f64,
    /// The frame it changed into, counted from the first pushed.
    pub frame: u64,
    /// The row.
    pub row: u32,
}

/// Row luminance, frame after frame.
#[derive(Clone, Debug, Default)]
pub struct RowLight {
    last: Option<Vec<f64>>,
    frames: u64,
    worst: Flicker,
}

impl RowLight {
    /// No frames yet.
    #[must_use]
    pub fn new() -> RowLight {
        RowLight::default()
    }

    /// The next frame.
    pub fn push(&mut self, frame: &Frame) {
        let linear: Vec<f64> = frame.linear.iter().map(|&v| f64::from(v)).collect();
        self.push_linear(frame.width, &linear);
    }

    /// The next frame as its CPU reference.
    pub fn push_reference(&mut self, reference: &Reference) {
        self.push_linear(reference.width, &reference.linear);
    }

    fn push_linear(&mut self, width: u32, linear: &[f64]) {
        let rows: Vec<f64> = linear
            .chunks_exact(4 * width as usize)
            .map(|row| {
                row.as_chunks::<4>()
                    .0
                    .iter()
                    .map(|p| 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2])
                    .sum()
            })
            .collect();
        if let Some(last) = &self.last {
            for (y, (a, b)) in last.iter().zip(&rows).enumerate() {
                let d = (a - b).abs();
                if d > self.worst.worst {
                    self.worst = Flicker {
                        worst: d,
                        frame: self.frames,
                        row: u32::try_from(y).unwrap_or(u32::MAX),
                    };
                }
            }
        }
        self.last = Some(rows);
        self.frames += 1;
    }

    /// The worst row so far.
    #[must_use]
    pub fn worst(&self) -> Flicker {
        self.worst
    }
}
