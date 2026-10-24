//! The render graph (`render-mimarisi.md` §2): compiled from the resolved scene, never written
//! by hand. It has two node kinds: vector (coverage) and composite (source-over onto the
//! frame). A code-backed layer's paths (ADR 0046) are a vector node too. A text layer is a vector node of its glyph contours, set by `atelier-text`
//! (ADR 0036): glyphs are coverage like any shape, and their color is the compositor's.
//!
//! A text layer's vector node is supersampled, and so is a moving layer's; a moving layer under
//! an open shutter carries its instants (ADR 0069, ADR 0070). Which layers move and when the
//! shutter opens is the engine's to say ([`Exposure`]): it sees the frame's neighbors.
//!
//! Node ids are stable across frames: they name the layer and the node's job, not its values.
//! Each node also carries a cache key: its resolved values, its inputs' keys and the engine.
//! The cache itself is a later step; a key that does not change means the node's output
//! would not either.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use atelier_doc::ContentHash;
use atelier_eval::{Align, Content, Scene, ShaderValue, Transform, TypeSpec};
use atelier_text::{Seg, Setting};

use crate::color::linear;
use crate::resolve::{self, Supersample};
use crate::vector::{Fill, FillRule, PathEl, Shape};
use crate::{ENGINE, RenderCode, RenderError, flatten, overlap};

/// Value slots a shader takes (ADR 0071): `atelier_code::shader::SLOTS`.
pub const SHADER_SLOTS: usize = 32;

/// The cache key domain (`spec/05` §2: every hash kind has its own context string).
pub const NODE_KEY_CONTEXT: &str = "atelier 2026-10-24 render node key v1";

/// A node's stable identity: `background`, `<layer>/vector`, `<layer>/composite`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(String);

impl NodeId {
    /// As text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A node's cache key: BLAKE3 in [`NODE_KEY_CONTEXT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CacheKey(pub [u8; 32]);

/// What a node does.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Rasterize the union coverage of these fills, in canvas pixels.
    Vector {
        /// The fills as resolved: curves, every glyph's own contours. The reference
        /// rasterizes these and the key hashes them.
        fills: Vec<Fill>,
        /// The same coverage as the backend draws it: flattened (ADR 0060) and united
        /// (ADR 0063), lines only, no two subpaths overlapping.
        drawn: Vec<Fill>,
        /// Drawn at several samples per pixel and resolved with a filter (ADR 0069), or at one,
        /// its coverage the rasterizer's own.
        supersample: Option<Supersample>,
        /// Under an open shutter, the instants whose weighted coverage is the node's (ADR 0070);
        /// empty, the frame's own instant (`fills`, `drawn`) alone.
        moments: Vec<Moment>,
    },
    /// A code-backed layer's shader run over the frame, its light times `opacity` composited
    /// source-over (ADR 0071).
    Shader {
        /// The module with the engine's entry.
        program: String,
        /// The ABI's values: the layer's parameters packed, colors linear.
        values: Box<[[f32; 4]; SHADER_SLOTS]>,
        /// The frame's randomness.
        seed: u32,
        /// Seconds since the layer's start.
        seconds: f32,
        /// The layer's opacity.
        opacity: f32,
    },
    /// Source-over onto the frame: `color` (linear, premultiplied) times the coverage of
    /// `coverage`, or of the whole frame without one.
    Composite {
        /// Linear premultiplied RGBA.
        color: [f32; 4],
        /// The vector node whose coverage masks the color.
        coverage: Option<NodeId>,
    },
}

/// One instant of a moving layer under the shutter (ADR 0070).
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// Its share of the node's coverage: one over the instants, times the layer's opacity at
    /// the instant over its opacity at the frame (the composite carries the frame's).
    pub weight: f32,
    /// The fills at the instant, as resolved.
    pub fills: Vec<Fill>,
    /// The same as the backend draws them.
    pub drawn: Vec<Fill>,
}

