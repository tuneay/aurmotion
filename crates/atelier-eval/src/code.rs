//! Code-backed primitives (`"behavior": {"code": …}`, ADR 0029, ADR 0046): the evaluator gives
//! the logic module the layer's parameters (keyframes interpolated), its motions' progress,
//! the frame and the seed; `atelier-code` runs it in the sandbox and applies its channels.

use std::collections::BTreeMap;

use atelier_code::{LogicInput, Prop, Resolved};
use atelier_doc::{Canvas, Document, Fps, Id, Layer, PropValue};
use atelier_motion::{Contract, Randomness};
use atelier_solver::Solution;

use crate::{Content, EvalCode, EvalError, MotionState, Transform, keyframe, motion};

/// A code-backed layer at `frame`.
#[expect(
    clippy::too_many_arguments,
    reason = "the evaluator's state, as `primitive::resolve` takes it"
)]
pub(crate) fn resolve(
    doc: &Document,
    canvas: Canvas,
    solution: &Solution,
    fps: Fps,
    frame: i64,
    id: &Id,
    layer: &Layer,
    contract: &Contract,
) -> Result<crate::Layer, EvalError> {
    let at = |anchor: String| {
        solution
            .frame(&anchor, fps)
            .ok_or_else(|| EvalError::inconsistent("", format!("no anchor {anchor}")))
    };
    let mut props = BTreeMap::new();
    for (name, value) in &layer.props {
        let keyed = keyframe::value(doc, solution, fps, frame, id, layer, name.as_str())?;
        props.insert(name.clone(), prop(value, keyed));
    }
    let seed = match &contract.randomness {
        Randomness::None => None,
        Randomness::Seed(name) => match layer.props.get(name) {
            Some(PropValue::Int(n)) => Some(*n),
            _ => {
                return Err(EvalError::inconsistent(
                    format!("nodes/{id}/props/{name}"),
                    "the seed is not an int",
                ));
            }
        },
    };
    let motions = motion::progress(doc, solution, fps, frame, id, layer, contract)?;
    let slots = motions
        .iter()
        .map(|m| {
            let own = layer.motions[m.slot]
                .props
                .iter()
                .map(|(n, v)| (n.clone(), prop(v, None)))
                .collect();
            let state = atelier_code::SlotState {
                role: m.state.role,
                progress: m.state.progress,
                start: m.start,
                end: m.end,
                props: own,
            };
            (m.slot.clone(), state)
        })
        .collect();
    let input = LogicInput {
        frame,
        fps,
        start: at(format!("{id}.start"))?,
        end: at(format!("{id}.end"))?,
        canvas,
        seed,
        props,
        slots,
    };
    let Resolved {
        opacity,
        translate,
        scale,
        drawing,
    } = atelier_code::evaluate(contract, &input).map_err(|e| {
        EvalError::new(
            EvalCode::CodeRejected,
            format!("nodes/{id}/use"),
            format!("{}: {e}", layer.primitive.as_str()),
        )
    })?;
    let content = match drawing {
        None => Content::Nothing,
        Some(d) => {
            let path = format!("nodes/{id}/props/{}", d.ink);
            let color = match layer.props.get(&d.ink) {
                Some(PropValue::Token(t)) => crate::primitive::color(doc, t, &path)?,
                _ => return Err(EvalError::inconsistent(&path, "the ink is not a token")),
            };
            Content::Vector {
                paths: d.paths,
                color,
            }
        }
    };
    let states: BTreeMap<Id, MotionState> = motions
        .into_iter()
        .map(|m| (m.slot.clone(), m.state))
        .collect();
    Ok(crate::Layer {
        id: id.clone(),
        primitive: layer.primitive.clone(),
        transform: Transform { translate, scale },
        opacity,
        content,
        motions: states,
    })
}

/// A document value as the logic API carries it; `keyed` is a keyframed length, ratio or
/// angle's value at this frame.
fn prop(value: &PropValue, keyed: Option<f64>) -> Prop {
    match value {
        PropValue::Text(t) => Prop::Text(t.as_str().to_owned()),
        PropValue::Int(n) => Prop::Int(*n),
        PropValue::Bool(b) => Prop::Bool(*b),
        PropValue::Enum(s) => Prop::Enum(s.clone()),
        PropValue::Px(n) => Prop::Px(keyed.unwrap_or(crate::primitive::real(*n))),
        PropValue::Milli(n) => Prop::Milli(keyed.unwrap_or(crate::primitive::real(*n))),
        PropValue::Mdeg(n) => Prop::Mdeg(keyed.unwrap_or(crate::primitive::real(*n))),
        PropValue::Time(t) => Prop::Time(*t),
        PropValue::Token(t) => Prop::Token(t.clone()),
        PropValue::Asset(a) => Prop::Asset(a.clone()),
        PropValue::Node(n) => Prop::Node(n.clone()),
        PropValue::List(items) => Prop::List(items.iter().map(|v| prop(v, None)).collect()),
    }
}
