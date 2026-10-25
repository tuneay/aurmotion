//! The engine's own evaluation of data primitives (`"behavior": "data"`, ADR 0028 §4), their
//! meanings settled in ADR 0030, 0036, 0084–0086:
//! - `solid@1`: the whole canvas in `color`; `enter` and `exit` fade it.
//! - `mark@1`: the vector asset `shape` filled with `color`, its larger side `size`, centered
//!   on (`x`, `y`) from the canvas's top-left corner and scaled by `scale`‰; `cover` grows it to
//!   `to_size`, `push` does too and parts the `target` sentence's words around it (T15).
//! - `text@1`, `text@2` (ADR 0036, 0085): `text` set in the `style` token's font and values and
//!   in the film's language, ink `color`, anchored at (`x`, `y`); `align` places each line on x.
//!   `reveal` types it (T70, T09; `text@2` with an accent that settles, T05), `bridge_from`
//!   opens it from another layer (T01's mask), `accelerate_out` is T69's exit, `collapse_edges`
//!   masks it shut from its edges (T17).
//! - `word_swap@1` (T13, T69, T71): one slot of a sentence whose word changes every `every`,
//!   its `bg_sync` ground taking the word's palette on the same frame (`links`).
//! - `iris@1` (T14) and `focus@1` (T18): they act on the layers below them (`adjust`).
//! - `grain_gradient@1`: drawn by `grain_gradient@2`'s shader, which superseded it (ADR 0086).
//! - `cursor@1` (T06): `cursor`.

use atelier_doc::{
    AssetKind, Canvas, Document, Id, Language, Layer, PropValue, Role, Srgb, Token, TokenId,
};
use atelier_motion::{Behavior, Channel};

use crate::channel::{Effects, Writer};
use crate::clock::Clock;
use crate::links::Links;
use crate::motion::{self, Timed};
use crate::{Align, Content, EvalCode, EvalError, Paint, Run, Transform, TypeSpec, keyframe, text};

/// What resolving a layer needs beyond the layer.
pub(crate) struct Cx<'a> {
    pub(crate) doc: &'a Document,
    pub(crate) language: &'a Language,
    pub(crate) canvas: Canvas,
    pub(crate) links: &'a Links,
}

