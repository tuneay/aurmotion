//! Spatial difference constraints (`spec/03` §10, schema 2). Each axis is its own graph: the
//! canvas lines (S2), the written positions as lower bounds (S3) and the `align` and `gap`
//! constraints. Its least solution is the same longest path as time's (`spec/03` §6); its
//! conflict is the same fewest-edge cycle (`spec/03` §7.3), reported in pixels. Values are
//! integer ticks of 1/20 px, so every canvas line (W/2, W/20) is exact.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use atelier_doc::text::{Axis, CANVAS_LINES, SpaceAnchorParts};
use atelier_doc::{
    Change, Code, Constraint, Document, Fix, Id, Issue, Node, PropValue, Remedy, SpaceAnchor,
    SpaceConflict, SpaceEdge, Unsolvable,
};

use crate::cycle::smallest_positive;
use crate::frame::{ceil_ms, floor_ms, ms};
use crate::graph::{Dir, Graph, RawEdge, Rule, at_least, equal};
use crate::longest::Search;

/// Ticks of one design pixel in spatial values (`spec/03` §10.2).
pub const SPACE_TICKS_PER_PX: i128 = 20;

/// The largest |px| of a position or a spatial difference (`spec/03` §10.4–§10.5).
const MAX_PX: i128 = 65_536;

/// One spatial constraint, read for its axis.
struct Edge<'a> {
    id: &'a Id,
    from: &'a SpaceAnchor,
    to: &'a SpaceAnchor,
    px: i64,
    align: bool,
}

/// Solves both axes: x, then y. A document without spatial constraints has no spatial values.
///
/// # Errors
///
/// `space_infeasible` with the report for the first axis that has a positive cycle;
/// `space_range`; and, for a document that did not pass validation, the structural code.
pub(crate) fn solve(doc: &Document) -> Result<BTreeMap<String, i128>, Unsolvable> {
    let mut out = BTreeMap::new();
    for axis in [Axis::X, Axis::Y] {
        out.extend(solve_axis(doc, axis)?);
    }
    Ok(out)
}

fn one(issue: Issue) -> Unsolvable {
    Unsolvable {
        issues: vec![issue],
        conflict: None,
        space_conflict: None,
    }
}

/// An axis's root and its other canvas lines with their values in ticks.
type Lines = (&'static str, Vec<(&'static str, i128)>);

/// The axis's root and its other canvas lines with their values in ticks.
fn lines(doc: &Document, axis: Axis) -> Result<Lines, Issue> {
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Err(Issue::new(Code::Root, "nodes", "there is no `film` node"));
    };
    let side = i128::from(match axis {
        Axis::X => film.canvas.width_px,
        Axis::Y => film.canvas.height_px,
    }) * SPACE_TICKS_PER_PX;
    // left/top 0, center side/2, right/bottom side, the title-safe insets side/20.
    let value = |line: &str| match line {
        "center_x" | "center_y" => side / 2,
        "right" | "bottom" => side,
        "safe_left" | "safe_top" => side / 20,
        "safe_right" | "safe_bottom" => side - side / 20,
        _ => 0,
    };
    let mut on_axis = CANVAS_LINES
        .iter()
        .filter(|(_, a)| *a == axis)
        .map(|(l, _)| *l);
    let root = on_axis.next().unwrap_or("left");
    Ok((root, on_axis.map(|l| (l, value(l))).collect()))
}

