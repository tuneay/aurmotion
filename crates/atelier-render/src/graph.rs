//! The render graph (`render-mimarisi.md` §2): compiled from the resolved scene, never written
//! by hand. It has three node kinds: vector (coverage), shader (a code-backed primitive's WGSL,
//! ADR 0071) and composite (source-over onto the frame). A code-backed layer's paths (ADR 0046)
//! are a vector node too. A text layer is a vector node of its glyph contours, set by
//! `atelier-text` (ADR 0036): glyphs are coverage like any shape, and their color is the
//! compositor's.
//!
//! A text layer's vector node is supersampled, and so is a moving layer's; a moving layer under
//! an open shutter carries its instants (ADR 0069, ADR 0070). Which layers move and when the
//! shutter opens is the engine's to say ([`Exposure`]): it sees the frame's neighbors.
//!
//! The channels (ADR 0084) land here: a layer's rotation is in its placement; its blur is a
//! Gaussian of its vector node's coverage, in linear light; its mask is a vector node whose
//! coverage multiplies its composite's; a clip over a run of layers (`iris@1`) draws them on a
//! fresh frame and merges that frame under the clip's mask. A text whose characters draw in
//! several ways is one vector node and one composite per run.
//!
//! Node ids are stable across frames: they name the layer and the node's job, not its values.
//! Each node also carries a cache key: its resolved values, its inputs' keys and the engine.
//! The cache itself is a later step; a key that does not change means the node's output
//! would not either.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use atelier_doc::ContentHash;
use atelier_eval::{
    Align, Clip, Content, Glide, Grain, Mask, Paint, Part, Scene, ShaderValue, Transform, TypeSpec,
};
use atelier_text::{Block, Seg, Setting};

use crate::color::linear;
use crate::resolve::{self, Supersample};
use crate::vector::{Fill, FillRule, PathEl, Shape};
use crate::{ENGINE, RenderCode, RenderError, exact, flatten, overlap};

/// Value slots a shader takes (ADR 0071): `atelier_code::shader::SLOTS`.
pub const SHADER_SLOTS: usize = 32;

/// A shader layer's placement without the film's camera: the module sees the pixel's center.
pub const SHADER_AT_REST: [f32; 3] = [0.0, 0.0, 1.0];

/// The cache key domain (`spec/05` §2: every hash kind has its own context string).
pub const NODE_KEY_CONTEXT: &str = "atelier 2026-10-24 render node key v1";

/// A node's stable identity: `background`, `<layer>/vector`, `<layer>/composite`,
/// `<layer>/mask`, `<clip>/group`, `<clip>/merge`; a layer drawn in several runs or inks names
/// each `<layer>/vector@<n>` and `<layer>/composite@<n>`.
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
        /// A Gaussian blur of the resolved coverage, σ in pixels, separable, the frame's edges
        /// repeated (ADR 0084); 0 for none.
        blur: f64,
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
        /// The layer's placement, `[x, y, scale]`: the module sees the point `(p − [x, y]) /
        /// scale` of its own plane (ADR 0096). `[0, 0, 1]` without the film's camera.
        place: [f32; 3],
    },
    /// Source-over onto the frame: `color` (linear, premultiplied) times the coverage of
    /// `coverage`, or of the whole frame without one, times the coverage of `mask` if it has
    /// one. With another [`Layering`] it opens or merges a group instead (ADR 0084).
    Composite {
        /// Linear premultiplied RGBA.
        color: [f32; 4],
        /// The vector node whose coverage masks the color.
        coverage: Option<NodeId>,
        /// A vector node whose coverage multiplies the source's: the layer's mask, or a clip's.
        mask: Option<NodeId>,
        /// What the composite draws onto what.
        layering: Layering,
    },
}

