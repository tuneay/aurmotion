//! The solution of a document (`spec/03` §6): least solution, snapping, keyframe checks; then
//! space (`spec/03` §10).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use atelier_doc::{
    Code, Document, Fps, Id, Issue, Node, PrimitiveContracts, Rational, Snap, Unsolvable, validate,
};
use atelier_motion::Contracts;

use crate::cycle::smallest_positive;
use crate::frame::{frame, ms};
use crate::graph::{Graph, Model, ORIGIN, RawEdge, Rule, anchor_node, equal};
use crate::longest::Search;
use crate::report::{Attempt, conflict};
use crate::snap::grid_point;
use crate::space::{self, SPACE_TICKS_PER_PX};

/// The largest anchor value: one hour (`spec/01` §6.3).
const MAX_MS: i128 = 3_600_000;

/// Every anchor at an exact time (`spec/03` §6, "Sonuç").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solution {
    ticks_per_ms: i128,
    anchors: BTreeMap<String, i128>,
    snaps: Vec<Snapped>,
    keyframes: BTreeMap<String, i128>,
    space: BTreeMap<String, i128>,
}

/// One snap as step 4 placed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapped {
    /// The `snap` constraint.
    pub constraint: Id,
    /// The anchor's value before this snap, in ticks.
    pub natural: i128,
    /// The grid point it was placed at, in ticks.
    pub placed: i128,
}

impl Solution {
    /// Ticks of one millisecond for this document: `192 · B` (`spec/01` §6.3).
    #[must_use]
    pub fn ticks_per_ms(&self) -> i128 {
        self.ticks_per_ms
    }

    /// Every anchor and its time in ticks, in byte order.
    pub fn anchors(&self) -> impl Iterator<Item = (&str, i128)> {
        self.anchors.iter().map(|(a, &t)| (a.as_str(), t))
    }

    /// An anchor's time in ticks.
    #[must_use]
    pub fn ticks(&self, anchor: &str) -> Option<i128> {
        self.anchors.get(anchor).copied()
    }

    /// An anchor's time in exact milliseconds.
    #[must_use]
    pub fn ms(&self, anchor: &str) -> Option<Rational> {
        ms(self.ticks(anchor)?, self.ticks_per_ms)
    }

    /// The frame an anchor falls on at `fps` (`spec/01` §6.4).
    #[must_use]
    pub fn frame(&self, anchor: &str, fps: Fps) -> Option<i64> {
        frame(self.ticks(anchor)?, self.ticks_per_ms, fps)
    }

    /// A keyframe's instant in ticks: its anchor plus its offset.
    #[must_use]
    pub fn keyframe(&self, layer: &str, keyframe: &str) -> Option<i128> {
        self.keyframes.get(&format!("{layer}/{keyframe}")).copied()
    }

    /// The frame a keyframe falls on at `fps`.
    #[must_use]
    pub fn keyframe_frame(&self, layer: &str, keyframe: &str, fps: Fps) -> Option<i64> {
        frame(self.keyframe(layer, keyframe)?, self.ticks_per_ms, fps)
    }

    /// A camera keyframe's instant in ticks (`spec/02` §1.1): its anchor plus its offset.
    #[must_use]
    pub fn camera_keyframe(&self, keyframe: &str) -> Option<i128> {
        self.keyframes.get(&camera_key(keyframe)).copied()
    }

    /// The frame a camera keyframe falls on at `fps`.
    #[must_use]
    pub fn camera_keyframe_frame(&self, keyframe: &str, fps: Fps) -> Option<i64> {
        frame(self.camera_keyframe(keyframe)?, self.ticks_per_ms, fps)
    }

    /// The snaps, in the order step 4 placed them.
    #[must_use]
    pub fn snaps(&self) -> &[Snapped] {
        &self.snaps
    }

    /// Every spatial anchor a spatial constraint names, with the canvas lines of its axis, and
    /// its value in ticks of 1/20 px ([`SPACE_TICKS_PER_PX`]), in byte order (`spec/03` §10.5).
    /// Empty for a document without spatial constraints.
    pub fn space_anchors(&self) -> impl Iterator<Item = (&str, i128)> {
        self.space.iter().map(|(a, &t)| (a.as_str(), t))
    }

    /// A spatial anchor's value in exact design pixels: `title.x`, `film.safe_left`. `None` if
    /// no spatial constraint names it; a layer's position is then its `x` or `y` parameter.
    #[must_use]
    pub fn px(&self, anchor: &str) -> Option<Rational> {
        ms(*self.space.get(anchor)?, SPACE_TICKS_PER_PX)
    }
}

