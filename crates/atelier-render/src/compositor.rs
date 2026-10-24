//! The linear float compositor on wgpu (ADR 0031): the frame is premultiplied RGBA f32 in a
//! storage buffer; each composite node is one source-over dispatch; the output transform
//! encodes to sRGB in a last dispatch. A supersampled vector node is drawn at its factor and
//! resolved to one f32 coverage per pixel first (ADR 0069). Every pixel is computed
//! independently, without atomics, so the result depends only on the inputs and the backend.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::mpsc;

use wgpu::util::DeviceExt;

use crate::gpu::Gpu;
use crate::graph::{NodeId, Op, RenderGraph};
use crate::resolve::{self, Resolver, dispatch, entry, settle};
use crate::vector::{Fill, VectorBackend};
use crate::{RenderCode, RenderError};

const WORKGROUP: u32 = 8;

/// The compositor's pipelines.
#[derive(Debug)]
pub(crate) struct Compositor {
    over: wgpu::ComputePipeline,
    encode: wgpu::ComputePipeline,
    resolver: Resolver,
    /// Shader nodes' pipelines by their program's BLAKE3 (ADR 0071): compiled once a renderer.
    shaders: RefCell<BTreeMap<[u8; 32], wgpu::ComputePipeline>>,
    /// Bound where a composite has no coverage; never read.
    empty: wgpu::TextureView,
}

/// A vector node's coverage: the rasterizer's own, or resolved from its samples.
enum Mask {
    Texture(wgpu::Texture),
    Resolved(wgpu::Buffer),
}

/// The frame as the GPU left it.
pub(crate) struct Readback {
    pub(crate) linear: Vec<f32>,
    pub(crate) encoded: Vec<f32>,
}