/// What a composite node does with the frames it draws on (ADR 0084). Groups are composites so
/// that every reader of the graph keeps the three node kinds it knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layering {
    /// `color` times the coverage, onto the frame being drawn.
    Over,
    /// Opens a group: the nodes that follow draw onto a fresh transparent frame until the
    /// group's merge. `color`, `coverage` and `mask` are unused.
    Open,
    /// Closes the innermost group: its frame, times the coverage of `mask`, source-over onto the
    /// frame it was opened on. `color` and `coverage` are unused.
    Merge,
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
    /// The layers that move across the frame: their vector nodes, and their masks, are
    /// supersampled; a clip's id here supersamples its mask.
    pub moving: BTreeSet<String>,
    /// Per layer, its instants under the open shutter.
    pub moments: BTreeMap<String, Vec<Moment>>,
    /// The shutter's angle, thousandths of a degree; 0 closed. The render record names it.
    pub shutter_mdeg: u32,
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
/// that reads it, composites in paint order, a group's nodes between its open and its merge.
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
    /// The shutter the frame was exposed under, thousandths of a degree; 0 closed (ADR 0070).
    pub shutter_mdeg: u32,
    /// The film's grain: a stage over the whole frame after the last node, before the output
    /// transform (ADR 0095). Not a node: it reads the frame, not a layer.
    pub grain: Option<Grain>,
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
/// A vector asset that is not supplied or not a silhouette (ADR 0031), a text that cannot be
/// set, or a shader layer with a mask or a blur.
pub fn compile_exposed(
    scene: &Scene,
    assets: &Assets,
    exposure: &Exposure,
) -> Result<RenderGraph, RenderError> {
    let (width, height) = (scene.width_px, scene.height_px);
    let mut graph = Compiling {
        nodes: Vec::new(),
        fonts: Vec::new(),
        size: (width, height),
        assets,
        exposure,
        below: CacheKey([0; 32]),
    };
    let [red, green, blue] = linear(&scene.background);
    graph.below = composite(
        &mut graph.nodes,
        NodeId("background".into()),
        [red, green, blue, 1.0],
        (None, None),
        None,
        (width, height),
    );
    let clips: Vec<&Clip> = scene
        .clips
        .iter()
        .filter(|c| !c.layers.is_empty())
        .collect();
    // The key below each open group.
    let mut open: Vec<CacheKey> = Vec::new();
    for (i, layer) in scene.layers.iter().enumerate() {
        // Outermost first.
        let mut starting: Vec<&&Clip> = clips.iter().filter(|c| c.layers.start == i).collect();
        starting.sort_by_key(|c| std::cmp::Reverse(c.layers.end));
        for clip in starting {
            open.push(graph.below);
            graph.below = group(&mut graph.nodes, clip.by.as_str(), (width, height));
        }
        graph.layer(layer)?;
        // Innermost first.
        let mut ending: Vec<&&Clip> = clips.iter().filter(|c| c.layers.end == i + 1).collect();
        ending.sort_by_key(|c| std::cmp::Reverse(c.layers.start));
        for clip in ending {
            let id = clip.by.as_str();
            let fills = mask_fills(&clip.mask, None, height);
            let mask = vector(
                &mut graph.nodes,
                NodeId(format!("{id}/mask")),
                (fills.clone(), overlap_free(&fills), Vec::new()),
                (exposure.moving.contains(id).then_some(resolve::FINAL), 0.0),
                (width, height),
            );
            let outer = open.pop().ok_or_else(|| {
                RenderError::new(RenderCode::Graph, format!("clip {id} closes no group"))
            })?;
            graph.below = merge(
                &mut graph.nodes,
                id,
                (graph.below, mask, outer),
                (width, height),
            );
        }
    }
    if !open.is_empty() {
        return Err(RenderError::new(
            RenderCode::Graph,
            "a clip runs past the last layer",
        ));
    }
    let Compiling {
        nodes, mut fonts, ..
    } = graph;
    fonts.sort();
    fonts.dedup();
    Ok(RenderGraph {
        width,
        height,
        nodes,
        fonts,
        shutter_mdeg: exposure.shutter_mdeg,
        grain: scene.grain,
    })
}

/// The graph as it is being compiled.
struct Compiling<'a> {
    nodes: Vec<Node>,
    fonts: Vec<FontUse>,
    size: (u32, u32),
    assets: &'a Assets,
    exposure: &'a Exposure,
    /// The key of the frame's last composite.
    below: CacheKey,
}

/// One drawable piece of a layer: its coverage and its ink.
struct Piece {
    fills: Vec<Fill>,
    drawn: Vec<Fill>,
    /// Linear, not premultiplied.
    color: [f32; 3],
    /// Times the layer's opacity.
    opacity: f32,
    /// Supersampled for its fine detail even at rest (text's serif hairlines).
    fine: bool,
}

