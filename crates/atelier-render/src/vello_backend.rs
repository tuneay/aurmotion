//! Vello behind [`VectorBackend`] (ADR 0004): analytic area coverage of lines, white on
//! transparent. Curves reach it flattened on the CPU (ADR 0060); its own flattening stays
//! behind [`Vello::with_flattening`] for measurement. Its fine shader is patched twice, in
//! `vendor/vello_shaders` (ADR 0039, ADR 0060).

use std::borrow::Cow;
use std::num::NonZeroUsize;

use vello::kurbo::{Affine, BezPath, Point};
use vello::peniko::{Color, Fill as Rule};
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, Scene};

use crate::flatten::{self, line_count};
use crate::gpu::Gpu;
use crate::vector::{BackendError, Coverage, Fill, FillRule, PathEl, VectorBackend};

/// The Vello version the workspace pins; `Cargo.toml` and this must agree (a test checks).
pub const VELLO_VERSION: &str = "0.11.0";

/// How many lines, and how many per-tile segments, one Vello render holds:
/// `vello_encoding::BufferSizes::new` sizes `lines`, `seg_counts` and `segments` at `1 << 21`
/// each, a hand-picked constant. Past it Vello's stages flag a failure and the fine stage draws
/// nothing, silently; the backend refuses such a coverage instead (a test pins the number).
pub const VELLO_CAPACITY: u64 = 1 << 21;

/// How many 16 × 16 tiles one Vello render may have. `coarse.wgsl` starts every tile's command
/// list at `tile × 64` in a `ptcl` buffer of `1 << 23` words (`BufferSizes::new`), and lists
/// that outgrow their 64 words take more from what is left. Past `1 << 17` tiles the start alone
/// overruns it and Vello draws garbage that differs from render to render (measured: a 4K sheet
/// at 4 × 4 samples, 518 400 tiles); half of it keeps the other half for the lists that grow.
/// A 1080p sheet at 4 × 4 (129 600 tiles, 94 208 words left to grow in) drew the same bits
/// three times in one render, but not the bits it draws in bands; the banded frame is the one
/// the edge gate measured. Bands keep every render within half the buffer.
pub const VELLO_TILES: u64 = 1 << 16;

/// Vello on the compositor's device.
pub struct Vello {
    renderer: Renderer,
    /// Curves are flattened on the CPU within this many px before Vello sees them; `None`
    /// leaves them to Vello's shader and its fixed quarter pixel.
    flatten: Option<f64>,
}

impl std::fmt::Debug for Vello {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vello")
            .field("flatten", &self.flatten)
            .finish_non_exhaustive()
    }
}

impl Vello {
    /// The renderer that ships: area antialiasing only, shaders compiled on one thread, curves
    /// flattened on the CPU within [`flatten::TOLERANCE`].
    ///
    /// # Errors
    ///
    /// Vello could not build its pipelines on this device.
    pub fn new(gpu: &Gpu) -> Result<Vello, BackendError> {
        Vello::with_flattening(gpu, Some(flatten::TOLERANCE))
    }

    /// As [`Vello::new`], but with curves flattened on the CPU within `tolerance` px, or with
    /// `None` by Vello's shader: the measurement's knob (ADR 0060).
    ///
    /// # Errors
    ///
    /// Vello could not build its pipelines on this device.
    pub fn with_flattening(gpu: &Gpu, tolerance: Option<f64>) -> Result<Vello, BackendError> {
        let renderer = Renderer::new(
            &gpu.device,
            RendererOptions {
                use_cpu: false,
                antialiasing_support: AaSupport::area_only(),
                num_init_threads: NonZeroUsize::new(1),
                pipeline_cache: None,
            },
        )
        .map_err(|e| BackendError(format!("vello: {e}")))?;
        Ok(Vello {
            renderer,
            flatten: tolerance,
        })
    }
}

impl VectorBackend for Vello {
    fn name(&self) -> String {
        match self.flatten {
            None => format!("vello {VELLO_VERSION}"),
            Some(t) => format!("vello {VELLO_VERSION}, curves flattened on the CPU within {t} px"),
        }
    }

    fn max_rows(&self, width: u32) -> u32 {
        let across = u64::from(width.div_ceil(16)).max(1);
        u32::try_from((VELLO_TILES / across).max(1) * 16).unwrap_or(u32::MAX)
    }

