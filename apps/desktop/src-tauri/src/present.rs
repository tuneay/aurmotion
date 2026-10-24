//! The presenter (ADR 0068): one wgpu pipeline that draws the canvas and the timeline into a
//! target, the drawable in the app or an offscreen texture in the tests. Solid rounded quads
//! carry the sheet's edge, the ground, the ruler and the playhead; the film's frame is loaded
//! texel for texel from its `Rgba16Uint` texture at a whole-number scale; text and icons come
//! as premultiplied overlay textures. The frame's codes are not touched on the way.

use std::sync::mpsc;

use wgpu::util::DeviceExt as _;

use crate::layout::{PxRect, Scale};

/// One instance of the pipeline, 64 bytes as `present.wgsl` reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    /// x, y, width, height in device pixels.
    pub rect: [f32; 4],
    /// Frame: texel origin and the frame's extent. Overlay: texel origin.
    pub uv: [f32; 4],
    /// Premultiplied, sRGB-encoded.
    pub color: [f32; 4],
    /// Corner radius in device pixels.
    pub radius: f32,
    /// 0 solid, 1 frame, 2 overlay.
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

impl Quad {
    /// A solid quad over `rect`, premultiplied `color`, corners `radius` pixels.
    #[must_use]
    pub fn solid(rect: PxRect, color: [f32; 4], radius: f32) -> Quad {
        Quad {
            rect: [px(rect.x), px(rect.y), px(rect.w), px(rect.h)],
            uv: [0.0; 4],
            color,
            radius,
            kind: 0,
            up: 1,
            down: 1,
        }
    }

    /// The film's `frame_w × frame_h` frame over `rect` at `scale`, corners `radius` pixels.
    #[must_use]
    pub fn frame(rect: PxRect, scale: Scale, frame_w: u32, frame_h: u32, radius: f32) -> Quad {
        let (up, down) = match scale {
            Scale::Up(n) => (n.max(1), 1),
            Scale::Down(n) => (1, n.max(2)),
        };
        Quad {
            rect: [px(rect.x), px(rect.y), px(rect.w), px(rect.h)],
            uv: [0.0, 0.0, px(i64::from(frame_w)), px(i64::from(frame_h))],
            color: [1.0; 4],
            radius,
            kind: 1,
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
            radius: 0.0,
            kind: 2,
            up: 1,
            down: 1,
        }
    }

    fn bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        let floats = self.rect.iter().chain(&self.uv).chain(&self.color);
        for (i, f) in floats.enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&f.to_le_bytes());
        }
        out[48..52].copy_from_slice(&self.radius.to_le_bytes());
        out[52..56].copy_from_slice(&self.kind.to_le_bytes());
        out[56..60].copy_from_slice(&self.up.to_le_bytes());
        out[60..64].copy_from_slice(&self.down.to_le_bytes());
        out
    }
}

/// Quads drawn with one frame texture and one overlay texture bound; either may be absent.
pub struct Batch<'a> {
    /// The film's `Rgba16Uint` frame, for `kind` 1 quads.
    pub frame: Option<&'a wgpu::Texture>,
    /// A premultiplied `Rgba8Unorm` overlay, for `kind` 2 quads.
    pub overlay: Option<&'a wgpu::Texture>,
    /// The quads, in paint order.
    pub quads: Vec<Quad>,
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
            let start = bytes.len() / 64;
            for quad in &batch.quads {
                bytes.extend_from_slice(&quad.bytes());
            }
            ranges.push(start..bytes.len() / 64);
        }
        if bytes.is_empty() {
            // A storage binding cannot be empty; one unused quad keeps the layout valid.
            bytes.extend_from_slice(&[0u8; 64]);
        }
        let quads = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quads"),
            contents: &bytes,
            usage: wgpu::BufferUsages::STORAGE,
        });
        let views: Vec<(Option<wgpu::TextureView>, Option<wgpu::TextureView>)> = batches
            .iter()
            .map(|b| {
                let view =
                    |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
                (b.frame.map(view), b.overlay.map(view))
            })
            .collect();
        let groups: Vec<wgpu::BindGroup> = views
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
            .collect();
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
            for (group, range) in groups.iter().zip(&ranges) {
                if range.is_empty() {
                    continue;
                }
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
        assert_eq!(f32::from_le_bytes([b[48], b[49], b[50], b[51]]), 2.5);
        assert_eq!(u32::from_le_bytes([b[52], b[53], b[54], b[55]]), 1);
        assert_eq!(u32::from_le_bytes([b[56], b[57], b[58], b[59]]), 1);
        assert_eq!(u32::from_le_bytes([b[60], b[61], b[62], b[63]]), 3);
    }

    /// A solid quad covers exactly its pixels; a frame quad at one to one shows each texel's
    /// nearest 8-bit code; at 2× every texel is a 2 × 2 block; at a third every pixel is the
    /// mean of the texels under it, the edge's partial block included.
    #[test]
    #[expect(clippy::too_many_lines, reason = "one scene, four checks")]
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
        // A third: the one pixel averages all six texels (two rows, three columns).
        let mean = |c: usize| {
            let sum: u32 = texels.chunks(4).map(|t| u32::from(t[c])).sum();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a mean of 8-bit codes"
            )]
            let m = (f64::from(sum) / 6.0 / 65_535.0 * 255.0).round() as u8;
            m
        };
        let down = at(0, 3);
        for (c, &got) in down.iter().take(3).enumerate() {
            assert!(
                got.abs_diff(mean(c)) <= 1,
                "channel {c}: {got} vs {}",
                mean(c)
            );
        }
        assert_eq!(at(0, 6), [0, 255, 0, 255]);
        assert_eq!(at(11, 7), [0, 255, 0, 255]);
        assert_eq!(at(3, 0), [0, 0, 0, 0]);
        assert_eq!(at(10, 0), [0, 0, 0, 0]);
        assert_eq!(at(0, 5), [0, 0, 0, 0]);
    }
}
