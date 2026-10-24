//! The presenter (ADR 0068, ADR 0072): one wgpu pipeline that draws the canvas and the timeline
//! into a target, the drawable in the app or an offscreen texture in the tests. Solid rounded
//! quads carry the sheet's edge, the ground, the ruler, the clips and the playhead; the film's
//! frame is loaded texel for texel from its `Rgba16Uint` texture at a whole-number scale; text
//! and icons come as premultiplied overlay textures; the Kutup gradient (in Oklab), the popover
//! shadow, the entry curve's segments, keyframe diamonds and the checker ground are their own
//! kinds of quad. The frame's codes are not touched on the way.

use std::sync::mpsc;

use wgpu::util::DeviceExt as _;

use crate::layout::{PxRect, Scale};

/// The size of one [`Quad`] as `present.wgsl` reads it.
const QUAD_BYTES: usize = 80;

/// What a quad draws; the numbers are `present.wgsl`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Kind {
    /// A rounded rectangle in one color.
    Solid = 0,
    /// The film's frame.
    Frame = 1,
    /// An overlay texture: text or an icon.
    Overlay = 2,
    /// A two-stop gradient interpolated in Oklab.
    Gradient = 3,
    /// A rounded box blurred by a Gaussian.
    Shadow = 4,
    /// A line segment with round ends.
    Segment = 5,
    /// A square turned 45°.
    Diamond = 6,
    /// A checkerboard of two colors.
    Checker = 7,
    /// An overlay's coverage filled with a gradient.
    GradientIcon = 8,
}

/// One instance of the pipeline, [`QUAD_BYTES`] as `present.wgsl` reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    /// x, y, width, height in device pixels.
    pub rect: [f32; 4],
    /// Frame: texel origin and the frame's extent. Overlay: texel origin. Gradient: the line it
    /// runs along. Shadow: sigma. Checker: cell side and origin.
    pub uv: [f32; 4],
    /// Premultiplied, sRGB-encoded; a gradient's start in Oklab and its alpha.
    pub color: [f32; 4],
    /// A gradient's end, a shadow's casting box, a segment's ends, the checker's second color.
    pub extra: [f32; 4],
    /// Corner radius in device pixels; a segment's half width; a diamond's half diagonal.
    pub radius: f32,
    /// What it draws.
    pub kind: u32,
    /// Pixels a texel while `down <= 1`.
    pub up: u32,
    /// Texels a pixel, averaged, while above 1.
    pub down: u32,
}

/// A quad's texel origin or extent, from pixels.
#[expect(
    clippy::cast_precision_loss,
    reason = "device pixel coordinates stay far below 2^24"
)]
fn px(v: i64) -> f32 {
    v as f32
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "device pixel coordinates and colors lose nothing a display shows"
)]
fn f(v: f64) -> f32 {
    v as f32
}

/// A token color in Oklab with its alpha times `opacity`: what a gradient stop is.
#[must_use]
pub fn oklab(color: atelier_tokens::Oklch, opacity: f64) -> [f32; 4] {
    let (l, c, h) = (
        f64::from(color.l),
        f64::from(color.c),
        f64::from(color.h).to_radians(),
    );
    [
        f(l),
        f(c * h.cos()),
        f(c * h.sin()),
        f(f64::from(color.alpha) * opacity),
    ]
}

impl Quad {
    /// A solid quad over `rect`, premultiplied `color`, corners `radius` pixels.
    #[must_use]
    pub fn solid(rect: PxRect, color: [f32; 4], radius: f32) -> Quad {
        Quad {
            rect: [px(rect.x), px(rect.y), px(rect.w), px(rect.h)],
            uv: [0.0; 4],
            color,
            extra: [0.0; 4],
            radius,
            kind: Kind::Solid as u32,
            up: 1,
            down: 1,
        }
    }

    /// The outline of `rect`, `width` pixels thick, inside it, corners `radius`.
    #[must_use]
    pub fn ring(rect: PxRect, color: [f32; 4], radius: f32, width: f32) -> Quad {
        Quad {
            extra: [width, 0.0, 0.0, 0.0],
            ..Quad::solid(rect, color, radius)
        }
    }