impl Compiling<'_> {
    /// A layer's nodes: its pieces' vector nodes and composites, its mask's vector node.
    fn layer(&mut self, layer: &atelier_eval::Layer) -> Result<(), RenderError> {
        // A layer at opacity 0 adds nothing to the frame: src = 0 leaves dst bit for bit.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "f32 is the working precision"
        )]
        let alpha = layer.opacity as f32;
        if alpha == 0.0 {
            return Ok(());
        }
        let id = layer.id.as_str();
        let place = Place::of(layer.transform);
        // A text's glyph cells, for an edges mask that hops glyph to glyph.
        let mut cells: Vec<[f64; 2]> = Vec::new();
        let pieces: Vec<Piece> = match &layer.content {
            Content::Nothing => return Ok(()),
            Content::Shader {
                program,
                values,
                seed,
                seconds,
            } => {
                if layer.mask.is_some() || layer.blur > 0.0 || layer.transform.rotate != 0.0 {
                    return Err(RenderError::new(
                        RenderCode::Graph,
                        format!("layer {id}: a shader layer is neither masked, blurred nor turned"),
                    ));
                }
                let t = layer.transform;
                self.below = shader(
                    &mut self.nodes,
                    id,
                    Op::Shader {
                        program: program.clone(),
                        values: Box::new(pack(id, values)?),
                        seed: *seed,
                        #[expect(clippy::cast_possible_truncation, reason = "the shader's f32")]
                        seconds: *seconds as f32,
                        opacity: alpha,
                        #[expect(clippy::cast_possible_truncation, reason = "the shader's f32")]
                        place: [t.translate[0] as f32, t.translate[1] as f32, t.scale as f32],
                    },
                    self.below,
                    self.size,
                );
                return Ok(());
            }
            Content::Fill { color } => return self.fill(layer, color, alpha),
            Content::Vector { paths, color } => {
                let fills = vector_fills(paths, place);
                vec![Piece {
                    drawn: overlap_free(&fills),
                    fills,
                    color: linear(color),
                    opacity: 1.0,
                    fine: false,
                }]
            }
            Content::Shape {
                asset,
                extent_px,
                color,
            } => {
                let fills = self.shape(id, asset, *extent_px, layer.transform)?;
                vec![Piece {
                    drawn: overlap_free(&fills),
                    fills,
                    color: linear(color),
                    opacity: 1.0,
                    fine: false,
                }]
            }
            Content::Text {
                text,
                language,
                style,
                align,
                color: _,
                runs,
                glide,
                parting,
            } => {
                let content = TextContent {
                    text,
                    language: language.as_str(),
                    style,
                    align: *align,
                };
                let (pieces, glyphs) =
                    self.text(id, layer.transform, content, runs, (*glide, *parting))?;
                cells = glyphs;
                pieces
            }
            Content::Drawing(parts) => self.drawing(id, layer.transform, parts)?,
        };
        let drawn: Vec<&Fill> = pieces.iter().flat_map(|p| &p.drawn).collect();
        let mask = self.mask(layer, &drawn, &cells)?;
        self.pieces(layer, alpha, pieces, mask.as_ref());
        Ok(())
    }

    /// A layer that fills the frame with one color, under its mask.
    fn fill(
        &mut self,
        layer: &atelier_eval::Layer,
        color: &atelier_doc::Srgb,
        alpha: f32,
    ) -> Result<(), RenderError> {
        let id = layer.id.as_str();
        let mask = self.mask(layer, &[], &[])?;
        let [red, green, blue] = linear(color);
        self.below = composite(
            &mut self.nodes,
            NodeId(format!("{id}/composite")),
            [red * alpha, green * alpha, blue * alpha, alpha],
            (None, mask),
            Some(self.below),
            self.size,
        );
        Ok(())
    }

    /// A text's pieces, one a run, and its glyph cells: where an edges mask may stop when it
    /// hops a glyph at a time (T17).
    fn text(
        &mut self,
        id: &str,
        transform: Transform,
        content: TextContent<'_>,
        runs: &[atelier_eval::Run],
        (glide, parting): (Option<Glide>, Option<atelier_eval::Parting>),
    ) -> Result<(Vec<Piece>, Vec<[f64; 2]>), RenderError> {
        let place = Place::of(transform);
        let set = self.set(id, content, transform)?;
        let shift = glide.map_or(0.0, |g| g.remaining * set.chunk_shift(g));
        let (left, right) = parting.map_or((0.0, 0.0), |p| set.parting(p, place));
        let split = parting.map_or(usize::MAX, |p| p.split);
        let offset_of = |run: &atelier_eval::Run, c: usize| {
            let part = if c < split { left } else { right };
            [run.offset[0] + shift + part, run.offset[1]]
        };
        // Where an edges mask may stop when it hops a glyph at a time (T17): every
        // inked glyph's two sides on the canvas, as the glyphs are placed.
        let cells = runs
            .iter()
            .flat_map(|run| set.cells(place, |c| offset_of(run, c), |c| run.bytes.contains(&c)))
            .collect();
        let mut pieces = Vec::new();
        for run in runs {
            let offset = |c: usize| offset_of(run, c);
            let (fills, drawn) = set.placed(place, offset, |c| run.bytes.contains(&c));
            if fills.is_empty() {
                continue;
            }
            #[expect(clippy::cast_possible_truncation, reason = "the working f32")]
            let opacity = run.opacity as f32;
            // Serif hairlines are the fine detail `render-mimarisi.md` §4 supersamples.
            pieces.push(Piece {
                fills,
                drawn,
                color: paint(&run.paint),
                opacity,
                fine: true,
            });
        }
        Ok((pieces, cells))
    }

    /// A drawing's pieces, one an ink: its paths, its texts kept level and their backings.
    fn drawing(
        &mut self,
        id: &str,
        transform: Transform,
        parts: &[Part],
    ) -> Result<Vec<Piece>, RenderError> {
        let place = Place::of(transform);
        let mut pieces = Vec::new();
        for part in parts {
            match part {
                Part::Paths { paths, paint: p } => {
                    let fills = vector_fills(paths, place);
                    pieces.push(Piece {
                        drawn: overlap_free(&fills),
                        fills,
                        color: paint(p),
                        opacity: 1.0,
                        fine: false,
                    });
                }
                Part::Text {
                    text,
                    language,
                    style,
                    align,
                    at,
                    paint: p,
                    backing,
                } => {
                    // A drawing's text keeps level when its layer turns: its anchor
                    // turns with the layer, its glyphs do not.
                    let level = Place::of(Transform {
                        translate: place.point(*at),
                        rotate: 0.0,
                        ..transform
                    });
                    let set = self.set(
                        id,
                        TextContent {
                            text,
                            language: language.as_str(),
                            style,
                            align: *align,
                        },
                        level.transform,
                    )?;
                    if let Some(b) = backing {
                        let fills = vec![Fill {
                            path: set.backing(level, b),
                            rule: FillRule::NonZero,
                        }];
                        pieces.push(Piece {
                            drawn: overlap_free(&fills),
                            fills,
                            color: paint(&b.paint),
                            opacity: 1.0,
                            fine: false,
                        });
                    }
                    let (fills, drawn) = set.placed(level, |_| [0.0, 0.0], |_| true);
                    pieces.push(Piece {
                        fills,
                        drawn,
                        color: paint(p),
                        opacity: 1.0,
                        fine: true,
                    });
                }
            }
        }
        Ok(pieces)
    }

    /// A layer's pieces into the graph: each a vector node and a composite over what is below,
    /// all under the layer's one mask.
    fn pieces(
        &mut self,
        layer: &atelier_eval::Layer,
        alpha: f32,
        pieces: Vec<Piece>,
        mask: Option<&Input>,
    ) {
        let id = layer.id.as_str();
        let single = pieces.len() == 1;
        let moves = self.exposure.moving.contains(id);
        for (n, piece) in pieces.into_iter().enumerate() {
            let name = |job: &str| {
                if single {
                    NodeId(format!("{id}/{job}"))
                } else {
                    NodeId(format!("{id}/{job}@{n}"))
                }
            };
            // A layer's instants under the shutter are of its one vector node (ADR 0070).
            let moments = if single {
                self.exposure.moments.get(id).cloned().unwrap_or_default()
            } else {
                Vec::new()
            };
            let coverage = vector(
                &mut self.nodes,
                name("vector"),
                (piece.fills, piece.drawn, moments),
                ((piece.fine || moves).then_some(resolve::FINAL), layer.blur),
                self.size,
            );
            let [red, green, blue] = piece.color;
            let a = alpha * piece.opacity;
            self.below = composite(
                &mut self.nodes,
                name("composite"),
                [red * a, green * a, blue * a, a],
                (Some(coverage), mask.cloned()),
                Some(self.below),
                self.size,
            );
        }
    }

    /// The layer's mask as a vector node, if it has one; `drawn` is the layer's ink, which an
    /// [`Mask::Edges`] mask is cut from.
    fn mask(
        &mut self,
        layer: &atelier_eval::Layer,
        drawn: &[&Fill],
        cells: &[[f64; 2]],
    ) -> Result<Option<Input>, RenderError> {
        let Some(mask) = &layer.mask else {
            return Ok(None);
        };
        let id = layer.id.as_str();
        let bounds = ink_bounds(drawn.iter().copied());
        if matches!(mask, Mask::Edges { .. }) && bounds.is_none() {
            return Err(RenderError::new(
                RenderCode::Graph,
                format!("layer {id}: an edges mask needs ink to cut from"),
            ));
        }
        let fills = match *mask {
            Mask::Edges {
                toward,
                open,
                glyphs: true,
            } if !cells.is_empty() => hop(toward, open, bounds, cells, self.size.1),
            _ => mask_fills(mask, bounds, self.size.1),
        };
        let moves = self.exposure.moving.contains(id);
        Ok(Some(vector(
            &mut self.nodes,
            NodeId(format!("{id}/mask")),
            (fills.clone(), overlap_free(&fills), Vec::new()),
            (moves.then_some(resolve::FINAL), 0.0),
            self.size,
        )))
    }

    /// A vector asset centered on the layer's origin at `extent` px, placed.
    fn shape(
        &self,
        id: &str,
        asset: &ContentHash,
        extent_px: i64,
        transform: Transform,
    ) -> Result<Vec<Fill>, RenderError> {
        let missing = || {
            RenderError::new(
                RenderCode::AssetMissing,
                format!(
                    "layer {id}: the bytes of asset {} are not supplied",
                    asset.as_str()
                ),
            )
        };
        let shape = Shape::from_svg(self.assets.get(asset).ok_or_else(missing)?).map_err(|e| {
            RenderError::new(RenderCode::UnsupportedVector, format!("layer {id}: {e}"))
        })?;
        #[expect(clippy::cast_precision_loss, reason = "px values are far below 2^53")]
        let extent = extent_px as f64;
        let center = shape.center();
        if transform.rotate == 0.0 {
            // Center the shape on the origin at `extent` px, then place it.
            let factor = transform.scale * extent / shape.extent();
            return Ok(shape.mapped(
                factor,
                [
                    transform.translate[0] - factor * center[0],
                    transform.translate[1] - factor * center[1],
                ],
            ));
        }
        let place = Place::of(transform);
        let unit = extent / shape.extent();
        Ok(
            shape
                .mapped_by(|p| place.point([unit * (p[0] - center[0]), unit * (p[1] - center[1])])),
        )
    }

    /// A text set by `atelier-text` (ADR 0036) at the transform's scale.
    fn set(
        &mut self,
        id: &str,
        content: TextContent<'_>,
        transform: Transform,
    ) -> Result<SetText, RenderError> {
        let set = SetText::new(id, content, transform, self.assets)?;
        self.fonts.push(set.font.clone());
        Ok(set)
    }
}

