//! Flashes (`render-mimarisi.md` §12, WCAG 2.3.1 "Three Flashes or Below Threshold"), on the
//! rendered frames' linear light.
//!
//! WCAG's general flash threshold, as its Understanding note defines it:
//! - A **transition** is a change of relative luminance of at least 0.1 where the darker side
//!   is below 0.8. A **flash** is a pair of opposing transitions.
//! - It counts when the flashing area is at least a quarter of a 10° visual field: 341 × 256 px
//!   of a 1024 × 768 screen, `87 296 / 786 432` of the frame.
//! - The red flash: a pair of opposing transitions to or from a saturated red,
//!   `R / (R + G + B) ≥ 0.8`, each changing `max(0, R − G − B) · 320` by more than 20.
//!
//! Each pixel follows its own luminance: a transition is counted against the extreme reached
//! since its last one, so a slow fade is one transition, not many small ones. A frame
//! transitions when enough pixels transition at it in one direction. **Simplification,
//! stricter than WCAG:** the area is counted over the whole frame, not within one 10° field.

use atelier_render::Frame;
use serde::Serialize;

/// At most this many flashes in any one second (WCAG 2.3.1).
pub const MAX_FLASHES_PER_SECOND: u32 = 3;

/// The flashing area that counts, as a fraction of the frame: a quarter of a 10° field,
/// `341 · 256 / (1024 · 768)`.
pub const AREA: f64 = 87_296.0 / 786_432.0;

/// A pixel's signal since its last transition.
#[derive(Clone, Copy, Debug)]
struct Track {
    low: f32,
    high: f32,
    /// Whether the pixel was a saturated red where it reached `high`.
    high_red: bool,
    /// The last transition's direction: `1` up, `-1` down, `0` none yet.
    last: i8,
}

impl Track {
    fn new(v: f32, red: bool) -> Track {
        Track {
            low: v,
            high: v,
            high_red: red,
            last: 0,
        }
    }

    /// Follows `v` (`red`: the pixel is a saturated red now). Returns the direction of a
    /// transition it completes, `0` for none, and whether the transition's high end is a
    /// saturated red.
    fn step(&mut self, v: f32, red: bool, counts: impl Fn(f32, f32) -> bool) -> (i8, bool) {
        let (dir, high_red) = if self.last != 1 && counts(self.low, v) {
            (1, red)
        } else if self.last != -1 && counts(v, self.high) {
            (-1, self.high_red)
        } else {
            self.low = self.low.min(v);
            if v > self.high {
                self.high = v;
                self.high_red = red;
            }
            return (0, false);
        };
        *self = Track {
            low: v,
            high: v,
            high_red: red,
            last: dir,
        };
        (dir, high_red)
    }
}

/// The flash measurement: frames in, the worst second out.
#[derive(Clone, Debug)]
pub struct Flashes {
    rate: (u32, u32),
    general: Vec<Track>,
    red: Vec<Track>,
    /// Frame-level transitions: (frame index, direction), general and red.
    transitions: [Vec<(u64, i8)>; 2],
    frames: u64,
}

/// The worst second of a film.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FlashCount {
    /// General flashes in the worst one-second window.
    pub general: u32,
    /// Red flashes in the worst one-second window.
    pub red: u32,
    /// The frame that window starts at.
    pub at: u64,
}

impl Flashes {
    /// A measurement at `num / den` frames per second.
    #[must_use]
    pub fn new(num: u32, den: u32) -> Flashes {
        Flashes {
            rate: (num, den),
            general: Vec::new(),
            red: Vec::new(),
            transitions: [Vec::new(), Vec::new()],
            frames: 0,
        }
    }

