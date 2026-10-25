//! The linear float compositor on wgpu (ADR 0031): the frame is premultiplied RGBA f32 in a
//! storage buffer; each composite node is one source-over dispatch; the output transform
//! encodes to sRGB in a last dispatch. A supersampled vector node is drawn at its factor and
//! resolved to one f32 coverage per pixel first (ADR 0069); so is a blurred one, then blurred
//! along rows and down columns, and one a mask reads (ADR 0084). A group draws onto a fresh
//! frame and merges onto the one below it under its mask. The film's grain, if it has one, is
//! one dispatch over the frame before the output transform (ADR 0095). Every pixel is computed
//! independently, without atomics, so the result depends only on the inputs and the backend.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc;

use wgpu::util::DeviceExt;

use crate::gpu::Gpu;
use crate::graph::{Layering, Node, NodeId, Op, RenderGraph};
use crate::resolve::{self, Resolver, dispatch, entry, settle};
use crate::vector::{Fill, VectorBackend};
use crate::{RenderCode, RenderError, exact};

const WORKGROUP: u32 = 8;

/// The compositor's pipelines.
#[derive(Debug)]
pub(crate) struct Compositor {
    over: wgpu::ComputePipeline,
    encode: wgpu::ComputePipeline,
    /// The film's grain (ADR 0095).
    grain: wgpu::ComputePipeline,
    resolver: Resolver,
    /// A blur's passes (ADR 0084).
    blur: wgpu::ComputePipeline,
    /// Source-over with a mask's coverage.
    over_masked: wgpu::ComputePipeline,
    /// A group's frame onto the one below it.
    merge: wgpu::ComputePipeline,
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
            grain: pipeline(include_str!("grain.wgsl"), "film_grain"),
            resolver: Resolver::new(gpu),
            blur: pipeline(include_str!("layers.wgsl"), "blur"),
            over_masked: pipeline(include_str!("layers.wgsl"), "over_masked"),
            merge: pipeline(include_str!("layers.wgsl"), "merge"),
            shaders: RefCell::new(BTreeMap::new()),
            empty,
        }
    }

    /// Runs the graph: every vector node through `backend`, then the composites in order, the
    /// film's grain, the output transform, and a readback of both buffers.
    pub(crate) fn run(
        &self,
        gpu: &Gpu,
        backend: &mut dyn VectorBackend,
        graph: &RenderGraph,
    ) -> Result<Readback, RenderError> {
        let (w, h) = (graph.width, graph.height);
        let mut coverage: BTreeMap<&NodeId, Mask> = BTreeMap::new();
        let backend_failed = |e: crate::BackendError| RenderError::new(RenderCode::Backend, e.0);
        // A masked composite and a merge read their coverages as f32 buffers.
        let mut buffered: BTreeSet<&NodeId> = BTreeSet::new();
        for node in &graph.nodes {
            if let Op::Composite {
                coverage,
                mask: Some(mask),
                ..
            } = &node.op
            {
                buffered.insert(mask);
                buffered.extend(coverage);
            }
        }
        for node in &graph.nodes {
            let Op::Vector {
                drawn,
                supersample,
                moments,
                blur,
                ..
            } = &node.op
            else {
                continue;
            };
            let mask = if supersample.is_none()
                && moments.is_empty()
                && *blur == 0.0
                && !buffered.contains(&node.id)
            {
                Mask::Texture(
                    backend
                        .coverage(gpu, drawn, w, h)
                        .map_err(backend_failed)?
                        .texture,
                )
            } else {
                let resolved = self.resolved(gpu, backend, node, (w, h))?;
                if *blur > 0.0 {
                    Mask::Resolved(self.blurred(gpu, &resolved, *blur, (w, h))?)
                } else {
                    Mask::Resolved(resolved)
                }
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
        if let Some(grain) = &graph.grain {
            self.grained(gpu, grain, &frame, &mut commands, (w, h), groups);
        }
        let mut dims = Vec::with_capacity(16);
        for v in [w, h, 0, 0] {
            dims.extend_from_slice(&v.to_le_bytes());
        }
        let uniform = uniform(gpu, "size", &dims);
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
        node: &Node,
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

    /// The film's grain over the whole frame, in place (ADR 0095).
    fn grained(
        &self,
        gpu: &Gpu,
        grain: &atelier_eval::Grain,
        frame: &wgpu::Buffer,
        commands: &mut wgpu::CommandEncoder,
        (w, h): (u32, u32),
        groups: (u32, u32),
    ) {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "f32 is the working precision"
        )]
        let sigma = grain.codes as f32;
        let mut input = Vec::with_capacity(16);
        for v in [w, h, grain.frame_seed] {
            input.extend_from_slice(&v.to_le_bytes());
        }
        input.extend_from_slice(&sigma.to_le_bytes());
        let input = uniform(gpu, "grain", &input);
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("grain"),
            layout: &self.grain.get_bind_group_layout(0),
            entries: &[
                entry(0, input.as_entire_binding()),
                entry(1, frame.as_entire_binding()),
            ],
        });
        dispatch(commands, &self.grain, &bind, groups);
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
            place,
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
        let mut input = Vec::with_capacity(48 + 16 * values.len());
        for v in [size[0], size[1], *seconds] {
            input.extend_from_slice(&v.to_le_bytes());
        }
        input.extend_from_slice(&seed.to_le_bytes());
        input.extend_from_slice(&opacity.to_le_bytes());
        for v in [w, h, 0] {
            input.extend_from_slice(&v.to_le_bytes());
        }
        for v in [place[0], place[1], place[2], 0.0] {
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

    /// One source-over dispatch per composite node, in order; a group's nodes onto its own
    /// frame, merged onto the frame below at its close.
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
        // The groups opened and not yet merged, innermost last; the frame is under them all.
        let mut open: Vec<wgpu::Buffer> = Vec::new();
        for node in &graph.nodes {
            let target = open.last().unwrap_or(frame);
            if let Op::Shader { .. } = &node.op {
                self.shade(gpu, &node.op, target, commands, (w, h), groups);
                continue;
            }
            let Op::Composite { mask, layering, .. } = &node.op else {
                continue;
            };
            match layering {
                Layering::Open => {
                    // wgpu zero-initializes buffers: the group starts transparent black.
                    open.push(gpu.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some(node.id.as_str()),
                        size: u64::from(w) * u64::from(h) * 16,
                        usage: wgpu::BufferUsages::STORAGE,
                        mapped_at_creation: false,
                    }));
                }
                Layering::Merge => {
                    let mask = mask.as_ref().ok_or_else(|| {
                        RenderError::new(RenderCode::Graph, format!("{} has no mask", node.id))
                    })?;
                    let mask = buffer_of(coverage, mask, &node.id)?;
                    let grouped = open.pop().ok_or_else(|| {
                        RenderError::new(RenderCode::Graph, format!("{} merges no group", node.id))
                    })?;
                    let target = open.last().unwrap_or(frame);
                    self.merged(
                        gpu,
                        commands,
                        &node.id,
                        (&grouped, target, mask),
                        (w, h),
                        groups,
                    );
                }
                Layering::Over => {
                    self.over_target(gpu, commands, node, (coverage, target), ((w, h), groups))?;
                }
            }
        }
        if open.is_empty() {
            Ok(())
        } else {
            Err(RenderError::new(
                RenderCode::Graph,
                "a group is never merged",
            ))
        }
    }

    /// A group merged over the target through its mask.
    fn merged(
        &self,
        gpu: &Gpu,
        commands: &mut wgpu::CommandEncoder,
        id: &NodeId,
        (grouped, target, mask): (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer),
        (w, h): (u32, u32),
        groups: (u32, u32),
    ) {
        let mut size = Vec::with_capacity(16);
        for v in [w, h, 0, 0] {
            size.extend_from_slice(&v.to_le_bytes());
        }
        let uniform = uniform(gpu, "merge", &size);
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(id.as_str()),
            layout: &self.merge.get_bind_group_layout(0),
            entries: &[
                entry(8, uniform.as_entire_binding()),
                entry(9, grouped.as_entire_binding()),
                entry(5, target.as_entire_binding()),
                entry(7, mask.as_entire_binding()),
            ],
        });
        dispatch(commands, &self.merge, &bind, groups);
    }

    /// A composite over the target: through its mask when it has one, else by its coverage
    /// (a texture or a resolved buffer) or over the whole frame.
    fn over_target(
        &self,
        gpu: &Gpu,
        commands: &mut wgpu::CommandEncoder,
        node: &Node,
        (coverage, target): (&BTreeMap<&NodeId, Mask>, &wgpu::Buffer),
        ((w, h), groups): ((u32, u32), (u32, u32)),
    ) -> Result<(), RenderError> {
        let Op::Composite {
            color,
            coverage: id,
            mask,
            ..
        } = &node.op
        else {
            return Ok(());
        };
        let mut op = Vec::with_capacity(32);
        for c in color {
            op.extend_from_slice(&c.to_le_bytes());
        }
        for v in [w, h, u32::from(id.is_some()), 0] {
            op.extend_from_slice(&v.to_le_bytes());
        }
        let uniform = uniform(gpu, "op", &op);
        if let Some(mask) = mask {
            let mask = buffer_of(coverage, mask, &node.id)?;
            let cover = match id {
                Some(id) => buffer_of(coverage, id, &node.id)?,
                None => mask,
            };
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(node.id.as_str()),
                layout: &self.over_masked.get_bind_group_layout(0),
                entries: &[
                    entry(4, uniform.as_entire_binding()),
                    entry(5, target.as_entire_binding()),
                    entry(6, cover.as_entire_binding()),
                    entry(7, mask.as_entire_binding()),
                ],
            });
            dispatch(commands, &self.over_masked, &bind, groups);
            return Ok(());
        }
        let mask = match id {
            Some(id) => Some(coverage_of(coverage, id, &node.id)?),
            None => None,
        };
        if let Some(Mask::Resolved(cover)) = mask {
            let over = self.resolver.over();
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(node.id.as_str()),
                layout: &over.get_bind_group_layout(0),
                entries: &[
                    entry(6, uniform.as_entire_binding()),
                    entry(7, target.as_entire_binding()),
                    entry(8, cover.as_entire_binding()),
                ],
            });
            dispatch(commands, over, &bind, groups);
            return Ok(());
        }
        let view = match mask {
            Some(Mask::Texture(t)) => Some(t.create_view(&wgpu::TextureViewDescriptor::default())),
            _ => None,
        };
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(node.id.as_str()),
            layout: &self.over.get_bind_group_layout(0),
            entries: &[
                entry(0, uniform.as_entire_binding()),
                entry(1, target.as_entire_binding()),
                entry(
                    2,
                    wgpu::BindingResource::TextureView(view.as_ref().unwrap_or(&self.empty)),
                ),
            ],
        });
        dispatch(commands, &self.over, &bind, groups);
        Ok(())
    }

    /// A resolved coverage blurred by a Gaussian of `sigma` px (ADR 0084): along rows, then down
    /// columns, each into a fresh buffer; the weights sum to exactly 1 in the shader's order.
    fn blurred(
        &self,
        gpu: &Gpu,
        coverage: &wgpu::Buffer,
        sigma: f64,
        (w, h): (u32, u32),
    ) -> Result<wgpu::Buffer, RenderError> {
        let taps = exact::gaussian_f32(sigma);
        let bytes: Vec<u8> = taps.weights.iter().flat_map(|w| w.to_le_bytes()).collect();
        let weights = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("blur weights"),
                contents: &bytes,
                usage: wgpu::BufferUsages::STORAGE,
            });
        let count = u32::try_from(taps.weights.len())
            .map_err(|_| RenderError::new(RenderCode::Graph, "a blur wider than a frame"))?;
        let mut commands = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("blur"),
            });
        let mut input = coverage;
        let across = Resolver::buffer(gpu, (w, h));
        let down = Resolver::buffer(gpu, (w, h));
        for (vertical, out) in [(0u32, &across), (1, &down)] {
            let mut p = Vec::with_capacity(32);
            for v in [w, h, count] {
                p.extend_from_slice(&v.to_le_bytes());
            }
            p.extend_from_slice(&taps.first.to_le_bytes());
            for v in [vertical, 0, 0, 0] {
                p.extend_from_slice(&v.to_le_bytes());
            }
            let params = uniform(gpu, "blur", &p);
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("blur"),
                layout: &self.blur.get_bind_group_layout(0),
                entries: &[
                    entry(0, params.as_entire_binding()),
                    entry(1, weights.as_entire_binding()),
                    entry(2, input.as_entire_binding()),
                    entry(3, out.as_entire_binding()),
                ],
            });
            dispatch(
                &mut commands,
                &self.blur,
                &bind,
                (w.div_ceil(WORKGROUP), h.div_ceil(WORKGROUP)),
            );
            input = out;
        }
        gpu.queue.submit([commands.finish()]);
        settle(gpu)?;
        Ok(down)
    }
}

/// A uniform buffer holding `bytes`.
/// The coverage of node `id` as composite `node` reads it.
fn coverage_of<'a>(
    coverage: &'a BTreeMap<&NodeId, Mask>,
    id: &NodeId,
    node: &NodeId,
) -> Result<&'a Mask, RenderError> {
    coverage
        .get(id)
        .ok_or_else(|| RenderError::new(RenderCode::Graph, format!("{node} reads no node {id}")))
}

/// The coverage of node `id` as an f32 buffer, as composite `node` reads it.
fn buffer_of<'a>(
    coverage: &'a BTreeMap<&NodeId, Mask>,
    id: &NodeId,
    node: &NodeId,
) -> Result<&'a wgpu::Buffer, RenderError> {
    match coverage_of(coverage, id, node)? {
        Mask::Resolved(buffer) => Ok(buffer),
        Mask::Texture(_) => Err(RenderError::new(
            RenderCode::Graph,
            format!("{node} reads {id} as a buffer"),
        )),
    }
}

fn uniform(gpu: &Gpu, label: &str, bytes: &[u8]) -> wgpu::Buffer {
    gpu.device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytes,
            usage: wgpu::BufferUsages::UNIFORM,
        })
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
