//! The timeline's model (`tasarim-sistemi.md` §12.2): one track a layer, topmost first, each
//! with its role, its solved frames, its keys and its entry curve. Everything comes from the
//! document and its solution: the frames are the solver's (`spec/01` §6.4), the curve is the
//! motion's own token through `atelier_solver::Curve`, the same the evaluator reads (ADR 0030).

use std::collections::BTreeMap;
use std::ops::Range;

use atelier_doc::{Document, Fps, Id, Node, Role as MotionRole};
use atelier_solver::{Curve, Solution, cubic_bezier, exp_in, ms, spring};

use crate::time::float;

/// What a layer is, for its icon and its role tint (`packages/ui`'s `LayerRole`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Set type.
    Text,
    /// A shape, a mark or a fill.
    Shape,
    /// An image, a video or a generated surface.
    Media,
    /// Sound.
    Audio,
}

impl Role {
    /// The role of a primitive, by its name.
    #[must_use]
    pub fn of(primitive: &str) -> Role {
        let name = primitive.split('@').next().unwrap_or(primitive);
        match name {
            "text" | "word_swap" => Role::Text,
            "mark" | "solid" | "iris" | "burst" => Role::Shape,
            "audio" => Role::Audio,
            _ => Role::Media,
        }
    }

    /// The name the panels use, and the icon's in `icons.json`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Role::Text => "text",
            Role::Shape => "shape",
            Role::Media => "media",
            Role::Audio => "audio",
        }
    }
}

/// Which key a diamond is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeyId {
    /// A hand-pinned keyframe, by its id.
    Keyframe(String),
    /// A motion's start, by its slot.
    MotionStart(String),
    /// A motion's end, by its slot.
    MotionEnd(String),
}

/// A diamond on a track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    /// The frame it sits on.
    pub frame: i64,
    /// What it is.
    pub id: KeyId,
}

/// A layer's entry: its enter motion, drawn on the selected clip as its curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    /// The motion's first frame.
    pub start: i64,
    /// Its end frame.
    pub end: i64,
    /// Its duration in milliseconds, exact.
    pub duration_ms: f64,
    /// Its curve, from its token.
    pub curve: Curve,
}

impl Entry {
    /// The progress at a frame that may fall between frames: the same curve the evaluator reads
    /// at whole frames, sampled in between for drawing.
    #[must_use]
    pub fn progress(&self, frame: f64, fps: Fps) -> f64 {
        let start = float(self.start);
        if frame <= start {
            return 0.0;
        }
        if let Curve::Spring { period_ms, bounce } = self.curve {
            let t_ms = (frame - start) * 1000.0 * float(fps.den) / float(fps.num);
            return spring(t_ms, period_ms, bounce);
        }
        let end = float(self.end);
        if frame >= end || self.end <= self.start {
            return 1.0;
        }
        let u = (frame - start) / (end - start);
        match self.curve {
            Curve::Bezier { x1, y1, x2, y2 } => cubic_bezier(x1, y1, x2, y2, u),
            Curve::ExpIn { ratio } => exp_in(u, ratio),
            Curve::Spring { .. } | Curve::Linear => u,
        }
    }
}

/// One track.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// The layer.
    pub id: String,
    /// Its primitive, `mark@1`.
    pub primitive: String,
    /// What it is.
    pub role: Role,
    /// The frames it is on: `[n(start), n(end))`.
    pub span: Range<i64>,
    /// Its diamonds, in frame order.
    pub keys: Vec<Key>,
    /// Its enter motion, if it has one with a curve.
    pub entry: Option<Entry>,
    /// The waveform's amplitudes, 0–1, one a bar, when the layer is sound and its analysis is
    /// in (A5). Never made up: no analysis, no bars.
    pub wave: Option<Vec<f32>>,
}

/// The node's ancestors, nearest first.
fn ancestors<'a>(doc: &'a Document, id: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut at = doc.nodes.get(id).and_then(Node::parent);
    while let Some(parent) = at {
        out.push(parent.as_str());
        at = doc.nodes.get(parent.as_str()).and_then(Node::parent);
    }
    out
}

/// Every node depth first from `film`, children in `order`'s byte order: the evaluator's paint
/// order (ADR 0030), bottom first.
fn paint_order(doc: &Document) -> Vec<&Id> {
    let mut children: BTreeMap<&str, Vec<(&str, &Id)>> = BTreeMap::new();
    for (id, node) in &doc.nodes {
        if let (Some(parent), Some(order)) = (node.parent(), node.order()) {
            children
                .entry(parent.as_str())
                .or_default()
                .push((order.as_str(), id));
        }
    }
    for list in children.values_mut() {
        list.sort_unstable();
    }
    let mut out = Vec::new();
    let mut stack: Vec<&Id> = children
        .get("film")
        .map(|c| c.iter().rev().map(|(_, id)| *id).collect())
        .unwrap_or_default();
    while let Some(id) = stack.pop() {
        out.push(id);
        if let Some(c) = children.get(id.as_str()) {
            stack.extend(c.iter().rev().map(|(_, id)| *id));
        }
    }
    out
}

