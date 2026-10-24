//! Banding after encoding (`render-mimarisi.md` §0 rule 6, §12; ADR 0053).
//!
//! Two halves, because the encoded frame is only seen after the encoder:
//! - **Gradient runs** in the rendered frame: rows and columns along which the 16-bit codes
//!   change smoothly and in one direction for at least [`MIN_RUN`] px — at most one 8-bit code
//!   per pixel, by at least two in all. Antialiased edges change faster and flat areas not at
//!   all, so neither is a run.
//! - **Bands** in the decoded frame along those runs: the decoded luma holds still in plateaus
//!   and steps between them. The source has no plateau there: it changes at every pixel. A step
//!   is a visible band when the plateaus on both sides are at least [`MIN_PLATEAU`] px wide and
//!   the step is at least [`STEP_CODES`] 8-bit sRGB codes: a stair a display shows as whole
//!   codes. 10-bit steps (a quarter code) are below it, and dither (A3.1) breaks the plateaus.
//!
//! CIEDE2000 of the step is reported too, but it is not the threshold: it weighs lightness
//! differences in the dark down (its `S_L`, fitted on surface colors on a mid-gray surround),
//! and a one-code 8-bit step on a dark ramp measures 0.37 there while it is the textbook band.
//!
//! The thresholds are house rules (ev kuralı), to be calibrated with the panel.

use atelier_media::Planes;
use atelier_media::color::{delta_e2000, rgb};
use serde::Serialize;

/// The shortest gradient run, px.
pub const MIN_RUN: usize = 32;

/// The narrowest plateau a band shows as, px.
pub const MIN_PLATEAU: usize = 8;

/// The smallest visible step, in 8-bit sRGB codes, the larger channel.
pub const STEP_CODES: f64 = 1.0;

/// The steepest gradient, in 16-bit luma per pixel: one 8-bit code.
const MAX_SLOPE: i64 = 257;

/// One gradient run of a frame: a row (`vertical: false`) or a column, from `start` for `len`
/// pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Run {
    /// The row's y or the column's x.
    pub line: u32,
    /// Whether the run goes down a column.
    pub vertical: bool,
    /// Its first pixel along the line.
    pub start: u32,
    /// Its length, px.
    pub len: u32,
}

/// The gradient runs of a frame of interleaved 16-bit sRGB codes.
#[must_use]
pub fn gradient_runs(rgb16: &[u16], width: u32, height: u32) -> Vec<Run> {
    let (w, h) = (width as usize, height as usize);
    // BT.709 luma of the codes, in 16-bit code units times 10 000: exact integers.
    let luma: Vec<i64> = rgb16
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| 2126 * i64::from(p[0]) + 7152 * i64::from(p[1]) + 722 * i64::from(p[2]))
        .collect();
    let mut runs = Vec::new();
    for y in 0..h {
        line_runs(|x| luma[y * w + x], w, y, false, &mut runs);
    }
    for x in 0..w {
        line_runs(|y| luma[y * w + x], h, x, true, &mut runs);
    }
    runs
}

fn line_runs(
    at: impl Fn(usize) -> i64,
    len: usize,
    line: usize,
    vertical: bool,
    out: &mut Vec<Run>,
) {
    let max = MAX_SLOPE * 10_000;
    let mut start = 0;
    let mut dir = 0i64;
    let close = |start: usize, end: usize, out: &mut Vec<Run>| {
        // [start, end] inclusive; the change over it at least two 8-bit codes.
        if end + 1 - start >= MIN_RUN && (at(end) - at(start)).abs() >= 2 * max {
            out.push(Run {
                line: u32::try_from(line).unwrap_or(u32::MAX),
                vertical,
                start: u32::try_from(start).unwrap_or(u32::MAX),
                len: u32::try_from(end + 1 - start).unwrap_or(u32::MAX),
            });
        }
    };
    for x in 1..len {
        let d = at(x) - at(x - 1);
        let smooth = d != 0 && d.abs() <= max && (dir == 0 || d.signum() == dir);
        if smooth {
            dir = d.signum();
        } else {
            close(start, x - 1, out);
            // A step that is smooth but turns starts a run at the turning pixel.
            (start, dir) = if d != 0 && d.abs() <= max {
                (x - 1, d.signum())
            } else {
                (x, 0)
            };
        }
    }
    if len > 0 {
        close(start, len - 1, out);
    }
}

/// The bands of one decoded frame along its source's runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Bands {
    /// Visible bands: steps of at least [`STEP_CODES`] between plateaus of at least
    /// [`MIN_PLATEAU`] px.
    pub visible: u64,
    /// The widest plateau seen in a run, px.
    pub widest: u32,
    /// The largest step between two wide plateaus, 8-bit sRGB codes.
    pub step_codes: f64,
    /// The largest step between two wide plateaus, ΔE2000.
    pub step_delta_e: f64,
}