/// One visible layer at the clock's instant: its content and placement at rest, then each of
/// its motions written through the channels its slot declares.
#[expect(
    clippy::too_many_lines,
    reason = "one arm per data primitive; splitting them would scatter the table above"
)]
pub(crate) fn resolve(
    cx: &Cx<'_>,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
) -> Result<crate::Layer, EvalError> {
    let doc = cx.doc;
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
    let primitive = layer.primitive.as_str();
    if !matches!(contract.behavior, Behavior::Data) {
        return crate::code::resolve(cx, clock, id, layer, contract);
    }
    if primitive == "grain_gradient@1" {
        return crate::code::superseded_grain(cx, clock, id, layer);
    }
    let props = Props { doc, id, layer };
    // A keyframed property is the keyframes'; otherwise its value at rest.
    let animated = |name: &str, fixed: i64| -> Result<f64, EvalError> {
        Ok(keyframe::value(doc, clock, id, layer, name)?
            .or_else(|| placed(clock, id, name))
            .unwrap_or(real(fixed)))
    };
    let anchored = || -> Result<Transform, EvalError> {
        Ok(Transform {
            translate: [
                animated("x", props.px("x")?)?,
                animated("y", props.px("y")?)?,
            ],
            scale: 1.0,
            rotate: 0.0,
        })
    };
    let height = real(cx.canvas.height_px);
    let timed = motion::timed(doc, clock, id, layer, contract)?;
    let mut fx = Effects::NONE;
    // The content at rest and the layer's own placement before its motions.
    let (mut content, mut place) = match primitive {
        "solid@1" => (
            Content::Fill {
                color: props.color("color")?,
            },
            Transform::IDENTITY,
        ),
        "mark@1" => {
            let shape_path = format!("nodes/{id}/props/shape");
            let PropValue::Asset(asset) = props.get("shape")? else {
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
            let mut place = anchored()?;
            place.scale = animated("scale", props.milli("scale")?)? / 1000.0;
            (
                Content::Shape {
                    asset: hash,
                    extent_px: props.px("size")?,
                    color: props.color("color")?,
                },
                place,
            )
        }
        "text@1" | "text@2" => (
            text_content(doc, cx.language, id, layer, props.color("color")?)?,
            anchored()?,
        ),
        "word_swap@1" => {
            let tempo = film(doc)?.tempo.as_ref();
            let swap = text::swap(id, layer, &timed, clock, tempo, height, &mut fx)?;
            let PropValue::List(words) = props.get("words")? else {
                return Err(EvalError::inconsistent(
                    format!("nodes/{id}/props/words"),
                    "not a list",
                ));
            };
            let Some(PropValue::Text(word)) = words.get(swap.word) else {
                return Err(EvalError::inconsistent(
                    format!("nodes/{id}/props/words"),
                    "not a word",
                ));
            };
            let style_path = format!("nodes/{id}/props/style");
            let PropValue::Token(style) = props.get("style")? else {
                return Err(EvalError::inconsistent(&style_path, "not a token"));
            };
            let ink = props.color("color")?;
            (
                Content::Text {
                    runs: vec![Run {
                        bytes: 0..word.as_str().len(),
                        paint: Paint::solid(ink.clone()),
                        opacity: 1.0,
                        offset: [0.0, 0.0],
                    }],
                    glide: None,
                    parting: None,
                    text: word.as_str().to_owned(),
                    language: cx.language.clone(),
                    style: type_spec(doc, style, &style_path)?,
                    align: props.align()?,
                    color: ink,
                },
                anchored()?,
            )
        }
        "iris@1" => (Content::Nothing, Transform::IDENTITY),
        "focus@1" => (
            crate::adjust::handles(cx, clock, id, layer)?,
            Transform::IDENTITY,
        ),
        "cursor@1" => crate::cursor::rest(cx, clock, id, layer)?,
        _ => return Err(unsupported("has no evaluation meaning in the engine yet")),
    };
    for m in &timed {
        let p = m.at(clock, motion::hold(m, &timed));
        let path = format!("nodes/{id}/motions/{}", m.slot);
        let motion = &layer.motions[m.slot];
        let mut w = Writer {
            effects: &mut fx,
            animates: &m.animates,
            path: &path,
        };
        match primitive {
            "solid@1" => fade(m, p, &mut w)?,
            // `push` and `cover` grow the mark to `to_size`; a push's parting of words is the
            // target text's (`links`).
            "mark@1" => {
                let to = match motion.props.get("to_size") {
                    Some(PropValue::Px(n)) => real(*n),
                    _ => return Err(EvalError::inconsistent(&path, "no to_size")),
                };
                let size = real(props.px("size")?);
                w.scale("size", 1.0 + (to / size - 1.0) * p)?;
            }
            "text@1" | "text@2" => {
                let symbol = m.symbols.values().next().map(|s| s.as_str());
                let Content::Text {
                    text: words,
                    color: ink,
                    runs,
                    glide,
                    ..
                } = &mut content
                else {
                    return Err(EvalError::inconsistent(
                        &use_path,
                        "a text resolves to text",
                    ));
                };
                match (m.role, symbol) {
                    (Role::Enter, Some("reveal")) => {
                        let accent = match motion.props.get("accent") {
                            Some(PropValue::Token(t)) => Some(color(doc, t, &path)?),
                            _ => None,
                        };
                        let (r, g) = text::reveal(words, ink, m, clock, accent.as_ref(), &w)?;
                        *runs = r;
                        *glide = g;
                    }
                    (Role::Enter, Some("bridge_from")) => {
                        let at = text::anchor(doc, clock, node_prop(motion, "source", &path)?)?;
                        text::bridge(p, at[0], place.translate[0], &mut w)?;
                    }
                    (Role::Exit, Some("accelerate_out")) => {
                        text::momentum_out(p, height, &mut w)?;
                    }
                    (Role::Exit, Some("collapse_edges")) => {
                        let at = text::anchor(doc, clock, node_prop(motion, "into", &path)?)?;
                        text::collapse(p, at[0], &mut w)?;
                    }
                    _ => {
                        return Err(EvalError::inconsistent(
                            &path,
                            "a text motion is reveal, bridge_from, accelerate_out or collapse_edges",
                        ));
                    }
                }
            }
            "cursor@1" => {
                let rest = [
                    animated("x", props.px("x")?)?,
                    animated("y", props.px("y")?)?,
                ];
                let size = real(props.px("size")?);
                crate::cursor::motion(m, p, motion, (rest, size), &mut w)?;
            }
            // `word_swap@1`'s motions recur and were read with its words; `iris@1`'s and
            // `focus@1`'s act on other layers (`adjust`).
            _ => {}
        }
    }
    // A mark pushing this sentence apart (T15) parts its words around it.
    if let (
        Some(push),
        Content::Text {
            text: words,
            parting,
            ..
        },
    ) = (cx.links.pushes.get(id), &mut content)
    {
        *parting = Some(push.parting(words));
    }
    place.translate[0] += fx.translate[0];
    place.translate[1] += fx.translate[1];
    place.scale *= fx.scale;
    place.rotate += fx.rotate;
    Ok(crate::Layer {
        id: id.clone(),
        primitive: layer.primitive.clone(),
        transform: place,
        opacity: fx.opacity.clamp(0.0, 1.0),
        content,
        motions: motion::states(&timed, clock),
        blur: fx.blur(),
        mask: fx.mask,
    })
}

/// The opacity channel of an `enter` or `exit` (ADR 0030): multiplied by the progress, or by
/// one minus it; a spring's overshoot is clamped with the product.
pub(crate) fn fade(m: &Timed<'_>, p: f64, w: &mut Writer<'_>) -> Result<(), EvalError> {
    for (property, channel) in &m.animates {
        if *channel != Channel::Opacity {
            continue;
        }
        match m.role {
            Role::Enter => w.opacity(property.as_str(), p)?,
            Role::Exit => w.opacity(property.as_str(), 1.0 - p)?,
            Role::Standard => {}
        }
    }
    Ok(())
}

/// A layer's motions at the instant and the opacity their `enter` and `exit` give it: what a
/// shader layer's motions do (ADR 0071).
pub(crate) fn faded(
    doc: &Document,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    contract: &atelier_motion::Contract,
) -> Result<(std::collections::BTreeMap<Id, crate::MotionState>, f64), EvalError> {
    let timed = motion::timed(doc, clock, id, layer, contract)?;
    let mut fx = Effects::NONE;
    for m in &timed {
        let p = m.at(clock, motion::hold(m, &timed));
        let path = format!("nodes/{id}/motions/{}", m.slot);
        // A shader draws the light; only its opacity is the engine's to move (ADR 0071).
        if let Some((property, channel)) = m.animates.iter().find(|(_, c)| **c != Channel::Opacity)
        {
            return Err(EvalError::new(
                EvalCode::UnsupportedChannel,
                path,
                format!("{property} ({channel:?}) does not move a shader layer"),
            ));
        }
        fade(
            m,
            p,
            &mut Writer {
                effects: &mut fx,
                animates: &m.animates,
                path: &path,
            },
        )?;
    }
    Ok((motion::states(&timed, clock), fx.opacity.clamp(0.0, 1.0)))
}

/// A layer's props, read by name.
pub(crate) struct Props<'a> {
    pub(crate) doc: &'a Document,
    pub(crate) id: &'a Id,
    pub(crate) layer: &'a Layer,
}