    /// The next frame.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f32 is the frame's precision"
    )]
    pub fn push(&mut self, frame: &Frame) {
        let pixels = frame.linear.as_chunks::<4>().0.iter();
        let lum = |p: &[f32; 4]| 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
        let red = |p: &[f32; 4]| (p[0] - p[1] - p[2]).max(0.0) * 320.0;
        let saturated = |p: &[f32; 4]| p[0] >= 0.8 * (p[0] + p[1] + p[2]) && p[0] > 0.0;
        if self.frames == 0 {
            self.general = pixels.clone().map(|p| Track::new(lum(p), false)).collect();
            self.red = pixels.map(|p| Track::new(red(p), saturated(p))).collect();
            self.frames = 1;
            return;
        }
        let general = |a: f32, b: f32| b - a >= 0.1 && a.min(b) < 0.8;
        let mut counts = [[0u64; 2]; 2];
        for (i, p) in pixels.enumerate() {
            let (d, _) = self.general[i].step(lum(p), false, general);
            if d != 0 {
                counts[0][usize::from(d > 0)] += 1;
            }
            // The red end of a red transition is its high end: it must be a saturated red.
            let (d, high_red) = self.red[i].step(red(p), saturated(p), |a, b| b - a > 20.0);
            if d != 0 && high_red {
                counts[1][usize::from(d > 0)] += 1;
            }
        }
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_sign_loss,
            reason = "a positive pixel count, far below 2^53"
        )]
        let need = (AREA * self.general.len() as f64).ceil() as u64;
        for (kind, [down, up]) in counts.into_iter().enumerate() {
            for (n, dir) in [(up, 1), (down, -1)] {
                if n >= need {
                    let list = &mut self.transitions[kind];
                    // Frame-level transitions alternate too.
                    if list.last().is_none_or(|&(_, last)| last != dir) {
                        list.push((self.frames, dir));
                    }
                }
            }
        }
        self.frames += 1;
    }

    /// The worst one-second window so far.
    #[must_use]
    pub fn worst(&self) -> FlashCount {
        let (num, den) = self.rate;
        // Frames in one second, rounded down: a window never spans more than a second.
        let window = (u64::from(num) / u64::from(den.max(1))).max(1);
        let worst = |list: &[(u64, i8)]| {
            let mut best = (0u32, 0u64);
            for (i, &(start, _)) in list.iter().enumerate() {
                let n = list[i..]
                    .iter()
                    .take_while(|&&(f, _)| f < start + window)
                    .count();
                let flashes = u32::try_from(n / 2).unwrap_or(u32::MAX);
                if flashes > best.0 {
                    best = (flashes, start);
                }
            }
            best
        };
        let (general, at) = worst(&self.transitions[0]);
        let (red, red_at) = worst(&self.transitions[1]);
        FlashCount {
            general,
            red,
            at: if red > general { red_at } else { at },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(level: f32, w: u32, h: u32) -> Frame {
        Frame {
            width: w,
            height: h,
            linear: [level, level, level, 1.0].repeat((w * h) as usize),
            encoded: vec![0.0; (w * h * 4) as usize],
        }
    }

    fn count(frames: &[Frame]) -> FlashCount {
        let mut f = Flashes::new(30, 1);
        for frame in frames {
            f.push(frame);
        }
        f.worst()
    }

    #[test]
    fn alternating_black_and_white_flashes_fifteen_times_a_second() {
        let frames: Vec<Frame> = (0..60)
            .map(|i| flat(f32::from(u8::from(i % 2 == 0)), 8, 8))
            .collect();
        assert_eq!(count(&frames).general, 15);
    }

    #[test]
    fn three_flashes_a_second_is_the_limit() {
        // Five frames dark, five light: three flashes a second.
        let frames: Vec<Frame> = (0..90)
            .map(|i| flat(if (i / 5) % 2 == 0 { 0.05 } else { 0.6 }, 8, 8))
            .collect();
        assert_eq!(count(&frames).general, 3);
        // Four frames each: almost four.
        let frames: Vec<Frame> = (0..90)
            .map(|i| flat(if (i / 4) % 2 == 0 { 0.05 } else { 0.6 }, 8, 8))
            .collect();
        assert!(count(&frames).general > MAX_FLASHES_PER_SECOND);
    }

    #[test]
    fn a_fade_is_one_transition_and_a_small_change_none() {
        let fade: Vec<Frame> = (0..30)
            .map(|i| flat(f32::from(u8::try_from(i).unwrap_or(0)) / 29.0, 8, 8))
            .collect();
        assert_eq!(count(&fade).general, 0);
        let small: Vec<Frame> = (0..30)
            .map(|i| flat(if i % 2 == 0 { 0.30 } else { 0.38 }, 8, 8))
            .collect();
        assert_eq!(count(&small).general, 0);
        // Bright to brighter: the darker side is above 0.8.
        let bright: Vec<Frame> = (0..30)
            .map(|i| flat(if i % 2 == 0 { 0.82 } else { 1.0 }, 8, 8))
            .collect();
        assert_eq!(count(&bright).general, 0);
    }

    #[test]
    fn a_small_area_does_not_flash() {
        // 10 % of the frame flips, under the 11.1 % of a 10° field.
        let frames: Vec<Frame> = (0..30)
            .map(|i| {
                let mut f = flat(0.0, 10, 10);
                if i % 2 == 0 {
                    for p in f.linear.as_chunks_mut::<4>().0.iter_mut().take(10) {
                        p[..3].copy_from_slice(&[1.0, 1.0, 1.0]);
                    }
                }
                f
            })
            .collect();
        assert_eq!(count(&frames).general, 0);
    }

    #[test]
    fn saturated_red_flashes_count_on_their_own() {
        // A red that does not change luminance by 0.1 still flashes red.
        let frames: Vec<Frame> = (0..60)
            .map(|i| {
                let mut f = flat(0.0, 4, 4);
                if i % 2 == 0 {
                    for p in f.linear.as_chunks_mut::<4>().0 {
                        p[..3].copy_from_slice(&[0.4, 0.0, 0.0]);
                    }
                }
                f
            })
            .collect();
        let c = count(&frames);
        assert_eq!(c.general, 0, "0.2126 · 0.4 < 0.1");
        assert_eq!(c.red, 15);
    }
}