impl Bands {
    /// Adds another frame's bands.
    pub fn add(&mut self, other: Bands) {
        self.visible += other.visible;
        self.widest = self.widest.max(other.widest);
        self.step_codes = self.step_codes.max(other.step_codes);
        self.step_delta_e = self.step_delta_e.max(other.step_delta_e);
    }
}

/// Measures `decoded` along `runs`.
#[must_use]
pub fn bands(decoded: &Planes, runs: &[Run]) -> Bands {
    let w = decoded.width as usize;
    let (cw, ch) = decoded.layout.chroma_size(decoded.width, decoded.height);
    let bits = decoded.layout.bits();
    let color = |x: usize, y: usize| {
        let cy = if ch == decoded.height { y } else { y / 2 };
        let c = cy * cw as usize + x / 2;
        rgb(decoded.y[y * w + x], decoded.cb[c], decoded.cr[c], bits)
    };
    let mut out = Bands::default();
    for run in runs {
        let pos = |i: usize| {
            let along = run.start as usize + i;
            if run.vertical {
                (run.line as usize, along)
            } else {
                (along, run.line as usize)
            }
        };
        let luma = |i: usize| {
            let (x, y) = pos(i);
            decoded.y[y * w + x]
        };
        // Plateaus: maximal stretches of equal decoded luma, as (first, len).
        let mut plateaus: Vec<(usize, usize)> = Vec::new();
        for i in 0..run.len as usize {
            match plateaus.last_mut() {
                Some((first, len)) if luma(*first) == luma(i) => *len += 1,
                _ => plateaus.push((i, 1)),
            }
        }
        for pair in plateaus.windows(2) {
            let ((a, a_len), (b, b_len)) = (pair[0], pair[1]);
            out.widest = out
                .widest
                .max(u32::try_from(a_len.max(b_len)).unwrap_or(u32::MAX));
            if a_len >= MIN_PLATEAU && b_len >= MIN_PLATEAU {
                let (pa, pb) = (pos(a + a_len - 1), pos(b));
                let (ca, cb) = (color(pa.0, pa.1), color(pb.0, pb.1));
                let codes = (0..3)
                    .map(|c| (ca[c] - cb[c]).abs() * 255.0)
                    .fold(0.0, f64::max);
                out.step_codes = out.step_codes.max(codes);
                out.step_delta_e = out.step_delta_e.max(delta_e2000(ca, cb));
                if codes >= STEP_CODES {
                    out.visible += 1;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A horizontal gradient of 16-bit grays from `a` to `b` over `w` px.
    fn ramp(from: u16, to: u16, width: u32, height: u32) -> Vec<u16> {
        let mut out = Vec::new();
        for _ in 0..height {
            for x in 0..width {
                let code = u32::from(from) + (u32::from(to) - u32::from(from)) * x / (width - 1);
                let code = u16::try_from(code).unwrap_or(u16::MAX);
                out.extend([code, code, code]);
            }
        }
        out
    }

    #[test]
    fn a_smooth_ramp_is_one_run_per_row_and_edges_are_none() {
        let rgb = ramp(0x2000, 0x3000, 256, 2);
        let runs = gradient_runs(&rgb, 256, 2);
        assert_eq!(runs.len(), 2, "{runs:?}");
        assert_eq!(
            (runs[0].start, runs[0].len, runs[0].vertical),
            (0, 256, false)
        );
        // A hard edge and flat sides: no run.
        let mut edge = vec![0u16; 64 * 3];
        edge[32 * 3..].fill(0xffff);
        assert_eq!(gradient_runs(&edge, 64, 1), []);
        // Too short a change: 1.5 8-bit codes over 64 px.
        assert_eq!(gradient_runs(&ramp(0x2000, 0x2000 + 385, 64, 1), 64, 1), []);
    }

    #[test]
    fn plateaus_and_steps_are_counted_on_the_decoded_luma() {
        let run = Run {
            line: 0,
            vertical: false,
            start: 0,
            len: 64,
        };
        let planes = |y: Vec<u16>| Planes {
            layout: atelier_media::Layout::Yuv422p10,
            width: 64,
            height: 1,
            y,
            cb: vec![512; 32],
            cr: vec![512; 32],
        };
        // Four plateaus of 16 px, two 8-bit codes apart in the dark: three steps.
        let stairs: Vec<u16> = (0..64u16).map(|x| 200 + 8 * (x / 16)).collect();
        let b = bands(&planes(stairs), &[run]);
        assert_eq!(b.widest, 16);
        assert_eq!(b.visible, 3, "{b:?}");
        // The same change at every pixel: no plateau, no band.
        let smooth: Vec<u16> = (0..64u16).map(|x| 200 + x / 2).collect();
        let b = bands(&planes(smooth), &[run]);
        assert_eq!(b.visible, 0);
        assert!(b.widest <= 2);
    }
}
