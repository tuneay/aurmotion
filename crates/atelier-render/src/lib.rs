//! Render graph, linear float wgpu compositor and the 2D vector backend abstraction.
//!
//! The first slice of the pipeline in `docs/render-mimarisi.md` §1: a resolved scene
//! ([`atelier_eval::Scene`]) compiles into a [`RenderGraph`] of vector and composite nodes;
//! vector nodes rasterize coverage behind [`VectorBackend`] (Vello, ADR 0004); the compositor
//! blends in linear f32 with premultiplied alpha (ADR 0031); the frame leaves as a 16-bit sRGB
//! PNG (ADR 0032). On one backend the same scene gives the same bits.
//!
//! Architecture: `docs/render-mimarisi.md`, `docs/cekirdek-mimari.md` §12.

mod color;
mod compositor;
pub mod exact;
mod flatten;
mod frame_hash;
mod gpu;
mod graph;
mod overlap;
mod resolve;
mod vector;
mod vello_backend;

use std::fmt;

use serde::Serialize;

pub use color::{decode, linear};
pub use flatten::{TOLERANCE as FLATTEN_TOLERANCE, flatten, line_count};
pub use frame_hash::{FRAME_HASH_CONTEXT, FrameHash, os_build};
pub use gpu::Gpu;
pub use graph::{
    Assets, CacheKey, Exposure, FontUse, Layering, Moment, NODE_KEY_CONTEXT, Node, NodeId, Op,
    RenderGraph, SHADER_AT_REST, SHADER_SLOTS, compile, compile_exposed,
};
pub use overlap::{GRID_BITS, I_OVERLAY_VERSION, UNION, united};
pub use resolve::{FINAL as FINAL_SUPERSAMPLE, Filter, Supersample, Taps, resolution};
pub use vector::{BackendError, Coverage, Fill, FillRule, PathEl, Shape, VectorBackend};
pub use vello_backend::{VELLO_CAPACITY, VELLO_TILES, VELLO_VERSION, Vello};

use compositor::Compositor;

/// This engine, as cache keys and render records name it.
pub const ENGINE: &str = concat!("atelier-render ", env!("CARGO_PKG_VERSION"));

/// The render record's account of antialiasing (ADR 0069).
pub const ANTIALIASING: &str = "analytic area coverage, 8-bit; text and moving layers at 4×4 samples per pixel, resolved separably in linear light with Mitchell-Netravali B = C = 1/3 (radius 2 px), weights summing to exactly 1, edges repeated; a moving layer under an open shutter the mean of its instants";

/// The render record's account of the film's grain model (ADR 0049, 0095); the document gives
/// σ and the seed.
pub const GRAIN_MODEL: &str = "white per output pixel, a fresh draw every frame from the seed and the frame, in linear light with σ ∝ L^0.58 (constant in coded values), color grain 0.46 of the luma grain, over the whole frame before the output transform; its stream apart from every layer's";

/// The wgpu version the workspace pins; `Cargo.toml` and this must agree (a test checks).
pub const WGPU_VERSION: &str = "30.0.1";

/// Why a frame could not be rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderCode {
    /// No adapter on Metal, Vulkan or DX12.
    NoAdapter,
    /// The device could not be created.
    Device,
    /// The vector backend failed.
    Backend,
    /// A vector asset's bytes are not supplied.
    AssetMissing,
    /// A vector asset is not a silhouette (ADR 0031).
    UnsupportedVector,
    /// A text could not be set: its message carries `atelier-text`'s code (ADR 0036).
    Text,
    /// The graph refers to a node it does not have.
    Graph,
    /// The frame could not be read back.
    Readback,
    /// The frame could not be put in a texture for presentation (ADR 0068).
    Texture,
    /// The PNG or the record could not be written.
    Output,
}

/// A coded render error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderError {
    /// What went wrong.
    pub code: RenderCode,
    /// For people.
    pub message: String,
}

