//! The L1 rules and the analyzer's checks on telemetry (`docs/mimari.md` §3.5, ADR 0083), as
//! critiques: time, elements, measure, expectation and suggestion (FELSEFE, principle 10).
//! Every number comes from the research report's rule table
//! (`docs/arastirma/01-motion-design-ve-ai-slop.md` §8), with its code and evidence; a rule
//! that is derived states its derivation and a test redoes it. No rule rejects: the accept
//! pipeline rejects, the linter reports.
//!
//! What the telemetry cannot see is reported as `unmeasured`, with the engine's reason: a
//! layer that does not evaluate, a contrast over a layer whose pixels only a render knows.

use std::collections::BTreeMap;

use atelier_doc::{Id, Rational, TextRole};

use crate::agent::{
    Critique, Evidence, Level, Measure, MeasureUnit, Suggestion, cmp, description, id, rational,
    sub,
};
use crate::analyze::{Analysis, Motion, ROUND_OFF, screen_speed, series};
use crate::color::{apca, coded, contrast, encode, linear, luminance, over};
use crate::telemetry::{Drawn, Element, Property, Sample, Telemetry};

pub use crate::agent::UNMEASURED;

/// The code of a critique on two read texts that overlap (`docs/mimari.md` §3.5,
/// `docs/cozumler.md` Y1.2: "istenmeyen çarpışma"); a house rule.
pub const COLLISION: &str = "collision";

/// `TYP-01`: the hold below which a read text warns, the larger of 5/6 s and `chars / 17` s,
/// and below which it is an error, `chars / 20` s (Netflix's 17 and 20 characters a second and
/// its 5/6 s minimum).
#[must_use]
pub fn reading_ms(chars: usize) -> (Rational, Rational) {
    let n = i128::try_from(chars).unwrap_or(i128::MAX / 2000);
    let comfortable = rational(n * 1000, 17);
    let floor = rational(2500, 3);
    let warn = if cmp(&comfortable, &floor).is_gt() {
        comfortable
    } else {
        floor
    };
    (warn, rational(n * 1000, 20))
}

/// `TYP-07` (WCAG 1.4.3): the least contrast of normal text, and of large text (≥ 24 px at
/// 1080p).
pub const CONTRAST: (f64, f64) = (4.5, 3.0);

/// `TYP-07`'s warning (APCA, a draft standard): the least `|Lc|` of body text, and of headings
/// (the large text of WCAG).
pub const APCA_LC: (f64, f64) = (60.0, 45.0);

/// Large text for `TYP-07`: an em of at least 24 px at 1080p.
pub const LARGE_PX_1080: f64 = 24.0;

/// `TYP-01`, `TYP-07`: a text is fully entered once it is at least this opaque.
pub const READ_OPACITY: f64 = 0.9;

/// `GRS-12` (SMPTE ST 2046-1, EBU R95): the title-safe inset per edge, 5 %, and the
/// action-safe inset, 3.5 %, in thousandths of the side.
pub const SAFE_PERMILLE: (i64, i64) = (50, 35);

/// `GRS-14` (WCAG 2.3.1): at most three flashes in any second.
pub const MAX_FLASHES: u32 = 3;

/// `GRS-14`: the flashing area that counts, a quarter of a 10° field, `341 · 256 / (1024 · 768)`
/// of the frame (as the engine's pixel gate reads it).
pub const FLASH_AREA: f64 = 87_296.0 / 786_432.0;

/// `HRK-01`: more than this many independent spatial starts on one frame (±1) is an error
/// (FELSEFE's zero-tolerance list; ADR 0083 records the table's warning–error split).
pub const MAX_STARTS: usize = 3;

/// `HRK-01`: a spatial start counts when it moves more than 2 % of the frame's diagonal, or
/// scales by more than 5 %, in thousandths.
pub const START_PERMILLE: (i64, i64) = (20, 50);

/// `HRK-04`: a stagger of at least this many items whose offsets vary less than
/// [`STAGGER_CV_PERMILLE`] reads mechanical.
pub const STAGGER_ITEMS: usize = 4;

/// `HRK-04`: the offsets' coefficient of variation below which a stagger is mechanical, 5 %.
pub const STAGGER_CV_PERMILLE: i64 = 50;

/// `HRK-14`: a step change of speed larger than this share of the motion's peak, in
/// thousandths, is a jump; a stop from it, a stop without slowing.
pub const SPEED_JUMP_PERMILLE: i64 = 500;

/// `HRK-16`: a sharp edge moving more than this many pixels a frame at 1080p strobes without
/// motion blur.
pub const STROBE_PX_1080: f64 = 10.0;