fn solve_axis(doc: &Document, axis: Axis) -> Result<BTreeMap<String, i128>, Unsolvable> {
    let mut edges = Vec::new();
    for (id, constraint) in &doc.constraints {
        let edge = match constraint {
            Constraint::Align(c) => Edge {
                id,
                from: &c.from,
                to: &c.to,
                px: c.delta_px,
                align: true,
            },
            Constraint::Gap(c) => Edge {
                id,
                from: &c.from,
                to: &c.to,
                px: c.min_px,
                align: false,
            },
            _ => continue,
        };
        let (Some(from), Some(to)) = (edge.from.parts(), edge.to.parts()) else {
            continue;
        };
        if from.axis != to.axis {
            return Err(one(Issue::new(
                Code::SpaceAxis,
                format!("constraints/{id}"),
                "the two ends are on different axes",
            )));
        }
        if from.axis == axis {
            edges.push(edge);
        }
    }
    if edges.is_empty() {
        return Ok(BTreeMap::new());
    }

    let (root, others) = lines(doc, axis).map_err(one)?;
    let root = format!("film.{root}");
    let mut anchors = vec![root.clone()];
    let mut raw: Vec<RawEdge> = Vec::new();
    for &(line, value) in &others {
        let anchor = format!("film.{line}");
        equal(&mut raw, &root, &anchor, value, &Rule::Canvas(line));
        anchors.push(anchor);
    }
    let placed: BTreeSet<&str> = edges
        .iter()
        .filter(|e| e.align)
        .map(|e| e.to.as_str())
        .collect();
    let mut positions: BTreeSet<&str> = BTreeSet::new();
    for e in &edges {
        for anchor in [e.from, e.to] {
            if let Some(parts) = anchor.parts().filter(SpaceAnchorParts::is_position) {
                positions.insert(anchor.as_str());
                if !placed.contains(anchor.as_str()) {
                    let written = written(doc, anchor, parts).map_err(one)?;
                    let rule = Rule::Position {
                        node: Id::new(parts.node).map_err(one)?,
                        axis: if parts.axis == Axis::X { "x" } else { "y" },
                    };
                    at_least(&mut raw, &root, anchor.as_str(), written, rule);
                }
            }
        }
        let rule = Rule::Constraint(e.id.clone());
        let c = i128::from(e.px) * SPACE_TICKS_PER_PX;
        if e.align {
            equal(&mut raw, e.from.as_str(), e.to.as_str(), c, &rule);
        } else {
            at_least(&mut raw, e.from.as_str(), e.to.as_str(), c, rule);
        }
    }
    anchors.extend(positions.iter().map(|p| (*p).to_owned()));
    let graph = Graph::rooted(&anchors, &raw, &root).map_err(one)?;
    let values = Search::new(&graph)
        .least()
        .map_err(|hint| infeasible(doc, &graph, hint))?;

    let max = MAX_PX * SPACE_TICKS_PER_PX;
    for (anchor, &v) in graph.anchors.iter().zip(&values) {
        if !(-max..=max).contains(&v) {
            let node = anchor.split_once('.').map_or("film", |(n, _)| n);
            return Err(one(Issue::new(
                Code::SpaceRange,
                format!("nodes/{node}"),
                format!("`{anchor}` resolves to {}, beyond ±65536 px", show(v)),
            )));
        }
    }
    Ok(graph.anchors.iter().cloned().zip(values).collect())
}

/// A free position's written value in ticks.
fn written(
    doc: &Document,
    anchor: &SpaceAnchor,
    parts: SpaceAnchorParts<'_>,
) -> Result<i128, Issue> {
    match doc.nodes.get(parts.node) {
        Some(Node::Layer(layer)) => match layer.props.get(parts.name) {
            Some(PropValue::Px(n)) => Ok(i128::from(*n) * SPACE_TICKS_PER_PX),
            _ => Err(dangling(anchor)),
        },
        _ => Err(dangling(anchor)),
    }
}

fn dangling(anchor: &SpaceAnchor) -> Issue {
    Issue::new(
        Code::DanglingReference,
        "",
        format!("spatial anchor `{anchor}` points at nothing"),
    )
}

/// `n` px, or `num/den` px.
fn show(ticks: i128) -> String {
    match ms(ticks, SPACE_TICKS_PER_PX) {
        Some(r) if r.den == 1 => format!("{} px", r.num),
        Some(r) => format!("{}/{} px", r.num, r.den),
        None => format!("{ticks} ticks of 1/20 px"),
    }
}