impl RenderError {
    pub(crate) fn new(code: RenderCode, message: impl Into<String>) -> RenderError {
        RenderError {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for RenderError {}

/// The determinism constants of a render (`cekirdek-mimari.md` §8.1): the same scene on the
/// same record gives the same bits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RenderRecord {
    /// This engine.
    pub engine: String,
    /// The GPU API layer.
    pub wgpu: String,
    /// The vector rasterizer.
    pub vector: String,
    /// What happens to a path's overlapping subpaths before the rasterizer sees them
    /// (ADR 0063).
    pub overlaps: String,
    /// How coverage is sampled and resolved (ADR 0069).
    pub antialiasing: String,
    /// What a shader node gives a code-backed primitive's WGSL and takes back (ADR 0071).
    pub shaders: String,
    /// The shaper and glyph outline reader.
    pub text: String,
    /// The JavaScript engine code-backed primitives run in: it decides their layers' values
    /// (ADR 0045).
    pub code: String,
    /// The film's shutter: `closed`, or its angle (ADR 0070, 0095).
    pub shutter: String,
    /// The film's grain: `none`, or its σ, its seed and the model (ADR 0049, 0095).
    pub grain: String,
    /// The font files the frame sets text in, with their axis values.
    pub fonts: Vec<FontUse>,
    /// The GPU backend: Metal, Vulkan, DX12.
    pub backend: String,
    /// The adapter's name.
    pub adapter: String,
    /// PCI vendor id, or the backend's own.
    pub vendor: u32,
    /// PCI device id, or the backend's own.
    pub device: u32,
    /// Discrete, integrated, CPU…
    pub device_type: String,
    /// The driver's name.
    pub driver: String,
    /// The driver's version and build. Metal reports neither; there the OS build is the
    /// driver.
    pub driver_info: String,
    /// The operating system and architecture the engine was built for.
    pub os: String,
    /// The OS release and build it runs on (ADR 0050): Metal's driver.
    pub os_build: String,
    /// The compositor's working space (ADR 0031).
    pub working_space: String,
    /// The still format (ADR 0032).
    pub output: String,
}

impl RenderRecord {
    /// As pretty JSON, keys in byte order.
    ///
    /// # Errors
    ///
    /// A driver string the document's text rules refuse.
    pub fn to_json(&self) -> Result<String, RenderError> {
        atelier_doc::to_value(self)
            .map(|v| atelier_doc::encode_pretty(&v))
            .map_err(|e| RenderError::new(RenderCode::Output, format!("render record: {e:?}")))
    }
}

/// A rendered frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The compositor's frame: linear premultiplied RGBA f32, rows top to bottom.
    pub linear: Vec<f32>,
    /// After the output transform: sRGB-encoded straight RGBA f32, before quantization.
    pub encoded: Vec<f32>,
}

impl Frame {
    /// Quantized to 16 bits per channel, RGB (ADR 0032): `⌊v · 65535 + ½⌋` on `[0, 1]`, with
    /// only IEEE-exact operations so the CPU adds no platform dependence. The canvas always
    /// has a ground, so the frame is opaque and alpha is not kept.
    #[must_use]
    pub fn rgb16(&self) -> Vec<u16> {
        self.encoded
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .map(quantize)
            .collect()
    }

    /// The codes as RGBA16 texels: the samples of [`Frame::rgb16`] with a full alpha channel
    /// after each pixel, rows top to bottom, so a texture can hold them (ADR 0068).
    #[must_use]
    pub fn rgba16(&self) -> Vec<u16> {
        self.encoded
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [quantize(p[0]), quantize(p[1]), quantize(p[2]), u16::MAX])
            .collect()
    }

    /// The codes in an `Rgba16Uint` texture on `gpu`, bit for bit: what a viewer loads
    /// (ADR 0068). Read back with [`Gpu::read_rgba16`], the texels are [`Frame::rgba16`] and
    /// their RGB hashes to [`Frame::hash`].
    ///
    /// # Errors
    ///
    /// The frame is larger than the device's textures go.
    pub fn texture(&self, gpu: &Gpu) -> Result<wgpu::Texture, RenderError> {
        gpu.texture_rgba16(self.width, self.height, &self.rgba16())
    }

    /// The frame as a 16-bit RGB PNG with an sRGB chunk; fixed compression and filter, so the
    /// same frame gives the same bytes.
    ///
    /// # Errors
    ///
    /// The encoder failed.
    pub fn png(&self) -> Result<Vec<u8>, RenderError> {
        let failed =
            |e: png::EncodingError| RenderError::new(RenderCode::Output, format!("png: {e}"));
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Sixteen);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        encoder.set_compression(png::Compression::Balanced);
        encoder.set_filter(png::Filter::Paeth);
        let mut writer = encoder.write_header().map_err(failed)?;
        let samples: Vec<u8> = self.rgb16().iter().flat_map(|s| s.to_be_bytes()).collect();
        writer.write_image_data(&samples).map_err(failed)?;
        writer.finish().map_err(failed)?;
        Ok(out)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to [0, 65535.5); truncation of a non-negative value is floor"
)]
fn quantize(v: f32) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16
}

/// A device, its vector backend and the compositor.
pub struct Renderer {
    gpu: Gpu,
    vector: Box<dyn VectorBackend>,
    compositor: Compositor,
}

impl fmt::Debug for Renderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Renderer")
            .field("adapter", &self.gpu.info.name)
            .field("vector", &self.vector.name())
            .finish_non_exhaustive()
    }
}

impl Renderer {
    /// A fresh device with Vello.
    ///
    /// # Errors
    ///
    /// No adapter, no device, or Vello could not start on it.
    pub fn new() -> Result<Renderer, RenderError> {
        let gpu = Gpu::new()?;
        let vello = Vello::new(&gpu).map_err(|e| RenderError::new(RenderCode::Backend, e.0))?;
        Ok(Renderer::with_backend(gpu, Box::new(vello)))
    }

