//! The engine's own evaluation of data primitives (`"behavior": "data"`, ADR 0028 §4).
//!
//! The smallest meanings agreed for the first frame (ADR 0030); A3.3 settles the draft ones:
//! - `solid@1`: the whole canvas in `color`.
//! - `mark@1`: the vector asset `shape` filled with `color`, its larger side `size`, centered
//!   on (`x`, `y`) from the canvas's top-left corner and scaled by `scale`‰.

use atelier_doc::{AssetKind, Document, Fps, Id, Layer, PropValue, Srgb, TokenId};
use atelier_motion::Behavior;
use atelier_solver::Solution;

use crate::{Content, EvalCode, EvalError, Transform, keyframe, motion};

/// One visible layer at `frame`.
pub(crate) fn resolve(
    doc: &Document,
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
        return Err(unsupported(
            "is code-backed; the primitive runtime is a later step",
        ));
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

/// A color token's value.
pub(crate) fn color(doc: &Document, token: &TokenId, path: &str) -> Result<Srgb, EvalError> {
    match doc.tokens.get(token) {
        Some(atelier_doc::Token::Color(c)) => Ok(c.srgb.clone()),
        _ => Err(EvalError::inconsistent(path, "not a color token")),
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "prop values are I-JSON integers, far below 2^53"
)]
fn real(n: i64) -> f64 {
    n as f64
}
