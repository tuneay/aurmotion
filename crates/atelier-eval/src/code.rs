//! Code-backed primitives (`"behavior": {"code": …}`, ADR 0029, ADR 0046): the evaluator gives
//! the logic module the layer's parameters (keyframes interpolated), its motions' progress,
//! the frame and the seed; `atelier-code` runs it in the sandbox and applies its channels. A
//! primitive with only a shader module is drawn by it (ADR 0071): the evaluator resolves its
//! parameters, the frame's seed and the time, and the render graph runs the shader.

use std::collections::BTreeMap;

use atelier_code::{LogicInput, Prop, Resolved};
use atelier_doc::{Canvas, Document, Id, Layer, PropValue, Token};
use atelier_motion::{Contract, Randomness};

use crate::clock::Clock;
use crate::{Content, EvalCode, EvalError, MotionState, ShaderValue, Transform, keyframe, motion};

/// A code-backed layer at the clock's instant. Between frames (ADR 0070) the logic sees the
/// film on the clock's finer grid: its frame, rate and slot frames all scaled alike.
pub(crate) fn resolve(
    doc: &Document,
    canvas: Canvas,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    contract: &Contract,
) -> Result<crate::Layer, EvalError> {
    let at = |anchor: String| {
        clock
            .frame(&anchor)
            .ok_or_else(|| EvalError::inconsistent("", format!("no anchor {anchor}")))
    };
    let mut props = BTreeMap::new();
    for (name, value) in &layer.props {
        let keyed = keyframe::value(doc, clock, id, layer, name.as_str())?;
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
    if let Some((source, entry)) = atelier_code::shader_module(contract).map_err(|e| {
        EvalError::new(
            EvalCode::CodeRejected,
            format!("nodes/{id}/use"),
            format!("{}: {e}", layer.primitive.as_str()),
        )
    })? {
        return shaded(doc, clock, id, layer, contract, (source, entry), seed);
    }
    let motions = motion::progress(doc, clock, id, layer, contract)?;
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
        frame: clock.now(),
        fps: clock.fps(),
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

/// A shader-only layer (ADR 0071): its parameters as the shader takes them, the frame's seed,
/// the seconds since its start; its opacity its motions'.
fn shaded(
    doc: &Document,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    contract: &Contract,
    (source, entry): (&str, &str),
    seed: Option<i64>,
) -> Result<crate::Layer, EvalError> {
    let mut values = Vec::new();
    for name in contract.props.keys() {
        let path = format!("nodes/{id}/props/{name}");
        let keyed = keyframe::value(doc, clock, id, layer, name.as_str())?;
        let value = match layer.props.get(name) {
            Some(PropValue::Px(n) | PropValue::Milli(n) | PropValue::Mdeg(n)) => {
                let raw = keyed.unwrap_or(crate::primitive::real(*n));
                ShaderValue::Number(match layer.props.get(name) {
                    Some(PropValue::Milli(_)) => raw / 1000.0,
                    _ => raw,
                })
            }
            Some(PropValue::Int(n)) => ShaderValue::Number(crate::primitive::real(*n)),
            Some(PropValue::Bool(b)) => ShaderValue::Number(if *b { 1.0 } else { 0.0 }),
            Some(PropValue::Token(t)) => match doc.tokens.get(t) {
                Some(Token::Color(c)) => ShaderValue::Color(c.srgb.clone()),
                Some(Token::Palette(p)) => ShaderValue::Palette(p.srgb.clone()),
                _ => {
                    return Err(EvalError::inconsistent(
                        &path,
                        "not a color or palette token",
                    ));
                }
            },
            _ => {
                return Err(EvalError::new(
                    EvalCode::CodeRejected,
                    path,
                    "a shader takes numbers, colors and palettes (ADR 0071)",
                ));
            }
        };
        values.push(value);
    }
    let start = clock
        .frame(&format!("{id}.start"))
        .ok_or_else(|| EvalError::inconsistent("", format!("no anchor {id}.start")))?;
    let fps = clock.fps();
    #[expect(clippy::cast_precision_loss, reason = "frame counts far below 2^53")]
    let seconds = (clock.now() - start) as f64 * fps.den as f64 / fps.num as f64;
    let (motions, opacity) = motion::evaluate(doc, clock, id, layer, contract)?;
    Ok(crate::Layer {
        id: id.clone(),
        primitive: layer.primitive.clone(),
        transform: Transform::IDENTITY,
        opacity,
        content: Content::Shader {
            program: atelier_code::shader::program(source, entry),
            values,
            seed: atelier_code::shader::frame_seed(seed.unwrap_or(0), clock.now()),
            seconds,
        },
        motions,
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