/// Solves a document: validation and the primitive contracts (`spec/02` §11), then
/// [`solve_valid`].
///
/// # Errors
///
/// The structural and contract issues, or what [`solve_valid`] reports.
pub fn solve(doc: &Document) -> Result<Solution, Unsolvable> {
    let mut issues = validate(doc);
    issues.extend(Contracts.check(doc));
    if !issues.is_empty() {
        return Err(Unsolvable {
            issues,
            conflict: None,
            space_conflict: None,
        });
    }
    solve_valid(doc)
}

/// Solves a document that passed validation, as the accept pipeline's step 5 does. A document
/// that did not pass is reported, never a panic.
///
/// # Errors
///
/// `infeasible` or `snap_blocked` with the conflict report; `time_range`; `keyframe_*`; then
/// `space_infeasible` with the spatial report, or `space_range`.
pub fn solve_valid(doc: &Document) -> Result<Solution, Unsolvable> {
    let model = Model::new(doc).map_err(one)?;
    let graph = model.graph(&[]).map_err(one)?;
    let mut search = Search::new(&graph);
    let mut values = search
        .least()
        .map_err(|hint| unsolvable(&model, &graph, hint, None))?;
    in_range(&model, &graph, &values)?;

    let mut pending: Vec<(&Id, &Snap, usize)> = Vec::with_capacity(model.snaps.len());
    for &(id, snap) in &model.snaps {
        let index = graph.index(snap.anchor.as_str()).ok_or_else(|| {
            one(Issue::new(
                Code::DanglingReference,
                format!("constraints/{id}/anchor"),
                format!("anchor `{}` points at nothing", snap.anchor),
            ))
        })?;
        pending.push((id, snap, index));
    }
    let mut extra: Vec<RawEdge> = Vec::new();
    let mut snaps = Vec::with_capacity(pending.len());
    // Step 4 of `spec/03` §5: earliest anchor first; ties by the constraint id's bytes.
    while let Some(next) = pending
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (values[a.2], a.0.as_str().as_bytes()).cmp(&(values[b.2], b.0.as_str().as_bytes()))
        })
        .map(|(i, _)| i)
    {
        let (id, snap, index) = pending.swap_remove(next);
        let path = format!("constraints/{id}/shift");
        let shift = model.ticks(&snap.shift, &path).map_err(one)?;
        let Some(tempo) = model.tempo else {
            return Err(one(Issue::new(
                Code::TempoMissing,
                format!("constraints/{id}"),
                "`snap` needs a tempo",
            )));
        };
        let natural = values[index];
        let candidate = grid_point(tempo, snap.grid, shift, model.tpm, natural);
        let rule = Rule::Constraint(id.clone());
        equal(&mut extra, ORIGIN, snap.anchor.as_str(), candidate, &rule);
        search.add(graph.origin, index, candidate);
        search.add(index, graph.origin, -candidate);
        let attempt = Attempt {
            id,
            snap,
            natural,
            candidate,
        };
        values = match search.resume(&values, &[graph.origin, index]) {
            Ok(values) => values,
            Err(hint) => {
                // The merged graph, with the snaps' labels, only for the report.
                let merged = model.graph(&extra).map_err(one)?;
                return Err(unsolvable(&model, &merged, hint, Some(&attempt)));
            }
        };
        in_range(&model, &graph, &values)?;
        snaps.push(Snapped {
            constraint: id.clone(),
            natural,
            placed: candidate,
        });
    }

    let keyframes = keyframes(&model, &graph, &values)?;
    let space = space::solve(doc)?;
    Ok(Solution {
        ticks_per_ms: model.tpm,
        anchors: graph.anchors.iter().cloned().zip(values).collect(),
        snaps,
        keyframes,
        space,
    })
}

/// A camera keyframe's key among the layers' (`<layer>/<keyframe>`): no node id holds a `/`.
fn camera_key(keyframe: &str) -> String {
    format!("film/camera/{keyframe}")
}

fn one(issue: Issue) -> Unsolvable {
    Unsolvable {
        issues: vec![issue],
        conflict: None,
        space_conflict: None,
    }
}