/// A layer's placement as a map from its own coordinates to the canvas (ADR 0084): scale and
/// rotation about the origin, then translation. Without a rotation it is the arithmetic the
/// renderer has always used, so frames without one keep their bits.
#[derive(Clone, Copy, Debug)]
struct Place {
    transform: Transform,
    /// Sine and cosine of the rotation, if it has one.
    turn: Option<(f64, f64)>,
}

impl Place {
    fn of(transform: Transform) -> Place {
        Place {
            transform,
            turn: (transform.rotate != 0.0).then(|| exact::sin_cos_deg(transform.rotate)),
        }
    }

    /// A vector of the layer's coordinates on the canvas: scaled and turned.
    fn vector(&self, v: [f64; 2]) -> [f64; 2] {
        let s = self.transform.scale;
        match self.turn {
            None => [s * v[0], s * v[1]],
            Some((sin, cos)) => [s * (cos * v[0] - sin * v[1]), s * (sin * v[0] + cos * v[1])],
        }
    }

    /// A point of the layer's coordinates on the canvas.
    fn point(&self, p: [f64; 2]) -> [f64; 2] {
        let t = self.transform.translate;
        let v = self.vector(p);
        [t[0] + v[0], t[1] + v[1]]
    }
}

/// A layer's vector node: its id and key.
fn vector(
    nodes: &mut Vec<Node>,
    id: NodeId,
    (fills, drawn, moments): (Vec<Fill>, Vec<Fill>, Vec<Moment>),
    (supersample, blur): (Option<Supersample>, f64),
    size: (u32, u32),
) -> (NodeId, CacheKey) {
    let key = vector_key(&fills, supersample, &moments, blur, size);
    nodes.push(Node {
        id: id.clone(),
        key,
        op: Op::Vector {
            fills,
            drawn,
            supersample,
            moments,
            blur,
        },
    });
    (id, key)
}

