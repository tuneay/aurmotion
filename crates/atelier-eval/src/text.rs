//! The text primitives' motions (ADR 0085): `text@1`'s and `text@2`'s reveal, bridge, momentum
//! exit and edge collapse, and `word_swap@1`'s beat. Every number is a measured one, its source
//! beside it; the layout itself stays the renderer's (`atelier-text`), so a reveal says which
//! characters draw and how far the first chunk still has to glide, never where a glyph lands.

use atelier_doc::{Document, Id, Layer, PropValue, Srgb, Tempo};
use atelier_motion::Channel;

use crate::channel::{Effects, Writer};
use crate::clock::Clock;
use crate::motion::Timed;
use crate::{EvalError, Glide, Mask, Paint, Run};

/// T70, "blok + yaz + süzül" (0007 `motion-measurements.json`, `summary.defaults`): the first
/// chunk to the first typed glyph, median of 267–567 ms.
pub(crate) const GAP_MS: f64 = 333.0;
/// T70: between glyphs of a word, median of 33–133 ms (16 characters a second, TYP-01's
/// reading speed).
pub(crate) const INTRA_MS: f64 = 67.0;
/// T70: before the first glyph after a space, median of 100–200 ms.
pub(crate) const AFTER_SPACE_MS: f64 = 133.0;
/// T70: the first chunk is one to three words ("ilk 1–3 kelime")…
pub(crate) const CHUNK_WORDS: usize = 3;
/// …within two thirds of the first line's characters: 0007's chunks hold 59–67 % of theirs
/// (M03 11/17, M07 22/33, M16 19/32).
pub(crate) const CHUNK_SHARE: f64 = 2.0 / 3.0;
/// T69, momentum exit: the visible path, median of 0007's five exits (14.3–34.8 px at
/// 2160 px), as a share of the canvas's height.
pub(crate) const EXIT_TRAVEL: f64 = 17.98 / 2160.0;
/// T69: the entry's starting offset, median of 0007's eight entries (24–64 px at 2160 px).
pub(crate) const ENTER_OFFSET: f64 = 46.0 / 2160.0;
/// T69, scale swap (0007 M08): out 1 → 0.989, in 0.962 → 1; `text@1` and `word_swap@1` write
/// 0.99 and 0.963.
pub(crate) const EXIT_SCALE: f64 = 0.99;
/// T69: the entering scale.
pub(crate) const ENTER_SCALE: f64 = 0.963;

/// One character of a reveal: its bytes and when it appears, ms after the motion's start at
/// the natural pace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Typed {
    pub(crate) bytes: (usize, usize),
    pub(crate) at_ms: f64,
}

/// A reveal's schedule at the natural pace (T70): the first chunk at 0, then each character of
/// the rest, a word's glyphs `INTRA_MS` apart and the first after a space `AFTER_SPACE_MS`
/// after the last; whitespace draws nothing and takes no time of its own. The chunk is the
/// first line's first words, one to `CHUNK_WORDS`, within `CHUNK_SHARE` of its characters;
/// a text of one word is all chunk.
pub(crate) fn schedule(text: &str) -> (usize, Vec<Typed>) {
    let first_line = text.split('\n').next().unwrap_or("");
    let line_chars = first_line.chars().count();
    // Word ends in the first line, in bytes.
    let mut ends = Vec::new();
    let mut in_word = false;
    for (i, c) in first_line.char_indices() {
        if c.is_whitespace() {
            if in_word {
                ends.push(i);
            }
            in_word = false;
        } else {
            in_word = true;
        }
    }
    if in_word {
        ends.push(first_line.len());
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a text holds at most 500 characters"
    )]
    let budget = CHUNK_SHARE * line_chars as f64;
    let mut chunk = ends.first().copied().unwrap_or(0);
    for &end in ends.iter().take(CHUNK_WORDS).skip(1) {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a text holds at most 500 characters"
        )]
        let chars = first_line[..end].chars().count() as f64;
        if chars <= budget {
            chunk = end;
        }
    }
    if ends.len() <= 1 && !text.contains('\n') {
        chunk = text.len();
    }
    let mut out = Vec::new();
    let mut t = 0.0;
    let mut first = true;
    let mut after_space = false;
    for (i, c) in text.char_indices() {
        let bytes = (i, i + c.len_utf8());
        if i < chunk {
            out.push(Typed { bytes, at_ms: 0.0 });
            continue;
        }
        if c.is_whitespace() {
            after_space = true;
            continue;
        }
        t += if first {
            GAP_MS
        } else if after_space {
            AFTER_SPACE_MS
        } else {
            INTRA_MS
        };
        first = false;
        after_space = false;
        out.push(Typed { bytes, at_ms: t });
    }
    (chunk, out)
}