    /// A gradient over `rect`, corners `radius`, from `start` at `from` to `end` at `to`
    /// (device pixels; the stops are [`oklab`]'s), clamped beyond them.
    #[must_use]
    pub fn gradient(
        rect: PxRect,
        start: [f32; 4],
        end: [f32; 4],
        from: [f64; 2],
        to: [f64; 2],
        radius: f32,
    ) -> Quad {
        Quad {
            uv: [f(from[0]), f(from[1]), f(to[0]), f(to[1])],
            color: start,
            extra: end,
            kind: Kind::Gradient as u32,
            ..Quad::solid(rect, [0.0; 4], radius)
        }
    }

    /// The shadow of `box_` (device pixels, corners `radius`) blurred by `sigma`, in `color`:
    /// the quad covers the box grown by three sigmas.
    #[must_use]
    pub fn shadow(box_: [f64; 4], radius: f32, sigma: f64, color: [f32; 4]) -> Quad {
        let reach = (3.0 * sigma).ceil() + 1.0;
        let x = (box_[0] - reach).floor();
        let y = (box_[1] - reach).floor();
        let rect = PxRect {
            x: crate::draw::px(x),
            y: crate::draw::px(y),
            w: crate::draw::px((box_[0] + box_[2] + reach).ceil() - x),
            h: crate::draw::px((box_[1] + box_[3] + reach).ceil() - y),
        };
        Quad {
            uv: [f(sigma), 0.0, 0.0, 0.0],
            extra: [f(box_[0]), f(box_[1]), f(box_[2]), f(box_[3])],
            kind: Kind::Shadow as u32,
            ..Quad::solid(rect, color, radius)
        }
    }

    /// A segment from `a` to `b` (device pixels), `width` wide with round ends.
    #[must_use]
    pub fn segment(from: [f64; 2], to: [f64; 2], width: f64, color: [f32; 4]) -> Quad {
        let reach = width / 2.0 + 1.0;
        let left = (from[0].min(to[0]) - reach).floor();
        let top = (from[1].min(to[1]) - reach).floor();
        let rect = PxRect {
            x: crate::draw::px(left),
            y: crate::draw::px(top),
            w: crate::draw::px((from[0].max(to[0]) + reach).ceil() - left),
            h: crate::draw::px((from[1].max(to[1]) + reach).ceil() - top),
        };
        Quad {
            extra: [f(from[0]), f(from[1]), f(to[0]), f(to[1])],
            kind: Kind::Segment as u32,
            ..Quad::solid(rect, color, f(width / 2.0))
        }
    }