/// A code-backed layer's paths (ADR 0046), placed: scaled and turned about the origin, then
/// translated.
fn vector_fills(paths: &[atelier_eval::Path], place: Place) -> Vec<Fill> {
    let at = |p: [f64; 2]| place.point(p);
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

/// An ink in linear light: two tokens mixed (the `color` channel, ADR 0084), or one.
fn paint(p: &Paint) -> [f32; 3] {
    let from = linear(&p.from);
    if p.from == p.to {
        return from;
    }
    let to = linear(&p.to);
    #[expect(clippy::cast_possible_truncation, reason = "the working f32")]
    let m = p.mix.clamp(0.0, 1.0) as f32;
    [0, 1, 2].map(|k| (1.0 - m) * from[k] + m * to[k])
}

/// The bounds `[x0, y0, x1, y1]` of drawn (flattened) fills, or `None` if they have no point.
fn ink_bounds<'a>(fills: impl Iterator<Item = &'a Fill>) -> Option<[f64; 4]> {
    let mut b = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for fill in fills {
        for el in &fill.path {
            let mut grow = |p: [f64; 2]| {
                b = [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ];
            };
            match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => grow(p),
                PathEl::QuadTo(c, p) => {
                    grow(c);
                    grow(p);
                }
                PathEl::CubicTo(c1, c2, p) => {
                    grow(c1);
                    grow(c2);
                    grow(p);
                }
                PathEl::Close => {}
            }
        }
    }
    (b[0] <= b[2]).then_some(b)
}