/// How a reveal draws at `elapsed_ms` after its start, its motion lasting `duration_ms`: the
/// natural schedule is compressed, never stretched, so the last glyph arrives by the motion's
/// end and the reading window opens on the whole text (`spec/03` §4).
pub(crate) struct Reveal {
    /// The schedule, compressed.
    pub(crate) typed: Vec<Typed>,
    /// The chunk's end, in bytes.
    pub(crate) chunk: usize,
    /// When the first typed glyph lands, ms; the glide starts with it (0007:
    /// `glide_start_vs_first_glyph` 0).
    pub(crate) glide_from_ms: Option<f64>,
}

impl Reveal {
    pub(crate) fn of(text: &str, duration_ms: f64) -> Reveal {
        let (chunk, natural) = schedule(text);
        let last = natural.iter().map(|t| t.at_ms).fold(0.0, f64::max);
        let k = if last > duration_ms && last > 0.0 {
            duration_ms / last
        } else {
            1.0
        };
        let typed: Vec<Typed> = natural
            .into_iter()
            .map(|t| Typed {
                at_ms: t.at_ms * k,
                ..t
            })
            .collect();
        let glide_from_ms = typed.iter().find(|t| t.bytes.0 >= chunk).map(|t| t.at_ms);
        Reveal {
            typed,
            chunk,
            glide_from_ms,
        }
    }
}

/// Whether frame `now` shows something that arrives `at_ms` after frame `start`, at `fps`
/// frames a second on the clock's grid: the first frame at or after it.
fn arrived(clock: &Clock<'_>, start: i64, now: i64, at_ms: f64) -> bool {
    let fps = clock.fps();
    #[expect(clippy::cast_precision_loss, reason = "frame counts far below 2^53")]
    let elapsed = (now - start) as f64 * 1000.0 * fps.den as f64 / fps.num as f64;
    // A schedule's instants are rational; the same comparison on every platform.
    elapsed + 1e-9 >= at_ms
}

/// The frame of the first frame at or after `at_ms` from `start`.
fn frame_at(clock: &Clock<'_>, start: i64, at_ms: f64) -> i64 {
    let fps = clock.fps();
    #[expect(clippy::cast_precision_loss, reason = "frame rates far below 2^53")]
    let frames = at_ms / 1000.0 * fps.num as f64 / fps.den as f64;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a motion's frames are far within i64"
    )]
    let whole = (frames - 1e-9).ceil() as i64;
    start + whole
}

/// T05, "vurgu-oturan yazım" (0001, frames 503–587): a glyph reaches the ink 25 frames at
/// 60 fps after it arrives (within ΔE76 5 at 23–28 frames).
pub(crate) const SETTLE_MS: f64 = 25.0 * 1000.0 / 60.0;
/// T05: the settle is an exponential ease-in, τ 118–179 ms, median 140 ms: the glyph holds its
/// arrival colour, then darkens fast.
pub(crate) const SETTLE_TAU_MS: f64 = 140.0;

/// How far a glyph `ms` after its arrival has settled from the accent to the ink, 0–1: the
/// motion library's own `exp_in` over `SETTLE_MS`.
pub(crate) fn settle(ms: f64) -> f64 {
    if ms <= 0.0 {
        return 0.0;
    }
    if ms >= SETTLE_MS {
        return 1.0;
    }
    atelier_solver::exp_in(ms / SETTLE_MS, SETTLE_MS / SETTLE_TAU_MS)
}