    /// A square of side `side` turned 45° about `center` (device pixels).
    #[must_use]
    pub fn diamond(center: [f64; 2], side: f64, color: [f32; 4]) -> Quad {
        let half = side / std::f64::consts::SQRT_2;
        // One pixel of reach beyond the corners for the edge's ramp; the shader measures from
        // the quad's middle, so the quad is centered on `center` exactly.
        let reach = half + 1.0;
        Quad {
            rect: [
                f(center[0] - reach),
                f(center[1] - reach),
                f(2.0 * reach),
                f(2.0 * reach),
            ],
            kind: Kind::Diamond as u32,
            radius: f(half),
            ..Quad::solid(
                PxRect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                },
                color,
                0.0,
            )
        }
    }

    /// A checkerboard over `rect`: cells `cell` pixels square from `origin`, `light` on even
    /// cells, `dark` on odd ones.
    #[must_use]
    pub fn checker(
        rect: PxRect,
        cell: f64,
        origin: [f64; 2],
        light: [f32; 4],
        dark: [f32; 4],
        radius: f32,
    ) -> Quad {
        Quad {
            uv: [f(cell), f(origin[0]), f(origin[1]), 0.0],
            extra: dark,
            kind: Kind::Checker as u32,
            ..Quad::solid(rect, light, radius)
        }
    }

    /// An overlay's coverage over `rect` filled with a gradient from `start` at `from` to `end`
    /// at `to`: the director's sparkle while it works.
    #[must_use]
    pub fn gradient_icon(
        rect: PxRect,
        start: [f32; 4],
        end: [f32; 4],
        from: [f64; 2],
        to: [f64; 2],
    ) -> Quad {
        Quad {
            kind: Kind::GradientIcon as u32,
            ..Quad::gradient(rect, start, end, from, to, 0.0)
        }
    }

    /// The film's `frame_w × frame_h` frame over `rect` at `scale`, corners `radius` pixels: at
    /// a whole number up each texel's codes over `n × n` pixels; otherwise each pixel averages
    /// its footprint of `frame_w / rect.w × frame_h / rect.h` texels (`n × n` at a whole number
    /// down) by area, in linear light.
    #[must_use]
    pub fn frame(rect: PxRect, scale: Scale, frame_w: u32, frame_h: u32, radius: f32) -> Quad {
        let (up, down, texels) = match scale {
            Scale::Up(n) => (n.max(1), 1, [0.0, 0.0]),
            Scale::Down(n) => {
                let n = n.max(1);
                (0, n, [px(i64::from(n)), px(i64::from(n))])
            }
            Scale::Ratio(_) => (
                0,
                0,
                [
                    px(i64::from(frame_w)) / px(rect.w.max(1)),
                    px(i64::from(frame_h)) / px(rect.h.max(1)),
                ],
            ),
        };
        Quad {
            rect: [px(rect.x), px(rect.y), px(rect.w), px(rect.h)],
            uv: [0.0, 0.0, px(i64::from(frame_w)), px(i64::from(frame_h))],
            color: [1.0; 4],
            extra: [texels[0], texels[1], 0.0, 0.0],
            radius,
            kind: Kind::Frame as u32,
            up,
            down,
        }
    }

    /// An overlay texture's texels from `(u, v)` over `rect`, one texel a pixel.
    #[must_use]
    pub fn overlay(rect: PxRect, u: i64, v: i64) -> Quad {
        Quad {
            rect: [px(rect.x), px(rect.y), px(rect.w), px(rect.h)],
            uv: [px(u), px(v), 0.0, 0.0],
            color: [1.0; 4],
            extra: [0.0; 4],
            radius: 0.0,
            kind: Kind::Overlay as u32,
            up: 1,
            down: 1,
        }
    }

    fn bytes(&self) -> [u8; QUAD_BYTES] {
        let mut out = [0u8; QUAD_BYTES];
        let floats = self
            .rect
            .iter()
            .chain(&self.uv)
            .chain(&self.color)
            .chain(&self.extra);
        for (i, f) in floats.enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&f.to_le_bytes());
        }
        out[64..68].copy_from_slice(&self.radius.to_le_bytes());
        out[68..72].copy_from_slice(&self.kind.to_le_bytes());
        out[72..76].copy_from_slice(&self.up.to_le_bytes());
        out[76..80].copy_from_slice(&self.down.to_le_bytes());
        out
    }
}

/// Quads drawn with one frame texture and one overlay texture bound; either may be absent.
pub struct Batch<'a> {
    /// The film's `Rgba16Uint` frame, for frame quads.
    pub frame: Option<&'a wgpu::Texture>,
    /// A premultiplied `Rgba8Unorm` overlay, for overlay and gradient icon quads.
    pub overlay: Option<&'a wgpu::Texture>,
    /// The quads, in paint order.
    pub quads: Vec<Quad>,
    /// Pixels outside this rectangle are not drawn: the canvas clips the film and what is on
    /// it when the sheet is larger than the canvas.
    pub clip: Option<PxRect>,
}

impl<'a> Batch<'a> {
    /// Quads with nothing bound and no clip.
    #[must_use]
    pub fn of(quads: Vec<Quad>) -> Batch<'a> {
        Batch {
            frame: None,
            overlay: None,
            quads,
            clip: None,
        }
    }
}

/// The pipeline and what it binds when a batch brings no texture.
pub struct Presenter {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    no_frame: wgpu::TextureView,
    no_overlay: wgpu::TextureView,
    format: wgpu::TextureFormat,
}