/// `n` ms, or `num/den` ms.
fn show(ticks: i128, tpm: i128) -> String {
    match ms(ticks, tpm) {
        Some(r) if r.den == 1 => format!("{} ms", r.num),
        Some(r) => format!("{}/{} ms", r.num, r.den),
        None => format!("{ticks} ticks"),
    }
}

/// The report for a graph with a positive cycle.
fn unsolvable(
    model: &Model<'_>,
    graph: &Graph,
    hint: Option<usize>,
    attempt: Option<&Attempt<'_>>,
) -> Unsolvable {
    let cycle = smallest_positive(graph, hint).unwrap_or_default();
    let excess: i128 = cycle.iter().map(|&i| graph.edges[i].weight).sum();
    let mut detail = String::new();
    let path = match attempt {
        Some(a) => {
            let _ = write!(
                detail,
                "`{}` cannot move from {} to the grid point at {}: ",
                a.snap.anchor,
                show(a.natural, model.tpm),
                show(a.candidate, model.tpm)
            );
            format!("constraints/{}", a.id)
        }
        None => String::new(),
    };
    let _ = write!(
        detail,
        "a cycle of {} constraints needs {} more than it allows",
        cycle.len(),
        show(excess, model.tpm)
    );
    let code = if attempt.is_some() {
        Code::SnapBlocked
    } else {
        Code::Infeasible
    };
    let report = if cycle.is_empty() {
        None
    } else {
        conflict(model, graph, &cycle, attempt).map(Box::new)
    };
    Unsolvable {
        issues: vec![Issue::new(code, path, detail)],
        conflict: report,
        space_conflict: None,
    }
}

/// `time_range`: the first anchor, in byte order, outside 0 – 3 600 000 ms.
fn in_range(model: &Model<'_>, graph: &Graph, values: &[i128]) -> Result<(), Unsolvable> {
    let max = MAX_MS * model.tpm;
    for (anchor, &v) in graph.anchors.iter().zip(values) {
        if !(0..=max).contains(&v) {
            let node = anchor_node(anchor).unwrap_or("film");
            return Err(one(Issue::new(
                Code::TimeRange,
                format!("nodes/{node}"),
                format!(
                    "`{anchor}` resolves to {}, beyond 3600000 ms",
                    show(v, model.tpm)
                ),
            )));
        }
    }
    Ok(())
}

/// Step 5: the keyframe checks (`spec/02` §6, `spec/03` §7.6); their instants on success.
fn keyframes(
    model: &Model<'_>,
    graph: &Graph,
    values: &[i128],
) -> Result<BTreeMap<String, i128>, Unsolvable> {
    let mut issues = Vec::new();
    let mut out = BTreeMap::new();
    let at = |anchor: &str| graph.index(anchor).map(|i| values[i]);
    for (id, node) in &model.doc.nodes {
        let Node::Layer(layer) = node else { continue };
        let (Some(start), Some(end)) = (at(&format!("{id}.start")), at(&format!("{id}.end")))
        else {
            continue;
        };
        let mut by_property: BTreeMap<&Id, Vec<(i128, &Id)>> = BTreeMap::new();
        for (k, kf) in &layer.keyframes {
            let path = format!("nodes/{id}/keyframes/{k}");
            let Some(base) = at(kf.at.anchor.as_str()) else {
                issues.push(Issue::new(
                    Code::DanglingReference,
                    format!("{path}/at/anchor"),
                    format!("anchor `{}` points at nothing", kf.at.anchor),
                ));
                continue;
            };
            let t = match model.ticks(&kf.at.offset, &format!("{path}/at/offset")) {
                Ok(offset) => base + offset,
                Err(issue) => {
                    issues.push(issue);
                    continue;
                }
            };
            if t < start || t > end {
                issues.push(Issue::new(
                    Code::KeyframeOutsideSpan,
                    path,
                    format!(
                        "at {}, outside `{id}`'s {} – {}",
                        show(t, model.tpm),
                        show(start, model.tpm),
                        show(end, model.tpm)
                    ),
                ));
            }
            by_property.entry(&kf.property).or_default().push((t, k));
            out.insert(format!("{id}/{k}"), t);
        }
        for list in by_property.values_mut() {
            list.sort_by(|a, b| {
                (a.0, a.1.as_str().as_bytes()).cmp(&(b.0, b.1.as_str().as_bytes()))
            });
            for pair in list.windows(2) {
                if pair[0].0 == pair[1].0 {
                    issues.push(Issue::new(
                        Code::KeyframeCollision,
                        format!("nodes/{id}/keyframes/{}", pair[1].1),
                        format!(
                            "at the same instant as `{}`, {}",
                            pair[0].1,
                            show(pair[0].0, model.tpm)
                        ),
                    ));
                }
            }
            for &(t, k) in list.iter() {
                let Some(from) = layer.keyframes.get(k).and_then(|kf| kf.from.as_ref()) else {
                    continue;
                };
                // The keyframes just before this one: the latest instant before it.
                let before = list.iter().filter(|(u, _)| *u < t).map(|(u, _)| *u).max();
                let ok = before.is_some_and(|b| list.iter().any(|(u, j)| *u == b && *j == from));
                if !ok {
                    issues.push(Issue::new(
                        Code::KeyframeOrder,
                        format!("nodes/{id}/keyframes/{k}"),
                        format!("`from` is `{from}`, not the keyframe just before"),
                    ));
                }
            }
        }
    }
    camera_keyframes(model, &at, &mut issues, &mut out);
    if issues.is_empty() {
        Ok(out)
    } else {
        Err(Unsolvable {
            issues,
            conflict: None,
            space_conflict: None,
        })
    }
}