/// Every check on the film's telemetry, by start, then rule, then elements.
#[must_use]
pub fn check(t: &Telemetry, a: &Analysis) -> Vec<Critique> {
    let mut out = Vec::new();
    unmeasured(t, &mut out);
    for e in &t.elements {
        if e.samples().is_none() {
            continue;
        }
        reading(t, e, &mut out);
        contrast_of(t, e, &mut out);
        safe_area(t, e, &mut out);
        strobe(t, e, &mut out);
        speed_jumps(t, e, a, &mut out);
        linear_easing(e, a, &mut out);
    }
    simultaneous(t, a, &mut out);
    stagger(t, a, &mut out);
    collisions(t, &mut out);
    flashes(t, &mut out);
    out.sort_by(|x, y| {
        cmp(&x.start_ms, &y.start_ms)
            .then_with(|| x.rule.cmp(&y.rule))
            .then_with(|| x.elements.cmp(&y.elements))
    });
    out
}

/// What the evaluator or the geometry reader stopped on, by element: an error of the text's
/// setting (a missing glyph, a weight outside the font's range) is `TYP-08`, the rest is
/// `unmeasured`.
fn unmeasured(t: &Telemetry, out: &mut Vec<Critique>) {
    for e in &t.elements {
        let (why, what) = match (&e.track, &e.bounds) {
            (Err(why), _) => (why, "frames"),
            (Ok(_), Err(why)) => (why, "bounds"),
            (Ok(_), Ok(())) => continue,
        };
        let text_code = matches!(
            why.code.as_str(),
            "missing_glyph" | "weight" | "font" | "cap_height" | "direction"
        );
        let (rule, level, evidence, advice) = if text_code {
            (
                "TYP-08",
                Level::Error,
                Evidence::Standard,
                "the text cannot be set in its font as written; a renderer would fall back or fail",
            )
        } else {
            (
                UNMEASURED,
                Level::Info,
                Evidence::HouseRule,
                "telemetry names it instead of writing 0",
            )
        };
        out.push(critique(
            rule,
            level,
            evidence,
            e.span_ms,
            vec![e.id.clone()],
            measure(what, Rational { num: 0, den: 1 }, MeasureUnit::Count),
            None,
            format!(
                "{} not measured: {} at {}: {}; {advice}",
                e.id.as_str(),
                why.code,
                if why.path.is_empty() {
                    "the root"
                } else {
                    &why.path
                },
                why.message
            ),
        ));
    }
}

/// How a read text is held in its reading window (`TYP-01`).
enum Hold {
    /// Fully in and at least [`READ_OPACITY`] opaque over these frames, `[start, end)`: from
    /// the first such frame until it starts leaving or fades below.
    Held(i64, i64),
    /// Never so inside the window.
    Never,
}

/// The hold of a read text with a reading window; `None` for any other element.
fn hold(e: &Element) -> Option<Hold> {
    if e.text_role != TextRole::Read {
        return None;
    }
    let (from, to) = e.reading?;
    let held = |f: i64| {
        e.at(f)
            .is_some_and(|s| s.visible() && s.opacity >= READ_OPACITY)
    };
    let Some(start) = (from..to).find(|&f| held(f)) else {
        return Some(Hold::Never);
    };
    let end = (start..to).find(|&f| !held(f)).unwrap_or(to);
    Some(Hold::Held(start, end))
}

/// `TYP-01`: a read text is held at least `max(5/6 s, chars / 17 s)`; under `chars / 20 s` is an
/// error.
fn reading(t: &Telemetry, e: &Element, out: &mut Vec<Critique>) {
    let (Some(held), Some(text)) = (hold(e), &e.text) else {
        return;
    };
    let (window, ms) = match held {
        Hold::Held(s, f) => ((t.ms(s), t.ms(f)), sub(t.ms(f), t.ms(s))),
        Hold::Never => {
            let (s, f) = e.reading.unwrap_or(e.span);
            ((t.ms(s), t.ms(f)), Rational { num: 0, den: 1 })
        }
    };
    let (warn, error) = reading_ms(text.chars);
    let (level, expected) = if cmp(&ms, &error).is_lt() {
        (Level::Error, error)
    } else if cmp(&ms, &warn).is_lt() {
        (Level::Warning, warn)
    } else {
        return;
    };
    out.push(critique(
        "TYP-01",
        level,
        Evidence::Recommendation,
        window,
        vec![e.id.clone()],
        measure("hold", ms, MeasureUnit::Ms),
        Some(measure("hold", expected, MeasureUnit::Ms)),
        format!(
            "{} is held {} ms after it is fully in, for {} characters; hold it at least {} ms \
             (max(5/6 s, characters / 17 s); under characters / 20 s is an error)",
            e.id.as_str(),
            crate::agent::ms(ms),
            text.chars,
            crate::agent::ms(expected)
        ),
    ));
}