impl Presenter {
    /// A presenter drawing into `format` targets.
    #[must_use]
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Presenter {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("present"),
            source: wgpu::ShaderSource::Wgsl(include_str!("present.wgsl").into()),
        });
        let layout = bind_group_layout(device);
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("present"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("present"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..wgpu::PrimitiveState::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let one = |label, format| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: 1,
                        height: 1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        Presenter {
            pipeline,
            layout,
            no_frame: one("no frame", wgpu::TextureFormat::Rgba16Uint),
            no_overlay: one("no overlay", wgpu::TextureFormat::Rgba8Unorm),
            format,
        }
    }

    /// The target format this presenter draws into.
    #[must_use]
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// An overlay texture: `width × height` premultiplied RGBA8 texels, rows top to bottom.
    #[must_use]
    pub fn overlay_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> wgpu::Texture {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("overlay"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            texture.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            size,
        );
        texture
    }

    /// Draws `batches` in order into `target`, `size` pixels, over `clear`, and submits.
    pub fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: &wgpu::TextureView,
        size: (u32, u32),
        clear: wgpu::Color,
        batches: &[Batch<'_>],
    ) {
        let mut globals = Vec::with_capacity(16);
        for v in [size.0, size.1, 0, 0] {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a target's side in pixels stays far below 2^24"
            )]
            globals.extend_from_slice(&(v as f32).to_le_bytes());
        }
        let globals = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("globals"),
            contents: &globals,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let mut bytes = Vec::new();
        let mut ranges = Vec::with_capacity(batches.len());
        for batch in batches {
            let start = bytes.len() / QUAD_BYTES;
            for quad in &batch.quads {
                bytes.extend_from_slice(&quad.bytes());
            }
            ranges.push(start..bytes.len() / QUAD_BYTES);
        }
        if bytes.is_empty() {
            // A storage binding cannot be empty; one unused quad keeps the layout valid.
            bytes.extend_from_slice(&[0u8; QUAD_BYTES]);
        }
        let quads = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quads"),
            contents: &bytes,
            usage: wgpu::BufferUsages::STORAGE,
        });
        let groups = self.groups(device, &globals, &quads, batches);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("present"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("present"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..wgpu::RenderPassDescriptor::default()
            });
            pass.set_pipeline(&self.pipeline);
            for ((group, range), batch) in groups.iter().zip(&ranges).zip(batches) {
                if range.is_empty() {
                    continue;
                }
                let clip = scissor(batch.clip, size);
                let Some((x, y, w, h)) = clip else {
                    continue;
                };
                pass.set_scissor_rect(x, y, w, h);
                pass.set_bind_group(0, group, &[]);
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "instance counts stay far below 2^32"
                )]
                pass.draw(0..4, range.start as u32..range.end as u32);
            }
        }
        queue.submit([encoder.finish()]);
    }

    /// One bind group a batch: the globals, the quads and the batch's textures (or the blank
    /// ones).
    fn groups(
        &self,
        device: &wgpu::Device,
        globals: &wgpu::Buffer,
        quads: &wgpu::Buffer,
        batches: &[Batch<'_>],
    ) -> Vec<wgpu::BindGroup> {
        let views: Vec<(Option<wgpu::TextureView>, Option<wgpu::TextureView>)> = batches
            .iter()
            .map(|b| {
                let view =
                    |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
                (b.frame.map(view), b.overlay.map(view))
            })
            .collect();
        views
            .iter()
            .map(|(frame, overlay)| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("present"),
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: globals.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: quads.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::TextureView(
                                frame.as_ref().unwrap_or(&self.no_frame),
                            ),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(
                                overlay.as_ref().unwrap_or(&self.no_overlay),
                            ),
                        },
                    ],
                })
            })
            .collect()
    }
}

/// A batch's clip as a scissor rectangle inside the target; the whole target without a clip,
/// `None` when nothing of it is inside.
fn scissor(clip: Option<PxRect>, size: (u32, u32)) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = (i64::from(size.0), i64::from(size.1));
    let r = clip.unwrap_or(PxRect { x: 0, y: 0, w, h });
    let x0 = r.x.clamp(0, w);
    let y0 = r.y.clamp(0, h);
    let x1 = (r.x + r.w).clamp(0, w);
    let y1 = (r.y + r.h).clamp(0, h);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let u = |v: i64| u32::try_from(v).unwrap_or(0);
    Some((u(x0), u(y0), u(x1 - x0), u(y1 - y0)))
}

