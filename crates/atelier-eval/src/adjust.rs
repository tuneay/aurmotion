//! Layers that act on the layers painted below them in their parent (ADR 0084, 0086), after
//! every layer has resolved:
//! - `iris@1` (T14): a clip. The layers before it in its parent are drawn as one and masked by a
//!   circle on (`x`, `y`) that closes from the canvas's farthest corner to `end_size` across.
//!   A closed iris stays closed until its parent ends: an exit is not undone.
//! - `focus@1` (T18): a camera push. The same layers scale about its point and the point moves
//!   toward the canvas's center; with `depth`, they blur by the background blur token's σ.
//!   Shader layers stay: a ground is far, a push does not grow it.

use std::ops::Range;

use atelier_doc::{Document, Id, Node, PropValue};

use crate::clock::Clock;
use crate::motion::{self, Timed};
use crate::primitive::{Cx, placed, real};
use crate::{Clip, Content, EvalError, FillRule, Layer, Mask, Paint, Part, Path, Seg};

/// A node's ancestors, nearest first.
fn ancestors<'a>(doc: &'a Document, id: &'a Id) -> impl Iterator<Item = &'a Id> + 'a {
    std::iter::successors(doc.nodes.get(id).and_then(Node::parent), move |p| {
        doc.nodes.get(*p).and_then(Node::parent)
    })
}

/// The layers an adjusting layer acts on: the visible ones before its place in paint order
/// whose ancestry holds its parent. Paint order is depth first, so they are one run.
fn below(doc: &Document, order: &[&Id], visible: &[Layer], by: &Id) -> Option<Range<usize>> {
    let parent = doc.nodes.get(by).and_then(Node::parent)?;
    let place = order.iter().position(|id| *id == by)?;
    let before: Vec<&Id> = order[..place].to_vec();
    let mut run: Option<Range<usize>> = None;
    for (i, layer) in visible.iter().enumerate() {
        let id = &layer.id;
        if !before.contains(&id) || !ancestors(doc, id).any(|a| a == parent) {
            continue;
        }
        run = Some(match run {
            None => i..i + 1,
            Some(r) => r.start..i + 1,
        });
    }
    run
}

/// The clips and camera moves of the instant: clips in the order their runs end, the camera
/// written into the layers it moves.
pub(crate) fn apply(
    cx: &Cx<'_>,
    clock: &Clock<'_>,
    order: &[&Id],
    layers: &mut [Layer],
) -> Result<Vec<Clip>, EvalError> {
    let doc = cx.doc;
    let now = clock.now();
    let mut clips = Vec::new();
    for &id in order {
        let Some(Node::Layer(layer)) = doc.nodes.get(id) else {
            continue;
        };
        match layer.primitive.as_str() {
            "iris@1" => {
                let path = format!("nodes/{id}");
                let parent = doc
                    .nodes
                    .get(id)
                    .and_then(Node::parent)
                    .ok_or_else(|| EvalError::inconsistent(&path, "no parent"))?;
                let (start, end) = (
                    clock.frame(&format!("{id}.start")),
                    clock.frame(&format!("{parent}.end")),
                );
                let (Some(start), Some(end)) = (start, end) else {
                    return Err(EvalError::inconsistent(&path, "no span"));
                };
                if now < start || now >= end {
                    continue;
                }
                let Some(run) = below(doc, order, layers, id) else {
                    continue;
                };
                let contract = atelier_motion::contract("iris@1")
                    .ok_or_else(|| EvalError::inconsistent(&path, "no contract"))?;
                let timed = motion::timed(doc, clock, id, layer, contract)?;
                let p = close(&timed, clock);
                // Before it closes the circle holds the whole canvas: no clip to draw.
                if p == 0.0 {
                    continue;
                }
                let px = |name: &str| match layer.props.get(name) {
                    Some(PropValue::Px(n)) => Ok(placed(clock, id, name).unwrap_or(real(*n))),
                    _ => Err(EvalError::inconsistent(
                        format!("{path}/props/{name}"),
                        "not a px value",
                    )),
                };
                let center = [px("x")?, px("y")?];
                let (w, h) = (real(cx.canvas.width_px), real(cx.canvas.height_px));
                let far = [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]]
                    .iter()
                    .map(|c| {
                        let (dx, dy) = (c[0] - center[0], c[1] - center[1]);
                        (dx * dx + dy * dy).sqrt()
                    })
                    .fold(0.0, f64::max);
                let shut = px("end_size")? / 2.0;
                let radius = (far + (shut - far) * p).max(0.0);
                clips.push(Clip {
                    by: id.clone(),
                    layers: run,
                    mask: Mask::Circle { center, radius },
                });
            }
            "focus@1" => camera(cx, clock, order, layers, id, layer)?,
            _ => {}
        }
    }
    clips.sort_by_key(|c| (c.layers.end, std::cmp::Reverse(c.layers.start)));
    Ok(clips)
}