/// The colour under a sample at its frame, if every layer under its bounds is a flat fill:
/// the canvas's ground and the fills over it, in paint order, in linear light. `Err` names the
/// first layer whose pixels only a render knows.
fn backdrop(t: &Telemetry, s: &Sample) -> Result<[f64; 3], Id> {
    let mut under: Vec<(&Element, &Sample)> = t
        .elements
        .iter()
        .filter_map(|o| o.at(s.frame).map(|os| (o, os)))
        .filter(|(_, os)| os.z < s.z && os.visible())
        .filter(|(_, os)| match (os.bounds, s.bounds) {
            (Some(a), Some(b)) => intersection(a, b) > 0.0,
            _ => true,
        })
        .collect();
    under.sort_by_key(|(_, os)| os.z);
    let mut c = linear(coded(&t.background));
    for (o, os) in under {
        match (os.drawn, &os.ink) {
            (Drawn::Fill, Some(ink)) => c = over(c, linear(coded(ink)), os.opacity),
            _ => return Err(o.id.clone()),
        }
    }
    Ok(c)
}

/// `TYP-07`: the worst contrast of a read text over its hold, against what lies under it.
fn contrast_of(t: &Telemetry, e: &Element, out: &mut Vec<Critique>) {
    let (Some(Hold::Held(start, end)), Some(text)) = (hold(e), &e.text) else {
        return;
    };
    let mut worst: Option<(f64, f64, i64)> = None;
    let mut hidden: BTreeMap<Id, (i64, i64)> = BTreeMap::new();
    let mut large = false;
    for f in start..end {
        let Some(s) = e.at(f) else { continue };
        let Some(ink) = &s.ink else { continue };
        #[expect(clippy::cast_precision_loss, reason = "type sizes are small integers")]
        let em = text.size_px as f64 * s.scale * t.px_1080();
        large = em >= LARGE_PX_1080;
        match backdrop(t, s) {
            Ok(ground) => {
                let glyph = over(ground, linear(coded(ink)), s.opacity);
                let ratio = contrast(glyph, ground);
                let lc = apca(encode(glyph), encode(ground)).abs();
                if worst.is_none_or(|(r, _, _)| ratio < r) {
                    worst = Some((ratio, lc, f));
                }
            }
            Err(under) => {
                let span = hidden.entry(under).or_insert((f, f));
                span.1 = f + 1;
            }
        }
    }
    for (under, (s, f)) in hidden {
        out.push(critique(
            UNMEASURED,
            Level::Info,
            Evidence::Standard,
            (t.ms(s), t.ms(f)),
            vec![e.id.clone(), under.clone()],
            measure("frames", rational(i128::from(f - s), 1), MeasureUnit::Count),
            None,
            format!(
                "TYP-07: the contrast of {} over {} needs the rendered frame; the engine's pixel \
                 gates read it",
                e.id.as_str(),
                under.as_str()
            ),
        ));
    }
    let Some((ratio, lc, frame)) = worst else {
        return;
    };
    let (least, least_lc) = if large {
        (CONTRAST.1, APCA_LC.1)
    } else {
        (CONTRAST.0, APCA_LC.0)
    };
    let at = (t.ms(frame), t.ms(frame + 1));
    if ratio < least {
        out.push(critique(
            "TYP-07",
            Level::Error,
            Evidence::Standard,
            at,
            vec![e.id.clone()],
            measure("contrast", permille(ratio), MeasureUnit::Permille),
            Some(measure("contrast", permille(least), MeasureUnit::Permille)),
            format!(
                "{} reads at {ratio:.2}:1 against what lies under it; {} text needs {least}:1 \
                 (WCAG 1.4.3)",
                e.id.as_str(),
                if large { "large" } else { "normal" }
            ),
        ));
    } else if lc < least_lc {
        out.push(critique(
            "TYP-07",
            Level::Warning,
            Evidence::Recommendation,
            at,
            vec![e.id.clone()],
            measure("apca_lc", permille(lc), MeasureUnit::Permille),
            Some(measure(
                "apca_lc",
                permille(least_lc),
                MeasureUnit::Permille,
            )),
            format!(
                "{} has APCA Lc {lc:.1}; {} wants at least {least_lc} (APCA, a draft standard)",
                e.id.as_str(),
                if large { "a heading" } else { "body text" }
            ),
        ));
    }
}