/// The bindings: globals, the quads, the frame and the overlay.
fn bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("present"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Uint,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    })
}

/// An offscreen `format` target `width × height`, drawable and readable: the tests' and the
/// measurements' stand-in for the window's drawable.
#[must_use]
pub fn offscreen(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// The bytes of a four-byte-a-pixel texture (`Bgra8Unorm`, `Rgba8Unorm`), rows top to bottom:
/// what the drawable shows, for the tests and the measurements.
///
/// # Errors
///
/// The format is not four bytes a pixel, or the copy could not be read.
pub fn read_rgba8(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Result<Vec<u8>, String> {
    if texture.format().block_copy_size(None) != Some(4) {
        return Err(format!("{:?} is not four bytes a pixel", texture.format()));
    }
    let (width, height) = (texture.width(), texture.height());
    let row = width * 4;
    let padded =
        row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("read target"),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("read target"),
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(height),
            },
        },
        texture.size(),
    );
    queue.submit([encoder.finish()]);
    let (tx, rx) = mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |r| {
        // The receiver outlives the poll below; a closed channel cannot happen.
        let _ = tx.send(r);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|e| format!("poll: {e}"))?;
    rx.recv()
        .map_err(|e| format!("map: {e}"))?
        .map_err(|e| format!("map: {e}"))?;
    let bytes = {
        let mapped = buffer
            .get_mapped_range(..)
            .map_err(|e| format!("map: {e}"))?;
        mapped
            .chunks_exact(padded as usize)
            .flat_map(|line| line[..row as usize].iter().copied())
            .collect()
    };
    buffer.unmap();
    Ok(bytes)
}

