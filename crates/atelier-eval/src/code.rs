//! Code-backed primitives (`"behavior": {"code": …}`, ADR 0029, ADR 0046): the evaluator gives
//! the logic module the layer's parameters (keyframes interpolated), its motions' progress,
//! the frame and the seed; `atelier-code` runs it in the sandbox and applies its channels. A
//! primitive with only a shader module is drawn by it (ADR 0071): the evaluator resolves its
//! parameters, the frame's seed and the time, and the render graph runs the shader.

use std::collections::BTreeMap;

use atelier_code::{LogicInput, Prop, Resolved};
use atelier_doc::{Id, Layer, PropValue, Token};
use atelier_motion::{Contract, Randomness};

use crate::clock::Clock;
use crate::{Content, EvalCode, EvalError, MotionState, ShaderValue, Transform, keyframe, motion};

/// A code-backed layer at the clock's instant. Between frames (ADR 0070) the logic sees the
/// film on the clock's finer grid: its frame, rate and slot frames all scaled alike.
pub(crate) fn resolve(
    cx: &crate::primitive::Cx<'_>,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    contract: &Contract,
) -> Result<crate::Layer, EvalError> {
    let (doc, canvas) = (cx.doc, cx.canvas);
    let at = |anchor: String| {
        clock
            .frame(&anchor)
            .ok_or_else(|| EvalError::inconsistent("", format!("no anchor {anchor}")))
    };
    let mut props = BTreeMap::new();
    for (name, value) in &layer.props {
        let keyed = keyframe::value(doc, clock, id, layer, name.as_str())?
            .or_else(|| crate::primitive::placed(clock, id, name.as_str()));
        props.insert(name.clone(), prop(value, keyed));
    }
    let seed = seed(id, layer, contract)?;
    if let Some((source, entry)) = atelier_code::shader_module(contract).map_err(|e| {
        EvalError::new(
            EvalCode::CodeRejected,
            format!("nodes/{id}/use"),
            format!("{}: {e}", layer.primitive.as_str()),
        )
    })? {
        return shaded(cx, clock, id, layer, contract, (source, entry), seed);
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
        transform: Transform {
            translate,
            scale,
            rotate: 0.0,
        },
        opacity,
        content,
        motions: states,
        blur: 0.0,
        mask: None,
    })
}

/// The layer's seed, if its contract takes one.
fn seed(id: &Id, layer: &Layer, contract: &Contract) -> Result<Option<i64>, EvalError> {
    match &contract.randomness {
        Randomness::None => Ok(None),
        Randomness::Seed(name) => match layer.props.get(name) {
            Some(PropValue::Int(n)) => Ok(Some(*n)),
            _ => Err(EvalError::inconsistent(
                format!("nodes/{id}/props/{name}"),
                "the seed is not an int",
            )),
        },
    }
}

/// A shader-only layer (ADR 0071): its parameters as the shader takes them, the frame's seed,
/// the seconds since its start; its opacity its motions'.
fn shaded(
    cx: &crate::primitive::Cx<'_>,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    contract: &Contract,
    (source, entry): (&str, &str),
    seed: Option<i64>,
) -> Result<crate::Layer, EvalError> {
    let doc = cx.doc;
    let mut values = Vec::new();
    for name in contract.props.keys() {
        let path = format!("nodes/{id}/props/{name}");
        let keyed = keyframe::value(doc, clock, id, layer, name.as_str())?
            .or_else(|| crate::primitive::placed(clock, id, name.as_str()));
        // While a word swap drives this ground (T13), its palette is the word's.
        let linked = cx
            .links
            .palettes
            .get(id)
            .filter(|_| name.as_str() == "palette")
            .map(|t| PropValue::Token(t.clone()));
        let value = match linked.as_ref().or_else(|| layer.props.get(name)) {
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
        if layer.primitive.as_str() == "grain_gradient@2"
            && name.as_str() == "grain"
            && matches!(value, ShaderValue::Number(g) if g > 0.0)
        {
            grain_under_camera(doc, &path)?;
        }
        values.push(value);
    }
    let start = clock
        .frame(&format!("{id}.start"))
        .ok_or_else(|| EvalError::inconsistent("", format!("no anchor {id}.start")))?;
    let fps = clock.fps();
    #[expect(clippy::cast_precision_loss, reason = "frame counts far below 2^53")]
    let seconds = (clock.now() - start) as f64 * fps.den as f64 / fps.num as f64;
    let (motions, opacity) = crate::primitive::faded(doc, clock, id, layer, contract)?;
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
        blur: 0.0,
        mask: None,
    })
}

/// A document value as the logic API carries it; `keyed` is a keyframed length, ratio or
/// angle's value at this frame, or a position's at rest where the spatial solution places it.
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

