//! The engine's own evaluation of data primitives (`"behavior": "data"`, ADR 0028 §4).
//!
//! The smallest meanings agreed for the first frame (ADR 0030); A3.3 settles the draft ones:
//! - `solid@1`: the whole canvas in `color`.
//! - `mark@1`: the vector asset `shape` filled with `color`, its larger side `size`, centered
//!   on (`x`, `y`) from the canvas's top-left corner and scaled by `scale`‰.
//! - `text@1` (ADR 0036): `text` set in the `style` token's font and values and in the film's
//!   language, ink `color`, anchored at (`x`, `y`); `align` places each line on x. Its slots
//!   animate channels that come in A3.3 (blur, translate, scale, mask): a motion on it is
//!   `unsupported_channel`.

use atelier_doc::{
    AssetKind, Canvas, Document, Fps, Id, Language, Layer, PropValue, Srgb, Token, TokenId,
};
use atelier_motion::Behavior;
use atelier_solver::Solution;

use crate::{Align, Content, EvalCode, EvalError, Transform, TypeSpec, keyframe, motion};

/// One visible layer at `frame`.
#[expect(
    clippy::too_many_arguments,
    reason = "the evaluator's state; a struct would only rename it"
)]
pub(crate) fn resolve(
    doc: &Document,
    language: &Language,
    canvas: Canvas,
    solution: &Solution,
    fps: Fps,
    frame: i64,
    id: &Id,
    layer: &Layer,
) -> Result<crate::Layer, EvalError> {
    let use_path = format!("nodes/{id}/use");
    let contract = atelier_motion::contract(layer.primitive.as_str())
        .ok_or_else(|| EvalError::inconsistent(&use_path, "the primitive has no contract"))?;
    let unsupported = |why: &str| {
        EvalError::new(
            EvalCode::UnsupportedPrimitive,
            &use_path,
            format!("{} {why}", layer.primitive.as_str()),
        )
    };
    if !matches!(contract.behavior, Behavior::Data) {
        return crate::code::resolve(doc, canvas, solution, fps, frame, id, layer, contract);
    }
    let prop = |name: &str| {
        layer.props.get(name).ok_or_else(|| {
            EvalError::inconsistent(format!("nodes/{id}/props/{name}"), "the prop is missing")
        })
    };
    let px = |name: &str| match prop(name)? {
        PropValue::Px(n) => Ok(*n),
        _ => Err(EvalError::inconsistent(
            format!("nodes/{id}/props/{name}"),
            "not a px value",
        )),
    };
    let milli = |name: &str| match prop(name)? {
        PropValue::Milli(n) => Ok(*n),
        _ => Err(EvalError::inconsistent(
            format!("nodes/{id}/props/{name}"),
            "not a milli value",
        )),
    };
    let color_prop = |name: &str| match prop(name)? {
        PropValue::Token(t) => color(doc, t, &format!("nodes/{id}/props/{name}")),
        _ => Err(EvalError::inconsistent(
            format!("nodes/{id}/props/{name}"),
            "not a token",
        )),
    };
    // A keyframed property is the keyframes'; otherwise the static prop.
    let animated = |name: &str, fixed: i64| -> Result<f64, EvalError> {
        Ok(keyframe::value(doc, solution, fps, frame, id, layer, name)?.unwrap_or(real(fixed)))
    };

    let (content, transform) = match layer.primitive.as_str() {
        "solid@1" => (
            Content::Fill {
                color: color_prop("color")?,
            },
            Transform::IDENTITY,
        ),
        "mark@1" => {
            let shape_path = format!("nodes/{id}/props/shape");
            let PropValue::Asset(asset) = prop("shape")? else {
                return Err(EvalError::inconsistent(&shape_path, "not an asset"));
            };
            let slot = doc
                .assets
                .get(asset)
                .ok_or_else(|| EvalError::inconsistent(&shape_path, "no such asset"))?;
            if slot.kind != AssetKind::Vector {
                return Err(unsupported("with an image shape needs the image node"));
            }
            let hash = slot.hash.clone().ok_or_else(|| {
                EvalError::new(
                    EvalCode::AssetNotProvided,
                    format!("assets/{asset}"),
                    "the mark's shape is asked for but not provided",
                )
            })?;
            (
                Content::Shape {
                    asset: hash,
                    extent_px: px("size")?,
                    color: color_prop("color")?,
                },
                Transform {
                    translate: [animated("x", px("x")?)?, animated("y", px("y")?)?],
                    scale: animated("scale", milli("scale")?)? / 1000.0,
                },
            )
        }
        "text@1" => (
            text(doc, language, id, layer, color_prop("color")?)?,
            Transform {
                translate: [animated("x", px("x")?)?, animated("y", px("y")?)?],
                scale: 1.0,
            },
        ),
        _ => return Err(unsupported("has no evaluation meaning in the engine yet")),
    };
    let (motions, opacity) = motion::evaluate(doc, solution, fps, frame, id, layer, contract)?;
    Ok(crate::Layer {
        id: id.clone(),
        primitive: layer.primitive.clone(),
        transform,
        opacity,
        content,
        motions,
    })
}