impl Props<'_> {
    pub(crate) fn get(&self, name: &str) -> Result<&PropValue, EvalError> {
        self.layer.props.get(name).ok_or_else(|| {
            EvalError::inconsistent(
                format!("nodes/{}/props/{name}", self.id),
                "the prop is missing",
            )
        })
    }

    fn bad(&self, name: &str, what: &str) -> EvalError {
        EvalError::inconsistent(format!("nodes/{}/props/{name}", self.id), what)
    }

    pub(crate) fn px(&self, name: &str) -> Result<i64, EvalError> {
        match self.get(name)? {
            PropValue::Px(n) => Ok(*n),
            _ => Err(self.bad(name, "not a px value")),
        }
    }

    pub(crate) fn milli(&self, name: &str) -> Result<i64, EvalError> {
        match self.get(name)? {
            PropValue::Milli(n) => Ok(*n),
            _ => Err(self.bad(name, "not a milli value")),
        }
    }

    pub(crate) fn color(&self, name: &str) -> Result<Srgb, EvalError> {
        match self.get(name)? {
            PropValue::Token(t) => color(self.doc, t, &format!("nodes/{}/props/{name}", self.id)),
            _ => Err(self.bad(name, "not a token")),
        }
    }

    pub(crate) fn align(&self) -> Result<Align, EvalError> {
        match self.get("align")? {
            PropValue::Enum(a) if a.as_str() == "start" => Ok(Align::Start),
            PropValue::Enum(a) if a.as_str() == "center" => Ok(Align::Center),
            PropValue::Enum(a) if a.as_str() == "end" => Ok(Align::End),
            _ => Err(self.bad("align", "not start, center or end")),
        }
    }
}

