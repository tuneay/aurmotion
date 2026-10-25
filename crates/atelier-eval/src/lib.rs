//! Evaluator: a document, its solution and a frame → the resolved scene (ADR 0030).
//!
//! The scene is what the renderer draws and what motion telemetry reads without rendering:
//! every visible layer in paint order with its transform, its opacity, its content and the
//! progress of each of its motions. Timing is exact (the solution's frames); values are
//! floating point and bit-identical on one backend (`spec/01` §6.5).
//!
//! - Visibility: a layer is in the scene on the frames `[n(start), n(end))` (`spec/01` §6.4).
//! - Paint order: depth first from `film`, siblings by `order`; a later sibling is drawn on
//!   top (ADR 0030).
//! - Motion progress comes from [`atelier_solver::Curve`]; a spring's tail runs until the
//!   node ends or the next motion on the same property starts, then holds (`spec/02` §5).
//! - Hand-pinned keyframes take a property over for the node's whole span (`spec/02` §6).
//! - Channels: only `opacity` has an evaluation meaning so far. A primitive whose meaning is
//!   not written yet is a coded error, never a partial frame.
//! - Code-backed primitives (ADR 0046) run their logic in `atelier-code`'s sandbox; their
//!   channels and vector content come from it.
//! - Text (`text@1`, ADR 0036) resolves to its words, the film's language, the `type` token's
//!   font and values, and the anchor (`x`, `y`); shaping happens where the font's bytes are,
//!   in the renderer (`atelier-text`).
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/render-mimarisi.md` §1.

mod clock;
mod code;
mod error;
mod keyframe;
mod motion;
mod primitive;

use std::collections::BTreeMap;

use atelier_doc::{ContentHash, Document, Id, Language, Node, PrimitiveRef, Role, Srgb};
use atelier_solver::Solution;

pub use atelier_code::shader::SHADER_ABI;
pub use atelier_code::{ENGINE as CODE_ENGINE, FillRule, Path, Seg};
pub use clock::Offset;
pub use error::{EvalCode, EvalError};

use clock::Clock;

/// The resolved scene at one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// Canvas width in design pixels.
    pub width_px: u32,
    /// Canvas height in design pixels.
    pub height_px: u32,
    /// The frame, at the film's frame rate.
    pub frame: i64,
    /// The canvas's ground: the film's `background` token.
    pub background: Srgb,
    /// The visible layers in paint order, bottom first.
    pub layers: Vec<Layer>,
}

/// One visible layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// The layer's node id.
    pub id: Id,
    /// Its primitive.
    pub primitive: PrimitiveRef,
    /// Where its content sits on the canvas.
    pub transform: Transform,
    /// Opacity, 0–1: the product of its opacity channels.
    pub opacity: f64,
    /// What it draws.
    pub content: Content,
    /// Each motion's progress at this frame, by slot name.
    pub motions: BTreeMap<Id, MotionState>,
}

/// A layer's placement: content coordinates are scaled about the origin, then translated.
/// Rotation joins when a primitive animates it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// Translation in design pixels from the canvas's top-left corner.
    pub translate: [f64; 2],
    /// Uniform scale.
    pub scale: f64,
}

impl Transform {
    /// No translation, unit scale.
    pub const IDENTITY: Transform = Transform {
        translate: [0.0, 0.0],
        scale: 1.0,
    };
}

/// What a layer draws, in its own coordinates.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Nothing at this frame: a code-backed primitive's logic returned no content.
    Nothing,
    /// Filled paths in one color, from a code-backed primitive's logic (ADR 0046).
    Vector {
        /// The paths; their coverage is united.
        paths: Vec<Path>,
        /// The ink: a color token of the layer.
        color: Srgb,
    },
    /// The whole canvas in one color (`solid@1`).
    Fill {
        /// The color.
        color: Srgb,
    },
    /// A vector asset filled with one color, centered on the origin, its larger side
    /// `extent_px` long (`mark@1`).
    Shape {
        /// The asset's content hash.
        asset: ContentHash,
        /// The larger side of the shape's bounds, in design pixels.
        extent_px: i64,
        /// The fill; the asset's own colors are ignored.
        color: Srgb,
    },
    /// A code-backed layer drawn by its WGSL shader over the whole canvas (ADR 0071).
    Shader {
        /// The module with the engine's entry: what the render graph compiles.
        program: String,
        /// The layer's parameters in the order of their names, as the shader takes them.
        values: Vec<ShaderValue>,
        /// The frame's randomness, from the contract's seed and the frame's number.
        seed: u32,
        /// Seconds since the layer's start.
        seconds: f64,
    },
    /// Set text in one color, its anchor on the origin (`text@1`, ADR 0036).
    Text {
        /// The text; U+000A breaks a line.
        text: String,
        /// The film's language: shaping reads it.
        language: Language,
        /// The style: the `type` token's font and values.
        style: TypeSpec,
        /// Where each line sits relative to the anchor's x.
        align: Align,
        /// The ink.
        color: Srgb,
    },
}

/// A parameter as a shader takes it (ADR 0071); the render graph packs it.
#[derive(Clone, Debug, PartialEq)]
pub enum ShaderValue {
    /// A length, ratio, angle, count or switch: px, a thousandth for milli, degrees for mdeg.
    Number(f64),
    /// A color token's color.
    Color(Srgb),
    /// A palette token's colors, in order.
    Palette(Vec<Srgb>),
}

/// A `type` token resolved to its font file and values (`spec/02` §7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeSpec {
    /// The font asset's content hash.
    pub font: ContentHash,
    /// The em size in design pixels.
    pub size_px: i64,
    /// The `wght` axis value.
    pub weight: i64,
    /// Thousandths of an em between clusters.
    pub tracking_milli_em: i64,
    /// Baseline to baseline, in thousandths of the size.
    pub line_height_milli: i64,
}

/// Where each line of a text sits relative to the anchor's x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// The line starts at x.
    Start,
    /// The line's middle is at x.
    Center,
    /// The line ends at x.
    End,
}

/// A motion at this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionState {
    /// Its role.
    pub role: Role,
    /// The curve's progress: 0 before the motion, 1 after it; a spring may overshoot.
    pub progress: f64,
}

/// A frame with every layer evaluated on its own, for motion telemetry (A3.2): one layer the
/// engine cannot evaluate yet does not hide the others. A renderer never reads this; it reads
/// [`Scene`], which has no partial frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    /// Canvas width in design pixels.
    pub width_px: u32,
    /// Canvas height in design pixels.
    pub height_px: u32,
    /// The frame, at the film's frame rate.
    pub frame: i64,
    /// The canvas's ground: the film's `background` token.
    pub background: Srgb,
    /// The layers in their span at this frame, in paint order, bottom first: each one
    /// resolved, or the coded error that stops it.
    pub layers: Vec<(Id, Result<Layer, EvalError>)>,
}

/// Evaluates `doc` at `frame` of its film, with `solution` its solution.
///
/// # Errors
///
/// A frame outside the film, a primitive or channel without an evaluation meaning yet, an
/// asset asked for but not provided, or a solution that does not belong to the document.
pub fn evaluate(doc: &Document, solution: &Solution, frame: i64) -> Result<Scene, EvalError> {
    evaluate_at(doc, solution, frame, Offset::ZERO)
}

/// Evaluates `doc` at `offset` from `frame` of its film, for motion blur (ADR 0070): the layers
/// are those visible at `frame`, their values the curves' at the instant. At [`Offset::ZERO`]
/// this is [`evaluate`].
///
/// # Errors
///
/// As [`evaluate`], and an offset past half a frame (`inconsistent`).
pub fn evaluate_at(
    doc: &Document,
    solution: &Solution,
    frame: i64,
    offset: Offset,
) -> Result<Scene, EvalError> {
    let each = evaluate_layers(doc, solution, frame, offset)?;
    // The first layer in paint order that does not evaluate stops the frame.
    let layers = each
        .layers
        .into_iter()
        .map(|(_, layer)| layer)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Scene {
        width_px: each.width_px,
        height_px: each.height_px,
        frame: each.frame,
        background: each.background,
        layers,
    })
}

/// [`evaluate_at`] layer by layer: the frame's own errors (a frame outside the film, an
/// invalid offset, a missing film or background) stop it, a layer's error stays that layer's.
///
/// # Errors
///
/// A frame outside the film, an offset past half a frame, or a document without a film or
/// a color background.
pub fn evaluate_layers(
    doc: &Document,
    solution: &Solution,
    frame: i64,
    offset: Offset,
) -> Result<Layers, EvalError> {
    if !offset.is_valid() {
        return Err(EvalError::inconsistent(
            "",
            format!(
                "the offset {}/{} is not within half a frame",
                offset.num, offset.den
            ),
        ));
    }
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Err(EvalError::inconsistent(
            "nodes/film",
            "the document has no film",
        ));
    };
    let fps = film.fps;
    let at = |anchor: &str| {
        solution
            .frame(anchor, fps)
            .ok_or_else(|| EvalError::inconsistent("", format!("no anchor {anchor}")))
    };
    let (first, last) = (at("film.start")?, at("film.end")?);
    if frame < first || frame >= last {
        return Err(EvalError::new(
            EvalCode::FrameRange,
            "",
            format!("frame {frame} is outside the film's frames [{first}, {last})"),
        ));
    }
    let background = primitive::color(doc, &film.background, "nodes/film/background")?;
    let mut layers = Vec::new();
    for id in paint_order(doc) {
        let Some(Node::Layer(layer)) = doc.nodes.get(id) else {
            continue;
        };
        let span = at(&format!("{id}.start")).and_then(|s| Ok((s, at(&format!("{id}.end"))?)));
        let (start, end) = match span {
            Ok(span) => span,
            Err(e) => {
                layers.push((id.clone(), Err(e)));
                continue;
            }
        };
        if frame < start || frame >= end {
            continue;
        }
        let resolved = primitive::resolve(
            doc,
            &film.language,
            film.canvas,
            &Clock::new(solution, fps, frame, offset),
            id,
            layer,
        );
        layers.push((id.clone(), resolved));
    }
    let side = |px: i64| {
        u32::try_from(px)
            .map_err(|_| EvalError::inconsistent("nodes/film/canvas", "a negative side"))
    };
    Ok(Layers {
        width_px: side(film.canvas.width_px)?,
        height_px: side(film.canvas.height_px)?,
        frame,
        background,
        layers,
    })
}

/// Every node depth first from `film`, children in `order`'s byte order: the paint order,
/// bottom first.
fn paint_order(doc: &Document) -> Vec<&Id> {
    let mut children: BTreeMap<&str, Vec<(&str, &Id)>> = BTreeMap::new();
    for (id, node) in &doc.nodes {
        if let (Some(parent), Some(order)) = (node.parent(), node.order()) {
            children
                .entry(parent.as_str())
                .or_default()
                .push((order.as_str(), id));
        }
    }
    for list in children.values_mut() {
        list.sort_unstable();
    }
    let mut out = Vec::new();
    let mut stack: Vec<&Id> = children
        .get("film")
        .map(|c| c.iter().rev().map(|(_, id)| *id).collect())
        .unwrap_or_default();
    while let Some(id) = stack.pop() {
        out.push(id);
        if let Some(c) = children.get(id.as_str()) {
            stack.extend(c.iter().rev().map(|(_, id)| *id));
        }
    }
    out
}