/// The text's runs and glide under a reveal at the clock's instant. With `accent` (T05), each
/// glyph arrives in the accent and settles to the ink along [`settle`].
pub(crate) fn reveal(
    text: &str,
    ink: &Srgb,
    m: &Timed<'_>,
    clock: &Clock<'_>,
    accent: Option<&Srgb>,
    w: &Writer<'_>,
) -> Result<(Vec<Run>, Option<Glide>), EvalError> {
    w.declares("opacity", Channel::Opacity)?;
    w.declares("offset", Channel::Translate)?;
    if accent.is_some() {
        w.declares("ink", Channel::Color)?;
    }
    let duration = ms_between(clock, m.start, m.end);
    let reveal = Reveal::of(text, duration);
    let now = clock.now();
    let elapsed = ms_between(clock, m.start, now);
    let mut runs: Vec<Run> = Vec::new();
    for t in &reveal.typed {
        if now >= m.end || arrived(clock, m.start, now, t.at_ms) {
            let paint = match accent {
                None => Paint::solid(ink.clone()),
                Some(a) => {
                    let mix = settle(elapsed - t.at_ms);
                    if mix >= 1.0 {
                        Paint::solid(ink.clone())
                    } else {
                        Paint {
                            from: a.clone(),
                            to: ink.clone(),
                            mix,
                        }
                    }
                }
            };
            // Whitespace draws nothing: a run reaches over it to the next glyph of its kind.
            match runs.last_mut() {
                Some(last)
                    if last.paint == paint
                        && text[last.bytes.end..t.bytes.0]
                            .chars()
                            .all(char::is_whitespace) =>
                {
                    last.bytes.end = t.bytes.1;
                }
                _ => runs.push(Run {
                    bytes: t.bytes.0..t.bytes.1,
                    paint,
                    opacity: 1.0,
                    offset: [0.0, 0.0],
                }),
            }
        }
    }
    let glide = reveal.glide_from_ms.map(|from| {
        let start = frame_at(clock, m.start, from).min(m.end);
        let g = m.curve.at(start, m.end, now, clock.fps());
        Glide {
            chunk_end: reveal.chunk,
            remaining: 1.0 - g,
        }
    });
    Ok((runs, glide.filter(|g| g.remaining != 0.0)))
}

/// A frame span in ms on the clock's grid.
fn ms_between(clock: &Clock<'_>, from: i64, to: i64) -> f64 {
    let fps = clock.fps();
    #[expect(clippy::cast_precision_loss, reason = "frame counts far below 2^53")]
    let ms = (to - from) as f64 * 1000.0 * fps.den as f64 / fps.num as f64;
    ms
}

/// T69's momentum exit (`text@1` `accelerate_out`, `word_swap@1` `swap_out`): the text speeds
/// up along the motion's curve and never slows, against the reading direction, scale 1 to
/// 0.99; the cut falls on the curve's fastest frame, its end.
pub(crate) fn momentum_out(p: f64, height: f64, w: &mut Writer<'_>) -> Result<(), EvalError> {
    w.translate("offset", [-EXIT_TRAVEL * height * p, 0.0])?;
    w.scale("scale", 1.0 - (1.0 - EXIT_SCALE) * p)
}

/// T69's entry (`word_swap@1` `swap_in`): the text settles from the swap's direction along the
/// motion's curve, scale 0.963 to 1.
pub(crate) fn momentum_in(p: f64, height: f64, w: &mut Writer<'_>) -> Result<(), EvalError> {
    w.translate("offset", [ENTER_OFFSET * height * (1.0 - p), 0.0])?;
    w.scale("scale", ENTER_SCALE + (1.0 - ENTER_SCALE) * p)
}

/// A node's anchor: its `x` and `y`, keyframed or placed by the spatial solution, on the
/// canvas.
pub(crate) fn anchor(doc: &Document, clock: &Clock<'_>, node: &Id) -> Result<[f64; 2], EvalError> {
    let path = format!("nodes/{node}");
    let Some(atelier_doc::Node::Layer(layer)) = doc.nodes.get(node) else {
        return Err(EvalError::inconsistent(&path, "not a layer"));
    };
    let px = |name: &str| -> Result<f64, EvalError> {
        let fixed = match layer.props.get(name) {
            Some(PropValue::Px(n)) => crate::primitive::real(*n),
            _ => {
                return Err(EvalError::inconsistent(
                    format!("{path}/props/{name}"),
                    "a layer to reach has no px anchor",
                ));
            }
        };
        Ok(crate::keyframe::value(doc, clock, node, layer, name)?
            .or_else(|| crate::primitive::placed(clock, node, name))
            .unwrap_or(fixed))
    };
    Ok([px("x")?, px("y")?])
}