/// How the engine exposes a frame's layers (ADR 0069, ADR 0070).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exposure {
    /// The layers that move across the frame: their vector nodes are supersampled.
    pub moving: BTreeSet<String>,
    /// Per layer, its instants under the open shutter.
    pub moments: BTreeMap<String, Vec<Moment>>,
}

/// A node.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Its stable id.
    pub id: NodeId,
    /// Its cache key at this frame.
    pub key: CacheKey,
    /// Its job.
    pub op: Op,
}

/// The graph of one frame, nodes in execution order: every vector node before the composite
/// that reads it, composites in paint order.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderGraph {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// The nodes.
    pub nodes: Vec<Node>,
    /// Every font instance the frame sets text in, sorted, each once: a determinism constant
    /// of the render (`cekirdek-mimari.md` §8.1).
    pub fonts: Vec<FontUse>,
}

/// A font file and the axis values it was set at.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct FontUse {
    /// The file's content hash, plain BLAKE3 (`spec/05` §2).
    pub hash: String,
    /// Every axis, in the font's order: `opsz 72, wght 600`.
    pub axes: String,
}

/// Vector and font assets by content hash, each hashed on the way in.
#[derive(Clone, Debug, Default)]
pub struct Assets(BTreeMap<String, Vec<u8>>);

impl Assets {
    /// No assets.
    #[must_use]
    pub fn new() -> Assets {
        Assets::default()
    }

    /// Adds an asset's bytes; returns their hash, plain BLAKE3 (`spec/05` §2).
    pub fn insert(&mut self, bytes: Vec<u8>) -> String {
        let hash = blake3::hash(&bytes).to_hex().to_string();
        self.0.insert(hash.clone(), bytes);
        hash
    }

    fn get(&self, hash: &ContentHash) -> Option<&[u8]> {
        self.0.get(hash.as_str()).map(Vec::as_slice)
    }
}

/// Compiles a resolved scene with nothing moving: its text supersampled, every other layer at
/// one sample. One pixel is one design pixel in this step.
///
/// # Errors
///
/// A vector asset that is not supplied or not a silhouette (ADR 0031).
pub fn compile(scene: &Scene, assets: &Assets) -> Result<RenderGraph, RenderError> {
    compile_exposed(scene, assets, &Exposure::default())
}