    /// A renderer on `gpu` with another vector backend behind the same trait.
    #[must_use]
    pub fn with_backend(gpu: Gpu, vector: Box<dyn VectorBackend>) -> Renderer {
        let compositor = Compositor::new(&gpu);
        Renderer {
            gpu,
            vector,
            compositor,
        }
    }

    /// The device the frames are rendered on. A viewer presents them on the same device
    /// (ADR 0068); the device and queue clone cheaply and cross threads.
    #[must_use]
    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// Renders a graph.
    ///
    /// # Errors
    ///
    /// The vector backend or the readback failed.
    pub fn render(&mut self, graph: &RenderGraph) -> Result<Frame, RenderError> {
        let back = self
            .compositor
            .run(&self.gpu, self.vector.as_mut(), graph)?;
        Ok(Frame {
            width: graph.width,
            height: graph.height,
            linear: back.linear,
            encoded: back.encoded,
        })
    }

    /// The determinism constants of a render of `graph` on this renderer.
    #[must_use]
    pub fn record(&self, graph: &RenderGraph) -> RenderRecord {
        let info = &self.gpu.info;
        RenderRecord {
            engine: ENGINE.into(),
            wgpu: format!("wgpu {WGPU_VERSION}"),
            vector: self.vector.name(),
            overlaps: UNION.into(),
            antialiasing: ANTIALIASING.into(),
            shaders: atelier_eval::SHADER_ABI.into(),
            text: atelier_text::SHAPER.into(),
            code: atelier_eval::CODE_ENGINE.into(),
            shutter: shutter(graph.shutter_mdeg),
            grain: graph.grain.as_ref().map_or_else(
                || "none".into(),
                |g| {
                    format!(
                        "σ {} 8-bit luma codes (limited range) on mid gray, seed {}: {GRAIN_MODEL}",
                        thousandths(g.sigma_milli),
                        g.seed
                    )
                },
            ),
            fonts: graph.fonts.clone(),
            backend: format!("{:?}", info.backend),
            adapter: info.name.clone(),
            vendor: info.vendor,
            device: info.device,
            device_type: format!("{:?}", info.device_type),
            driver: info.driver.clone(),
            driver_info: info.driver_info.clone(),
            os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
            os_build: os_build(),
            working_space: "linear sRGB/Rec.709 primaries, f32, premultiplied".into(),
            output: "PNG, RGB 16-bit, sRGB".into(),
        }
    }
}

/// The record's shutter: `closed`, or the angle in degrees, centered on the frame.
fn shutter(mdeg: u32) -> String {
    if mdeg == 0 {
        "closed".into()
    } else {
        format!("{}°, centered on the frame", thousandths(i64::from(mdeg)))
    }
}

/// `n` thousandths as a decimal with three places: 180000 → `180.000`.
fn thousandths(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let n = n.unsigned_abs();
    format!("{sign}{}.{:03}", n / 1000, n % 1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_writes_the_shutter_and_grain_values_exactly() {
        assert_eq!(shutter(0), "closed");
        assert_eq!(shutter(180_000), "180.000°, centered on the frame");
        assert_eq!(shutter(172_800), "172.800°, centered on the frame");
        assert_eq!(thousandths(770), "0.770");
        assert_eq!(thousandths(3800), "3.800");
    }

    #[test]
    fn quantization_rounds_to_the_nearest_code() {
        assert_eq!(quantize(0.0), 0);
        assert_eq!(quantize(1.0), 65535);
        assert_eq!(quantize(-0.5), 0);
        assert_eq!(quantize(1.5), 65535);
        assert_eq!(quantize(0.5 / 65535.0), 1);
        assert_eq!(quantize(0.49 / 65535.0), 0);
    }

    #[test]
    fn the_graph_packs_as_many_slots_as_the_abi_takes() {
        assert_eq!(SHADER_SLOTS, 32);
        assert!(atelier_eval::SHADER_ABI.contains("array<vec4<f32>, 32>"));
    }

    #[test]
    fn pinned_versions_match_the_workspace() {
        let manifest = include_str!("../../../Cargo.toml");
        assert!(manifest.contains(&format!("vello = \"={VELLO_VERSION}\"")));
        assert!(manifest.contains(&format!("wgpu = \"={WGPU_VERSION}\"")));
        assert!(manifest.contains(&format!(
            "i_overlay = {{ version = \"={I_OVERLAY_VERSION}\""
        )));
        assert!(UNION.contains(&format!("i_overlay {I_OVERLAY_VERSION}")));
        assert!(UNION.contains(&format!("{GRID_BITS}-bit grid")));
    }

    #[test]
    fn the_record_names_the_final_supersampling() {
        let f = FINAL_SUPERSAMPLE.factor;
        assert!(ANTIALIASING.contains(&format!("{f}×{f} samples per pixel")));
    }
}