/// `GRS-12`: a read text's ink inside title safe (5 % per edge) while it is held is the
/// standard; any other drawn element at rest outside action safe (3.5 %) warns.
fn safe_area(tel: &Telemetry, element: &Element, out: &mut Vec<Critique>) {
    let Some(samples) = element.samples() else {
        return;
    };
    let (width, height) = (f64::from(tel.width_px), f64::from(tel.height_px));
    let inset = |permille: i64| {
        #[expect(clippy::cast_precision_loss, reason = "a small integer")]
        let k = permille as f64 / 1000.0;
        [
            k * width,
            k * height,
            width - k * width,
            height - k * height,
        ]
    };
    let read = element.text_role == TextRole::Read;
    let frames: Vec<&Sample> = if read {
        let Some(Hold::Held(s, f)) = hold(element) else {
            return;
        };
        samples
            .iter()
            .filter(|x| x.frame >= s && x.frame < f)
            .collect()
    } else {
        // At rest: seen, and where it was the frame before.
        samples
            .windows(2)
            .filter(|p| p[1].visible() && p[0].bounds == p[1].bounds)
            .map(|p| &p[1])
            .filter(|x| {
                matches!(
                    x.drawn,
                    Drawn::Shape | Drawn::Vector | Drawn::Text | Drawn::Drawing
                )
            })
            .collect()
    };
    let safe = inset(if read {
        SAFE_PERMILLE.0
    } else {
        SAFE_PERMILLE.1
    });
    let mut worst: Option<(f64, i64, i64)> = None;
    for s in frames {
        let Some(b) = s.bounds else { continue };
        let outside = [
            safe[0] - b[0],
            safe[1] - b[1],
            b[2] - safe[2],
            b[3] - safe[3],
        ]
        .into_iter()
        .fold(0.0, f64::max);
        if outside > ROUND_OFF * width.max(height) {
            worst = Some(match worst {
                None => (outside, s.frame, s.frame + 1),
                Some((o, a, _)) => (o.max(outside), a, s.frame + 1),
            });
        }
    }
    let Some((outside, s, f)) = worst else { return };
    let (level, which, share) = if read {
        (Level::Error, "title safe", "5 %")
    } else {
        (Level::Warning, "action safe", "3.5 %")
    };
    out.push(critique(
        "GRS-12",
        level,
        Evidence::Standard,
        (tel.ms(s), tel.ms(f)),
        vec![element.id.clone()],
        measure("outside", milli(outside), MeasureUnit::Px),
        Some(measure(
            "outside",
            Rational { num: 0, den: 1 },
            MeasureUnit::Px,
        )),
        format!(
            "{} reaches {outside:.1} px past {which} ({share} per edge, SMPTE ST 2046-1); bring it \
             inside",
            element.id.as_str()
        ),
    ));
}

/// `HRK-16`: a sharp edge faster than 10 px a frame at 1080p strobes with the shutter closed.
fn strobe(t: &Telemetry, e: &Element, out: &mut Vec<Critique>) {
    let Some(samples) = e.samples() else { return };
    let speeds = screen_speed(samples);
    let mut run: Option<(f64, i64, i64)> = None;
    let flush = |run: &mut Option<(f64, i64, i64)>, out: &mut Vec<Critique>| {
        if let Some((px, s, f)) = run.take() {
            out.push(critique(
                "HRK-16",
                Level::Warning,
                Evidence::Recommendation,
                (t.ms(s), t.ms(f)),
                vec![e.id.clone()],
                measure("screen_speed", milli(px), MeasureUnit::Px),
                Some(measure("screen_speed", milli(STROBE_PX_1080), MeasureUnit::Px)),
                format!(
                    "{} moves up to {px:.1} px a frame at 1080p with the shutter closed; it strobes \
                     past {STROBE_PX_1080}. Slow it, or blur it: the engine has the shutter \
                     (ADR 0070), the document cannot carry it yet (roadmap 1.5)",
                    e.id.as_str()
                ),
            ));
        }
    };
    for (i, speed) in speeds.iter().enumerate() {
        let px = speed.unwrap_or(0.0) * t.px_1080();
        let frame = samples[i].frame;
        if px > STROBE_PX_1080 {
            run = Some(match run {
                None => (px, frame, frame + 2),
                Some((p, s, _)) => (p.max(px), s, frame + 2),
            });
        } else {
            flush(&mut run, out);
        }
    }
    flush(&mut run, out);
}