/// `text@1`'s content: its words in the film's language, its style and alignment, its ink.
fn text(
    doc: &Document,
    language: &Language,
    id: &Id,
    layer: &Layer,
    color: Srgb,
) -> Result<Content, EvalError> {
    let prop = |name: &str| {
        layer.props.get(name).ok_or_else(|| {
            EvalError::inconsistent(format!("nodes/{id}/props/{name}"), "the prop is missing")
        })
    };
    let PropValue::Text(words) = prop("text")? else {
        return Err(EvalError::inconsistent(
            format!("nodes/{id}/props/text"),
            "not a text value",
        ));
    };
    let style_path = format!("nodes/{id}/props/style");
    let PropValue::Token(token) = prop("style")? else {
        return Err(EvalError::inconsistent(&style_path, "not a token"));
    };
    let align = match prop("align")? {
        PropValue::Enum(a) if a.as_str() == "start" => Align::Start,
        PropValue::Enum(a) if a.as_str() == "center" => Align::Center,
        PropValue::Enum(a) if a.as_str() == "end" => Align::End,
        _ => {
            return Err(EvalError::inconsistent(
                format!("nodes/{id}/props/align"),
                "not start, center or end",
            ));
        }
    };
    Ok(Content::Text {
        text: words.as_str().to_owned(),
        language: language.clone(),
        style: type_spec(doc, token, &style_path)?,
        align,
        color,
    })
}

/// A `type` token with its font asset's hash.
fn type_spec(doc: &Document, token: &TokenId, path: &str) -> Result<TypeSpec, EvalError> {
    let Some(Token::Type(t)) = doc.tokens.get(token) else {
        return Err(EvalError::inconsistent(path, "not a type token"));
    };
    let font_path = format!("tokens/{}/font", token.as_str());
    let slot = doc
        .assets
        .get(&t.font)
        .filter(|a| a.kind == AssetKind::Font)
        .ok_or_else(|| EvalError::inconsistent(&font_path, "not a font asset"))?;
    let font = slot.hash.clone().ok_or_else(|| {
        EvalError::new(
            EvalCode::AssetNotProvided,
            format!("assets/{}", t.font.as_str()),
            "the font is asked for but not provided",
        )
    })?;
    Ok(TypeSpec {
        font,
        size_px: t.size_px,
        weight: t.weight,
        tracking_milli_em: t.tracking_milli_em,
        line_height_milli: t.line_height_milli,
    })
}

/// A color token's value.
pub(crate) fn color(doc: &Document, token: &TokenId, path: &str) -> Result<Srgb, EvalError> {
    match doc.tokens.get(token) {
        Some(Token::Color(c)) => Ok(c.srgb.clone()),
        _ => Err(EvalError::inconsistent(path, "not a color token")),
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "prop values are I-JSON integers, far below 2^53"
)]
pub(crate) fn real(n: i64) -> f64 {
    n as f64
}