/// T17's collapse (`collapse_edges`): the text is masked from both edges toward the `into`
/// layer's anchor, shut at the motion's end.
pub(crate) fn collapse(p: f64, toward: f64, w: &mut Writer<'_>) -> Result<(), EvalError> {
    // 0001 (frames 103–120): the edges hop inward a glyph at a time on an accelerating
    // cadence (holds of 7, 4, 3, 2 frames); the glyphs left keep their place and size.
    edges(toward, 1.0 - p, true, w)
}

/// An edges mask `open` of the way open; wholly open, none: the text as it is.
fn edges(toward: f64, open: f64, glyphs: bool, w: &mut Writer<'_>) -> Result<(), EvalError> {
    let open = open.clamp(0.0, 1.0);
    if open >= 1.0 {
        return w.declares("mask", Channel::Mask);
    }
    w.mask(
        "mask",
        Mask::Edges {
            toward,
            open,
            glyphs,
        },
    )
}

/// T01's bridge (`bridge_from`), the part this step draws: the text opens from the `source`
/// layer's anchor, its edges moving apart, and slides from there to its own place (0001,
/// frames 1–103: the bars part, the text shows between them and slides 79 px to center). One
/// curve, the motion's, moves both; the shape's morph is P9's.
pub(crate) fn bridge(p: f64, from: f64, own: f64, w: &mut Writer<'_>) -> Result<(), EvalError> {
    edges(from, p, false, w)?;
    w.translate("offset", [(from - own) * (1.0 - p), 0.0])
}

/// `word_swap@1` at the clock's instant: the word shown, its effects, and the index of the
/// palette its `bg_sync` ground takes.
pub(crate) struct Swap {
    pub(crate) word: usize,
}