/// `HRK-14`: speed changes by more than half the motion's peak in one frame where a motion
/// hands over to the next (a keyframe, an interrupting motion), or a motion stops without
/// slowing where nothing cuts it. A motion that starts from rest is not a jump: entering with
/// momentum is what an ease-out is for.
fn speed_jumps(tel: &Telemetry, element: &Element, analysis: &Analysis, out: &mut Vec<Critique>) {
    let Some(samples) = element.samples() else {
        return;
    };
    let base = element.span.0;
    for property in [Property::X, Property::Y, Property::Scale] {
        let v = series(samples, property);
        let motions: Vec<&Motion> = analysis
            .of(element.id.as_str())
            .filter(|m| m.property == property)
            .collect();
        let mut boundaries: Vec<i64> = motions
            .iter()
            .flat_map(|m| [m.frames.0, m.frames.1])
            .collect();
        boundaries.sort_unstable();
        boundaries.dedup();
        for f in boundaries {
            let Ok(i) = usize::try_from(f - base) else {
                continue;
            };
            if i == 0 || i + 1 >= v.len() || samples[i].cut || samples[i + 1].cut {
                // The span's own edges are cuts, as the camera's are (ADR 0096).
                continue;
            }
            let (v_in, v_out) = (v[i] - v[i - 1], v[i + 1] - v[i]);
            let still = |d: f64| d.abs() <= ROUND_OFF * v[i].abs().max(1.0);
            if still(v_in) {
                continue;
            }
            let peak = motions
                .iter()
                .filter(|m| m.frames.0 <= f && f <= m.frames.1)
                .map(|m| m.peak_speed)
                .fold(0.0, f64::max);
            let jump = (v_out - v_in).abs();
            if peak <= 0.0 || jump <= peak * 0.5 {
                continue;
            }
            let stop = still(v_out);
            out.push(critique(
                "HRK-14",
                Level::Warning,
                Evidence::Recommendation,
                (tel.ms(f), tel.ms(f + 1)),
                vec![element.id.clone()],
                measure("speed_jump", permille(jump / peak), MeasureUnit::Permille),
                Some(measure(
                    "speed_jump",
                    rational(i128::from(SPEED_JUMP_PERMILLE), 1000),
                    MeasureUnit::Permille,
                )),
                format!(
                    "{}.{} {} at {} ms: its speed changes by {:.0} % of its peak in one frame; \
                     ease it {}",
                    element.id.as_str(),
                    property.name(),
                    if stop {
                        "stops without slowing"
                    } else {
                        "jumps"
                    },
                    crate::agent::ms(tel.ms(f)),
                    100.0 * jump / peak,
                    if stop { "out" } else { "through the handover" }
                ),
            ));
        }
    }
}

/// `HRK-06`: a spatial motion at constant speed. A deliberate one (a loop, a progress bar, a
/// constant camera drift through a cut) says so in its cause.
fn linear_easing(e: &Element, a: &Analysis, out: &mut Vec<Critique>) {
    let mut seen: Vec<Option<usize>> = Vec::new();
    for m in a.of(e.id.as_str()) {
        // The camera's motion is the frame's, not this element's (ADR 0096).
        if m.camera || !m.property.spatial() || m.class != crate::agent::CurveClass::Linear {
            continue;
        }
        if m.window.is_some() && seen.contains(&m.window) {
            continue;
        }
        seen.push(m.window);
        out.push(critique(
            "HRK-06",
            Level::Warning,
            Evidence::Standard,
            m.ms,
            vec![e.id.clone()],
            measure("speed", milli(m.peak_speed), unit_of(m.property)),
            None,
            format!(
                "{}.{} moves at constant speed, {:.2} a frame; a spatial motion eases (a library \
                 curve), unless its cause says why it must not",
                e.id.as_str(),
                m.property.name(),
                m.peak_speed
            ),
        ));
    }
}

/// `HRK-01`: independent elements whose spatial motion starts on one frame (±1). A motion
/// counts when it travels more than 2 % of the diagonal or scales by more than 5 %; members of
/// one group count once.
fn simultaneous(tel: &Telemetry, analysis: &Analysis, out: &mut Vec<Critique>) {
    let (width, height) = (f64::from(tel.width_px), f64::from(tel.height_px));
    let diagonal = width.hypot(height);
    #[expect(clippy::cast_precision_loss, reason = "small integers")]
    let (travel, grow) = (
        START_PERMILLE.0 as f64 / 1000.0 * diagonal,
        START_PERMILLE.1 as f64 / 1000.0,
    );
    let mut starts: Vec<(i64, Id, Id)> = Vec::new();
    for e in &tel.elements {
        // One window's x and y travel together.
        let mut by_window: BTreeMap<(i64, Option<usize>), (f64, f64, f64)> = BTreeMap::new();
        // The camera moves every element at once; it is one motion of the frame (ADR 0096).
        for m in analysis
            .of(e.id.as_str())
            .filter(|m| m.property.spatial() && !m.camera)
        {
            let entry = by_window
                .entry((m.frames.0, m.window))
                .or_insert((0.0, 0.0, 0.0));
            match m.property {
                Property::X => entry.0 = m.to - m.from,
                Property::Y => entry.1 = m.to - m.from,
                _ => {
                    entry.2 = if m.from.abs() > 0.0 {
                        (m.to / m.from - 1.0).abs()
                    } else {
                        f64::INFINITY
                    }
                }
            }
        }
        let key = group_key(e);
        for ((frame, _), (dx, dy, ds)) in by_window {
            if dx.hypot(dy) > travel || ds > grow {
                starts.push((frame, key.clone(), e.id.clone()));
            }
        }
    }
    starts.sort();
    let mut i = 0;
    let mut reported_until = i64::MIN;
    while i < starts.len() {
        let center = starts[i].0 + 1;
        let near: Vec<&(i64, Id, Id)> = starts
            .iter()
            .filter(|s| (s.0 - center).abs() <= 1)
            .collect();
        let mut keys: Vec<&Id> = near.iter().map(|s| &s.1).collect();
        keys.sort();
        keys.dedup();
        if keys.len() > MAX_STARTS && center - 1 > reported_until {
            let mut elements: Vec<Id> = near.iter().map(|s| s.2.clone()).collect();
            elements.sort();
            elements.dedup();
            let first = near.iter().map(|s| s.0).min().unwrap_or(center);
            let last = near.iter().map(|s| s.0).max().unwrap_or(center);
            out.push(critique(
                "HRK-01",
                Level::Error,
                Evidence::Recommendation,
                (tel.ms(first), tel.ms(last + 1)),
                elements,
                measure(
                    "simultaneous_starts",
                    rational(i128::try_from(keys.len()).unwrap_or(0), 1),
                    MeasureUnit::Count,
                ),
                Some(measure(
                    "simultaneous_starts",
                    rational(i128::try_from(MAX_STARTS).unwrap_or(0), 1),
                    MeasureUnit::Count,
                )),
                format!(
                    "{} independent elements start moving within one frame at {} ms; at most \
                     {MAX_STARTS} (the eye tracks few moving objects): stagger them or move \
                     them as one group",
                    keys.len(),
                    crate::agent::ms(tel.ms(first))
                ),
            ));
            reported_until = last + 1;
        }
        i += 1;
    }
}

