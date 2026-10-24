//! The render graph (`render-mimarisi.md` §2): compiled from the resolved scene, never written
//! by hand. This step has two node kinds, the ones the first frame needs: vector (coverage)
//! and composite (source-over onto the frame).
//!
//! Node ids are stable across frames: they name the layer and the node's job, not its values.
//! Each node also carries a cache key: its resolved values, its inputs' keys and the engine.
//! The cache itself is a later step; a key that does not change means the node's output
//! would not either.

use std::collections::BTreeMap;
use std::fmt;

use atelier_doc::ContentHash;
use atelier_eval::{Content, Scene};

use crate::color::linear;
use crate::vector::{Fill, PathEl, Shape};
use crate::{ENGINE, RenderCode, RenderError};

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
        /// The fills.
        fills: Vec<Fill>,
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
}

/// Vector assets by content hash, each checked against its hash on the way in.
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

/// Compiles a resolved scene. One pixel is one design pixel in this step; output scaling
/// comes with the quality profiles.
///
/// # Errors
///
/// A vector asset that is not supplied or not a silhouette (ADR 0031).
pub fn compile(scene: &Scene, assets: &Assets) -> Result<RenderGraph, RenderError> {
    let (width, height) = (scene.width_px, scene.height_px);
    let mut nodes = Vec::new();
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
        let (color, coverage) = match &layer.content {
            Content::Fill { color } => (color, None),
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
                let node = NodeId(format!("{id}/vector"));
                let key = vector_key(&fills, (width, height));
                nodes.push(Node {
                    id: node.clone(),
                    key,
                    op: Op::Vector { fills },
                });
                (color, Some((node, key)))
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
    Ok(RenderGraph {
        width,
        height,
        nodes,
    })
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

fn vector_key(fills: &[Fill], size: (u32, u32)) -> CacheKey {
    let mut h = Key::new("vector", size);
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
    h.finish()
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