/// Compiles a resolved scene exposed as the engine says: its text and its moving layers
/// supersampled (ADR 0069), a moving layer's instants under the shutter on its vector node
/// (ADR 0070).
///
/// # Errors
///
/// A vector asset that is not supplied or not a silhouette (ADR 0031).
#[expect(
    clippy::too_many_lines,
    reason = "the paint loop has one arm per content kind; splitting it would scatter the order"
)]
pub fn compile_exposed(
    scene: &Scene,
    assets: &Assets,
    exposure: &Exposure,
) -> Result<RenderGraph, RenderError> {
    let (width, height) = (scene.width_px, scene.height_px);
    let mut nodes = Vec::new();
    let mut fonts = Vec::new();
    let [red, green, blue] = linear(&scene.background);
    let mut below = composite(
        &mut nodes,
        NodeId("background".into()),
        [red, green, blue, 1.0],
        None,
        None,
        (width, height),
    );
    for layer in &scene.layers {
        // A layer at opacity 0 adds nothing to the frame: src = 0 leaves dst bit for bit.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "f32 is the working precision"
        )]
        let alpha = layer.opacity as f32;
        if alpha == 0.0 {
            continue;
        }
        let id = layer.id.as_str();
        let moves = exposure.moving.contains(id);
        let moments = exposure.moments.get(id).cloned().unwrap_or_default();
        let sampled = |fine: bool| (fine || moves).then_some(resolve::FINAL);
        let (color, coverage) = match &layer.content {
            Content::Nothing => continue,
            Content::Shader {
                program,
                values,
                seed,
                seconds,
            } => {
                below = shader(
                    &mut nodes,
                    id,
                    Op::Shader {
                        program: program.clone(),
                        values: Box::new(pack(id, values)?),
                        seed: *seed,
                        #[expect(clippy::cast_possible_truncation, reason = "the shader's f32")]
                        seconds: *seconds as f32,
                        opacity: alpha,
                    },
                    below,
                    (width, height),
                );
                continue;
            }
            Content::Fill { color } => (color, None),
            Content::Vector { paths, color } => {
                let fills = vector_fills(paths, layer.transform);
                let drawn = overlap_free(&fills);
                let node = (fills, drawn, moments);
                (
                    color,
                    Some(vector(
                        &mut nodes,
                        id,
                        node,
                        sampled(false),
                        (width, height),
                    )),
                )
            }
            Content::Shape {
                asset,
                extent_px,
                color,
            } => {
                let missing = || {
                    RenderError::new(
                        RenderCode::AssetMissing,
                        format!(
                            "layer {id}: the bytes of asset {} are not supplied",
                            asset.as_str()
                        ),
                    )
                };
                let shape =
                    Shape::from_svg(assets.get(asset).ok_or_else(missing)?).map_err(|e| {
                        RenderError::new(RenderCode::UnsupportedVector, format!("layer {id}: {e}"))
                    })?;
                #[expect(clippy::cast_precision_loss, reason = "px values are far below 2^53")]
                let extent = *extent_px as f64;
                // Center the shape on the origin at `extent` px, then place it.
                let place = layer.transform;
                let factor = place.scale * extent / shape.extent();
                let center = shape.center();
                let fills = shape.mapped(
                    factor,
                    [
                        place.translate[0] - factor * center[0],
                        place.translate[1] - factor * center[1],
                    ],
                );
                let drawn = overlap_free(&fills);
                let node = (fills, drawn, moments);
                (
                    color,
                    Some(vector(
                        &mut nodes,
                        id,
                        node,
                        sampled(false),
                        (width, height),
                    )),
                )
            }
            Content::Text {
                text,
                language,
                style,
                align,
                color,
            } => {
                let (fills, drawn, font) = text_fills(
                    id,
                    TextContent {
                        text,
                        language: language.as_str(),
                        style,
                        align: *align,
                    },
                    layer.transform,
                    assets,
                )?;
                fonts.push(font);
                // Serif hairlines are the fine detail `render-mimarisi.md` §4 supersamples.
                let node = (fills, drawn, moments);
                (
                    color,
                    Some(vector(&mut nodes, id, node, sampled(true), (width, height))),
                )
            }
        };
        let [red, green, blue] = linear(color);
        below = composite(
            &mut nodes,
            NodeId(format!("{id}/composite")),
            [red * alpha, green * alpha, blue * alpha, alpha],
            coverage,
            Some(below),
            (width, height),
        );
    }
    fonts.sort();
    fonts.dedup();
    Ok(RenderGraph {
        width,
        height,
        nodes,
        fonts,
    })
}

/// A layer's vector node: its id and key.
fn vector(
    nodes: &mut Vec<Node>,
    layer: &str,
    (fills, drawn, moments): (Vec<Fill>, Vec<Fill>, Vec<Moment>),
    supersample: Option<Supersample>,
    size: (u32, u32),
) -> (NodeId, CacheKey) {
    let id = NodeId(format!("{layer}/vector"));
    let key = vector_key(&fills, supersample, &moments, size);
    nodes.push(Node {
        id: id.clone(),
        key,
        op: Op::Vector {
            fills,
            drawn,
            supersample,
            moments,
        },
    });
    (id, key)
}

/// A code-backed layer's paths (ADR 0046), placed: scaled about the origin, then translated.
fn vector_fills(paths: &[atelier_eval::Path], place: Transform) -> Vec<Fill> {
    let at = |p: [f64; 2]| {
        [
            place.translate[0] + place.scale * p[0],
            place.translate[1] + place.scale * p[1],
        ]
    };
    paths
        .iter()
        .map(|path| Fill {
            path: path
                .segs
                .iter()
                .map(|seg| match *seg {
                    atelier_eval::Seg::Move(p) => PathEl::MoveTo(at(p)),
                    atelier_eval::Seg::Line(p) => PathEl::LineTo(at(p)),
                    atelier_eval::Seg::Quad([c, p]) => PathEl::QuadTo(at(c), at(p)),
                    atelier_eval::Seg::Cubic([c1, c2, p]) => PathEl::CubicTo(at(c1), at(c2), at(p)),
                    atelier_eval::Seg::Close => PathEl::Close,
                })
                .collect(),
            rule: match path.rule {
                atelier_eval::FillRule::NonZero => FillRule::NonZero,
                atelier_eval::FillRule::EvenOdd => FillRule::EvenOdd,
            },
        })
        .collect()
}