/// The node an element's motion counts under for `HRK-01`: its group, if it hangs from one;
/// otherwise itself.
fn group_key(e: &Element) -> Id {
    e.group.clone().unwrap_or_else(|| e.id.clone())
}

/// `HRK-04`: the siblings of one parent, in start order, staggered by offsets whose
/// coefficient of variation is under 5 %, with at least four items: a mechanical rhythm,
/// unless the offset comes from the content (a reading time, an item's length).
fn stagger(t: &Telemetry, a: &Analysis, out: &mut Vec<Critique>) {
    let mut by_parent: BTreeMap<&Id, Vec<(i64, &Id)>> = BTreeMap::new();
    for e in &t.elements {
        let first_motion = a
            .of(e.id.as_str())
            .filter(|m| !m.camera)
            .map(|m| m.frames.0)
            .min();
        let first_seen = a
            .seen
            .iter()
            .find(|(id, _, _)| *id == e.id)
            .map(|(_, s, _)| *s);
        if let Some(start) = [first_motion, first_seen].into_iter().flatten().min() {
            by_parent.entry(&e.parent).or_default().push((start, &e.id));
        }
    }
    for items in by_parent.values_mut() {
        if items.len() < STAGGER_ITEMS {
            continue;
        }
        items.sort();
        #[expect(clippy::cast_precision_loss, reason = "frame counts far below 2^53")]
        let offsets: Vec<f64> = items.windows(2).map(|w| (w[1].0 - w[0].0) as f64).collect();
        if offsets.iter().any(|&d| d <= 0.0) {
            continue;
        }
        #[expect(clippy::cast_precision_loss, reason = "a short list")]
        let n = offsets.len() as f64;
        let mean = offsets.iter().sum::<f64>() / n;
        let sd = (offsets.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / n).sqrt();
        let cv = sd / mean;
        #[expect(clippy::cast_precision_loss, reason = "a small integer")]
        if cv >= STAGGER_CV_PERMILLE as f64 / 1000.0 {
            continue;
        }
        let first = items[0].0;
        let last = items[items.len() - 1].0;
        let step = sub(t.ms(items[1].0), t.ms(items[0].0));
        out.push(critique(
            "HRK-04",
            Level::Warning,
            Evidence::HouseRule,
            (t.ms(first), t.ms(last + 1)),
            items.iter().map(|(_, id)| (*id).clone()).collect(),
            measure("offset_cv", permille(cv), MeasureUnit::Permille),
            Some(measure("offset_cv", rational(i128::from(STAGGER_CV_PERMILLE), 1000), MeasureUnit::Permille)),
            format!(
                "{} items enter every {} ms with {:.1} % variation: a mechanical stagger. Derive the \
                 offsets from the content (reading time, item length), or say in the cause that \
                 they are",
                items.len(),
                crate::agent::ms(step),
                100.0 * cv
            ),
        ));
    }
}

