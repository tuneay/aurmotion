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
//! - A layer's position at rest is the spatial solution's where a constraint places it
//!   (ADR 0088), read in one place for every reader; its motions add to it (ADR 0095).
//! - The film's grain (`film.grain`) is the scene's, for the renderer's last stage (ADR 0095).
//! - The film's camera (`film.camera`, schema 3) frames the scene last: every layer, shader
//!   grounds included, by its depth; a cut is not blurred across (ADR 0096).
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/render-mimarisi.md` §1.

mod adjust;
mod camera;
mod channel;
mod clock;
mod code;
mod cursor;
mod error;
mod keyframe;
mod links;
mod motion;
mod primitive;
mod text;

use std::collections::BTreeMap;

use atelier_doc::{ContentHash, Document, Id, Language, Node, PrimitiveRef, Role, Srgb};
use atelier_solver::Solution;

pub use atelier_code::shader::SHADER_ABI;
pub use atelier_code::{ENGINE as CODE_ENGINE, FillRule, Path, Seg};
pub use camera::cuts;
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
    /// Masks over runs of layers (`iris@1`), in the order their runs end; a later clip's run is
    /// either inside an earlier one's or apart from it.
    pub clips: Vec<Clip>,
    /// The film's grain over the whole frame (`film.grain`); `None` without one.
    pub grain: Option<Grain>,
}

/// The film's grain at one frame (`film.grain`, ADR 0049, 0095): drawn over the whole frame
/// after every layer, before the output transform. The document chooses its strength and seed;
/// the model (per output pixel, new every frame, `L^0.58`, chroma 0.46) is the renderer's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    /// The document's σ on a mid-gray ground, in thousandths of a delivered 8-bit luma code,
    /// limited range (ADR 0048's unit, as `grain_gradient@1`'s `grain`).
    pub sigma_milli: i64,
    /// The document's seed.
    pub seed: i64,
    /// The same σ on each channel in full-range 8-bit codes, luma grain plus 0.46 of independent
    /// chroma grain: `grain_gradient@2`'s `grain` unit (ADR 0071, 0086 §8), what the stage draws.
    pub codes: f64,
    /// This frame's draw: the seed mixed with the frame's number (ADR 0071's frame seed).
    pub frame_seed: u32,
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
    /// A Gaussian blur of its coverage, σ in design pixels; 0 for none (the `blur` channel).
    pub blur: f64,
    /// Its own mask: its coverage times the mask's (the `mask` channel).
    pub mask: Option<Mask>,
}

/// A layer's placement: content coordinates are scaled and rotated about the origin, then
/// translated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// Translation in design pixels from the canvas's top-left corner.
    pub translate: [f64; 2],
    /// Uniform scale.
    pub scale: f64,
    /// Rotation in degrees, clockwise on the canvas (y grows downward).
    pub rotate: f64,
}

impl Transform {
    /// No translation, unit scale, no rotation.
    pub const IDENTITY: Transform = Transform {
        translate: [0.0, 0.0],
        scale: 1.0,
        rotate: 0.0,
    };
}

/// A mask, in canvas pixels unless it says otherwise: what it keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mask {
    /// Inside a circle.
    Circle {
        /// Its center.
        center: [f64; 2],
        /// Its radius; 0 keeps nothing.
        radius: f64,
    },
    /// The layer's own ink bounds with their left and right edges drawn toward `toward`, a
    /// canvas x: `open` of the way open, 1 the whole bounds, 0 shut on `toward`. The renderer
    /// knows the bounds; it resolves this to a rectangle.
    Edges {
        /// Where the edges meet when shut, canvas x.
        toward: f64,
        /// How far open, 0–1.
        open: f64,
        /// The edges hop from glyph to glyph instead of gliding (T17): each sits on the
        /// nearest glyph boundary inside it.
        glyphs: bool,
    },
}

/// A mask over a run of layers (`iris@1`): their composite, as one, times the mask.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    /// The masking layer's node id.
    pub by: Id,
    /// The layers it masks: indices into [`Scene::layers`].
    pub layers: std::ops::Range<usize>,
    /// The mask.
    pub mask: Mask,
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
    /// Set text, its anchor on the origin (`text@1`, ADR 0036). The whole text is set and laid
    /// out; `runs` say which of its characters draw and how, so a glyph never moves in the
    /// layout when its neighbours appear (T70).
    Text {
        /// The text; U+000A breaks a line.
        text: String,
        /// The film's language: shaping reads it.
        language: Language,
        /// The style: the `type` token's font and values.
        style: TypeSpec,
        /// Where each line sits relative to the anchor's x.
        align: Align,
        /// The ink the text settles to: its `color` token.
        color: Srgb,
        /// The characters that draw, by byte range of `text`, in order and apart; a glyph whose
        /// cluster falls in no run does not draw.
        runs: Vec<Run>,
        /// While a reveal's first chunk waits for the rest of its line (T70): every glyph moves
        /// by `remaining` times the distance between where the chunk would sit set alone and
        /// where it sits in the whole line. The renderer knows both; it lays them out.
        glide: Option<Glide>,
        /// While a mark pushes the sentence apart (T15): the words before `split` and after it
        /// move apart, `amount` of the way to a gap as wide as the mark and the space, centered
        /// on the mark. The renderer lays it out.
        parting: Option<Parting>,
    },
    /// Filled paths in several inks under one transform, bottom first (`cursor@1`).
    Drawing(Vec<Part>),
}

/// A run of a text's characters that draws one way.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// Byte range of the text.
    pub bytes: std::ops::Range<usize>,
    /// Its ink.
    pub paint: Paint,
    /// Its opacity, 0–1, times the layer's.
    pub opacity: f64,
    /// Moved by this, in the layer's own design pixels (before its scale and rotation).
    pub offset: [f64; 2],
}

/// A first chunk's glide to its place in the whole line (T70).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    /// The chunk: the text's bytes before this offset.
    pub chunk_end: usize,
    /// How much of the way is left, 1 at the chunk's arrival, 0 home.
    pub remaining: f64,
}

/// A sentence parting around a mark (T15, `mark@1`'s `push`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parting {
    /// The words before this byte offset stay left; the rest go right.
    pub split: usize,
    /// The mark's center, canvas x.
    pub center: f64,
    /// The mark's width now, canvas px.
    pub width: f64,
    /// How far the words have gone, 0–1.
    pub amount: f64,
}

/// An ink between two color tokens, mixed in linear light: `from` at 0, `to` at 1 (the
/// `color` channel). A plain color is `from = to`.
#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    /// The color at 0.
    pub from: Srgb,
    /// The color at 1.
    pub to: Srgb,
    /// How far from `from` toward `to`, 0–1.
    pub mix: f64,
}

impl Paint {
    /// One color.
    #[must_use]
    pub fn solid(color: Srgb) -> Paint {
        Paint {
            from: color.clone(),
            to: color,
            mix: 0.0,
        }
    }
}

/// One ink of a [`Content::Drawing`].
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Filled paths, in the layer's own coordinates; their coverage is united.
    Paths {
        /// The paths.
        paths: Vec<Path>,
        /// The ink.
        paint: Paint,
    },
    /// Set text, its anchor at `at` in the layer's own coordinates, kept level when the layer
    /// turns.
    Text {
        /// The text, one line.
        text: String,
        /// The film's language.
        language: Language,
        /// The style.
        style: TypeSpec,
        /// Where the line sits relative to `at`.
        align: Align,
        /// The anchor.
        at: [f64; 2],
        /// The ink.
        paint: Paint,
        /// A pill behind the text, as wide as the set line and its padding.
        backing: Option<Backing>,
    },
}

/// A pill behind a drawing's text: as tall as `height`, as wide as the set line and `pad` each
/// side, round at both ends, centered on the text's anchor.
#[derive(Clone, Debug, PartialEq)]
pub struct Backing {
    /// Its height, the layer's design px.
    pub height: f64,
    /// The room each side of the line.
    pub pad: f64,
    /// Its ink.
    pub paint: Paint,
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
    /// Masks over runs of layers (`iris@1`), as [`Scene::clips`]; the runs index `layers`, and
    /// an entry in a run that did not evaluate draws nothing.
    pub clips: Vec<Clip>,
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
    let grain = primitive::film(doc)?.grain.map(|g| Grain {
        sigma_milli: g.sigma_milli,
        seed: g.seed,
        codes: primitive::real(g.sigma_milli) / 1000.0 / code::luma_per_grain_code(),
        frame_seed: atelier_code::shader::frame_seed(g.seed, frame),
    });
    // The first layer in paint order that does not evaluate stops the frame. With every layer
    // resolved, the clips' runs index the scene's layers as they index `each.layers`.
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
        clips: each.clips,
        grain,
    })
}

/// [`evaluate_at`] layer by layer: the frame's own errors (a frame outside the film, an
/// invalid offset, a missing film or background) stop it, a layer's error stays that layer's.
/// The steps are [`evaluate_at`]'s (links, each layer, the adjustment layers); a layer whose
/// step fails leaves the steps after it, so the others are still linked, clipped and pushed.
///
/// # Errors
///
/// A frame outside the film, an offset past half a frame, a document without a film or a color
/// background, or an error of a step that no layer owns.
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
    let clock = Clock::new(solution, fps, frame, offset);
    let order = paint_order(doc);
    let spanned = in_span(doc, &order, frame, &at);
    let (layers, clips) = resolve_all(doc, &film.language, film.canvas, &clock, &order, spanned)?;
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
        clips,
    })
}

/// The layers in their span at a frame, in paint order: the document's node, or the error of
/// a span the solution lacks.
type Spanned<'a> = Vec<(&'a Id, Result<&'a atelier_doc::Layer, EvalError>)>;

/// The layers of one frame in paint order, each resolved or stopped by its error: [`Layers::layers`].
type Entries = Vec<(Id, Result<Layer, EvalError>)>;

fn in_span<'a>(
    doc: &'a Document,
    order: &[&'a Id],
    frame: i64,
    at: &dyn Fn(&str) -> Result<i64, EvalError>,
) -> Spanned<'a> {
    let mut spanned = Vec::new();
    for &id in order {
        let Some(Node::Layer(layer)) = doc.nodes.get(id) else {
            continue;
        };
        let span = at(&format!("{id}.start")).and_then(|s| Ok((s, at(&format!("{id}.end"))?)));
        match span {
            Err(e) => spanned.push((id, Err(e))),
            Ok((start, end)) if frame >= start && frame < end => spanned.push((id, Ok(layer))),
            Ok(_) => {}
        }
    }
    spanned
}

/// Links, then each layer, then the adjustment layers (ADR 0085, 0084), then the film's camera
/// (ADR 0096). A layer whose step fails keeps its error and leaves the steps after it; an error
/// no layer owns is the frame's.
/// Returns the layers in paint order and the clips, their runs indexing those layers.
fn resolve_all(
    doc: &Document,
    language: &Language,
    canvas: atelier_doc::Canvas,
    clock: &Clock<'_>,
    order: &[&Id],
    spanned: Spanned<'_>,
) -> Result<(Entries, Vec<Clip>), EvalError> {
    let mut failed: BTreeMap<Id, EvalError> = BTreeMap::new();
    let links = loop {
        let ids: Vec<&Id> = spanned
            .iter()
            .filter(|(id, layer)| layer.is_ok() && !failed.contains_key(*id))
            .map(|(id, _)| *id)
            .collect();
        match links::Links::of(doc, clock, &ids, canvas) {
            Ok(links) => break links,
            Err(e) => match owner(&e, &ids).cloned() {
                Some(id) => {
                    failed.insert(id, e);
                }
                None => return Err(e),
            },
        }
    };
    let cx = primitive::Cx {
        doc,
        language,
        canvas,
        links: &links,
    };
    let mut resolved = resolve_live(&cx, clock, &spanned, &mut failed);
    let clips = loop {
        match adjust::apply(&cx, clock, order, &mut resolved) {
            Ok(clips) => break clips,
            Err(e) => {
                let ids: Vec<&Id> = resolved.iter().map(|layer| &layer.id).collect();
                let Some(id) = owner(&e, &ids).cloned() else {
                    return Err(e);
                };
                failed.insert(id, e);
                // The pass may have moved layers before it failed: the rest resolve again.
                resolved = resolve_live(&cx, clock, &spanned, &mut failed);
            }
        }
    };
    let mut clips = clips;
    camera::apply(doc, canvas, clock, &mut resolved, &mut clips)?;
    let mut layers = Vec::with_capacity(spanned.len());
    let mut places = Vec::with_capacity(resolved.len());
    let mut done = resolved.into_iter();
    for (id, layer) in spanned {
        let entry = match layer {
            Err(e) => Err(e),
            Ok(_) => match failed.remove(id) {
                Some(e) => Err(e),
                None => match done.next() {
                    Some(layer) if layer.id == *id => {
                        places.push(layers.len());
                        Ok(layer)
                    }
                    _ => {
                        return Err(EvalError::inconsistent(
                            format!("nodes/{id}"),
                            "the layer did not resolve",
                        ));
                    }
                },
            },
        };
        layers.push((id.clone(), entry));
    }
    let clips = clips
        .into_iter()
        .map(|clip| {
            let (start, end) = (clip.layers.start, clip.layers.end);
            let last = end.checked_sub(1).and_then(|last| places.get(last));
            let run = match (places.get(start), last) {
                (Some(&first), Some(&last)) if start < end => first..last + 1,
                _ => layers.len()..layers.len(),
            };
            Clip {
                layers: run,
                ..clip
            }
        })
        .collect();
    Ok((layers, clips))
}

/// Each live layer resolved; one that fails joins `failed`.
fn resolve_live(
    cx: &primitive::Cx<'_>,
    clock: &Clock<'_>,
    spanned: &Spanned<'_>,
    failed: &mut BTreeMap<Id, EvalError>,
) -> Vec<Layer> {
    let mut resolved = Vec::new();
    for (id, layer) in spanned {
        let Ok(layer) = layer else {
            continue;
        };
        if failed.contains_key(*id) {
            continue;
        }
        match primitive::resolve(cx, clock, id, layer) {
            Ok(layer) => resolved.push(layer),
            Err(e) => {
                failed.insert((*id).clone(), e);
            }
        }
    }
    resolved
}

/// The layer an error belongs to: the one of `ids` whose `nodes/<id>` path it is at or under.
fn owner<'a>(error: &EvalError, ids: &[&'a Id]) -> Option<&'a Id> {
    let rest = error.path.strip_prefix("nodes/")?;
    ids.iter().copied().find(|id| {
        rest.strip_prefix(id.as_str())
            .is_some_and(|tail| tail.is_empty() || tail.starts_with('/'))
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