/// A mask's geometry in canvas pixels. An [`Mask::Edges`] mask is the band between its two
/// edges over the canvas's whole height, cut from `bounds`, the layer's ink.
fn mask_fills(mask: &Mask, bounds: Option<[f64; 4]>, height: u32) -> Vec<Fill> {
    let path = match *mask {
        Mask::Circle { center, radius } if radius > 0.0 => exact::circle(center, radius),
        Mask::Circle { .. } => Vec::new(),
        Mask::Edges { toward, open, .. } => {
            let [x0, _, x1, _] = bounds.unwrap_or([toward, 0.0, toward, 0.0]);
            let open = open.clamp(0.0, 1.0);
            return band(
                toward - (toward - x0) * open,
                toward + (x1 - toward) * open,
                height,
            );
        }
    };
    if path.is_empty() {
        Vec::new()
    } else {
        vec![Fill {
            path,
            rule: FillRule::NonZero,
        }]
    }
}

/// An edges mask that hops a glyph at a time (T17): the edges where the gliding mask would put
/// them, each drawn in to the nearest side of a glyph cell inside it, so a glyph is whole or
/// gone.
fn hop(
    toward: f64,
    open: f64,
    bounds: Option<[f64; 4]>,
    cells: &[[f64; 2]],
    height: u32,
) -> Vec<Fill> {
    let [x0, _, x1, _] = bounds.unwrap_or([toward, 0.0, toward, 0.0]);
    let open = open.clamp(0.0, 1.0);
    let (left, right) = (toward - (toward - x0) * open, toward + (x1 - toward) * open);
    // The glyphs wholly inside the gliding mask keep their ink; the mask is their span.
    let kept: Vec<&[f64; 2]> = cells
        .iter()
        .filter(|c| c[0] >= left - 1e-9 && c[1] <= right + 1e-9)
        .collect();
    let (Some(lo), Some(hi)) = (
        kept.iter().map(|c| c[0]).reduce(f64::min),
        kept.iter().map(|c| c[1]).reduce(f64::max),
    ) else {
        return Vec::new();
    };
    band(lo, hi, height)
}

/// The band between two canvas x over the canvas's whole height.
fn band(left: f64, right: f64, height: u32) -> Vec<Fill> {
    if right <= left {
        return Vec::new();
    }
    let bottom = f64::from(height) + 1.0;
    vec![Fill {
        path: vec![
            PathEl::MoveTo([left, -1.0]),
            PathEl::LineTo([right, -1.0]),
            PathEl::LineTo([right, bottom]),
            PathEl::LineTo([left, bottom]),
            PathEl::Close,
        ],
        rule: FillRule::NonZero,
    }]
}

/// A text layer's content, as the evaluator resolved it.
#[derive(Clone, Copy)]
struct TextContent<'a> {
    text: &'a str,
    language: &'a str,
    style: &'a TypeSpec,
    align: Align,
}

/// A text set by `atelier-text` (ADR 0036): its block and each distinct glyph's contours at the
/// origin in canvas pixels, with the same flattened and united (ADR 0063).
struct SetText {
    block: Block,
    shaped: BTreeMap<u32, Shaped>,
    font: FontUse,
    tracking_px: f64,
    align: Align,
}