/// Two read texts whose ink overlaps while both are seen.
fn collisions(t: &Telemetry, out: &mut Vec<Critique>) {
    let texts: Vec<&Element> = t
        .elements
        .iter()
        .filter(|e| e.text_role == TextRole::Read && e.samples().is_some())
        .collect();
    for (i, a) in texts.iter().enumerate() {
        for b in &texts[i + 1..] {
            let mut run: Option<(f64, i64, i64)> = None;
            for f in a.span.0.max(b.span.0)..a.span.1.min(b.span.1) {
                let (Some(sa), Some(sb)) = (a.at(f), b.at(f)) else {
                    continue;
                };
                if !(sa.visible() && sb.visible()) {
                    continue;
                }
                let (Some(ba), Some(bb)) = (sa.bounds, sb.bounds) else {
                    continue;
                };
                let overlap = intersection(ba, bb);
                if overlap > 0.0 {
                    run = Some(match run {
                        None => (overlap, f, f + 1),
                        Some((o, s, _)) => (o.max(overlap), s, f + 1),
                    });
                }
            }
            let Some((area, s, f)) = run else { continue };
            out.push(critique(
                COLLISION,
                Level::Warning,
                Evidence::HouseRule,
                (t.ms(s), t.ms(f)),
                vec![a.id.clone(), b.id.clone()],
                measure("overlap", milli(area), MeasureUnit::Px),
                None,
                format!(
                    "{} and {} overlap by up to {area:.0} px² while both are read; move one, or \
                     let one leave before the other enters",
                    a.id.as_str(),
                    b.id.as_str()
                ),
            ));
        }
    }
}

/// `GRS-14`, analytically: the luminance of the frame's flat part (its ground and full-canvas
/// fills) as one signal, when that part is at least the flashing area; WCAG's transitions on it
/// (ΔY ≥ 0.1 with the darker side under 0.8; red: a saturated red changing `(R − G − B)·320` by
/// more than 20). A frame whose flat part is smaller, or that shows a shader, is not counted;
/// the engine's pixel gate reads it.
fn flashes(t: &Telemetry, out: &mut Vec<Critique>) {
    let canvas = f64::from(t.width_px) * f64::from(t.height_px);
    let mut general = Follower::new();
    let mut red = Follower::new();
    let mut transitions: [Vec<(i64, i8)>; 2] = [Vec::new(), Vec::new()];
    // The frames left to the pixel gate: their count, the first and the last.
    let mut skipped: Option<(i64, i64, i64)> = None;
    for f in t.frames.0..t.frames.1 {
        let mut layers: Vec<(&Element, &Sample)> = t
            .elements
            .iter()
            .filter_map(|e| e.at(f).map(|s| (e, s)))
            .filter(|(_, s)| s.visible())
            .collect();
        layers.sort_by_key(|(_, s)| s.z);
        let mut c = linear(coded(&t.background));
        let mut covered = 0.0;
        let mut known = true;
        let frame = [0.0, 0.0, f64::from(t.width_px), f64::from(t.height_px)];
        for (e, s) in &layers {
            match (s.drawn, &s.ink) {
                (Drawn::Fill, Some(ink)) => c = over(c, linear(coded(ink)), s.opacity),
                (Drawn::Shader, _) => known = false,
                // Geometry telemetry could not read; no bounds otherwise is nothing drawn.
                _ if e.bounds.is_err() => known = false,
                _ => covered += s.bounds.map_or(0.0, |b| intersection(b, frame)),
            }
        }
        if !known || canvas - covered < FLASH_AREA * canvas {
            general = Follower::new();
            red = Follower::new();
            skipped = Some(skipped.map_or((1, f, f + 1), |(n, s, _)| (n + 1, s, f + 1)));
            continue;
        }
        let y = luminance(c);
        let r = (c[0] - c[1] - c[2]).max(0.0) * 320.0;
        let saturated = c[0] >= 0.8 * (c[0] + c[1] + c[2]) && c[0] > 0.0;
        if let Some(d) = general.step(y, false, |a, b| b - a >= 0.1 && a.min(b) < 0.8) {
            push_alternating(&mut transitions[0], f, d.0);
        }
        if let Some((d, high_red)) = red.step(r, saturated, |a, b| b - a > 20.0)
            && high_red
        {
            push_alternating(&mut transitions[1], f, d);
        }
    }
    let window = (t.fps.num / t.fps.den.max(1)).max(1);
    for (kind, list) in transitions.iter().enumerate() {
        let mut best = (0usize, 0i64);
        for (i, &(start, _)) in list.iter().enumerate() {
            let n = list[i..]
                .iter()
                .take_while(|&&(f, _)| f < start + window)
                .count();
            if n / 2 > best.0 {
                best = (n / 2, start);
            }
        }
        if u32::try_from(best.0).unwrap_or(u32::MAX) > MAX_FLASHES {
            out.push(critique(
                "GRS-14",
                Level::Error,
                Evidence::Standard,
                (t.ms(best.1), t.ms(best.1 + window)),
                Vec::new(),
                measure("flashes", rational(i128::try_from(best.0).unwrap_or(0), 1), MeasureUnit::Count),
                Some(measure("flashes", rational(i128::from(MAX_FLASHES), 1), MeasureUnit::Count)),
                format!(
                    "{} {} flashes in one second from {} ms over the whole frame; at most {MAX_FLASHES} \
                     (WCAG 2.3.1)",
                    best.0,
                    if kind == 0 { "general" } else { "red" },
                    crate::agent::ms(t.ms(best.1))
                ),
            ));
        }
    }
    if let Some((n, s, f)) = skipped
        && !t.elements.is_empty()
    {
        out.push(critique(
            UNMEASURED,
            Level::Info,
            Evidence::Standard,
            (t.ms(s), t.ms(f)),
            Vec::new(),
            measure("frames", rational(i128::from(n), 1), MeasureUnit::Count),
            None,
            format!(
                "GRS-14: {n} frames between {} and {} ms show a shader, a layer whose geometry \
                 was not read, or a flat part under the flashing area; the engine's pixel gate \
                 counts them",
                crate::agent::ms(t.ms(s)),
                crate::agent::ms(t.ms(f))
            ),
        ));
    }
}

