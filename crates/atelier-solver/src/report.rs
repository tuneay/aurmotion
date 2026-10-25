//! The conflict report and its remedies (`spec/03` §7.4–§7.5).

use std::collections::BTreeMap;

use atelier_doc::{
    Change, Conflict, ConflictCode, Constraint, CycleEdge, Fix, Grid, Id, Node, PropValue, Remedy,
    Shorten, Snap, SnapAttempt, TextRole, Time, Timing, Token, Value,
};
use atelier_motion::{Param, READING_MS_PER_CHAR, Reading, Relax};

use crate::frame::{TICKS_PER_BEAT, ceil_ms, floor_ms, ms};
use crate::graph::{Dir, Edge, Graph, Model, Rule, Source};
use crate::primitive::{self, count, multiplier};
use crate::snap::grid_point;

/// The largest |ms| a time field holds (`spec/01` §6.2).
const MAX_MS: i128 = 3_600_000;
/// The largest |beats| a time field holds.
const MAX_BEATS: i128 = 10_000;
/// A spring's T range (`spec/02` §7).
const SPRING_MS: (i128, i128) = (1, 5000);

/// The snap a `snap_blocked` report is about.
pub(crate) struct Attempt<'a> {
    pub(crate) id: &'a Id,
    pub(crate) snap: &'a Snap,
    pub(crate) natural: i128,
    pub(crate) candidate: i128,
}

/// The report for `cycle` (edge indices into `graph`); `None` if a number in it leaves
/// I-JSON's range, which only a document far outside the time range can cause.
pub(crate) fn conflict(
    model: &Model<'_>,
    graph: &Graph,
    cycle: &[usize],
    attempt: Option<&Attempt<'_>>,
) -> Option<Conflict> {
    let tpm = model.tpm;
    let excess: i128 = cycle.iter().map(|&i| graph.edges[i].weight).sum();
    let mut edges = Vec::with_capacity(cycle.len());
    let mut remedies = Vec::new();
    let cycle_edges: Vec<&Edge> = cycle.iter().map(|&i| &graph.edges[i]).collect();
    for (index, &i) in cycle.iter().enumerate() {
        let edge = &graph.edges[i];
        edges.push(CycleEdge {
            from: graph.anchors[edge.from].clone(),
            to: graph.anchors[edge.to].clone(),
            bound_ms: ms(edge.weight, tpm)?,
            sources: edge.sources.iter().map(|s| s.label.clone()).collect(),
        });
        // An edge relaxes only if all its sources do; one change relaxes one source.
        if let [source] = edge.sources.as_slice() {
            let r = Remedies { model, excess };
            let options = match &source.rule {
                Rule::Primitive { node, rule } => r.primitive(node, rule, index, &cycle_edges),
                rule => r.options(rule, source.dir, attempt),
            };
            if !options.is_empty() {
                remedies.push(Remedy {
                    edge: i64::try_from(index).ok()?,
                    source: source.label.clone(),
                    options,
                });
            }
        }
    }
    Some(Conflict {
        code: if attempt.is_some() {
            ConflictCode::SnapBlocked
        } else {
            ConflictCode::Infeasible
        },
        excess_ms: ms(excess, tpm)?,
        cycle: edges,
        snap: match attempt {
            Some(a) => Some(SnapAttempt {
                constraint: a.id.clone(),
                natural_ms: ms(a.natural, tpm)?,
                candidate_ms: ms(a.candidate, tpm)?,
            }),
            None => None,
        },
        remedies,
    })
}

struct Remedies<'m, 'a> {
    model: &'m Model<'a>,
    excess: i128,
}

fn fix(path: String, change: Change) -> Fix {
    Fix { path, change }
}

fn ms_time(n: i128) -> Option<Time> {
    if n.abs() > MAX_MS {
        return None;
    }
    i64::try_from(n).ok().map(Time::ms)
}

impl Remedies<'_, '_> {
    fn tpm(&self) -> i128 {
        self.model.tpm
    }

    /// For an edge of `b = a + c` (or `b ≥ a + c`) with this `dir`: the c that relaxes it by
    /// the excess. Forward needs `c' ≤ c − excess`; backward needs `c' ≥ c + excess`.
    fn needed(&self, c: i128, dir: Dir) -> i128 {
        match dir {
            Dir::Forward => c - self.excess,
            Dir::Backward => c + self.excess,
        }
    }

    /// The whole-ms bound that satisfies `needed`, as `AtMost`/`AtLeast`.
    fn bound(&self, c: i128, dir: Dir, lo: i128, hi: i128) -> Option<Change> {
        let need = self.needed(c, dir);
        match dir {
            Dir::Forward => {
                let v = floor_ms(need, self.tpm());
                (v >= lo && v <= hi).then_some(())?;
                ms_time(v).map(Change::AtMost)
            }
            Dir::Backward => {
                let v = ceil_ms(need, self.tpm());
                (v >= lo && v <= hi).then_some(())?;
                ms_time(v).map(Change::AtLeast)
            }
        }
    }