/// A node's fills as the rasterizer should see them (ADR 0063): its nonzero paths joined into
/// one, since the rasterizer sums one path's subpaths exactly where they share a pixel without
/// sharing ink but composites separate fills source-over; even-odd paths kept apart, because
/// joined they would cancel where they overlap; then every path flattened and its subpaths
/// united. The union's output is overlap-free, so it is drawn nonzero whatever the rule was.
fn overlap_free(fills: &[Fill]) -> Vec<Fill> {
    let mut nonzero: Vec<PathEl> = Vec::new();
    let mut out = Vec::new();
    for fill in fills {
        match fill.rule {
            FillRule::NonZero => nonzero.extend_from_slice(&fill.path),
            FillRule::EvenOdd => out.push(fill.clone()),
        }
    }
    if !nonzero.is_empty() {
        out.insert(
            0,
            Fill {
                path: nonzero,
                rule: FillRule::NonZero,
            },
        );
    }
    out.into_iter()
        .map(|fill| Fill {
            path: overlap::united(&fill.path, fill.rule, flatten::TOLERANCE),
            rule: FillRule::NonZero,
        })
        .collect()
}

/// A text layer's content, as the evaluator resolved it.
#[derive(Clone, Copy)]
struct TextContent<'a> {
    text: &'a str,
    language: &'a str,
    style: &'a TypeSpec,
    align: Align,
}

/// A text layer set by `atelier-text` (ADR 0036): its glyphs' contours as one fill in canvas
/// pixels, the same united for the backend (ADR 0063), and the font instance it used.
fn text_fills(
    id: &str,
    content: TextContent<'_>,
    place: Transform,
    assets: &Assets,
) -> Result<(Vec<Fill>, Vec<Fill>, FontUse), RenderError> {
    let style = content.style;
    let bytes = assets.get(&style.font).ok_or_else(|| {
        RenderError::new(
            RenderCode::AssetMissing,
            format!(
                "layer {id}: the bytes of font {} are not supplied",
                style.font.as_str()
            ),
        )
    })?;
    #[expect(clippy::cast_precision_loss, reason = "px values are far below 2^53")]
    let size_px = style.size_px as f64;
    let block = atelier_text::set(
        bytes,
        &Setting {
            text: content.text,
            language: content.language,
            size_px,
            weight: style.weight,
            tracking_milli_em: style.tracking_milli_em,
            line_height_milli: style.line_height_milli,
            align: match content.align {
                Align::Start => atelier_text::Align::Start,
                Align::Center => atelier_text::Align::Center,
                Align::End => atelier_text::Align::End,
            },
            // One output pixel is one design pixel in this step.
            optical_px: size_px * place.scale,
        },
    )
    .map_err(|e| RenderError::new(RenderCode::Text, format!("layer {id}: {e}")))?;
    let font = FontUse {
        hash: style.font.as_str().to_owned(),
        axes: block
            .axes
            .iter()
            .map(|(tag, value)| format!("{tag} {value}"))
            .collect::<Vec<_>>()
            .join(", "),
    };
    // Each distinct glyph once, at the origin in canvas pixels (y down): its contours, and
    // the same flattened and united (ADR 0063). Neither depends on where the glyph lands, so
    // every occurrence is a translation of these.
    let k = place.scale * block.scale;
    let shaped: BTreeMap<u32, Shaped> = block
        .outlines
        .iter()
        .filter(|(_, outline)| !outline.is_empty())
        .map(|(&id, outline)| {
            let source: Vec<PathEl> = outline
                .iter()
                .map(|seg| element(seg.map(|p| [k * p[0], -k * p[1]])))
                .collect();
            let drawn = overlap::united(&source, FillRule::NonZero, flatten::TOLERANCE);
            (id, Shaped { source, drawn })
        })
        .collect();
    // The layer's glyphs are one path: the rasterizer sums the signed area of one path's
    // subpaths per pixel, which is exact where two glyphs share a pixel without sharing ink;
    // as separate fills they would composite source-over, `a + b − ab`, and a pixel on two
    // glyphs' edges would come out light (ADR 0063).
    let placed = |drawn: bool| -> Vec<Fill> {
        let path: Vec<PathEl> = block
            .glyphs
            .iter()
            .filter_map(|glyph| {
                let shaped = shaped.get(&glyph.id)?;
                let local = if drawn { &shaped.drawn } else { &shaped.source };
                let [ox, oy] = glyph.origin;
                let at = [
                    place.translate[0] + place.scale * ox,
                    place.translate[1] + place.scale * oy,
                ];
                Some(
                    local
                        .iter()
                        .map(move |el| el.map(|p| [at[0] + p[0], at[1] + p[1]])),
                )
            })
            .flatten()
            .collect();
        if path.is_empty() {
            Vec::new()
        } else {
            vec![Fill {
                path,
                rule: FillRule::NonZero,
            }]
        }
    };
    Ok((placed(false), placed(true), font))
}