fn push_alternating(list: &mut Vec<(i64, i8)>, frame: i64, dir: i8) {
    if list.last().is_none_or(|&(_, last)| last != dir) {
        list.push((frame, dir));
    }
}

/// A signal since its last transition, as the engine's flash gate follows a pixel.
struct Follower {
    low: f64,
    high: f64,
    high_red: bool,
    last: i8,
    started: bool,
}

impl Follower {
    fn new() -> Follower {
        Follower {
            low: 0.0,
            high: 0.0,
            high_red: false,
            last: 0,
            started: false,
        }
    }

    /// The direction of a transition `v` completes, and whether its high end is a saturated
    /// red.
    fn step(&mut self, v: f64, red: bool, counts: impl Fn(f64, f64) -> bool) -> Option<(i8, bool)> {
        if !self.started {
            *self = Follower {
                low: v,
                high: v,
                high_red: red,
                last: 0,
                started: true,
            };
            return None;
        }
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
            return None;
        };
        *self = Follower {
            low: v,
            high: v,
            high_red: red,
            last: dir,
            started: true,
        };
        Some((dir, high_red))
    }
}

/// The area two boxes share.
fn intersection(a: [f64; 4], b: [f64; 4]) -> f64 {
    let w = a[2].min(b[2]) - a[0].max(b[0]);
    let h = a[3].min(b[3]) - a[1].max(b[1]);
    if w > 0.0 && h > 0.0 { w * h } else { 0.0 }
}

fn unit_of(property: Property) -> MeasureUnit {
    match property {
        Property::X | Property::Y => MeasureUnit::Px,
        Property::Scale | Property::Opacity | Property::Content => MeasureUnit::Permille,
    }
}

/// A real number in thousandths, exact to a thousandth.
#[expect(clippy::cast_possible_truncation, reason = "measures far below 2^53")]
fn permille(v: f64) -> Rational {
    rational((v * 1000.0).round() as i128, 1)
}

/// A real number exact to a thousandth.
#[expect(clippy::cast_possible_truncation, reason = "measures far below 2^53")]
fn milli(v: f64) -> Rational {
    rational((v * 1000.0).round() as i128, 1000)
}

fn measure(what: &str, value: Rational, unit: MeasureUnit) -> Measure {
    Measure {
        what: id(what),
        value,
        unit,
    }
}

#[expect(clippy::too_many_arguments, reason = "a critique has this many parts")]
fn critique(
    rule: &str,
    level: Level,
    evidence: Evidence,
    (start_ms, end_ms): (Rational, Rational),
    elements: Vec<Id>,
    measured: Measure,
    expected: Option<Measure>,
    text: String,
) -> Critique {
    Critique {
        rule: rule.to_owned(),
        level,
        evidence,
        start_ms,
        end_ms,
        elements,
        measured,
        expected,
        suggestion: Suggestion {
            text: description(text),
            fix: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reading_times_are_the_tables() {
        // 0.833 s floor up to 14 characters (14 / 17 = 0.824 s); 24 characters: 1.412 s warn,
        // 1.2 s error.
        assert_eq!(reading_ms(10), (rational(2500, 3), rational(500, 1)));
        assert_eq!(reading_ms(24), (rational(24_000, 17), rational(1200, 1)));
    }

    #[test]
    fn the_flash_area_is_a_quarter_of_a_ten_degree_field() {
        assert!((FLASH_AREA - (341.0 * 256.0) / (1024.0 * 768.0)).abs() < 1e-15);
        assert!((FLASH_AREA - 0.111).abs() < 0.001);
    }

    #[test]
    fn the_safe_insets_are_smpte_and_ebu() {
        // Title safe is 90 % of the frame, 5 % per edge; action safe 93 %, 3.5 %.
        assert_eq!(1000 - 2 * SAFE_PERMILLE.0, 900);
        assert_eq!(1000 - 2 * SAFE_PERMILLE.1, 930);
    }
}