/// The tracks of the layers under `scene` (every layer without one), topmost first: the
/// reverse of the paint order, as a layer list reads.
#[must_use]
pub fn tracks(doc: &Document, solution: &Solution, fps: Fps, scene: Option<&str>) -> Vec<Track> {
    let frame = |anchor: &str| solution.frame(anchor, fps);
    let mut out = Vec::new();
    for id in paint_order(doc).into_iter().rev() {
        let Some(Node::Layer(layer)) = doc.nodes.get(id) else {
            continue;
        };
        if let Some(scene) = scene
            && !ancestors(doc, id.as_str()).contains(&scene)
        {
            continue;
        }
        let (Some(start), Some(end)) = (frame(&format!("{id}.start")), frame(&format!("{id}.end")))
        else {
            continue;
        };
        let mut keys = Vec::new();
        let mut entry = None;
        for (slot, motion) in &layer.motions {
            let anchor = |edge: &str| format!("{id}.{slot}.{edge}");
            let (Some(a), Some(b)) = (frame(&anchor("start")), frame(&anchor("end"))) else {
                continue;
            };
            keys.push(Key {
                frame: a,
                id: KeyId::MotionStart(slot.to_string()),
            });
            if b != a {
                keys.push(Key {
                    frame: b,
                    id: KeyId::MotionEnd(slot.to_string()),
                });
            }
            if motion.role == MotionRole::Enter && entry.is_none() {
                let ticks = |edge: &str| solution.ticks(&anchor(edge));
                let duration = ticks("start")
                    .zip(ticks("end"))
                    .and_then(|(t0, t1)| ms(t1 - t0, solution.ticks_per_ms()));
                let curve = duration.and_then(|d| {
                    doc.tokens
                        .get(&motion.curve)
                        .and_then(|token| Curve::of(token, d))
                        .map(|c| (c, float(d.num) / float(d.den)))
                });
                if let Some((curve, duration_ms)) = curve {
                    entry = Some(Entry {
                        start: a,
                        end: b,
                        duration_ms,
                        curve,
                    });
                }
            }
        }
        for kid in layer.keyframes.keys() {
            if let Some(f) = solution.keyframe_frame(id.as_str(), kid.as_str(), fps) {
                keys.push(Key {
                    frame: f,
                    id: KeyId::Keyframe(kid.to_string()),
                });
            }
        }
        keys.sort_by(|a, b| (a.frame, &a.id).cmp(&(b.frame, &b.id)));
        out.push(Track {
            id: id.to_string(),
            primitive: layer.primitive.to_string(),
            role: Role::of(layer.primitive.as_str()),
            span: start..end,
            keys,
            entry,
            wave: None,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
    const TEXT: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/text-frame.json");

    fn of(bytes: &[u8]) -> Vec<Track> {
        let doc = atelier_doc::parse_document(bytes).unwrap();
        let solution = atelier_solver::solve(&doc).unwrap();
        tracks(&doc, &solution, Fps { num: 30, den: 1 }, None)
    }

    #[test]
    fn the_first_frame_document_has_two_tracks_topmost_first() {
        let t = of(FIRST);
        let ids: Vec<&str> = t.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["fade", "mark"], "the fade is painted over the mark");
        assert_eq!(t[0].role, Role::Shape);
        assert_eq!(t[0].span, 42..60);
        assert_eq!(t[1].span, 0..60);
        // The fade's enter: 600 ms of ease.glide from frame 42, its two keys.
        let e = t[0].entry.unwrap();
        assert_eq!((e.start, e.end), (42, 60));
        assert!((e.duration_ms - 600.0).abs() < 1e-9);
        let frames: Vec<i64> = t[0].keys.iter().map(|k| k.frame).collect();
        assert_eq!(frames, [42, 60]);
        // The curve is the evaluator's: at whole frames the same value as Curve::at.
        let fps = Fps { num: 30, den: 1 };
        for f in 42..60 {
            assert_eq!(
                e.progress(float(f), fps),
                e.curve.at(42, 60, f, fps),
                "frame {f}"
            );
        }
        assert_eq!(e.progress(41.5, fps), 0.0);
        assert_eq!(e.progress(60.0, fps), 1.0);
        let between = e.progress(50.5, fps);
        assert!(between > e.progress(50.0, fps) && between < e.progress(51.0, fps));
        assert!(t[1].keys.is_empty() && t[1].entry.is_none());
    }

    #[test]
    fn hand_pinned_keyframes_are_keys_and_roles_follow_the_primitive() {
        let t = of(TEXT);
        let line = t.iter().find(|t| t.id == "line").unwrap();
        assert_eq!(line.role, Role::Text);
        let keys: Vec<(i64, &KeyId)> = line.keys.iter().map(|k| (k.frame, &k.id)).collect();
        assert_eq!(
            keys,
            [
                (0, &KeyId::Keyframe("x_from".into())),
                (120, &KeyId::Keyframe("x_to".into()))
            ]
        );
        assert_eq!(Role::of("grain_gradient@1"), Role::Media);
        assert_eq!(Role::of("word_swap@1").name(), "text");
    }
}
