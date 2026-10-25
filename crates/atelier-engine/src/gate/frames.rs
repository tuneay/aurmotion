//! Black or empty frames, and frame cadence (`render-mimarisi.md` §12, ADR 0057).

use atelier_media::Planes;
use atelier_render::{Frame, Op, RenderGraph};
use serde::Serialize;

/// What a rendered frame shows, for the empty-frame and cadence gates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Shown {
    /// Every pixel has the same code.
    pub flat: bool,
    /// A frame nobody meant: flat although the graph draws a shape or a text on it, or black
    /// on a ground that is not. A flat frame of a ground with nothing on it is meant.
    pub unexpected: bool,
}

impl Shown {
    /// Reads `frame` and the graph it was rendered from.
    #[must_use]
    pub fn of(frame: &Frame, graph: &RenderGraph) -> Shown {
        let rgb = frame.rgb16();
        let pixels = rgb.as_chunks::<3>().0;
        let flat = pixels.iter().all(|p| Some(p) == pixels.first());
        let black = flat && pixels.first().is_some_and(|p| *p == [0; 3]);
        let drawn = graph
            .nodes
            .iter()
            .any(|n| matches!(n.op, Op::Vector { .. }));
        let black_ground = graph.nodes.first().is_some_and(
            |n| matches!(n.op, Op::Composite { color, coverage: None, .. } if color[..3] == [0.0; 3]),
        );
        Shown {
            flat,
            unexpected: (flat && drawn) || (black && !black_ground),
        }
    }
}

/// Whether every sample of each decoded plane is the same.
#[must_use]
pub fn decoded_flat(planes: &Planes) -> bool {
    let same = |p: &[u16]| p.iter().all(|&s| Some(&s) == p.first());
    same(&planes.y) && same(&planes.cb) && same(&planes.cr)
}

/// The decoded film against the rendered one: frames that went flat in the encoder, and
/// frames the encoder repeated.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Decoded {
    /// Decoded frames.
    pub frames: u64,
    /// Frames flat after decoding but not before.
    pub went_flat: Vec<u64>,
    /// Frames identical to the one before after decoding but not before.
    pub repeated: Vec<u64>,
}

/// Follows a decode frame by frame.
#[derive(Clone, Debug, Default)]
pub struct DecodedFrames {
    last: Option<Planes>,
    out: Decoded,
}

impl DecodedFrames {
    /// No frames yet.
    #[must_use]
    pub fn new() -> DecodedFrames {
        DecodedFrames::default()
    }

    /// The next decoded frame, with whether its rendered frame was flat and whether it was
    /// the same as the rendered frame before it.
    pub fn push(&mut self, planes: Planes, rendered_flat: bool, rendered_repeat: bool) {
        let n = self.out.frames;
        if decoded_flat(&planes) && !rendered_flat {
            self.out.went_flat.push(n);
        }
        if self.last.as_ref() == Some(&planes) && !rendered_repeat {
            self.out.repeated.push(n);
        }
        self.last = Some(planes);
        self.out.frames += 1;
    }

    /// What was seen.
    #[must_use]
    pub fn finish(self) -> Decoded {
        self.out
    }
}

/// The decoded timestamps against the film's cadence: one frame every `den / num` s, from 0.
/// Returns the first frame whose timestamp is off, with the timestamp it should have had.
#[must_use]
pub fn cadence_break(
    timestamps: &[i64],
    time_base: (i64, i64),
    rate: (i64, i64),
) -> Option<(usize, i64)> {
    let (tb_num, tb_den) = time_base;
    let (num, den) = rate;
    // Frame k at k · den / num s, in units of tb_num / tb_den s.
    let expected = |k: i64| {
        let (top, bottom) = (k * den * tb_den, num * tb_num);
        (top + bottom / 2).div_euclid(bottom.max(1))
    };
    timestamps.iter().enumerate().find_map(|(k, &t)| {
        let want = expected(i64::try_from(k).unwrap_or(i64::MAX));
        (t != want).then_some((k, want))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cadence_from_zero_at_the_frame_rate_holds() {
        // MP4 at 30 fps: time base 1/15360, 512 per frame.
        let ts: Vec<i64> = (0..60).map(|k| 512 * k).collect();
        assert_eq!(cadence_break(&ts, (1, 15_360), (30, 1)), None);
        let mut skipped = ts.clone();
        skipped.remove(10);
        assert_eq!(
            cadence_break(&skipped, (1, 15_360), (30, 1)),
            Some((10, 5120))
        );
        let mut doubled = ts;
        doubled.insert(10, 4608);
        assert_eq!(
            cadence_break(&doubled, (1, 15_360), (30, 1)),
            Some((10, 5120))
        );
        // 30000/1001 in a 1/30000 time base: 1001 per frame.
        let ntsc: Vec<i64> = (0..10).map(|k| 1001 * k).collect();
        assert_eq!(cadence_break(&ntsc, (1, 30_000), (30_000, 1001)), None);
    }

    #[test]
    fn decoded_frames_that_change_what_was_rendered_are_named() {
        let planes = |y: u16| Planes {
            layout: atelier_media::Layout::Yuv420p8,
            width: 2,
            height: 2,
            y: vec![y, y, y, 16],
            cb: vec![128],
            cr: vec![128],
        };
        let mut d = DecodedFrames::new();
        d.push(planes(30), false, false);
        d.push(planes(30), false, false);
        d.push(planes(30), false, true);
        let mut flat = planes(16);
        flat.y = vec![16; 4];
        d.push(flat, false, false);
        let out = d.finish();
        assert_eq!(out.frames, 4);
        assert_eq!(out.repeated, [1]);
        assert_eq!(out.went_flat, [3]);
    }
}