/// The report for an axis graph with a positive cycle (`spec/03` §10.6).
fn infeasible(doc: &Document, graph: &Graph, hint: Option<usize>) -> Unsolvable {
    let cycle = smallest_positive(graph, hint).unwrap_or_default();
    let excess: i128 = cycle.iter().map(|&i| graph.edges[i].weight).sum();
    let mut detail = String::new();
    let _ = write!(
        detail,
        "a cycle of {} spatial constraints needs {} more room than it allows",
        cycle.len(),
        show(excess)
    );
    let report = if cycle.is_empty() {
        None
    } else {
        conflict(doc, graph, &cycle, excess).map(Box::new)
    };
    Unsolvable {
        issues: vec![Issue::new(Code::SpaceInfeasible, "", detail)],
        conflict: None,
        space_conflict: report,
    }
}

/// `None` if a number leaves I-JSON's range, which only a document far outside the spatial
/// range can cause (as for time, ADR 0027 §6).
fn conflict(doc: &Document, graph: &Graph, cycle: &[usize], excess: i128) -> Option<SpaceConflict> {
    let mut edges = Vec::with_capacity(cycle.len());
    let mut remedies = Vec::new();
    for (index, &i) in cycle.iter().enumerate() {
        let edge = &graph.edges[i];
        edges.push(SpaceEdge {
            from: graph.anchors[edge.from].clone(),
            to: graph.anchors[edge.to].clone(),
            bound_px: ms(edge.weight, SPACE_TICKS_PER_PX)?,
            sources: edge.sources.iter().map(|s| s.label.clone()).collect(),
        });
        // An edge relaxes only if all its sources do; one change relaxes one source.
        if let [source] = edge.sources.as_slice() {
            let options = options(doc, &source.rule, source.dir, edge.weight, excess);
            if !options.is_empty() {
                remedies.push(Remedy {
                    edge: i64::try_from(index).ok()?,
                    source: source.label.clone(),
                    options,
                });
            }
        }
    }
    Some(SpaceConflict {
        excess_px: ms(excess, SPACE_TICKS_PER_PX)?,
        cycle: edges,
        remedies,
    })
}

/// The whole-px value that relaxes an edge of weight `c` by `excess`: forward needs
/// `c' ≤ c − excess`, backward `c' ≥ c + excess`. `None` outside ±65 536 px.
fn bound(c: i128, dir: Dir, excess: i128) -> Option<Change> {
    let (v, change): (i128, fn(i64) -> Change) = match dir {
        Dir::Forward => (floor_ms(c - excess, SPACE_TICKS_PER_PX), Change::AtMostPx),
        Dir::Backward => (ceil_ms(c + excess, SPACE_TICKS_PER_PX), Change::AtLeastPx),
    };
    if !(-MAX_PX..=MAX_PX).contains(&v) {
        return None;
    }
    i64::try_from(v).ok().map(change)
}

/// The remedies of one source (`spec/03` §10.6).
fn options(doc: &Document, rule: &Rule, dir: Dir, weight: i128, excess: i128) -> Vec<Fix> {
    let fix = |path: String, change: Change| Fix { path, change };
    let mut out = Vec::new();
    match rule {
        Rule::Constraint(id) => {
            let p = format!("constraints/{id}");
            let field = match doc.constraints.get(id) {
                Some(Constraint::Align(_)) => "delta_px",
                Some(Constraint::Gap(_)) => "min_px",
                _ => return out,
            };
            // The edge's weight is the field (forward) or its negation (backward), in ticks.
            let c = match dir {
                Dir::Forward => weight,
                Dir::Backward => -weight,
            };
            out.extend(bound(c, dir, excess).map(|ch| fix(format!("{p}/{field}"), ch)));
            out.push(fix(p, Change::Remove));
        }
        Rule::Position { node, axis } => {
            let p = format!("nodes/{node}/props/{axis}");
            out.extend(bound(weight, dir, excess).map(|ch| fix(p, ch)));
        }
        // Canvas lines are structure; time's rules never reach a spatial graph.
        _ => {}
    }
    out
}