/// One distinct glyph at the origin, in canvas pixels: as the font draws it and as the backend
/// draws it.
struct Shaped {
    source: Vec<PathEl>,
    drawn: Vec<PathEl>,
}

/// A glyph outline's segment as a path element.
fn element(seg: Seg) -> PathEl {
    match seg {
        Seg::Move(p) => PathEl::MoveTo(p),
        Seg::Line(p) => PathEl::LineTo(p),
        Seg::Quad(c, p) => PathEl::QuadTo(c, p),
        Seg::Cubic(c1, c2, p) => PathEl::CubicTo(c1, c2, p),
        Seg::Close => PathEl::Close,
    }
}

/// A shader node: its key reads its program, its values and the composite below.
fn shader(
    nodes: &mut Vec<Node>,
    layer: &str,
    op: Op,
    below: CacheKey,
    size: (u32, u32),
) -> CacheKey {
    let mut h = Key::new("shader", size);
    if let Op::Shader {
        program,
        values,
        seed,
        seconds,
        opacity,
    } = &op
    {
        h.text(program);
        for v in values.iter().flatten() {
            h.bytes(&v.to_bits().to_le_bytes());
        }
        h.bytes(&seed.to_le_bytes());
        h.bytes(&seconds.to_bits().to_le_bytes());
        h.bytes(&opacity.to_bits().to_le_bytes());
    }
    h.input(Some(&below));
    let key = h.finish();
    nodes.push(Node {
        id: NodeId(format!("{layer}/shader")),
        key,
        op,
    });
    key
}

/// A shader layer's parameters in the ABI's slots (ADR 0071): a number in one, a color in one
/// (linear, alpha 1), a palette in seventeen (its count, then sixteen colors, the last
/// repeated).
fn pack(layer: &str, values: &[ShaderValue]) -> Result<[[f32; 4]; SHADER_SLOTS], RenderError> {
    let mut slots: Vec<[f32; 4]> = Vec::new();
    let rgb = |c: &atelier_doc::Srgb| {
        let [r, g, b] = linear(c);
        [r, g, b, 1.0]
    };
    for v in values {
        match v {
            #[expect(clippy::cast_possible_truncation, reason = "the shader's f32")]
            ShaderValue::Number(n) => slots.push([*n as f32, 0.0, 0.0, 0.0]),
            ShaderValue::Color(c) => slots.push(rgb(c)),
            ShaderValue::Palette(colors) => {
                #[expect(clippy::cast_precision_loss, reason = "at most 16 colors")]
                slots.push([colors.len() as f32, 0.0, 0.0, 0.0]);
                let last = colors.last().map_or([0.0, 0.0, 0.0, 1.0], rgb);
                for k in 0..16 {
                    slots.push(colors.get(k).map_or(last, rgb));
                }
            }
        }
    }
    if slots.len() > SHADER_SLOTS {
        return Err(RenderError::new(
            RenderCode::Graph,
            format!(
                "layer {layer}: its parameters take {} shader slots, the ABI has {SHADER_SLOTS}",
                slots.len()
            ),
        ));
    }
    let mut out = [[0.0; 4]; SHADER_SLOTS];
    out[..slots.len()].copy_from_slice(&slots);
    Ok(out)
}