impl SetText {
    fn new(
        id: &str,
        content: TextContent<'_>,
        place: Transform,
        assets: &Assets,
    ) -> Result<SetText, RenderError> {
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
        let turned = Place::of(place);
        let k = place.scale * block.scale;
        let b = block.scale;
        let shaped: BTreeMap<u32, Shaped> = block
            .outlines
            .iter()
            .filter(|(_, outline)| !outline.is_empty())
            .map(|(&id, outline)| {
                let source: Vec<PathEl> = outline
                    .iter()
                    .map(|seg| {
                        element(seg.map(|p| match turned.turn {
                            None => [k * p[0], -k * p[1]],
                            Some(_) => turned.vector([b * p[0], -b * p[1]]),
                        }))
                    })
                    .collect();
                let drawn = overlap::united(&source, FillRule::NonZero, flatten::TOLERANCE);
                (id, Shaped { source, drawn })
            })
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "token values far below 2^53")]
        let tracking_px = style.tracking_milli_em as f64 / 1000.0 * size_px;
        Ok(SetText {
            block,
            shaped,
            font,
            tracking_px,
            align: content.align,
        })
    }

    /// The glyphs whose clusters `keep` takes, as one fill (a layer's glyphs are one path: the
    /// rasterizer sums the signed area of one path's subpaths per pixel, which is exact where
    /// two glyphs share a pixel without sharing ink; as separate fills they would composite
    /// source-over, `a + b − ab`, and a pixel on two glyphs' edges would come out light,
    /// ADR 0063), moved by `offset` in the layer's own pixels: as the font draws them and as
    /// the backend draws them.
    fn placed(
        &self,
        place: Place,
        offset: impl Fn(usize) -> [f64; 2],
        keep: impl Fn(usize) -> bool,
    ) -> (Vec<Fill>, Vec<Fill>) {
        let fill = |drawn: bool| -> Vec<Fill> {
            let path: Vec<PathEl> = self
                .block
                .glyphs
                .iter()
                .filter(|g| usize::try_from(g.cluster).is_ok_and(&keep))
                .filter_map(|glyph| {
                    let shaped = self.shaped.get(&glyph.id)?;
                    let local = if drawn { &shaped.drawn } else { &shaped.source };
                    let [ox, oy] = glyph.origin;
                    let d = offset(usize::try_from(glyph.cluster).unwrap_or(usize::MAX));
                    let at = place.point([ox + d[0], oy + d[1]]);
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
        (fill(false), fill(true))
    }

    /// How far a reveal's first chunk sits from where it would sit set alone (T70): the chunk is
    /// the first line's text before `chunk_end`; set alone it keeps the line's alignment.
    fn chunk_shift(&self, glide: Glide) -> f64 {
        let Some(line) = self.block.lines.first() else {
            return 0.0;
        };
        // The pen where the chunk ends: the next glyph's origin, less the tracking after the
        // chunk's last cluster.
        let Some(next) = self
            .block
            .glyphs
            .iter()
            .find(|g| usize::try_from(g.cluster).is_ok_and(|c| c >= glide.chunk_end))
        else {
            return 0.0;
        };
        let width = next.origin[0] - line.start - self.tracking_px;
        let alone = match self.align {
            Align::Start => 0.0,
            Align::Center => -width / 2.0,
            Align::End => -width,
        };
        alone - line.start
    }
}

impl SetText {
    /// Each inked glyph's cell on the canvas, `[left, right]`: from its origin to the next
    /// glyph's origin on its line (or the line's end), as `placed` places it.
    fn cells(
        &self,
        place: Place,
        offset: impl Fn(usize) -> [f64; 2],
        keep: impl Fn(usize) -> bool,
    ) -> Vec<[f64; 2]> {
        let glyphs = &self.block.glyphs;
        let mut out = Vec::new();
        for (i, g) in glyphs.iter().enumerate() {
            let c = usize::try_from(g.cluster).unwrap_or(usize::MAX);
            if !keep(c) || !self.shaped.contains_key(&g.id) {
                continue;
            }
            let line = self.block.lines.iter().min_by(|a, b| {
                (a.baseline - g.origin[1])
                    .abs()
                    .total_cmp(&(b.baseline - g.origin[1]).abs())
            });
            #[expect(clippy::float_cmp, reason = "glyphs on one line share their y exactly")]
            let end = glyphs
                .get(i + 1)
                .filter(|n| n.origin[1] == g.origin[1])
                .map_or_else(
                    || line.map_or(g.origin[0], |l| l.start + l.width),
                    |n| n.origin[0],
                );
            let d = offset(c);
            let a = place.point([g.origin[0] + d[0], g.origin[1] + d[1]]);
            let b = place.point([end + d[0], g.origin[1] + d[1]]);
            out.push([a[0].min(b[0]), a[0].max(b[0])]);
        }
        out
    }

    /// A pill behind the first line, `backing.height` tall and `backing.pad` wider each side, centered on
    /// the anchor's cap box (its round ends cubic quarters).
    fn backing(&self, place: Place, backing: &atelier_eval::Backing) -> Vec<PathEl> {
        let width = self.block.lines.first().map_or(0.0, |l| l.width);
        let start = self.block.lines.first().map_or(0.0, |l| l.start);
        let s = place.transform.scale;
        let (height, pad) = (backing.height * s, backing.pad * s);
        let at = place.transform.translate;
        let (x0, x1) = (at[0] + s * start - pad, at[0] + s * (start + width) + pad);
        let (y0, y1) = (at[1] - height / 2.0, at[1] + height / 2.0);
        let r = height / 2.0;
        let x1 = x1.max(x0 + height);
        // 4/3 · (√2 − 1): a quarter circle as one cubic.
        let k = 0.552_284_749_830_793_4 * r;
        vec![
            PathEl::MoveTo([x0 + r, y0]),
            PathEl::LineTo([x1 - r, y0]),
            PathEl::CubicTo([x1 - r + k, y0], [x1, y0 + r - k], [x1, y0 + r]),
            PathEl::CubicTo([x1, y0 + r + k], [x1 - r + k, y1], [x1 - r, y1]),
            PathEl::LineTo([x0 + r, y1]),
            PathEl::CubicTo([x0 + r - k, y1], [x0, y1 - r + k], [x0, y1 - r]),
            PathEl::CubicTo([x0, y0 + r - k], [x0 + r - k, y0], [x0 + r, y0]),
            PathEl::Close,
        ]
    }

    /// How far a parting moves the words before its split and after it (T15), in the layer's
    /// own pixels: toward a gap as wide as the mark and the original space, centered on the
    /// mark, `amount` of the way.
    fn parting(&self, p: atelier_eval::Parting, place: Place) -> (f64, f64) {
        let cluster = |g: &atelier_text::Glyph| usize::try_from(g.cluster).unwrap_or(usize::MAX);
        let Some(after) = self.block.glyphs.iter().find(|g| cluster(g) >= p.split) else {
            return (0.0, 0.0);
        };
        let Some(next) = self
            .block
            .glyphs
            .iter()
            .find(|g| cluster(g) >= p.split && self.shaped.contains_key(&g.id))
        else {
            return (0.0, 0.0);
        };
        let left_end = after.origin[0] - self.tracking_px;
        let right_start = next.origin[0];
        let space = right_start - left_end;
        let s = place.transform.scale;
        let center = (p.center - place.transform.translate[0]) / s;
        let half = f64::midpoint(p.width / s, space);
        (
            p.amount * (center - half - left_end),
            p.amount * (center + half - right_start),
        )
    }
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

/// A group's opening: a fresh transparent frame. Its key names the clip and the frame's size.
fn group(nodes: &mut Vec<Node>, clip: &str, size: (u32, u32)) -> CacheKey {
    let mut h = Key::new("group", size);
    h.text(clip);
    let key = h.finish();
    nodes.push(Node {
        id: NodeId(format!("{clip}/group")),
        key,
        op: Op::Composite {
            color: [0.0; 4],
            coverage: None,
            mask: None,
            layering: Layering::Open,
        },
    });
    key
}

/// A group's merge under its clip's mask: its key reads the group's last composite, the mask
/// and the frame the group was opened on.
fn merge(
    nodes: &mut Vec<Node>,
    clip: &str,
    (inner, (mask, mask_key), outer): (CacheKey, (NodeId, CacheKey), CacheKey),
    size: (u32, u32),
) -> CacheKey {
    let mut h = Key::new("merge", size);
    h.input(Some(&inner));
    h.input(Some(&mask_key));
    h.input(Some(&outer));
    let key = h.finish();
    nodes.push(Node {
        id: NodeId(format!("{clip}/merge")),
        key,
        op: Op::Composite {
            color: [0.0; 4],
            coverage: None,
            mask: Some(mask),
            layering: Layering::Merge,
        },
    });
    key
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
        place,
    } = &op
    {
        h.text(program);
        for v in values.iter().flatten() {
            h.bytes(&v.to_bits().to_le_bytes());
        }
        h.bytes(&seed.to_le_bytes());
        h.bytes(&seconds.to_bits().to_le_bytes());
        h.bytes(&opacity.to_bits().to_le_bytes());
        // Read only where the camera places the layer: a frame without one keeps its key.
        if *place != SHADER_AT_REST {
            for v in place {
                h.bytes(&v.to_bits().to_le_bytes());
            }
        }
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

/// A node read as an input: its id and its key.
type Input = (NodeId, CacheKey);

/// A source-over composite: its key reads its color, its coverage, its mask (only when it has
/// one, so the keys of unmasked composites are what they were) and the composite below.
fn composite(
    nodes: &mut Vec<Node>,
    id: NodeId,
    color: [f32; 4],
    (coverage, mask): (Option<Input>, Option<Input>),
    below: Option<CacheKey>,
    size: (u32, u32),
) -> CacheKey {
    let mut h = Key::new("composite", size);
    for c in color {
        h.bytes(&c.to_bits().to_le_bytes());
    }
    h.input(coverage.as_ref().map(|(_, k)| k));
    h.input(below.as_ref());
    if let Some((_, k)) = &mask {
        h.bytes(b"mask").bytes(&k.0);
    }
    let key = h.finish();
    nodes.push(Node {
        id,
        key,
        op: Op::Composite {
            color,
            coverage: coverage.map(|(n, _)| n),
            mask: mask.map(|(n, _)| n),
            layering: Layering::Over,
        },
    });
    key
}

/// A vector node's key: its sampling, its fills, its instants and its blur (only when it has
/// one, so unblurred nodes keep the keys they had).
fn vector_key(
    fills: &[Fill],
    supersample: Option<Supersample>,
    moments: &[Moment],
    blur: f64,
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
    if blur > 0.0 {
        h.bytes(b"blur").bytes(&blur.to_bits().to_le_bytes());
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