impl Compositor {
    pub(crate) fn new(gpu: &Gpu) -> Compositor {
        let pipeline = |source: &str, entry: &str| {
            let module = gpu
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(entry),
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                });
            gpu.device
                .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some(entry),
                    layout: None,
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    cache: None,
                })
        };
        let empty = gpu
            .device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("no coverage"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        Compositor {
            over: pipeline(include_str!("composite.wgsl"), "over"),
            encode: pipeline(include_str!("encode.wgsl"), "encode"),
            resolver: Resolver::new(gpu),
            shaders: RefCell::new(BTreeMap::new()),
            empty,
        }
    }

    /// Runs the graph: every vector node through `backend`, then the composites in order, the
    /// output transform, and a readback of both buffers.
    pub(crate) fn run(
        &self,
        gpu: &Gpu,
        backend: &mut dyn VectorBackend,
        graph: &RenderGraph,
    ) -> Result<Readback, RenderError> {
        let (w, h) = (graph.width, graph.height);
        let mut coverage: BTreeMap<&NodeId, Mask> = BTreeMap::new();
        let backend_failed = |e: crate::BackendError| RenderError::new(RenderCode::Backend, e.0);
        for node in &graph.nodes {
            let Op::Vector {
                drawn,
                supersample,
                moments,
                ..
            } = &node.op
            else {
                continue;
            };
            let mask = if supersample.is_none() && moments.is_empty() {
                Mask::Texture(
                    backend
                        .coverage(gpu, drawn, w, h)
                        .map_err(backend_failed)?
                        .texture,
                )
            } else {
                Mask::Resolved(self.resolved(gpu, backend, node, (w, h))?)
            };
            coverage.insert(&node.id, mask);
        }
        let size = u64::from(w) * u64::from(h) * 16;
        let storage = |label| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            })
        };
        // wgpu zero-initializes buffers: the frame starts transparent black.
        let (frame, encoded) = (storage("frame"), storage("encoded"));
        let groups = (w.div_ceil(WORKGROUP), h.div_ceil(WORKGROUP));
        let mut commands = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        self.composites(gpu, graph, &coverage, &frame, &mut commands, groups)?;
        let mut dims = Vec::with_capacity(16);
        for v in [w, h, 0, 0] {
            dims.extend_from_slice(&v.to_le_bytes());
        }
        let uniform = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("size"),
                contents: &dims,
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("encode"),
            layout: &self.encode.get_bind_group_layout(0),
            entries: &[
                entry(0, uniform.as_entire_binding()),
                entry(1, frame.as_entire_binding()),
                entry(2, encoded.as_entire_binding()),
            ],
        });
        dispatch(&mut commands, &self.encode, &bind, groups);
        let staging = |label| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let (read_frame, read_encoded) = (staging("read frame"), staging("read encoded"));
        commands.copy_buffer_to_buffer(&frame, 0, &read_frame, 0, size);
        commands.copy_buffer_to_buffer(&encoded, 0, &read_encoded, 0, size);
        gpu.queue.submit([commands.finish()]);
        Ok(Readback {
            linear: read(gpu, &read_frame)?,
            encoded: read(gpu, &read_encoded)?,
        })
    }

    /// A supersampled vector node's coverage, resolved to one f32 per pixel (ADR 0069): the
    /// frame's own instant at weight 1, or each instant under the shutter at its share, summed
    /// in order (ADR 0070).
    fn resolved(
        &self,
        gpu: &Gpu,
        backend: &mut dyn VectorBackend,
        node: &crate::graph::Node,
        (w, h): (u32, u32),
    ) -> Result<wgpu::Buffer, RenderError> {
        let Op::Vector {
            drawn,
            supersample,
            moments,
            ..
        } = &node.op
        else {
            return Err(RenderError::new(
                RenderCode::Graph,
                format!("{} is not a vector node", node.id),
            ));
        };
        let backend_failed = |e: crate::BackendError| RenderError::new(RenderCode::Backend, e.0);
        let (factor, taps) = resolve::resolution(*supersample);
        let (sw, sh) = (w * factor, h * factor);
        let side = gpu.device.limits().max_texture_dimension_2d;
        if sw > side {
            return Err(RenderError::new(
                RenderCode::Backend,
                format!(
                    "{}: {sw} samples across, the device's textures stop at {side}",
                    node.id
                ),
            ));
        }
        let resolved = Resolver::buffer(gpu, (w, h));
        let rows = Resolver::rows(gpu, (w, h), factor);
        let band = backend.max_rows(sw).min(side).max(16);
        let instants: Vec<(&[Fill], f32)> = if moments.is_empty() {
            vec![(drawn.as_slice(), 1.0)]
        } else {
            moments
                .iter()
                .map(|m| (m.drawn.as_slice(), m.weight))
                .collect()
        };
        for (i, (drawn, weight)) in instants.into_iter().enumerate() {
            // The samples in bands the backend can draw at once, each band's lines moved up to
            // its first row; scaling by a power of two and moving by whole pixels are exact, so
            // every band sees the same lines.
            let k = f64::from(factor);
            let mut first = 0;
            while first < sh {
                let height = band.min(sh - first);
                let up = f64::from(first);
                let scaled: Vec<Fill> = drawn
                    .iter()
                    .map(|f| Fill {
                        path: f
                            .path
                            .iter()
                            .map(|el| el.map(|p| [k * p[0], k * p[1] - up]))
                            .collect(),
                        rule: f.rule,
                    })
                    .collect();
                let samples = backend
                    .coverage(gpu, &scaled, sw, height)
                    .map_err(backend_failed)?;
                self.resolver
                    .across(gpu, &samples.texture, (w, h), (factor, &taps), &rows, first);
                drop(samples);
                settle(gpu)?;
                first += height;
            }
            self.resolver.down(
                gpu,
                (w, h),
                (factor, &taps),
                &rows,
                (&resolved, weight, i > 0),
            );
        }
        Ok(resolved)
    }

    /// A shader node (ADR 0071): its program, compiled once, run over the frame with the ABI's
    /// inputs; it composites what it returns itself.
    fn shade(
        &self,
        gpu: &Gpu,
        op: &Op,
        frame: &wgpu::Buffer,
        commands: &mut wgpu::CommandEncoder,
        (w, h): (u32, u32),
        groups: (u32, u32),
    ) {
        let Op::Shader {
            program,
            values,
            seed,
            seconds,
            opacity,
        } = op
        else {
            return;
        };
        let id = *blake3::hash(program.as_bytes()).as_bytes();
        let mut shaders = self.shaders.borrow_mut();
        let pipeline = shaders.entry(id).or_insert_with(|| {
            let module = gpu
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("shader node"),
                    source: wgpu::ShaderSource::Wgsl(program.as_str().into()),
                });
            gpu.device
                .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some("shader node"),
                    layout: None,
                    module: &module,
                    entry_point: Some("atelier_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    cache: None,
                })
        });
        #[expect(clippy::cast_precision_loss, reason = "canvas sides far below 2^24")]
        let size = [w as f32, h as f32];
        let mut input = Vec::with_capacity(32 + 16 * values.len());
        for v in [size[0], size[1], *seconds] {
            input.extend_from_slice(&v.to_le_bytes());
        }
        input.extend_from_slice(&seed.to_le_bytes());
        input.extend_from_slice(&opacity.to_le_bytes());
        for v in [w, h, 0] {
            input.extend_from_slice(&v.to_le_bytes());
        }
        for v in values.iter().flatten() {
            input.extend_from_slice(&v.to_le_bytes());
        }
        let uniform = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("shader input"),
                contents: &input,
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shader node"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                entry(0, uniform.as_entire_binding()),
                entry(1, frame.as_entire_binding()),
            ],
        });
        dispatch(commands, pipeline, &bind, groups);
    }

    /// One source-over dispatch per composite node, in order.
    fn composites(
        &self,
        gpu: &Gpu,
        graph: &RenderGraph,
        coverage: &BTreeMap<&NodeId, Mask>,
        frame: &wgpu::Buffer,
        commands: &mut wgpu::CommandEncoder,
        groups: (u32, u32),
    ) -> Result<(), RenderError> {
        let (w, h) = (graph.width, graph.height);
        for node in &graph.nodes {
            if let Op::Shader { .. } = &node.op {
                self.shade(gpu, &node.op, frame, commands, (w, h), groups);
                continue;
            }
            let Op::Composite {
                color,
                coverage: id,
            } = &node.op
            else {
                continue;
            };
            let mask = match id {
                Some(id) => Some(coverage.get(id).ok_or_else(|| {
                    RenderError::new(RenderCode::Graph, format!("{} reads no node {id}", node.id))
                })?),
                None => None,
            };
            let mut op = Vec::with_capacity(32);
            for c in color {
                op.extend_from_slice(&c.to_le_bytes());
            }
            for v in [w, h, u32::from(id.is_some()), 0] {
                op.extend_from_slice(&v.to_le_bytes());
            }
            let uniform = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("op"),
                    contents: &op,
                    usage: wgpu::BufferUsages::UNIFORM,
                });
            if let Some(Mask::Resolved(cover)) = mask {
                let over = self.resolver.over();
                let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(node.id.as_str()),
                    layout: &over.get_bind_group_layout(0),
                    entries: &[
                        entry(6, uniform.as_entire_binding()),
                        entry(7, frame.as_entire_binding()),
                        entry(8, cover.as_entire_binding()),
                    ],
                });
                dispatch(commands, over, &bind, groups);
                continue;
            }
            let view = match mask {
                Some(Mask::Texture(t)) => {
                    Some(t.create_view(&wgpu::TextureViewDescriptor::default()))
                }
                _ => None,
            };
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(node.id.as_str()),
                layout: &self.over.get_bind_group_layout(0),
                entries: &[
                    entry(0, uniform.as_entire_binding()),
                    entry(1, frame.as_entire_binding()),
                    entry(
                        2,
                        wgpu::BindingResource::TextureView(view.as_ref().unwrap_or(&self.empty)),
                    ),
                ],
            });
            dispatch(commands, &self.over, &bind, groups);
        }
        Ok(())
    }
}

fn read(gpu: &Gpu, buffer: &wgpu::Buffer) -> Result<Vec<f32>, RenderError> {
    let failed = |e: String| RenderError::new(RenderCode::Readback, e);
    let (tx, rx) = mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |r| {
        // The receiver outlives the poll below; a closed channel cannot happen.
        let _ = tx.send(r);
    });
    gpu.device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|e| failed(format!("poll: {e}")))?;
    rx.recv()
        .map_err(|e| failed(format!("map: {e}")))?
        .map_err(|e| failed(format!("map: {e}")))?;
    let floats = buffer
        .get_mapped_range(..)
        .map_err(|e| failed(format!("map: {e}")))?
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    buffer.unmap();
    Ok(floats)
}