fn composite(
    nodes: &mut Vec<Node>,
    id: NodeId,
    color: [f32; 4],
    coverage: Option<(NodeId, CacheKey)>,
    below: Option<CacheKey>,
    size: (u32, u32),
) -> CacheKey {
    let mut h = Key::new("composite", size);
    for c in color {
        h.bytes(&c.to_bits().to_le_bytes());
    }
    h.input(coverage.as_ref().map(|(_, k)| k));
    h.input(below.as_ref());
    let key = h.finish();
    nodes.push(Node {
        id,
        key,
        op: Op::Composite {
            color,
            coverage: coverage.map(|(n, _)| n),
        },
    });
    key
}

fn vector_key(
    fills: &[Fill],
    supersample: Option<Supersample>,
    moments: &[Moment],
    size: (u32, u32),
) -> CacheKey {
    let mut h = Key::new("vector", size);
    match supersample {
        None => h.bytes(&[0]),
        Some(s) => h
            .bytes(&[1])
            .bytes(&s.factor.to_le_bytes())
            .bytes(&[s.filter as u8]),
    };
    h.fills(fills);
    for m in moments {
        h.bytes(b"m").bytes(&m.weight.to_bits().to_le_bytes());
        h.fills(&m.fills);
    }
    h.finish()
}

impl Key {
    fn fills(&mut self, fills: &[Fill]) {
        let h = self;
        for fill in fills {
            h.bytes(&[b'f', fill.rule as u8]);
            for el in &fill.path {
                let (tag, points): (u8, &[[f64; 2]]) = match el {
                    PathEl::MoveTo(p) => (b'M', std::slice::from_ref(p)),
                    PathEl::LineTo(p) => (b'L', std::slice::from_ref(p)),
                    PathEl::QuadTo(c, p) => (b'Q', &[*c, *p]),
                    PathEl::CubicTo(c1, c2, p) => (b'C', &[*c1, *c2, *p]),
                    PathEl::Close => (b'Z', &[]),
                };
                h.bytes(&[tag]);
                for p in points {
                    h.bytes(&p[0].to_bits().to_le_bytes());
                    h.bytes(&p[1].to_bits().to_le_bytes());
                }
            }
        }
    }
}

/// A key: the engine, the node kind, the frame size, then the node's values and inputs.
struct Key(blake3::Hasher);

impl Key {
    fn new(kind: &str, (w, h): (u32, u32)) -> Key {
        let mut k = Key(blake3::Hasher::new_derive_key(NODE_KEY_CONTEXT));
        k.text(ENGINE);
        k.text(kind);
        k.bytes(&w.to_le_bytes());
        k.bytes(&h.to_le_bytes());
        k
    }

    fn text(&mut self, s: &str) {
        self.bytes(&(s.len() as u64).to_le_bytes());
        self.bytes(s.as_bytes());
    }

    fn input(&mut self, key: Option<&CacheKey>) {
        match key {
            Some(k) => self.bytes(&[1]).bytes(&k.0),
            None => self.bytes(&[0]),
        };
    }

    fn bytes(&mut self, b: &[u8]) -> &mut Key {
        self.0.update(b);
        self
    }

    fn finish(&self) -> CacheKey {
        CacheKey(*self.0.finalize().as_bytes())
    }
}