/// The word `word_swap@1` shows at the instant (T13, T69, T71): word `k + 1` replaces word `k`
/// on the fastest frame of occurrence `k` of `swap_out` (its end for an `exp_in` exit), or,
/// without that motion, `every` after word `k` arrived. `fx` takes the outgoing word's exit and
/// the incoming word's entry.
pub(crate) fn swap(
    id: &Id,
    layer: &Layer,
    timed: &[Timed<'_>],
    clock: &Clock<'_>,
    tempo: Option<&Tempo>,
    height: f64,
    fx: &mut Effects,
) -> Result<Swap, EvalError> {
    let path = format!("nodes/{id}");
    let words = match layer.props.get("words") {
        Some(PropValue::List(items)) => items.len(),
        _ => return Err(EvalError::inconsistent(&path, "no words")),
    };
    let every = match layer.props.get("every") {
        Some(PropValue::Time(t)) => atelier_doc::time::ticks(t, tempo)
            .ok_or_else(|| EvalError::inconsistent(&path, "every needs a tempo"))?,
        _ => return Err(EvalError::inconsistent(&path, "no every")),
    };
    let now = clock.now();
    let out = timed.iter().find(|m| m.slot.as_str() == "swap_out");
    let into = timed.iter().find(|m| m.slot.as_str() == "swap_in");
    let start_ticks = clock
        .solution
        .ticks(&format!("{id}.start"))
        .ok_or_else(|| EvalError::inconsistent(&path, "no start"))?;
    // The word shown: one more for every cut at or before the instant.
    let mut word = 0;
    let mut cuts = Vec::new();
    for k in 0..words.saturating_sub(1) {
        let k64 = i64::try_from(k).unwrap_or(i64::MAX);
        let cut = if let Some(m) = out {
            peak(m, m.occurrence(clock, k64, every, &path)?, clock)
        } else {
            let at = start_ticks + every * i128::from(k64 + 1);
            clock
                .frame_of_ticks(at)
                .ok_or_else(|| EvalError::inconsistent(&path, "a word leaves the range"))?
        };
        cuts.push(cut);
        if now >= cut {
            word = k + 1;
        }
    }
    // The word on screen settles in from its arrival and, before its cut, exits; where the two
    // overlap their channels compose.
    let k = i64::try_from(word).unwrap_or(i64::MAX);
    let mut moves: Vec<(&Timed<'_>, (i64, i64), bool)> = Vec::new();
    if let (Some(m), true) = (into, word > 0) {
        moves.push((m, m.occurrence(clock, k - 1, every, &path)?, false));
    }
    if let (Some(m), Some(&cut)) = (out, cuts.get(word)) {
        let span = m.occurrence(clock, k, every, &path)?;
        if now < cut {
            moves.push((m, span, true));
        }
    }
    for (m, (start, end), leaving) in moves {
        let p = m.curve.at(start, end, now, clock.fps());
        let slot_path = format!("{path}/motions/{}", m.slot);
        let mut w = Writer {
            effects: fx,
            animates: &m.animates,
            path: &slot_path,
        };
        if leaving {
            momentum_out(p, height, &mut w)?;
        } else {
            momentum_in(p, height, &mut w)?;
        }
    }
    Ok(Swap { word })
}

/// The frame of a motion's occurrence on which its curve moves most (T71): the first film frame
/// `f` with the largest `p(f) − p(f − 1)` in `(start, end]`, found on the film's own grid so an
/// instant between frames cuts where its frame does. An `exp_in` curve never slows: its end.
fn peak(m: &Timed<'_>, (start, end): (i64, i64), clock: &Clock<'_>) -> i64 {
    if matches!(m.curve, atelier_solver::Curve::ExpIn { .. }) {
        return end;
    }
    let k = clock.scale();
    let (start, end) = (start / k, end / k);
    let fps = clock.film_fps();
    let mut best = (end, f64::NEG_INFINITY);
    for f in start + 1..=end {
        let step = m.curve.at(start, end, f, fps) - m.curve.at(start, end, f - 1, fps);
        if step > best.1 {
            best = (f, step);
        }
    }
    best.0 * k
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Vec<(&str, f64)> {
        let (_, typed) = schedule(text);
        typed
            .iter()
            .map(|t| (&text[t.bytes.0..t.bytes.1], t.at_ms))
            .collect()
    }

    /// T70: the chunk on the first frame, 333 ms to the first typed glyph, 67 ms within a word,
    /// 133 ms after a space; whitespace takes no time of its own.
    #[test]
    fn a_reveal_types_at_the_measured_pace() {
        let (chunk, _) = schedule("Bir kare düzelir.");
        assert_eq!(chunk, "Bir kare".len());
        let t = at("Bir kare düzelir.");
        assert!(t[..8].iter().all(|&(_, ms)| ms == 0.0));
        assert_eq!(t[8], ("d", GAP_MS));
        assert_eq!(t[9], ("ü", GAP_MS + INTRA_MS));
        assert_eq!(t.last().unwrap().1, GAP_MS + 7.0 * INTRA_MS);
        let t = at("Gerisi aynı kalır.");
        assert_eq!(schedule("Gerisi aynı kalır.").0, "Gerisi aynı".len());
        assert_eq!(t[11], ("k", GAP_MS));
        // Three words within two thirds are the chunk; a run of spaces is one gap.
        let codes = "a3f9     e04b     7c21     91d6     5b8e";
        assert_eq!(schedule(codes).0, "a3f9     e04b     7c21".len());
        let t = at(codes);
        let typed: Vec<&(&str, f64)> = t.iter().filter(|(_, ms)| *ms > 0.0).collect();
        assert_eq!(*typed[0], ("9", GAP_MS));
        assert_eq!(*typed[4], ("5", GAP_MS + 3.0 * INTRA_MS + AFTER_SPACE_MS));
    }

    /// One word is all chunk: it appears whole, with no typing and no glide.
    #[test]
    fn one_word_appears_whole() {
        for word in ["=", "b8e4", "aurmotion"] {
            let (chunk, typed) = schedule(word);
            assert_eq!(chunk, word.len());
            assert!(typed.iter().all(|t| t.at_ms == 0.0));
            assert_eq!(Reveal::of(word, 600.0).glide_from_ms, None);
        }
    }

    /// The schedule is compressed to end with the motion, never stretched.
    #[test]
    fn a_short_motion_compresses_the_schedule() {
        let natural = GAP_MS + 7.0 * INTRA_MS;
        let r = Reveal::of("Bir kare düzelir.", 600.0);
        let last = r.typed.iter().map(|t| t.at_ms).fold(0.0, f64::max);
        assert!((last - 600.0).abs() < 1e-9);
        assert!((r.glide_from_ms.unwrap() - GAP_MS * 600.0 / natural).abs() < 1e-9);
        let r = Reveal::of("Bir kare düzelir.", 2000.0);
        let last = r.typed.iter().map(|t| t.at_ms).fold(0.0, f64::max);
        assert_eq!(last, natural);
    }
}