    fn constraint(&self, id: &Id, dir: Dir, attempt: Option<&Attempt<'_>>) -> Vec<Fix> {
        let mut out = Vec::new();
        let p = format!("constraints/{id}");
        match self.model.doc.constraints.get(id) {
            Some(Constraint::Order(c)) => {
                if let Ok(g) = self.model.ticks(&c.min_gap, "") {
                    out.extend(
                        self.bound(g, dir, -MAX_MS, MAX_MS)
                            .map(|ch| fix(format!("{p}/min_gap"), ch)),
                    );
                }
            }
            Some(Constraint::Offset(c)) => {
                if let Ok(d) = self.model.ticks(&c.delta, "") {
                    out.extend(
                        self.bound(d, dir, -MAX_MS, MAX_MS)
                            .map(|ch| fix(format!("{p}/delta"), ch)),
                    );
                }
            }
            Some(Constraint::Pin(c)) => {
                let at = i128::from(c.at_ms) * self.tpm();
                let change = match self.bound(at, dir, 0, MAX_MS) {
                    Some(Change::AtMost(Time::Ms(m))) => Some(Change::AtMostMs(m.ms)),
                    Some(Change::AtLeast(Time::Ms(m))) => Some(Change::AtLeastMs(m.ms)),
                    _ => None,
                };
                out.extend(change.map(|ch| fix(format!("{p}/at_ms"), ch)));
            }
            Some(Constraint::Snap(_)) => {
                out.push(fix(p.clone(), Change::Remove));
                if let Some(a) = attempt.filter(|a| a.id == id && dir == Dir::Forward) {
                    out.extend(self.snap_options(&p, a));
                }
                return out;
            }
            // Spatial constraints never give a time edge (`crate::space`).
            Some(Constraint::Align(_) | Constraint::Gap(_)) | None => return out,
        }
        out.push(fix(p, Change::Remove));
        out
    }

    fn options(&self, rule: &Rule, dir: Dir, attempt: Option<&Attempt<'_>>) -> Vec<Fix> {
        let doc = self.model.doc;
        let mut out = Vec::new();
        match rule {
            Rule::Constraint(id) => return self.constraint(id, dir, attempt),
            Rule::Timing(id) => match doc.nodes.get(id).map(Node::timing) {
                Some(Timing::Fill) => {
                    let hug = Value::Object(BTreeMap::from([(
                        "mode".to_owned(),
                        Value::String("hug".into()),
                    )]));
                    out.push(fix(format!("nodes/{id}/timing"), Change::Set(hug)));
                }
                Some(Timing::Fixed(fixed)) => {
                    // `Timing` is written whole (`spec/04` §3).
                    let p = format!("nodes/{id}/timing");
                    if let Ok(d) = self.model.ticks(&fixed.duration, "") {
                        if matches!(fixed.duration, Time::Beats(_)) {
                            out.extend(self.whole_beats(d, dir).map(|ch| fix(p.clone(), ch)));
                        }
                        let ms = self.bound(d, dir, 0, MAX_MS).map(|ch| match ch {
                            Change::AtMost(t) => Change::FixedAtMost(t),
                            Change::AtLeast(t) => Change::FixedAtLeast(t),
                            other => other,
                        });
                        out.extend(ms.map(|ch| fix(p, ch)));
                    }
                }
                _ => {}
            },
            Rule::Sequence { child, .. } => {
                if let Some(Node::Scene(scene)) = doc.nodes.get(child)
                    && let Some(t) = &scene.transition_in
                    && let Ok(ov) = self.model.ticks(&t.overlap, "")
                {
                    // The edge's c is −overlap: a bound on c flips into one on the overlap.
                    let flipped = match dir {
                        Dir::Forward => Dir::Backward,
                        Dir::Backward => Dir::Forward,
                    };
                    let p = format!("nodes/{child}/transition_in/overlap");
                    out.extend(self.bound(ov, flipped, 0, MAX_MS).map(|ch| fix(p, ch)));
                }
            }
            Rule::MotionDuration { node, motion } => self.motion(node, motion, dir, &mut out),
            Rule::Reading(id) => {
                if let Some((layer, c)) = primitive::of(self.model, id)
                    && layer.text_role == TextRole::Read
                    && let Reading::Span(span) = &c.reading
                    && let Some(PropValue::Text(text)) = layer.props.get(&span.text)
                {
                    let n = count(atelier_doc::text::scalar_count(text.as_str()));
                    let per = i128::from(READING_MS_PER_CHAR) * self.tpm();
                    let by = (self.excess + per - 1).div_euclid(per);
                    if by < n {
                        out.push(fix(
                            format!("nodes/{id}/props/{}", span.text),
                            Change::ShortenText(Shorten {
                                by: i64::try_from(by).unwrap_or(0),
                                to_at_most: i64::try_from(n - by).unwrap_or(0),
                            }),
                        ));
                    }
                }
            }
            // R11 is `primitive`'s; the rest is structure. Space's rules are `crate::space`'s.
            Rule::Primitive { .. }
            | Rule::MotionRole { .. }
            | Rule::Containment { .. }
            | Rule::Span(_)
            | Rule::Position { .. }
            | Rule::Canvas(_) => {}
        }
        out
    }

