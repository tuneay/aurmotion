//! The motion analyzer (`docs/cozumler.md` Y1.2, ADR 0081): from telemetry to the motions an
//! eye sees. Speed, acceleration and jerk are finite differences of the sampled values, per
//! frame; nothing is fitted where the engine knows the answer.
//!
//! - **A measured motion** is one property of one element over one window: a motion slot or a
//!   keyframe segment that moves it (the window the solution gives, exact), or, for a change
//!   no window explains (a code-backed primitive's own motion), the run of frames over which
//!   the value changes.
//! - **Its curve class** is read by replaying: the window's own curve, evaluated on the same
//!   frames, must give every sampled value to within [`ROUND_OFF`] of the motion's amplitude.
//!   If it does, the class is the curve's token; if the speed is constant, `linear`; otherwise
//!   `unclassified`, never a guess.
//! - **Its peak** is the frame of the largest central difference inside the window.
//! - **A spring's tail** runs on past its window (`spec/02` §5): its motion ends where the
//!   value stops changing, or where the next window on the property starts.
//! - **A camera cut** (ADR 0096) is not a step: no motion, speed or difference is read across
//!   it. A window the cut ends stops on the frame before it.

use atelier_doc::{Id, Rational};
use atelier_solver::Curve;

use crate::agent::CurveClass;
use crate::telemetry::{Element, Property, Sample, Source, Telemetry};

/// The largest difference, relative to a motion's amplitude, between a sampled value and the
/// replayed curve that still counts as the curve: f64 round-off of `v0 + (v1 − v0)·p` is a few
/// units in the last place of the larger value, below 10⁻¹² of amplitudes ≥ 10⁻³ of it; a
/// test derives the bound.
pub const ROUND_OFF: f64 = 1e-9;

/// One measured motion.
#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    /// The layer.
    pub element: Id,
    /// The property.
    pub property: Property,
    /// The frames it moves over, `[start, end]`: the last frame before it moves and the
    /// first at the value it reaches. A spring's run past its window's end.
    pub frames: (i64, i64),
    /// Its window in film milliseconds, exact: the slot's or the keyframes' (a spring's ends
    /// at T, before it settles), or the run's own for a change no window explains.
    pub ms: (Rational, Rational),
    /// The value at the start.
    pub from: f64,
    /// The value it reaches: at the window's end, or where a spring settles.
    pub to: f64,
    /// The curve it was measured to follow.
    pub class: CurveClass,
    /// The frame of its peak speed.
    pub peak: i64,
    /// Its fastest step, in its unit per frame.
    pub peak_speed: f64,
    /// The window of [`Element::windows`] it is, if any.
    pub window: Option<usize>,
    /// Its window is the film camera's (ADR 0096): the frame moved, not the element on it.
    pub camera: bool,
}

/// What the analyzer read from telemetry.
#[derive(Clone, Debug, PartialEq)]
pub struct Analysis {
    /// Every measured motion, by element, then start, then property.
    pub motions: Vec<Motion>,
    /// Each measured element's first visible frame and the frame after its last, by element.
    pub seen: Vec<(Id, i64, i64)>,
}

impl Analysis {
    /// The motions of `element`.
    pub fn of<'a>(&'a self, element: &'a str) -> impl Iterator<Item = &'a Motion> + 'a {
        self.motions
            .iter()
            .filter(move |m| m.element.as_str() == element)
    }
}

/// The analyzer over the whole film.
#[must_use]
pub fn analyze(t: &Telemetry) -> Analysis {
    let mut motions = Vec::new();
    let mut seen = Vec::new();
    for element in &t.elements {
        let Some(samples) = element.samples() else {
            continue;
        };
        let visible: Vec<i64> = samples
            .iter()
            .filter(|s| s.visible())
            .map(|s| s.frame)
            .collect();
        if let (Some(&a), Some(&b)) = (visible.first(), visible.last()) {
            seen.push((element.id.clone(), a, b + 1));
        }
        for property in [Property::X, Property::Y, Property::Scale, Property::Opacity] {
            motions.extend(property_motions(t, element, samples, property));
        }
    }
    motions.sort_by(|a, b| {
        (a.element.as_str(), a.frames.0, a.property).cmp(&(
            b.element.as_str(),
            b.frames.0,
            b.property,
        ))
    });
    Analysis { motions, seen }
}

/// A property's values over the element's span.
#[must_use]
pub fn series(samples: &[Sample], property: Property) -> Vec<f64> {
    samples.iter().map(|s| s.value(property)).collect()
}

/// First differences: `v[i + 1] − v[i]`, per frame (speed; of speed, acceleration; of that,
/// jerk).
#[must_use]
pub fn diff(values: &[f64]) -> Vec<f64> {
    values.windows(2).map(|w| w[1] - w[0]).collect()
}

