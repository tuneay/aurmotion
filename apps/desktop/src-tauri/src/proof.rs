//! The proof of an edit (FELSEFE, ilke 7; ADR 0073): every frame of the state before and of the
//! state after is rendered by the engine and hashed (`Frame::hash`, ADR 0050); the frames whose
//! hashes differ are the changed frames, the rest are the same bit for bit. The edit's scope is
//! where its subjects live in time: the nodes its paths name, the nodes that use the token,
//! asset or constraint it writes, and every layer whose solved times moved. A changed frame
//! outside the scope fails the proof, and the status bar says so in words.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use atelier_doc::{Document, Fps, Node, Path, Value};
use atelier_render::FrameHash;
use atelier_solver::Solution;

/// The frame hashes of one document state, filled as the engine renders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hashes {
    /// The film's frames in this state.
    pub frames: Range<i64>,
    /// Each rendered frame's hash.
    pub hashes: BTreeMap<i64, FrameHash>,
}

impl Hashes {
    /// No frame hashed yet.
    #[must_use]
    pub fn new(frames: Range<i64>) -> Hashes {
        Hashes {
            frames,
            hashes: BTreeMap::new(),
        }
    }

    /// Whether every frame is hashed.
    #[must_use]
    pub fn complete(&self) -> bool {
        self.frames.clone().all(|n| self.hashes.contains_key(&n))
    }

    /// How many frames are hashed.
    #[must_use]
    pub fn done(&self) -> usize {
        self.frames
            .clone()
            .filter(|n| self.hashes.contains_key(n))
            .count()
    }

    /// The frames not hashed yet, in order.
    #[must_use]
    pub fn missing(&self) -> Vec<i64> {
        self.frames
            .clone()
            .filter(|n| !self.hashes.contains_key(n))
            .collect()
    }
}

/// The proof of one change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    /// Frames whose hash differs, or that exist in only one of the two states.
    pub changed: usize,
    /// Frames in both states with the same hash.
    pub unchanged: usize,
    /// Changed frames outside the scope: the proof failed if any.
    pub mismatched: usize,
    /// The changed frames as ranges, for the change band.
    pub ranges: Vec<Range<i64>>,
    /// The changed frames outside the scope, as ranges.
    pub outside: Vec<Range<i64>>,
}

/// Merges sorted, possibly overlapping or touching ranges.
#[must_use]
pub fn merge(mut ranges: Vec<Range<i64>>) -> Vec<Range<i64>> {
    ranges.retain(|r| r.start < r.end);
    ranges.sort_by_key(|r| (r.start, r.end));
    let mut out: Vec<Range<i64>> = Vec::new();
    for r in ranges {
        match out.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => out.push(r),
        }
    }
    out
}

/// Runs of consecutive frames.
fn runs(frames: &[i64]) -> Vec<Range<i64>> {
    merge(frames.iter().map(|&f| f..f + 1).collect())
}

/// The proof of going from `before` to `after` with `scope`, once both are complete.
#[must_use]
pub fn proof(before: &Hashes, after: &Hashes, scope: &[Range<i64>]) -> Option<Proof> {
    if !before.complete() || !after.complete() {
        return None;
    }
    let all = before.frames.start.min(after.frames.start)..before.frames.end.max(after.frames.end);
    let mut changed = Vec::new();
    let mut unchanged = 0;
    for n in all {
        match (before.hashes.get(&n), after.hashes.get(&n)) {
            (Some(a), Some(b)) if a == b => unchanged += 1,
            (None, None) => {}
            _ => changed.push(n),
        }
    }
    let inside = |n: i64| scope.iter().any(|r| r.contains(&n));
    let outside: Vec<i64> = changed.iter().copied().filter(|&n| !inside(n)).collect();
    Some(Proof {
        changed: changed.len(),
        unchanged,
        mismatched: outside.len(),
        ranges: runs(&changed),
        outside: runs(&outside),
    })
}

/// A solved document: what the scope reads.
pub struct Solved<'a> {
    /// The document.
    pub doc: &'a Document,
    /// Its solution.
    pub solution: &'a Solution,
    /// The film's rate.
    pub fps: Fps,
}

impl Solved<'_> {
    fn span(&self, id: &str) -> Option<Range<i64>> {
        let at = |end: &str| self.solution.frame(&format!("{id}.{end}"), self.fps);
        Some(at("start")?..at("end")?)
    }

    /// Every anchor's ticks, by the node it belongs to.
    fn anchors(&self) -> BTreeMap<&str, BTreeMap<&str, i128>> {
        let mut out: BTreeMap<&str, BTreeMap<&str, i128>> = BTreeMap::new();
        for (anchor, ticks) in self.solution.anchors() {
            let node = anchor.split('.').next().unwrap_or(anchor);
            out.entry(node).or_default().insert(anchor, ticks);
        }
        out
    }
}

/// Whether `value` holds the string `needle` anywhere.
fn mentions(value: &Value, needle: &str) -> bool {
    match value {
        Value::String(s) => s == needle,
        Value::Array(items) => items.iter().any(|v| mentions(v, needle)),
        Value::Object(map) => map.values().any(|v| mentions(v, needle)),
        _ => false,
    }
}

