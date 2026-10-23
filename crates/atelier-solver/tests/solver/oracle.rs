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
        };
        check(ok, format!("constraint {id}"))?;
    }
    Ok(())
}

/// A failure is coded; a cycle report is a closed, positive, fewest-edge-first cycle whose
/// remedies point at single-source edges.
pub(crate) fn coded(err: &Unsolvable) -> Result<(), String> {
    let first = err.issues.first().ok_or("no issue")?;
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