/// `grain_gradient@1`, superseded by `grain_gradient@2` (ADR 0086): drawn by @2's shader. Its
/// `palette` and `flow` are @2's; its `grain`, ‰ of no unit, is read against @2's range: 1000‰
/// is the top of ADR 0049's source range, 3.8 codes, so @2's `grain` is 3.8 times it. @1 has no
/// seed: its grain is the seed 0's, the same pattern in every @1 layer (ADR 0028's cost). While
/// a word swap drives the ground (`bg_sync`, T13), the palette is the word's.
pub(crate) fn superseded_grain(
    cx: &crate::primitive::Cx<'_>,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
) -> Result<crate::Layer, EvalError> {
    /// ADR 0049: `grain.fine.sigma`'s source range tops out at 3.8 codes, in P6's unit (ADR
    /// 0048: the delivered 8-bit luma code, limited range).
    const GRAIN_TOP_CODES: f64 = 3.8;
    let doc = cx.doc;
    let path = format!("nodes/{id}/use");
    let v2 = atelier_motion::contract("grain_gradient@2")
        .ok_or_else(|| EvalError::inconsistent(&path, "grain_gradient@2 is not published"))?;
    let (source, entry) = atelier_code::shader_module(v2)
        .map_err(|e| EvalError::new(EvalCode::CodeRejected, &path, format!("{e}")))?
        .ok_or_else(|| EvalError::inconsistent(&path, "grain_gradient@2 has no shader"))?;
    let milli = |name: &str| match layer.props.get(name) {
        Some(PropValue::Milli(n)) => Ok(crate::primitive::real(*n) / 1000.0),
        _ => Err(EvalError::inconsistent(
            format!("nodes/{id}/props/{name}"),
            "not a milli value",
        )),
    };
    let palette = match cx.links.palettes.get(id) {
        Some(p) => p,
        None => match layer.props.get("palette") {
            Some(PropValue::Token(t)) => t,
            _ => {
                return Err(EvalError::inconsistent(
                    format!("nodes/{id}/props/palette"),
                    "not a token",
                ));
            }
        },
    };
    let Some(Token::Palette(colors)) = doc.tokens.get(palette) else {
        return Err(EvalError::inconsistent(
            format!("nodes/{id}/props/palette"),
            "not a palette token",
        ));
    };
    if milli("grain")? > 0.0 {
        grain_under_camera(doc, &format!("nodes/{id}/props/grain"))?;
    }
    // @2's parameters in the order of their names: flow, grain, palette, seed.
    let values = vec![
        ShaderValue::Number(milli("flow")?),
        ShaderValue::Number(milli("grain")? * GRAIN_TOP_CODES / luma_per_grain_code()),
        ShaderValue::Palette(colors.srgb.clone()),
        ShaderValue::Number(0.0),
    ];
    let start = clock
        .frame(&format!("{id}.start"))
        .ok_or_else(|| EvalError::inconsistent("", format!("no anchor {id}.start")))?;
    let fps = clock.fps();
    #[expect(clippy::cast_precision_loss, reason = "frame counts far below 2^53")]
    let seconds = (clock.now() - start) as f64 * fps.den as f64 / fps.num as f64;
    Ok(crate::Layer {
        id: id.clone(),
        primitive: layer.primitive.clone(),
        transform: Transform::IDENTITY,
        opacity: 1.0,
        content: Content::Shader {
            program: atelier_code::shader::program(source, entry),
            values,
            seed: atelier_code::shader::frame_seed(0, clock.now()),
            seconds,
        },
        motions: BTreeMap::new(),
        blur: 0.0,
        mask: None,
    })
}

/// `grain_gradient`'s grain under the film's camera (ADR 0096): its module draws one grain a
/// pixel of its own plane (ABI 1's `p`), so a camera that grows the plane grows the grain's
/// cells, and one that shows the plane past its top or left edge collapses them. The film's
/// grain (`film.grain`) is per output pixel; a camera film writes that instead.
fn grain_under_camera(doc: &atelier_doc::Document, path: &str) -> Result<(), EvalError> {
    match crate::primitive::film(doc)?.camera {
        Some(_) => Err(EvalError::new(
            EvalCode::UnsupportedChannel,
            path,
            "a ground's grain is drawn per pixel of its plane, which the film's camera moves; \
             write the film's grain (film.grain) instead",
        )),
        None => Ok(()),
    }
}

/// P6's luma codes (ADR 0048: 8-bit, limited range) per code of `grain_gradient@2`'s `grain`,
/// which is σ on each channel in full-range codes: luma grain plus 0.46 of independent chroma
/// grain (ADR 0071). Rec. 709's luma of that is `√(1 + 0.46² · Σ w²)` codes, scaled by
/// 219/255: 0.9084. A3.2 measured 0.907 on rendered frames.
pub(crate) fn luma_per_grain_code() -> f64 {
    let (r, g, b): (f64, f64, f64) = (0.2126, 0.7152, 0.0722);
    219.0 / 255.0 * (1.0 + 0.46 * 0.46 * (r * r + g * g + b * b)).sqrt()
}