    /// An R11 rule's relaxation: its bound's time parameter, moved until the cycle loses its
    /// excess. The parameter may bound several edges of the same cycle (`word_swap@1`'s `every`
    /// bounds `words`, `swap_out` and `swap_in`), so the change is measured on the whole cycle:
    /// κ, the sum of the parameter's coefficients over the cycle's edges, must move by the
    /// excess. The remedy is listed once, on the first edge the parameter bounds. An edge also
    /// held by a source the parameter does not move cannot relax this way: no remedy.
    fn primitive(&self, node: &Id, rule: &str, index: usize, cycle: &[&Edge]) -> Vec<Fix> {
        let mut out = Vec::new();
        let Some((layer, contract)) = primitive::of(self.model, node) else {
            return out;
        };
        let Some(rule) = contract.rules.get(rule).filter(|r| r.relax == Relax::Param) else {
            return out;
        };
        let param = &rule.bound.param;
        let Some((kappa, first)) = Self::kappa(node, param, layer, contract, cycle) else {
            return out;
        };
        let (Some(PropValue::Time(time)), true, false) =
            (layer.props.get(param), first == index, kappa == 0)
        else {
            return out;
        };
        let Ok(now) = self.model.ticks(time, "") else {
            return out;
        };
        let (lo, hi) = Self::param_range(param, layer, contract);
        let tpm = self.tpm();
        let path = format!("nodes/{node}/props/{param}");
        // κ·(p − p') ≥ excess: p' ≤ p − excess/κ for κ > 0, p' ≥ p + excess/|κ| for κ < 0.
        let shrink = kappa > 0;
        let weight = kappa.abs();
        let target = if shrink {
            (weight * now - self.excess).div_euclid(weight)
        } else {
            -(-(weight * now + self.excess)).div_euclid(weight)
        };
        let change = |t: Time| {
            if shrink {
                Change::AtMost(t)
            } else {
                Change::AtLeast(t)
            }
        };
        if matches!(time, Time::Beats(_)) {
            let beats = if shrink {
                target.div_euclid(TICKS_PER_BEAT)
            } else {
                -(-target).div_euclid(TICKS_PER_BEAT)
            };
            let in_range = (lo * tpm..=hi * tpm).contains(&(beats * TICKS_PER_BEAT));
            if (1..=MAX_BEATS).contains(&beats)
                && in_range
                && let Ok(beats) = i64::try_from(beats)
            {
                out.push(fix(path.clone(), change(Time::beats(beats, 1))));
            }
        }
        let v = if shrink {
            floor_ms(target, tpm)
        } else {
            ceil_ms(target, tpm)
        };
        if (lo..=hi).contains(&v)
            && let Some(t) = ms_time(v)
        {
            out.push(fix(path, change(t)));
        }
        out
    }

    /// κ, the parameter's coefficient summed over the cycle, and the first edge it bounds;
    /// `None` if it bounds no edge or an edge that another source also holds.
    fn kappa(
        node: &Id,
        param: &Id,
        layer: &atelier_doc::Layer,
        contract: &atelier_motion::Contract,
        cycle: &[&Edge],
    ) -> Option<(i128, usize)> {
        let coefficient = |s: &Source| match &s.rule {
            Rule::Primitive { node: n, rule: r } if n == node => {
                let bound = &contract.rules.get(*r)?.bound;
                let k = (&bound.param == param).then(|| multiplier(layer, bound))??;
                Some(if s.dir == Dir::Forward { k } else { -k })
            }
            _ => None,
        };
        let mut kappa = 0;
        let mut first = None;
        for (i, edge) in cycle.iter().enumerate() {
            let deps: Vec<i128> = edge.sources.iter().filter_map(coefficient).collect();
            let Some(&k) = deps.first() else {
                continue;
            };
            if deps.len() != edge.sources.len() || deps.iter().any(|&d| d != k) {
                return None;
            }
            kappa += k;
            first.get_or_insert(i);
        }
        Some((kappa, first?))
    }

