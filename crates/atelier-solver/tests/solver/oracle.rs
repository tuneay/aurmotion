//! An independent reading of `spec/03` §2–§5 to check solutions and reports against: it
//! re-derives every rule from the document instead of sharing the solver's graph.

use std::collections::BTreeMap;

use atelier_doc::time::ticks;
use atelier_doc::{
    Arrange, Code, ConflictCode, Constraint, Document, Grid, Node, PropValue, Role, TextRole,
    Timing, Token, Unsolvable,
};
use atelier_solver::{Solution, TICKS_PER_BEAT};

/// Every rule holds in `sol`, every anchor is in range and every keyframe in its span.
#[expect(
    clippy::too_many_lines,
    reason = "one block per rule of spec/03 §2–§5, read top to bottom against it"
)]
pub(crate) fn holds(doc: &Document, sol: &Solution) -> Result<(), String> {
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Err("no film".into());
    };
    let tempo = film.tempo.as_ref();
    let tpm = sol.ticks_per_ms();
    let at = |a: &str| sol.ticks(a).ok_or_else(|| format!("no anchor {a}"));
    let dur = |time| ticks(time, tempo).ok_or("bad time".to_owned());
    let check = |ok: bool, what: String| if ok { Ok(()) } else { Err(what) };
    for (a, v) in sol.anchors() {
        check(
            (0..=3_600_000 * tpm).contains(&v),
            format!("{a} out of range"),
        )?;
    }
    let mut children: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
    for (id, node) in &doc.nodes {
        if let (Some(p), Some(o)) = (node.parent(), node.order()) {
            children
                .entry(p.as_str())
                .or_default()
                .push((o.as_str(), id.as_str()));
        }
    }
    for (id, node) in &doc.nodes {
        let (start, end) = (at(&format!("{id}.start"))?, at(&format!("{id}.end"))?);
        check(end >= start, format!("R2 {id}"))?;
        if let Some(p) = node.parent() {
            let (ps, pe) = (at(&format!("{p}.start"))?, at(&format!("{p}.end"))?);
            check(start >= ps && pe >= end, format!("R3 {id}"))?;
            if *node.timing() == Timing::Fill {
                check(end == pe, format!("R4 {id}"))?;
            }
        }
        if let Timing::Fixed(f) = node.timing() {
            check(end - start == dur(&f.duration)?, format!("R5 {id}"))?;
        }
        if node.arrange() == Some(Arrange::Sequence)
            && let Some(list) = children.get_mut(id.as_str())
        {
            list.sort_unstable();
            let mut prev_end = None;
            for &(_, c) in list.iter() {
                let cs = at(&format!("{c}.start"))?;
                let want = match prev_end {
                    None => start,
                    Some(pe) => {
                        let overlap = match doc.nodes.get(c) {
                            Some(Node::Scene(sc)) => match &sc.transition_in {
                                Some(tr) => dur(&tr.overlap)?,
                                None => 0,
                            },
                            _ => 0,
                        };
                        pe - overlap
                    }
                };
                check(cs == want, format!("R6 {c}"))?;
                prev_end = Some(at(&format!("{c}.end"))?);
            }
        }
        let Node::Layer(layer) = node else { continue };
        for (m, motion) in &layer.motions {
            let (ms, me) = (
                at(&format!("{id}.{m}.start"))?,
                at(&format!("{id}.{m}.end"))?,
            );
            check(ms >= start && end >= me, format!("R7 {id}.{m}"))?;
            let dur = match doc.tokens.get(&motion.curve) {
                Some(Token::Spring(sp)) => i128::from(sp.duration_ms) * tpm,
                _ => dur(motion.duration.as_ref().ok_or("no duration")?)?,
            };
            check(me - ms == dur, format!("R8 {id}.{m}"))?;
            match motion.role {
                Role::Enter => check(ms == start, format!("R9 {id}.{m}"))?,
                Role::Exit => check(me == end, format!("R9 {id}.{m}"))?,
                Role::Standard => {}
            }
        }
        match layer.primitive.as_str() {
            "text@1" if layer.text_role == TextRole::Read => {
                if let Some(PropValue::Text(text)) = layer.props.get("text") {
                    let ws = if layer.motions.contains_key("enter") {
                        at(&format!("{id}.enter.end"))?
                    } else {
                        start
                    };
                    let we = if layer.motions.contains_key("exit") {
                        at(&format!("{id}.exit.start"))?
                    } else {
                        end
                    };
                    let n = i128::try_from(text.as_str().chars().count()).unwrap();
                    check(we - ws >= 50 * n * tpm, format!("R10 {id}"))?;
                }
            }
            "word_swap@1" => {
                if let (Some(PropValue::Time(every)), Some(PropValue::List(words))) =
                    (layer.props.get("every"), layer.props.get("words"))
                {
                    let every = dur(every)?;
                    let n = i128::try_from(words.len()).unwrap();
                    check(end >= start + n * every, format!("R11 {id} words"))?;
                    if layer.motions.contains_key("swap_out") {
                        check(
                            at(&format!("{id}.swap_out.end"))? == start + every,
                            format!("R11 {id}"),
                        )?;
                    }
                    if layer.motions.contains_key("swap_in") {
                        check(
                            at(&format!("{id}.swap_in.start"))? == start + every,
                            format!("R11 {id}"),
                        )?;
                    }
                }
            }
            _ => {}
        }
        for (k, kf) in &layer.keyframes {
            let at = at(kf.at.anchor.as_str())? + dur(&kf.at.offset)?;
            check((start..=end).contains(&at), format!("keyframe {id}/{k}"))?;
            check(
                sol.keyframe(id.as_str(), k.as_str()) == Some(at),
                format!("keyframe {id}/{k}"),
            )?;
        }
    }
    for (id, c) in &doc.constraints {
        let ok = match c {
            Constraint::Order(o) => at(o.to.as_str())? >= at(o.from.as_str())? + dur(&o.min_gap)?,
            Constraint::Offset(o) => at(o.to.as_str())? == at(o.from.as_str())? + dur(&o.delta)?,
            Constraint::Pin(p) => at(p.anchor.as_str())? == i128::from(p.at_ms) * tpm,
            Constraint::Snap(sn) => {
                let tempo = tempo.ok_or("snap without tempo")?;
                let period = match sn.grid {
                    Grid::Beat => TICKS_PER_BEAT,
                    Grid::Bar => TICKS_PER_BEAT * i128::from(tempo.beats_per_bar),
                };
                let base = i128::from(tempo.origin_ms) * tpm + dur(&sn.shift)?;
                (at(sn.anchor.as_str())? - base).rem_euclid(period) == 0
            }
            // Space is `space`'s.
            Constraint::Align(_) | Constraint::Gap(_) => true,
        };
        check(ok, format!("constraint {id}"))?;
    }
    space(doc, sol)
}