/// A motion's node parameter.
fn node_prop<'a>(
    motion: &'a atelier_doc::Motion,
    name: &str,
    path: &str,
) -> Result<&'a Id, EvalError> {
    match motion.props.get(name) {
        Some(PropValue::Node(n)) => Ok(n),
        _ => Err(EvalError::inconsistent(
            format!("{path}/props/{name}"),
            "not a node",
        )),
    }
}

/// The document's film.
pub(crate) fn film(doc: &Document) -> Result<&atelier_doc::Film, EvalError> {
    match doc.nodes.get("film") {
        Some(atelier_doc::Node::Film(f)) => Ok(f),
        _ => Err(EvalError::inconsistent(
            "nodes/film",
            "the document has no film",
        )),
    }
}

/// `text@1`'s content at rest: its words in the film's language, its style and alignment, its
/// ink, every character drawing.
fn text_content(
    doc: &Document,
    language: &Language,
    id: &Id,
    layer: &Layer,
    color: Srgb,
) -> Result<Content, EvalError> {
    let props = Props { doc, id, layer };
    let PropValue::Text(words) = props.get("text")? else {
        return Err(EvalError::inconsistent(
            format!("nodes/{id}/props/text"),
            "not a text value",
        ));
    };
    let style_path = format!("nodes/{id}/props/style");
    let PropValue::Token(token) = props.get("style")? else {
        return Err(EvalError::inconsistent(&style_path, "not a token"));
    };
    Ok(Content::Text {
        runs: vec![Run {
            bytes: 0..words.as_str().len(),
            paint: Paint::solid(color.clone()),
            opacity: 1.0,
            offset: [0.0, 0.0],
        }],
        glide: None,
        parting: None,
        text: words.as_str().to_owned(),
        language: language.clone(),
        style: type_spec(doc, token, &style_path)?,
        align: props.align()?,
        color,
    })
}

/// A `type` token with its font asset's hash.
pub(crate) fn type_spec(
    doc: &Document,
    token: &TokenId,
    path: &str,
) -> Result<TypeSpec, EvalError> {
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

/// A layer's position at rest where the spatial solution has it (ADR 0088): `x` or `y` that a
/// spatial constraint names, in exact design pixels. `None` for every other parameter and for
/// a position no constraint names; its written value is then the rest. A position is placed
/// by constraints or keyframed, never both (`space_keyframed`), and a motion's `translate`
/// adds to it.
pub(crate) fn placed(clock: &Clock<'_>, id: &Id, name: &str) -> Option<f64> {
    if !matches!(name, "x" | "y") {
        return None;
    }
    let px = clock.solution.px(&format!("{id}.{name}"))?;
    Some(real(px.num) / real(px.den))
}