    fn coverage(
        &mut self,
        gpu: &Gpu,
        fills: &[Fill],
        width: u32,
        height: u32,
    ) -> Result<Coverage, BackendError> {
        let tiles = u64::from(width.div_ceil(16)) * u64::from(height.div_ceil(16));
        if tiles > VELLO_TILES {
            return Err(BackendError(format!(
                "vello: a {width}×{height} target is {tiles} tiles, one render holds {VELLO_TILES}"
            )));
        }
        if let Some(tolerance) = self.flatten {
            let lines: u64 = fills.iter().map(|f| line_count(&f.path, tolerance)).sum();
            if lines > VELLO_CAPACITY {
                return Err(BackendError(format!(
                    "vello: {lines} lines in one coverage, its buffer holds {VELLO_CAPACITY}"
                )));
            }
        }
        let mut scene = Scene::new();
        let mut crossings = 0u64;
        for fill in fills {
            let rule = match fill.rule {
                FillRule::NonZero => Rule::NonZero,
                FillRule::EvenOdd => Rule::EvenOdd,
            };
            let path = match self.flatten {
                Some(tolerance) => Cow::Owned(flatten::flatten(&fill.path, tolerance)),
                None => Cow::Borrowed(&fill.path[..]),
            };
            if self.flatten.is_some() {
                crossings += tile_crossings(&path);
            }
            scene.fill(rule, Affine::IDENTITY, Color::WHITE, None, &bez(&path));
        }
        if crossings > VELLO_CAPACITY {
            return Err(BackendError(format!(
                "vello: {crossings} per-tile segments in one coverage, its buffer holds \
                 {VELLO_CAPACITY}"
            )));
        }
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("coverage"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.renderer
            .render_to_texture(
                &gpu.device,
                &gpu.queue,
                &scene,
                &view,
                &RenderParams {
                    base_color: Color::TRANSPARENT,
                    width,
                    height,
                    antialiasing_method: AaConfig::Area,
                },
            )
            .map_err(|e| BackendError(format!("vello: {e}")))?;
        Ok(Coverage { texture })
    }
}

/// The per-tile segments Vello's `path_count` allots a flattened path's lines, counted as it
/// counts them (`span` in `path_count.wgsl`, 16 px tiles, f32), the line that closes an open
/// subpath included. Never short: zero-length lines Vello drops count too.
#[expect(
    clippy::float_cmp,
    reason = "a subpath is closed unless it ends exactly at its start"
)]
fn tile_crossings(path: &[PathEl]) -> u64 {
    let span = |a: f32, b: f32| (a.max(b).ceil() - a.min(b).floor()).max(1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "tile spans are small non-negative integers; the points are Vello's f32"
    )]
    let count = |p0: [f64; 2], p1: [f64; 2]| {
        let [x0, y0, x1, y1] = [p0[0], p0[1], p1[0], p1[1]].map(|v| v as f32 * (1.0 / 16.0));
        (span(x0, x1) - 1.0 + span(y0, y1)) as u64
    };
    let (mut start, mut at) = ([0.0; 2], [0.0; 2]);
    let mut open = false;
    let mut n = 0u64;
    for el in path {
        match *el {
            PathEl::MoveTo(p) => {
                if open && at != start {
                    n += count(at, start);
                }
                (start, at, open) = (p, p, true);
            }
            PathEl::LineTo(p) => {
                n += count(at, p);
                at = p;
            }
            PathEl::QuadTo(_, p) | PathEl::CubicTo(_, _, p) => {
                // Not flattened: Vello's own chords, at least the chord of the endpoints.
                n += count(at, p);
                at = p;
            }
            PathEl::Close => {
                n += count(at, start);
                at = start;
            }
        }
    }
    if open && at != start {
        n += count(at, start);
    }
    n
}

fn bez(path: &[PathEl]) -> BezPath {
    let p = |q: [f64; 2]| Point::new(q[0], q[1]);
    let mut b = BezPath::new();
    for el in path {
        match *el {
            PathEl::MoveTo(a) => b.move_to(p(a)),
            PathEl::LineTo(a) => b.line_to(p(a)),
            PathEl::QuadTo(c, a) => b.quad_to(p(c), p(a)),
            PathEl::CubicTo(c1, c2, a) => b.curve_to(p(c1), p(c2), p(a)),
            PathEl::Close => b.close_path(),
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use vello::low_level::vello_encoding::{BufferSizes, Layout, WorkgroupCounts};

    use super::*;

    #[test]
    fn the_pinned_capacity_is_vellos() {
        let sizes = BufferSizes::new(&Layout::default(), &WorkgroupCounts::default());
        assert_eq!(u64::from(sizes.lines.len()), VELLO_CAPACITY);
        assert_eq!(u64::from(sizes.seg_counts.len()), VELLO_CAPACITY);
        assert_eq!(u64::from(sizes.segments.len()), VELLO_CAPACITY);
    }

    #[test]
    fn tile_crossings_count_as_path_count_does() {
        // A line inside one tile is one segment, and the open subpath's closing line another.
        // Across a tile's right edge: two, `(span_x − 1) + span_y`; a diagonal across two
        // columns and two rows touches three tiles. A closed subpath gets no second close.
        let inside = [PathEl::MoveTo([1.0, 1.0]), PathEl::LineTo([10.0, 10.0])];
        assert_eq!(tile_crossings(&inside), 1 + 1);
        let across = [
            PathEl::MoveTo([1.0, 1.0]),
            PathEl::LineTo([20.0, 1.0]),
            PathEl::Close,
        ];
        assert_eq!(tile_crossings(&across), 2 + 2);
        let diagonal = [PathEl::MoveTo([1.0, 1.0]), PathEl::LineTo([20.0, 20.0])];
        assert_eq!(tile_crossings(&diagonal), 3 + 3);
    }
}