/// An iris's progress: its `close` motion's, its spring's tail running on past its node's end.
fn close(timed: &[Timed<'_>], clock: &Clock<'_>) -> f64 {
    timed
        .iter()
        .find(|m| m.slot.as_str() == "close")
        .map_or(0.0, |m| m.at(clock, motion::hold(m, timed)))
}

/// The background blur token's σ (ADR 0049, `blur.background`): 4.5–5.3 px at 1080 px tall,
/// the median of the three films' 4.49, 4.7 and 5.35 px, as a share of the canvas's height.
pub(crate) const DEPTH_SIGMA: f64 = 4.7 / 1080.0;

/// A focus's camera (T18): its `push` brings the amount from 0 to 1, its `release` back; the
/// layers below it in its parent scale by `1 + (to_scale − 1)·a` about its point while the point
/// moves `a` of the way to the canvas's center; with `depth` = `blur` they blur by
/// `DEPTH_SIGMA·a`. Shader layers stay.
fn camera(
    cx: &Cx<'_>,
    clock: &Clock<'_>,
    order: &[&Id],
    layers: &mut [Layer],
    id: &Id,
    layer: &atelier_doc::Layer,
) -> Result<(), EvalError> {
    let doc = cx.doc;
    let path = format!("nodes/{id}");
    if !layers.iter().any(|l| &l.id == id) {
        return Ok(());
    }
    let Some(run) = below(doc, order, layers, id) else {
        return Ok(());
    };
    let contract = atelier_motion::contract("focus@1")
        .ok_or_else(|| EvalError::inconsistent(&path, "no contract"))?;
    let timed = motion::timed(doc, clock, id, layer, contract)?;
    // The camera writes into other layers, so not through a `Writer`; its slots must still
    // declare what it moves, on the channels it moves them by (ADR 0084).
    for m in &timed {
        let path = format!("{path}/motions/{}", m.slot);
        let mut scratch = crate::channel::Effects::NONE;
        let w = crate::channel::Writer {
            effects: &mut scratch,
            animates: &m.animates,
            path: &path,
        };
        w.declares("zoom", atelier_motion::Channel::Scale)?;
        w.declares("pan", atelier_motion::Channel::Translate)?;
        w.declares("soft", atelier_motion::Channel::Blur)?;
    }
    let progress = |slot: &str| {
        timed
            .iter()
            .find(|m| m.slot.as_str() == slot)
            .map(|m| m.at(clock, motion::hold(m, &timed)))
    };
    let a = progress("push").unwrap_or(0.0) * (1.0 - progress("release").unwrap_or(0.0));
    if a == 0.0 {
        return Ok(());
    }
    let px = |name: &str| match layer.props.get(name) {
        Some(PropValue::Px(n)) => Ok(placed(clock, id, name).unwrap_or(real(*n))),
        _ => Err(EvalError::inconsistent(
            format!("{path}/props/{name}"),
            "not a px value",
        )),
    };
    let to = match layer
        .motions
        .get("push")
        .and_then(|m| m.props.get("to_scale"))
    {
        Some(PropValue::Milli(n)) => real(*n) / 1000.0,
        _ => return Err(EvalError::inconsistent(&path, "no to_scale")),
    };
    let blur = matches!(layer.props.get("depth"), Some(PropValue::Enum(d)) if d.as_str() == "blur");
    let focus = [px("x")?, px("y")?];
    let center = [
        real(cx.canvas.width_px) / 2.0,
        real(cx.canvas.height_px) / 2.0,
    ];
    let s = 1.0 + (to - 1.0) * a;
    let sigma = DEPTH_SIGMA * real(cx.canvas.height_px) * a;
    // The focus's own handles move with the camera: its drawing is in canvas pixels.
    if let Some(own) = layers.iter_mut().find(|l| &l.id == id)
        && matches!(own.content, Content::Drawing(_))
    {
        own.transform.translate =
            [0, 1].map(|k| focus[k] + (center[k] - focus[k]) * a - s * focus[k]);
        own.transform.scale = s;
    }
    for l in &mut layers[run] {
        if matches!(l.content, Content::Shader { .. }) {
            continue;
        }
        let t = l.transform.translate;
        l.transform.translate =
            [0, 1].map(|k| focus[k] + (center[k] - focus[k]) * a + s * (t[k] - focus[k]));
        l.transform.scale *= s;
        if blur {
            l.blur = (l.blur * l.blur + sigma * sigma).sqrt();
        }
    }
    Ok(())
}

/// T18's handles in 0001 (frames 924–978) at 1080 px tall: 12 px squares on the frame's
/// corners, a 1 px frame, 1 px dashed guides across the whole canvas with a 5.7 px period. As
/// shares of the canvas's height: they scale with the camera.
const HANDLE: f64 = 12.0 / 1080.0;
/// The frame's and the guides' width.
const HAIRLINE: f64 = 1.0 / 1080.0;
/// The guides' dash period; half of it is ink.
const DASH: f64 = 5.7 / 1080.0;

/// A focus's own drawing: nothing, or its handles (`handles` = `frame`) in canvas pixels, the
/// camera's push applied with the layers it moves (`camera`).
pub(crate) fn handles(
    cx: &Cx<'_>,
    clock: &Clock<'_>,
    id: &Id,
    layer: &atelier_doc::Layer,
) -> Result<Content, EvalError> {
    let path = format!("nodes/{id}/props");
    if !matches!(layer.props.get("handles"), Some(PropValue::Enum(h)) if h.as_str() == "frame") {
        return Ok(Content::Nothing);
    }
    let px = |name: &str| match layer.props.get(name) {
        Some(PropValue::Px(n)) => Ok(placed(clock, id, name).unwrap_or(real(*n))),
        _ => Err(EvalError::inconsistent(
            format!("{path}/{name}"),
            "not a px value",
        )),
    };
    let ink = |name: &str| match layer.props.get(name) {
        Some(PropValue::Token(t)) => {
            crate::primitive::color(cx.doc, t, &format!("{path}/{name}")).map(Paint::solid)
        }
        _ => Err(EvalError::inconsistent(
            format!("{path}/{name}"),
            "not a token",
        )),
    };
    let (w, h) = (real(cx.canvas.width_px), real(cx.canvas.height_px));
    let (cx0, cy0) = (px("x")?, px("y")?);
    let (x0, x1) = (cx0 - px("w")? / 2.0, cx0 + px("w")? / 2.0);
    let (y0, y1) = (cy0 - px("h")? / 2.0, cy0 + px("h")? / 2.0);
    let (line, square, dash) = (HAIRLINE * h, HANDLE * h, DASH * h);
    let rect = |a: [f64; 2], b: [f64; 2]| Path {
        segs: vec![
            Seg::Move(a),
            Seg::Line([b[0], a[1]]),
            Seg::Line(b),
            Seg::Line([a[0], b[1]]),
            Seg::Close,
        ],
        rule: FillRule::NonZero,
    };
    let mut guides = Vec::new();
    for y in [y0, y1] {
        let mut x = 0.0;
        while x < w {
            guides.push(rect(
                [x, y - line / 2.0],
                [(x + dash / 2.0).min(w), y + line / 2.0],
            ));
            x += dash;
        }
    }
    for x in [x0, x1] {
        let mut y = 0.0;
        while y < h {
            guides.push(rect(
                [x - line / 2.0, y],
                [x + line / 2.0, (y + dash / 2.0).min(h)],
            ));
            y += dash;
        }
    }
    let half = line / 2.0;
    let frame = vec![
        rect([x0 - half, y0 - half], [x1 + half, y0 + half]),
        rect([x0 - half, y1 - half], [x1 + half, y1 + half]),
        rect([x0 - half, y0 - half], [x0 + half, y1 + half]),
        rect([x1 - half, y0 - half], [x1 + half, y1 + half]),
    ];
    let s = square / 2.0;
    let corners = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]]
        .iter()
        .map(|c| rect([c[0] - s, c[1] - s], [c[0] + s, c[1] + s]))
        .collect();
    Ok(Content::Drawing(vec![
        Part::Paths {
            paths: guides,
            paint: ink("guide")?,
        },
        Part::Paths {
            paths: frame,
            paint: ink("ink")?,
        },
        Part::Paths {
            paths: corners,
            paint: ink("ink")?,
        },
    ]))
}