/// The camera's keyframe checks (`spec/02` §1.1, `spec/03` §7.6): a layer keyframe's, the film's
/// span for the layer's. Two keyframes of a property may share an instant only as a cut: the
/// one reached `from` another arrives, the one without `from` cuts away; at that instant the
/// arrival comes first, and a later keyframe travels from the cut.
fn camera_keyframes(
    model: &Model<'_>,
    at: &dyn Fn(&str) -> Option<i128>,
    issues: &mut Vec<Issue>,
    out: &mut BTreeMap<String, i128>,
) {
    let Some(Node::Film(film)) = model.doc.nodes.get("film") else {
        return;
    };
    let Some(camera) = &film.camera else {
        return;
    };
    let (Some(start), Some(end)) = (at("film.start"), at("film.end")) else {
        return;
    };
    let mut by_property: BTreeMap<_, Vec<(i128, bool, &Id)>> = BTreeMap::new();
    for (k, kf) in &camera.keyframes {
        let path = format!("nodes/film/camera/keyframes/{k}");
        let Some(base) = at(kf.at.anchor.as_str()) else {
            issues.push(Issue::new(
                Code::DanglingReference,
                format!("{path}/at/anchor"),
                format!("anchor `{}` points at nothing", kf.at.anchor),
            ));
            continue;
        };
        let t = match model.ticks(&kf.at.offset, &format!("{path}/at/offset")) {
            Ok(offset) => base + offset,
            Err(issue) => {
                issues.push(issue);
                continue;
            }
        };
        if t < start || t > end {
            issues.push(Issue::new(
                Code::KeyframeOutsideSpan,
                path,
                format!(
                    "at {}, outside the film's {} – {}",
                    show(t, model.tpm),
                    show(start, model.tpm),
                    show(end, model.tpm)
                ),
            ));
        }
        by_property
            .entry(kf.property)
            .or_default()
            .push((t, kf.from.is_none(), k));
        out.insert(camera_key(k.as_str()), t);
    }
    for list in by_property.values_mut() {
        // At one instant the arrival (`from`) before the cut.
        list.sort_by(|a, b| (a.0, a.1, a.2.as_str()).cmp(&(b.0, b.1, b.2.as_str())));
        for pair in list.windows(2) {
            let ((t0, cut0, _), (t1, cut1, k1)) = (pair[0], pair[1]);
            if t0 == t1 && (cut0 || !cut1) {
                issues.push(Issue::new(
                    Code::KeyframeCollision,
                    format!("nodes/film/camera/keyframes/{k1}"),
                    format!(
                        "at the same instant as `{}`, {}; only an arrival and a cut may share one",
                        pair[0].2,
                        show(t0, model.tpm)
                    ),
                ));
            }
        }
        for (i, &(_, _, k)) in list.iter().enumerate() {
            let Some(from) = camera.keyframes.get(k).and_then(|kf| kf.from.as_ref()) else {
                continue;
            };
            let ok = i.checked_sub(1).is_some_and(|j| list[j].2 == from);
            if !ok {
                issues.push(Issue::new(
                    Code::KeyframeOrder,
                    format!("nodes/film/camera/keyframes/{k}"),
                    format!("`from` is `{from}`, not the keyframe just before"),
                ));
            }
        }
    }
}
