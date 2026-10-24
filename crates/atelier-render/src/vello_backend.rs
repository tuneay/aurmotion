//! Vello behind [`VectorBackend`] (ADR 0004): analytic area coverage, white on transparent.

use std::num::NonZeroUsize;

use vello::kurbo::{Affine, BezPath, Point};
use vello::peniko::{Color, Fill as Rule};
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, Scene};

use crate::gpu::Gpu;
use crate::vector::{BackendError, Coverage, Fill, FillRule, PathEl, VectorBackend};

/// The Vello version the workspace pins; `Cargo.toml` and this must agree (a test checks).
pub const VELLO_VERSION: &str = "0.11.0";

/// Vello on the compositor's device.
pub struct Vello {
    renderer: Renderer,
}

impl std::fmt::Debug for Vello {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Vello")
    }
}

impl Vello {
    /// A renderer with area antialiasing only, its shaders compiled on one thread.
    ///
    /// # Errors
    ///
    /// Vello could not build its pipelines on this device.
    pub fn new(gpu: &Gpu) -> Result<Vello, BackendError> {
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
        Ok(Vello { renderer })
    }
}

impl VectorBackend for Vello {
    fn name(&self) -> &'static str {
        "vello 0.11.0"
    }

    fn coverage(
        &mut self,
        gpu: &Gpu,
        fills: &[Fill],
        width: u32,
        height: u32,
    ) -> Result<Coverage, BackendError> {
        let mut scene = Scene::new();
        for fill in fills {
            let rule = match fill.rule {
                FillRule::NonZero => Rule::NonZero,
                FillRule::EvenOdd => Rule::EvenOdd,
            };
            scene.fill(rule, Affine::IDENTITY, Color::WHITE, None, &bez(&fill.path));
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