/// The canvas lines of each axis, root first, and their values in 1/20 px of the side.
const AXES: [[&str; 5]; 2] = [
    ["left", "center_x", "right", "safe_left", "safe_right"],
    ["top", "center_y", "bottom", "safe_top", "safe_bottom"],
];

/// Space (`spec/03` §10): an independent least solution per axis by plain Bellman–Ford over
/// the document's own reading, compared value by value with the solver's.
pub(crate) fn space(doc: &Document, sol: &Solution) -> Result<(), String> {
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Err("no film".into());
    };
    let mut expected: BTreeMap<String, i128> = BTreeMap::new();
    for (lines, side) in AXES
        .iter()
        .zip([film.canvas.width_px, film.canvas.height_px])
    {
        let side = i128::from(side) * 20;
        let position = if lines[0] == "left" { "x" } else { "y" };
        let on_axis = |a: &str| {
            a.split_once('.')
                .is_some_and(|(_, n)| n == position || lines.contains(&n))
        };
        let constraints: Vec<(&str, &str, i128, bool)> = doc
            .constraints
            .values()
            .filter_map(|c| match c {
                Constraint::Align(a) => {
                    Some((a.from.as_str(), a.to.as_str(), i128::from(a.delta_px), true))
                }
                Constraint::Gap(g) => {
                    Some((g.from.as_str(), g.to.as_str(), i128::from(g.min_px), false))
                }
                _ => None,
            })
            .filter(|(from, _, _, _)| on_axis(from))
            .collect();
        if constraints.is_empty() {
            continue;
        }
        let root = format!("film.{}", lines[0]);
        let mut edges: Vec<(String, String, i128)> = Vec::new();
        for (line, value) in lines
            .iter()
            .zip([0, side / 2, side, side / 20, side - side / 20])
        {
            edges.push((root.clone(), format!("film.{line}"), value));
            edges.push((format!("film.{line}"), root.clone(), -value));
        }
        let placed: Vec<&str> = constraints.iter().filter(|c| c.3).map(|c| c.1).collect();
        for &(from, to, px, align) in &constraints {
            for anchor in [from, to] {
                let (node, name) = anchor.split_once('.').ok_or("anchor")?;
                if node != "film" && !placed.contains(&anchor) {
                    let Some(Node::Layer(layer)) = doc.nodes.get(node) else {
                        return Err(format!("no layer {node}"));
                    };
                    let Some(PropValue::Px(written)) = layer.props.get(name) else {
                        return Err(format!("no px {anchor}"));
                    };
                    edges.push((root.clone(), anchor.to_owned(), i128::from(*written) * 20));
                }
            }
            edges.push((from.to_owned(), to.to_owned(), px * 20));
            if align {
                edges.push((to.to_owned(), from.to_owned(), -px * 20));
            }
        }
        let mut value: BTreeMap<String, i128> = BTreeMap::from([(root.clone(), 0)]);
        let n = edges.len() + 1;
        for round in 0..=n {
            let mut changed = false;
            for (a, b, w) in &edges {
                if let Some(&va) = value.get(a)
                    && value.get(b).is_none_or(|&vb| va + w > vb)
                {
                    value.insert(b.clone(), va + w);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
            if round == n {
                return Err("the solver solved a positive spatial cycle".into());
            }
        }
        expected.extend(value);
    }
    let actual: BTreeMap<String, i128> = sol
        .space_anchors()
        .map(|(a, v)| (a.to_owned(), v))
        .collect();
    for (a, v) in &actual {
        if !(-65_536 * 20..=65_536 * 20).contains(v) {
            return Err(format!("{a} beyond the spatial range"));
        }
    }
    if expected != actual {
        return Err(format!("space: expected {expected:?}, solved {actual:?}"));
    }
    Ok(())
}

/// A failure is coded; a cycle report is a closed, positive, fewest-edge-first cycle whose
/// remedies point at single-source edges.
pub(crate) fn coded(err: &Unsolvable) -> Result<(), String> {
    let first = err.issues.first().ok_or("no issue")?;
    if first.code == Code::SpaceInfeasible {
        return space_coded(err);
    }
    if err.space_conflict.is_some() {
        return Err("stray spatial report".into());
    }
    let cycle_code = match first.code {
        Code::Infeasible => Some(ConflictCode::Infeasible),
        Code::SnapBlocked => Some(ConflictCode::SnapBlocked),
        _ => None,
    };
    let Some(want) = cycle_code else {
        return if err.conflict.is_none() {
            Ok(())
        } else {
            Err("stray report".into())
        };
    };
    let report = err.conflict.as_ref().ok_or("cycle without a report")?;
    if report.code != want || (report.snap.is_some() != (want == ConflictCode::SnapBlocked)) {
        return Err("report code".into());
    }
    let n = report.cycle.len();
    if n == 0 {
        return Err("empty cycle".into());
    }
    let (mut num, mut den) = (0i128, 1i128);
    for (i, edge) in report.cycle.iter().enumerate() {
        if edge.to != report.cycle[(i + 1) % n].from || edge.sources.is_empty() {
            return Err(format!("edge {i} does not chain"));
        }
        let (a, b) = (i128::from(edge.bound_ms.num), i128::from(edge.bound_ms.den));
        (num, den) = (num * b + a * den, den * b);
    }
    let (en, ed) = (
        i128::from(report.excess_ms.num),
        i128::from(report.excess_ms.den),
    );
    if num * ed != en * den || en <= 0 {
        return Err("excess is not the cycle's weight".into());
    }
    if report
        .cycle
        .iter()
        .any(|edge| edge.from < report.cycle[0].from)
    {
        return Err("the cycle does not start at its smallest anchor".into());
    }
    let mut anchors: Vec<&str> = report.cycle.iter().map(|edge| edge.from.as_str()).collect();
    anchors.sort_unstable();
    anchors.dedup();
    if anchors.len() != n {
        return Err("the cycle is not simple".into());
    }
    for r in &report.remedies {
        let edge = usize::try_from(r.edge)
            .ok()
            .and_then(|i| report.cycle.get(i))
            .ok_or("remedy edge")?;
        if edge.sources != [r.source.clone()] || r.options.is_empty() {
            return Err("remedy on a shared edge".into());
        }
    }
    Ok(())
}

/// A spatial cycle report: closed, positive, from its smallest anchor, simple; remedies on
/// single-source edges.
fn space_coded(err: &Unsolvable) -> Result<(), String> {
    if err.conflict.is_some() {
        return Err("a time report for a spatial conflict".into());
    }
    let report = err
        .space_conflict
        .as_ref()
        .ok_or("cycle without a report")?;
    let n = report.cycle.len();
    if n == 0 {
        return Err("empty cycle".into());
    }
    let (mut num, mut den) = (0i128, 1i128);
    for (i, edge) in report.cycle.iter().enumerate() {
        if edge.to != report.cycle[(i + 1) % n].from || edge.sources.is_empty() {
            return Err(format!("edge {i} does not chain"));
        }
        let (a, b) = (i128::from(edge.bound_px.num), i128::from(edge.bound_px.den));
        (num, den) = (num * b + a * den, den * b);
    }
    let (en, ed) = (
        i128::from(report.excess_px.num),
        i128::from(report.excess_px.den),
    );
    if num * ed != en * den || en <= 0 {
        return Err("excess is not the cycle's weight".into());
    }
    if report
        .cycle
        .iter()
        .any(|edge| edge.from < report.cycle[0].from)
    {
        return Err("the cycle does not start at its smallest anchor".into());
    }
    let mut anchors: Vec<&str> = report.cycle.iter().map(|edge| edge.from.as_str()).collect();
    anchors.sort_unstable();
    anchors.dedup();
    if anchors.len() != n {
        return Err("the cycle is not simple".into());
    }
    for r in &report.remedies {
        let edge = usize::try_from(r.edge)
            .ok()
            .and_then(|i| report.cycle.get(i))
            .ok_or("remedy edge")?;
        if edge.sources != [r.source.clone()] || r.options.is_empty() {
            return Err("remedy on a shared edge".into());
        }
    }
    Ok(())
}