/// The nodes `path` names or that use what it writes, in `doc`: a token's or an asset's users
/// (an asset also through the tokens that name it, a font through its type style). A
/// constraint has no content of its own: what it moves is found by the moved anchors.
fn subjects(path: &Path, doc: &Document) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut parts = path.segments();
    let (Some(root), key) = (parts.next(), parts.next()) else {
        return out;
    };
    let users = |needle: &str, out: &mut BTreeSet<String>| {
        for (id, node) in &doc.nodes {
            if atelier_doc::to_value(node).is_ok_and(|v| mentions(&v, needle)) {
                out.insert(id.to_string());
            }
        }
    };
    match (root, key) {
        ("nodes", Some(id)) => {
            out.insert(id.to_owned());
        }
        ("tokens", Some(id)) => users(id, &mut out),
        ("assets", Some(id)) => {
            users(id, &mut out);
            for (token, value) in &doc.tokens {
                if atelier_doc::to_value(value).is_ok_and(|v| mentions(&v, id)) {
                    users(token.as_str(), &mut out);
                }
            }
        }
        ("constraints", _) => {}
        _ => {
            out.insert("film".to_owned());
        }
    }
    out
}

/// The frames an edit of `paths` from `before` to `after` may change.
#[must_use]
pub fn scope(paths: &[Path], before: &Solved<'_>, after: &Solved<'_>) -> Vec<Range<i64>> {
    let mut nodes = BTreeSet::new();
    for path in paths {
        nodes.extend(subjects(path, before.doc));
        nodes.extend(subjects(path, after.doc));
    }
    // Layers whose solved times moved (their own span, a motion's or a keyframe's anchor):
    // their content moves in time, so all of their frames are in scope. A scene, a group or
    // the film whose times moved only because of what it holds adds the frames between its
    // old and new edges, where frames appear or disappear.
    let (a, b) = (before.anchors(), after.anchors());
    let mut edges = Vec::new();
    for id in a.keys().chain(b.keys()).copied().collect::<BTreeSet<_>>() {
        if a.get(id) == b.get(id) {
            continue;
        }
        let is_layer = matches!(after.doc.nodes.get(id), Some(Node::Layer(_)))
            || matches!(before.doc.nodes.get(id), Some(Node::Layer(_)));
        if is_layer {
            nodes.insert(id.to_owned());
        } else if let (Some(x), Some(y)) = (before.span(id), after.span(id)) {
            edges.push(x.start.min(y.start)..x.start.max(y.start));
            edges.push(x.end.min(y.end)..x.end.max(y.end));
        }
    }
    let mut ranges = edges;
    for id in &nodes {
        ranges.extend(before.span(id));
        ranges.extend(after.span(id));
    }
    merge(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");

    fn hashes(frames: Range<i64>, f: impl Fn(i64) -> u8) -> Hashes {
        Hashes {
            hashes: frames.clone().map(|n| (n, FrameHash([f(n); 32]))).collect(),
            frames,
        }
    }

    fn one(r: Range<i64>) -> Vec<Range<i64>> {
        vec![r]
    }

    #[test]
    fn ranges_merge_and_proofs_count_frames() {
        assert_eq!(merge(vec![5..7, 0..2, 2..3, 6..9, 4..4]), vec![0..3, 5..9]);
        let before = hashes(0..60, |_| 1);
        let after = hashes(0..60, |n| if (42..60).contains(&n) { 2 } else { 1 });
        let p = proof(&before, &after, &one(42..60)).unwrap();
        assert_eq!((p.changed, p.unchanged, p.mismatched), (18, 42, 0));
        assert_eq!(p.ranges, vec![42..60]);
        // The same change with a narrower scope leaks: frames 42–49 are outside it.
        let p = proof(&before, &after, &one(50..60)).unwrap();
        assert_eq!(p.mismatched, 8);
        assert_eq!(p.outside, vec![42..50]);
        // A longer film: the new frames are changed.
        let longer = hashes(0..72, |_| 1);
        let p = proof(&before, &longer, &one(60..72)).unwrap();
        assert_eq!((p.changed, p.unchanged, p.mismatched), (12, 60, 0));
        // Not complete yet: no proof.
        let mut partial = hashes(0..60, |_| 1);
        partial.hashes.remove(&7);
        assert_eq!(partial.missing(), vec![7]);
        assert_eq!(partial.done(), 59);
        assert!(proof(&before, &partial, &[]).is_none());
    }

    fn solved(doc: &Document) -> (Solution, Fps) {
        let solution = atelier_solver::solve(doc).unwrap();
        let Node::Film(film) = &doc.nodes["film"] else {
            unreachable!()
        };
        (solution, film.fps)
    }

    fn edited(path: &str, value: Value) -> Document {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let mut editor = crate::edit::Editor::open(&doc).unwrap();
        editor.set("test", path, value, 0.0).unwrap().document
    }

    fn scope_of(path: &str, value: Value) -> Vec<Range<i64>> {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let after = edited(path, value);
        let (sa, fa) = solved(&doc);
        let (sb, fb) = solved(&after);
        scope(
            &[Path::new(path).unwrap()],
            &Solved {
                doc: &doc,
                solution: &sa,
                fps: fa,
            },
            &Solved {
                doc: &after,
                solution: &sb,
                fps: fb,
            },
        )
    }

    #[test]
    fn the_scope_is_where_the_subjects_live_in_time() {
        let px = |v| atelier_doc::to_value(&atelier_doc::PropValue::Px(v)).unwrap();
        // The mark is on every frame.
        assert_eq!(scope_of("nodes/mark/props/size", px(300)), vec![0..60]);
        // The field color is the fade's, frames 42–59.
        let color =
            atelier_doc::parse(br##"{"kind":"color","srgb":"#2f4bd9","source":"document"}"##)
                .unwrap();
        assert_eq!(scope_of("tokens/color.field", color), vec![42..60]);
        // The fade comes 400 ms earlier: from frame 30.
        let gap = atelier_doc::parse(br#"{"ms":1000}"#).unwrap();
        assert_eq!(scope_of("constraints/fade_late/min_gap", gap), vec![30..60]);
    }
}
