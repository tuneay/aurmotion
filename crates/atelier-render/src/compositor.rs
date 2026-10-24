//! The linear float compositor on wgpu (ADR 0031): the frame is premultiplied RGBA f32 in a
//! storage buffer; each composite node is one source-over dispatch; the output transform
//! encodes to sRGB in a last dispatch. Every pixel is computed independently, without atomics,
//! so the result depends only on the inputs and the backend.

use std::collections::BTreeMap;
use std::sync::mpsc;

use wgpu::util::DeviceExt;

use crate::gpu::Gpu;
use crate::graph::{NodeId, Op, RenderGraph};
use crate::vector::{Coverage, VectorBackend};
use crate::{RenderCode, RenderError};

const WORKGROUP: u32 = 8;

/// The compositor's two pipelines.
#[derive(Debug)]
pub(crate) struct Compositor {
    over: wgpu::ComputePipeline,
    encode: wgpu::ComputePipeline,
    /// Bound where a composite has no coverage; never read.
    empty: wgpu::TextureView,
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
        let mut coverage: BTreeMap<&NodeId, Coverage> = BTreeMap::new();
        for node in &graph.nodes {
            if let Op::Vector { drawn, .. } = &node.op {
                let c = backend
                    .coverage(gpu, drawn, w, h)
                    .map_err(|e| RenderError::new(RenderCode::Backend, e.0))?;
                coverage.insert(&node.id, c);
            }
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

    /// One source-over dispatch per composite node, in order.
    fn composites(
        &self,
        gpu: &Gpu,
        graph: &RenderGraph,
        coverage: &BTreeMap<&NodeId, Coverage>,
        frame: &wgpu::Buffer,
        commands: &mut wgpu::CommandEncoder,
        groups: (u32, u32),
    ) -> Result<(), RenderError> {
        let (w, h) = (graph.width, graph.height);
        for node in &graph.nodes {
            let Op::Composite {
                color,
                coverage: id,
            } = &node.op
            else {
                continue;
            };
            let view = match id {
                Some(id) => Some(
                    coverage
                        .get(id)
                        .ok_or_else(|| {
                            RenderError::new(
                                RenderCode::Graph,
                                format!("{} reads no node {id}", node.id),
                            )
                        })?
                        .texture
                        .create_view(&wgpu::TextureViewDescriptor::default()),
                ),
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

fn entry(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

fn dispatch(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::ComputePipeline,
    bind: &wgpu::BindGroup,
    (x, y): (u32, u32),
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: None,
        timestamp_writes: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind, &[]);
    pass.dispatch_workgroups(x, y, 1);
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