/// The 8-bit code a drawable shows for a 16-bit code: the nearest, as the GPU rounds a unorm.
#[must_use]
pub fn to_8bit(code: u16) -> u8 {
    // 65535 = 255 · 257: no 16-bit code lands exactly halfway between two 8-bit codes.
    u8::try_from((u32::from(code) * 255 + 32_767) / 65_535).unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use atelier_render::Gpu;

    #[test]
    fn eight_bit_codes_are_the_nearest() {
        assert_eq!(to_8bit(0), 0);
        assert_eq!(to_8bit(65_535), 255);
        assert_eq!(to_8bit(257), 1);
        assert_eq!(to_8bit(128), 0);
        assert_eq!(to_8bit(129), 1);
        assert_eq!(to_8bit(32_767), 127);
        assert_eq!(to_8bit(32_768), 128);
    }

    #[test]
    fn quads_pack_as_the_shader_reads_them() {
        let q = Quad::frame(
            PxRect {
                x: 3,
                y: 4,
                w: 5,
                h: 6,
            },
            Scale::Down(3),
            15,
            18,
            2.5,
        );
        let b = q.bytes();
        assert_eq!(f32::from_le_bytes([b[0], b[1], b[2], b[3]]), 3.0);
        assert_eq!(f32::from_le_bytes([b[24], b[25], b[26], b[27]]), 15.0);
        assert_eq!(f32::from_le_bytes([b[64], b[65], b[66], b[67]]), 2.5);
        assert_eq!(f32::from_le_bytes([b[48], b[49], b[50], b[51]]), 3.0);
        assert_eq!(u32::from_le_bytes([b[68], b[69], b[70], b[71]]), 1);
        assert_eq!(u32::from_le_bytes([b[72], b[73], b[74], b[75]]), 0);
        assert_eq!(u32::from_le_bytes([b[76], b[77], b[78], b[79]]), 3);
        let s = Quad::segment([1.0, 2.0], [5.0, 2.0], 3.0, [1.0; 4]).bytes();
        assert_eq!(f32::from_le_bytes([s[48], s[49], s[50], s[51]]), 1.0);
        assert_eq!(f32::from_le_bytes([s[56], s[57], s[58], s[59]]), 5.0);
        assert_eq!(u32::from_le_bytes([s[68], s[69], s[70], s[71]]), 5);
        assert_eq!(scissor(None, (8, 4)), Some((0, 0, 8, 4)));
        assert_eq!(
            scissor(
                Some(PxRect {
                    x: -2,
                    y: 1,
                    w: 5,
                    h: 9
                }),
                (8, 4)
            ),
            Some((0, 1, 3, 3))
        );
        assert_eq!(
            scissor(
                Some(PxRect {
                    x: 9,
                    y: 0,
                    w: 5,
                    h: 9
                }),
                (8, 4)
            ),
            None
        );
    }

    /// The marks of ADR 0072, drawn into an `Rgba8Unorm` target: the gradient's ends are its
    /// stops' sRGB codes and its middle is the Oklab midpoint, not the sRGB one; a crisp shadow
    /// is its box; a blurred one falls off away from the box; a diamond covers its center and
    /// not the square's corner; a segment covers its axis and not beyond its width; the checker
    /// alternates; a batch's clip keeps its quads inside it.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::too_many_lines,
        reason = "pixel coordinates and 8-bit codes, as the drawing's own names; every kind"
    )]
    fn the_new_kinds_draw_what_they_say() {
        let gpu = Gpu::new().unwrap();
        let presenter = Presenter::new(&gpu.device, wgpu::TextureFormat::Rgba8Unorm);
        let (w, h) = (64, 48);
        let target = offscreen(&gpu.device, wgpu::TextureFormat::Rgba8Unorm, w, h);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let start = atelier_tokens::DARK.ai_start;
        let end = atelier_tokens::DARK.ai_end;
        let row = |y| PxRect {
            x: 0,
            y,
            w: 64,
            h: 4,
        };
        let batches = [
            Batch::of(vec![
                Quad::gradient(
                    row(0),
                    oklab(start, 1.0),
                    oklab(end, 1.0),
                    [0.5, 0.0],
                    [63.5, 0.0],
                    0.0,
                ),
                Quad::shadow([8.0, 8.0, 8.0, 8.0], 0.0, 0.0, [1.0, 1.0, 1.0, 1.0]),
                Quad::shadow([40.0, 8.0, 8.0, 8.0], 0.0, 3.0, [1.0, 1.0, 1.0, 1.0]),
                Quad::diamond([12.0, 30.0], 8.0, [1.0, 0.0, 0.0, 1.0]),
                Quad::segment([24.0, 30.5], [40.0, 30.5], 3.0, [0.0, 1.0, 0.0, 1.0]),
                Quad::ring(
                    PxRect {
                        x: 30,
                        y: 36,
                        w: 8,
                        h: 8,
                    },
                    [1.0, 1.0, 0.0, 1.0],
                    0.0,
                    2.0,
                ),
                Quad::checker(
                    PxRect {
                        x: 48,
                        y: 24,
                        w: 16,
                        h: 8,
                    },
                    4.0,
                    [48.0, 24.0],
                    [1.0, 1.0, 1.0, 1.0],
                    [0.0, 0.0, 0.0, 1.0],
                    0.0,
                ),
            ]),
            Batch {
                clip: Some(PxRect {
                    x: 0,
                    y: 40,
                    w: 10,
                    h: 8,
                }),
                ..Batch::of(vec![Quad::solid(
                    PxRect {
                        x: 0,
                        y: 40,
                        w: 64,
                        h: 8,
                    },
                    [0.0, 0.0, 1.0, 1.0],
                    0.0,
                )])
            },
        ];
        presenter.draw(
            &gpu.device,
            &gpu.queue,
            &view,
            (w, h),
            wgpu::Color::TRANSPARENT,
            &batches,
        );
        let out = read_rgba8(&gpu.device, &gpu.queue, &target).unwrap();
        let at = |x: usize, y: usize| {
            let i = (y * w as usize + x) * 4;
            [out[i], out[i + 1], out[i + 2], out[i + 3]]
        };
        let code = |v: f64| (v * 255.0).round() as u8;
        let srgb = |c: atelier_tokens::Oklch| {
            let [r, g, b] = c.to_srgb();
            [code(r), code(g), code(b), 255]
        };
        let near =
            |a: [u8; 4], b: [u8; 4], tol: u8| a.iter().zip(&b).all(|(x, y)| x.abs_diff(*y) <= tol);
        assert!(
            near(at(0, 1), srgb(start), 1),
            "{:?} vs {:?}",
            at(0, 1),
            srgb(start)
        );
        assert!(
            near(at(63, 1), srgb(end), 1),
            "{:?} vs {:?}",
            at(63, 1),
            srgb(end)
        );
        // The Oklab midpoint of the two stops.
        let mid = {
            let (a, b) = (oklab(start, 1.0), oklab(end, 1.0));
            let m: Vec<f64> = (0..3).map(|i| f64::from(a[i] + b[i]) / 2.0).collect();
            let (l, aa, bb) = (m[0], m[1], m[2]);
            let c = (aa * aa + bb * bb).sqrt();
            let hue = bb.atan2(aa).to_degrees().rem_euclid(360.0);
            #[expect(clippy::cast_possible_truncation, reason = "token-sized values")]
            srgb(atelier_tokens::Oklch::new(
                l as f32, c as f32, hue as f32, 1.0,
            ))
        };
        assert!(near(at(32, 1), mid, 2), "{:?} vs {mid:?}", at(32, 1));
        assert_eq!(at(10, 10), [255, 255, 255, 255], "inside the crisp box");
        assert_eq!(at(17, 10)[3], 0, "outside the crisp box");
        let blurred_in = at(44, 12)[3];
        let blurred_edge = at(48, 12)[3];
        let blurred_out = at(52, 12)[3];
        assert!(
            blurred_in > blurred_edge && blurred_edge > blurred_out,
            "{blurred_in} {blurred_edge} {blurred_out}"
        );
        assert_eq!(at(12, 30), [255, 0, 0, 255], "the diamond's center");
        assert_eq!(
            at(8, 26)[3],
            0,
            "the square's corner is outside the diamond"
        );
        assert_eq!(at(32, 30)[1], 255, "on the segment");
        assert_eq!(at(32, 33)[3], 0, "beyond its width");
        assert_eq!(at(49, 25), [255, 255, 255, 255]);
        assert_eq!(at(53, 25), [0, 0, 0, 255]);
        assert_eq!(at(53, 29), [255, 255, 255, 255]);
        assert_eq!(at(30, 36), [255, 255, 0, 255], "the ring's edge");
        assert_eq!(at(31, 41), [255, 255, 0, 255]);
        assert_eq!(at(33, 39)[3], 0, "the ring's hole");
        assert_eq!(at(5, 44), [0, 0, 255, 255], "inside the clip");
        assert_eq!(at(20, 44), [0, 0, 0, 0], "outside the clip");
    }

    /// A solid quad covers exactly its pixels; a frame quad at one to one shows each texel's
    /// nearest 8-bit code; at 2× every texel is a 2 × 2 block; at a third every pixel is the
    /// linear-light mean of the texels under it, the edge's partial block included; at a ratio
    /// a pixel inside one texel is that texel, one across two weighs each by its area.
    #[test]
    #[expect(clippy::too_many_lines, reason = "one scene, five checks")]
    fn the_presenter_draws_solids_and_frames_pixel_for_pixel() {
        let gpu = Gpu::new().unwrap();
        let presenter = Presenter::new(&gpu.device, wgpu::TextureFormat::Rgba8Unorm);
        let target = offscreen(&gpu.device, wgpu::TextureFormat::Rgba8Unorm, 12, 8);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        // A 3 × 2 frame: distinct codes, one of them 65535 and one 0.
        let texels: Vec<u16> = [
            [65_535, 0, 32_768],
            [257, 514, 771],
            [1000, 2000, 3000],
            [40_000, 50_000, 60_000],
            [128, 129, 130],
            [65_534, 65_533, 65_532],
        ]
        .iter()
        .flat_map(|p| [p[0], p[1], p[2], u16::MAX])
        .collect();
        let frame = gpu.texture_rgba16(3, 2, &texels).unwrap();
        let batches = [
            Batch {
                frame: None,
                overlay: None,
                clip: None,
                quads: vec![Quad::solid(
                    PxRect {
                        x: 0,
                        y: 6,
                        w: 12,
                        h: 2,
                    },
                    [0.0, 1.0, 0.0, 1.0],
                    0.0,
                )],
            },
            Batch {
                frame: Some(&frame),
                overlay: None,
                clip: None,
                quads: vec![
                    Quad::frame(
                        PxRect {
                            x: 0,
                            y: 0,
                            w: 3,
                            h: 2,
                        },
                        Scale::Up(1),
                        3,
                        2,
                        0.0,
                    ),
                    Quad::frame(
                        PxRect {
                            x: 4,
                            y: 0,
                            w: 6,
                            h: 4,
                        },
                        Scale::Up(2),
                        3,
                        2,
                        0.0,
                    ),
                    Quad::frame(
                        PxRect {
                            x: 0,
                            y: 3,
                            w: 1,
                            h: 1,
                        },
                        Scale::Down(3),
                        3,
                        2,
                        0.0,
                    ),
                    // 5 × 2 pixels for 3 × 2 texels: 0.6 texels a pixel across, one down.
                    Quad::frame(
                        PxRect {
                            x: 6,
                            y: 4,
                            w: 5,
                            h: 2,
                        },
                        Scale::Ratio(5.0 / 3.0),
                        3,
                        2,
                        0.0,
                    ),
                ],
            },
        ];
        presenter.draw(
            &gpu.device,
            &gpu.queue,
            &view,
            (12, 8),
            wgpu::Color::TRANSPARENT,
            &batches,
        );
        let out = read_rgba8(&gpu.device, &gpu.queue, &target).unwrap();
        let at = |x: usize, y: usize| &out[(y * 12 + x) * 4..(y * 12 + x) * 4 + 4];
        for (i, t) in texels.chunks(4).enumerate() {
            let (x, y) = (i % 3, i / 3);
            let want = [to_8bit(t[0]), to_8bit(t[1]), to_8bit(t[2]), 255];
            assert_eq!(at(x, y), want, "texel {x},{y} at one to one");
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                assert_eq!(at(4 + 2 * x + dx, 2 * y + dy), want, "texel {x},{y} at 2×");
            }
        }
        // Texels weighed in linear light, the mean encoded again, as an 8-bit code.
        let linear = |code: u16| {
            let c = f64::from(code) / 65_535.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let encoded = |l: f64| {
            let c = if l <= 0.003_130_8 {
                l * 12.92
            } else {
                1.055 * l.powf(1.0 / 2.4) - 0.055
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a code in 0..=255"
            )]
            let m = (c * 255.0).round() as u8;
            m
        };
        let weighed = |weights: &[(usize, f64)], c: usize| {
            let total: f64 = weights.iter().map(|w| w.1).sum();
            encoded(
                weights
                    .iter()
                    .map(|&(i, w)| linear(texels[i * 4 + c]) * w)
                    .sum::<f64>()
                    / total,
            )
        };
        let near = |got: &[u8], weights: &[(usize, f64)], what: &str| {
            for (c, &g) in got.iter().take(3).enumerate() {
                let want = weighed(weights, c);
                assert!(g.abs_diff(want) <= 1, "{what}, channel {c}: {g} vs {want}");
            }
        };
        // A third: the one pixel averages all six texels (two rows, three columns).
        let all: Vec<(usize, f64)> = (0..6).map(|i| (i, 1.0)).collect();
        near(at(0, 3), &all, "a third");
        // The ratio: the first pixel is inside texel 0; the second covers 0.4 of it and 0.2 of
        // texel 1; the second row is texels 3 and 4.
        near(at(6, 4), &[(0, 1.0)], "inside one texel");
        near(at(7, 4), &[(0, 0.4), (1, 0.2)], "across two texels");
        near(at(7, 5), &[(3, 0.4), (4, 0.2)], "the second row");
        assert_eq!(at(0, 6), [0, 255, 0, 255]);
        assert_eq!(at(11, 7), [0, 255, 0, 255]);
        assert_eq!(at(3, 0), [0, 0, 0, 0]);
        assert_eq!(at(10, 0), [0, 0, 0, 0]);
        assert_eq!(at(0, 5), [0, 0, 0, 0]);
    }
}