    /// The whole-ms range a time parameter may take: its declared range and, if it is an
    /// `each` window that is read, at least the longest item's hard reading time.
    fn param_range(
        param: &Id,
        layer: &atelier_doc::Layer,
        contract: &atelier_motion::Contract,
    ) -> (i128, i128) {
        let (mut lo, mut hi) = (-MAX_MS, MAX_MS);
        if let Some(Param::Time(r)) = contract.props.get(param) {
            lo = r.min_ms.map_or(lo, i128::from);
            hi = r.max_ms.map_or(hi, i128::from);
        }
        if layer.text_role == TextRole::Read
            && let Reading::Each(each) = &contract.reading
            && &each.every == param
            && let Some(PropValue::List(items)) = layer.props.get(&each.list)
        {
            let longest = items
                .iter()
                .filter_map(|item| match item {
                    PropValue::Text(t) => Some(atelier_doc::text::scalar_count(t.as_str())),
                    _ => None,
                })
                .max()
                .unwrap_or(0);
            lo = lo.max(i128::from(READING_MS_PER_CHAR) * count(longest));
        }
        (lo, hi)
    }

    /// The smallest (or largest) whole number of beats a fixed duration needs.
    fn whole_beats(&self, c: i128, dir: Dir) -> Option<Change> {
        let need = self.needed(c, dir);
        match dir {
            Dir::Forward => {
                let b = need.div_euclid(TICKS_PER_BEAT);
                (0..=MAX_BEATS).contains(&b).then_some(())?;
                Some(Change::FixedAtMost(Time::beats(i64::try_from(b).ok()?, 1)))
            }
            Dir::Backward => {
                let b = -(-need).div_euclid(TICKS_PER_BEAT);
                (0..=MAX_BEATS).contains(&b).then_some(())?;
                Some(Change::FixedAtLeast(Time::beats(i64::try_from(b).ok()?, 1)))
            }
        }
    }

    fn motion(&self, node: &Id, motion: &Id, dir: Dir, out: &mut Vec<Fix>) {
        let Some(Node::Layer(layer)) = self.model.doc.nodes.get(node) else {
            return;
        };
        let Some(entry) = layer.motions.get(motion) else {
            return;
        };
        let path = format!("nodes/{node}/motions/{motion}");
        match (self.model.doc.tokens.get(&entry.curve), &entry.duration) {
            (Some(Token::Spring(s)), _) => {
                let t = i128::from(s.duration_ms) * self.tpm();
                let need = self.needed(t, dir);
                let change = match dir {
                    Dir::Forward => {
                        let v = floor_ms(need, self.tpm());
                        (v >= SPRING_MS.0).then(|| Change::SpringAtMost(clamp(v)))
                    }
                    Dir::Backward => {
                        let v = ceil_ms(need, self.tpm());
                        (v <= SPRING_MS.1).then(|| Change::SpringAtLeast(clamp(v)))
                    }
                };
                out.extend(change.map(|ch| fix(format!("{path}/curve"), ch)));
            }
            (Some(token), Some(time)) => {
                if let (Some((lo, hi)), Ok(d)) =
                    (token.duration_range(), self.model.ticks(time, ""))
                {
                    let change = self.bound(d, dir, i128::from(lo), i128::from(hi));
                    out.extend(change.map(|ch| fix(format!("{path}/duration"), ch)));
                }
            }
            _ => {}
        }
    }

    /// A different `shift` or the beat grid, if either lands at or before the reachable bound.
    fn snap_options(&self, p: &str, a: &Attempt<'_>) -> Vec<Fix> {
        let mut out = Vec::new();
        let Some(tempo) = self.model.tempo else {
            return out;
        };
        let Ok(shift) = self.model.ticks(&a.snap.shift, "") else {
            return out;
        };
        let tpm = self.tpm();
        let reachable = a.candidate - self.excess;
        // Moving every grid point back by δ ∈ [excess, candidate − natural] moves the next
        // point from `candidate` to `candidate − δ`. The new shift is whole ms.
        let new_shift = floor_ms(shift - self.excess, tpm);
        let delta = shift - new_shift * tpm;
        if delta <= a.candidate - a.natural
            && let Some(time) = ms_time(new_shift)
            && let Ok(value) = atelier_doc::to_value(&time)
        {
            out.push(fix(format!("{p}/shift"), Change::Set(value)));
        }
        if a.snap.grid == Grid::Bar {
            let beat = grid_point(tempo, Grid::Beat, shift, tpm, a.natural);
            if beat <= reachable {
                out.push(fix(
                    format!("{p}/grid"),
                    Change::Set(Value::String("beat".into())),
                ));
            }
        }
        out
    }
}

fn clamp(v: i128) -> i64 {
    i64::try_from(v).unwrap_or(0)
}