/// Screen speed per step: the largest travel of any edge of the bounds between two frames,
/// design pixels per frame (as ADR 0070 measures a layer's travel under the shutter). `None`
/// where either frame has no bounds or the layer is not seen on both.
#[must_use]
pub fn screen_speed(samples: &[Sample]) -> Vec<Option<f64>> {
    samples
        .windows(2)
        .map(|w| match (w[0].bounds, w[1].bounds) {
            (Some(a), Some(b)) if w[0].visible() && w[1].visible() && !w[1].cut => {
                Some((0..4).map(|k| (b[k] - a[k]).abs()).fold(0.0, f64::max))
            }
            _ => None,
        })
        .collect()
}

/// Whether a step between two values moves at all: more than round-off of their magnitude.
fn moves(a: f64, b: f64) -> bool {
    (b - a).abs() > ROUND_OFF * a.abs().max(b.abs()).max(1.0)
}

/// One property's values over an element's span: which steps change it, and where the camera
/// cuts (ADR 0096).
struct Track {
    values: Vec<f64>,
    /// `changes[i]`: the step from `i` to `i + 1` moves the value. A step onto a cut does not:
    /// the frame was framed anew.
    changes: Vec<bool>,
    /// The indices the camera cuts on.
    cuts: Vec<usize>,
    /// The span's first frame.
    base: i64,
}

impl Track {
    fn of(element: &Element, samples: &[Sample], property: Property) -> Track {
        let values = series(samples, property);
        let changes = values
            .windows(2)
            .zip(&samples[1..])
            .map(|(w, next)| moves(w[0], w[1]) && !next.cut)
            .collect();
        let cuts = (1..values.len()).filter(|&i| samples[i].cut).collect();
        Track {
            values,
            changes,
            cuts,
            base: element.span.0,
        }
    }

    fn index(&self, frame: i64) -> Option<usize> {
        usize::try_from(frame - self.base)
            .ok()
            .filter(|&i| i < self.values.len())
    }

    fn frame(&self, i: usize) -> i64 {
        self.base + i64::try_from(i).unwrap_or(0)
    }

    /// The frames between the cuts around `[s, e]`: no difference reads past them.
    fn shot(&self, s: usize, e: usize) -> (usize, usize) {
        let lo = self
            .cuts
            .iter()
            .copied()
            .filter(|&c| c <= s)
            .max()
            .unwrap_or(0);
        let hi = self
            .cuts
            .iter()
            .copied()
            .find(|&c| c > e)
            .map_or(self.values.len() - 1, |c| c - 1);
        (lo, hi)
    }

    /// `e`, or the frame before the first cut in `(s, e]`: a window a cut ends stops there.
    fn before_cut(&self, s: usize, e: usize) -> usize {
        self.cuts
            .iter()
            .copied()
            .find(|&c| c > s && c <= e)
            .map_or(e, |c| c - 1)
    }
}

/// The motions of one property: one per window that moves it, then the runs no window
/// explains.
fn property_motions(
    tel: &Telemetry,
    element: &Element,
    samples: &[Sample],
    property: Property,
) -> Vec<Motion> {
    let track = Track::of(element, samples, property);
    let (values, changes) = (&track.values, &track.changes);
    let len = values.len();
    let mut covered = vec![false; changes.len()];
    let mut out = Vec::new();
    let starts: Vec<i64> = element
        .windows
        .iter()
        .filter(|w| w.moves.contains(&property))
        .map(|w| w.frames.0)
        .collect();
    for (wi, w) in element.windows.iter().enumerate() {
        if !w.moves.contains(&property) {
            continue;
        }
        let (Some(s), Some(e)) = (
            track.index(w.frames.0),
            track.index(w.frames.1).or(len.checked_sub(1)),
        ) else {
            continue;
        };
        let e = track.before_cut(s, e);
        // The motion runs from the window's start to its end; a spring's tail on until the
        // value stops changing or the next window on the property starts.
        let next = starts
            .iter()
            .copied()
            .filter(|&f| f > w.frames.0)
            .min()
            .and_then(|f| track.index(f))
            .unwrap_or(len - 1);
        let mut end = e.min(next);
        if matches!(w.curve, Curve::Spring { .. }) {
            end = s;
            while end < next && changes.get(end).copied().unwrap_or(false) {
                end += 1;
            }
            end = end.max(e.min(next));
        }
        if !(s..end).any(|i| changes[i]) {
            continue;
        }
        for c in &mut covered[s..end] {
            *c = true;
        }
        let class = classify(tel, values, s, e.min(end), track.base, w.curve, w.frames)
            .map_or_else(|| linear_or_unclassified(values, s, end), |()| w.class);
        let (peak, peak_speed) = peak(values, s, end, track.shot(s, end));
        out.push(Motion {
            element: element.id.clone(),
            property,
            frames: (track.frame(s), track.frame(end)),
            ms: w.ms,
            from: values[s],
            to: values[end],
            class,
            peak: track.frame(peak),
            peak_speed,
            window: Some(wi),
            camera: matches!(w.source, Source::Camera { .. }),
        });
    }
    out.extend(unexplained(tel, element, property, &track, &covered));
    out
}

/// The runs of change no window explains (a code-backed primitive's own motion).
fn unexplained(
    tel: &Telemetry,
    element: &Element,
    property: Property,
    track: &Track,
    covered: &[bool],
) -> Vec<Motion> {
    let (values, changes) = (&track.values, &track.changes);
    let mut out = Vec::new();
    let mut i = 0;
    while i < changes.len() {
        if !changes[i] || covered[i] {
            i += 1;
            continue;
        }
        let s = i;
        while i < changes.len() && changes[i] && !covered[i] {
            i += 1;
        }
        let end = i;
        let (peak, peak_speed) = peak(values, s, end, track.shot(s, end));
        let (f0, f1) = (track.frame(s), track.frame(end));
        out.push(Motion {
            element: element.id.clone(),
            property,
            frames: (f0, f1),
            ms: (tel.ms(f0), tel.ms(f1)),
            from: values[s],
            to: values[end],
            class: linear_or_unclassified(values, s, end),
            peak: track.frame(peak),
            peak_speed,
            window: None,
            camera: false,
        });
    }
    out
}

/// `Some(())` if replaying the window's curve over frames `[s, e]` gives every sampled value.
/// The target is implied by the curve's progress at the window's end (1 for every curve but a
/// spring, whose window ends before it settles).
fn classify(
    t: &Telemetry,
    v: &[f64],
    s: usize,
    e: usize,
    base: i64,
    curve: Curve,
    frames: (i64, i64),
) -> Option<()> {
    let at = |i: usize| {
        curve.at(
            frames.0,
            frames.1,
            base + i64::try_from(i).unwrap_or(0),
            t.fps,
        )
    };
    let reach = at(e);
    if reach == 0.0 || e <= s {
        return None;
    }
    let from = v[s];
    let target = from + (v[e] - from) / reach;
    let amplitude = (target - from).abs();
    let scale = amplitude.max(from.abs()).max(target.abs()).max(1.0);
    (s..=e)
        .all(|i| (v[i] - (from + (target - from) * at(i))).abs() <= ROUND_OFF * scale)
        .then_some(())
}

/// `linear` when every step over `[s, end]` is the same, to round-off; `unclassified`
/// otherwise.
fn linear_or_unclassified(v: &[f64], s: usize, end: usize) -> CurveClass {
    let steps = diff(&v[s..=end]);
    let Some(&first) = steps.first() else {
        return CurveClass::Unclassified;
    };
    let scale = v[s].abs().max(v[end].abs()).max(1.0);
    if first != 0.0 && steps.iter().all(|d| (d - first).abs() <= ROUND_OFF * scale) {
        CurveClass::Linear
    } else {
        CurveClass::Unclassified
    }
}

/// The frame of the largest central difference in `[s, end]` (the first of equals) and the
/// largest step; the differences read no frame outside `[lo, hi]`, the shot between cuts.
fn peak(v: &[f64], s: usize, end: usize, (lo, hi): (usize, usize)) -> (usize, f64) {
    let mut best = (s, -1.0);
    for i in s..=end {
        let central = (v[(i + 1).min(hi)] - v[i.saturating_sub(1).max(lo)]).abs();
        if central > best.1 {
            best = (i, central);
        }
    }
    let fastest = (s..end)
        .map(|i| (v[i + 1] - v[i]).abs())
        .fold(0.0, f64::max);
    (best.0, fastest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_off_bounds_the_evaluators_lerp() {
        // The evaluator writes v0 + (v1 − v0)·p. Over a canvas-sized range of values and every
        // progress on a fine grid, the error against the exact value (computed in a wider
        // form, via the identity's two orders) stays far below ROUND_OFF of the magnitude.
        let mut worst: f64 = 0.0;
        for (v0, v1) in [
            (0.0, 1.0),
            (960.0, 961.0),
            (-3840.0, 7680.0),
            (0.92, 1.0),
            (1.0, 0.0),
        ] {
            for k in 0..=1000 {
                let p = f64::from(k) / 1000.0;
                let a: f64 = v0 + (v1 - v0) * p;
                let b: f64 = v0 * (1.0 - p) + v1 * p;
                let scale = f64::max(f64::abs(v0), f64::abs(v1)).max(1.0);
                worst = worst.max((a - b).abs() / scale);
            }
        }
        assert!(worst < ROUND_OFF * 1e-3, "{worst}");
    }

    #[test]
    fn the_peak_is_the_largest_central_difference() {
        let v = [0.0, 0.0, 1.0, 3.0, 4.0, 4.0, 4.0];
        assert_eq!(peak(&v, 1, 4, (0, 6)), (2, 2.0));
        // A cut after frame 3: the difference at 3 does not read frame 4.
        assert_eq!(peak(&v, 1, 3, (0, 3)), (2, 2.0));
        assert_eq!(peak(&[0.0, 1.0, 9.0, 9.5], 0, 1, (0, 1)), (0, 1.0));
        let v = [0.0, 1.0, 2.0, 3.0];
        assert_eq!(linear_or_unclassified(&v, 0, 3), CurveClass::Linear);
        let v = [0.0, 1.0, 3.0, 4.0];
        assert_eq!(linear_or_unclassified(&v, 0, 3), CurveClass::Unclassified);
    }
}
