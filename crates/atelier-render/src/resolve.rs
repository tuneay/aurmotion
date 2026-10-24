//! Supersampled coverage (`render-mimarisi.md` §4, §9; ADR 0069): a vector node drawn at
//! `factor × factor` samples per pixel, then resolved to one coverage per pixel with a
//! reconstruction filter, separably, in linear light. Coverage is linear in light under one
//! color, so filtering it is filtering the light the node adds.
//!
//! The filter's weights are taken at the samples' centers and normalized so that, summed in the
//! order the shader sums them, in f32, they make exactly 1: a pixel the node covers wholly
//! resolves to exactly 1, one it misses to exactly 0, and the compositor leaves both as it
//! would without supersampling. Where the filter has negative lobes the resolved coverage may
//! step a little past 0 or 1 beside an edge; it is not clamped, so the resolve stays linear and
//! light stays where it was. Samples past the frame repeat the edge sample.
//!
//! The weights are polynomials of exact rationals for Mitchell–Netravali (no libm on the frame's
//! path); Lanczos-3 needs `sin` and stays in the measurement.

use wgpu::util::DeviceExt;

use crate::gpu::Gpu;
use crate::{RenderCode, RenderError};

/// A reconstruction filter, in output pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Filter {
    /// Mitchell–Netravali, `B = C = 1/3`: radius 2, a small negative lobe.
    Mitchell,
    /// Lanczos with three lobes: radius 3, sharper, ringing. Measurement only: its weights need
    /// `sin`.
    Lanczos3,
}

impl Filter {
    /// Its radius, output pixels.
    #[must_use]
    pub fn radius(self) -> f64 {
        match self {
            Filter::Mitchell => 2.0,
            Filter::Lanczos3 => 3.0,
        }
    }

    /// Its value at `x` output pixels from the pixel's center.
    #[must_use]
    pub fn at(self, x: f64) -> f64 {
        let x = x.abs();
        match self {
            Filter::Mitchell => {
                // (B, C) = (1/3, 1/3), Mitchell and Netravali 1988; times 18 to keep integers.
                if x < 1.0 {
                    (21.0 * x * x * x - 36.0 * x * x + 16.0) / 18.0
                } else if x < 2.0 {
                    (-7.0 * x * x * x + 36.0 * x * x - 60.0 * x + 32.0) / 18.0
                } else {
                    0.0
                }
            }
            Filter::Lanczos3 => {
                if x == 0.0 {
                    1.0
                } else if x < 3.0 {
                    let p = std::f64::consts::PI * x;
                    3.0 * p.sin() * (p / 3.0).sin() / (p * p)
                } else {
                    0.0
                }
            }
        }
    }

    /// Its name in the render record.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Filter::Mitchell => "Mitchell-Netravali B = C = 1/3, radius 2 px",
            Filter::Lanczos3 => "Lanczos-3, radius 3 px",
        }
    }
}

/// How a vector node is supersampled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Supersample {
    /// Samples per pixel along each axis.
    pub factor: u32,
    /// The filter that resolves them.
    pub filter: Filter,
}

/// The `final` profile's supersampling: 2 × 2 samples, resolved with Mitchell–Netravali
/// (ADR 0069). `render-mimarisi.md` §9 asks 4 × 4; measured, 4 × 4 puts one of Vello's own
/// stray coverages past the edge gate, and the decision is the founder's.
pub const FINAL: Supersample = Supersample {
    factor: 2,
    filter: Filter::Mitchell,
};

/// The samples per pixel and the f32 taps that resolve a node drawn with `supersample`; one
/// sample and one tap of weight 1 without it.
#[must_use]
pub fn resolution(supersample: Option<Supersample>) -> (u32, Taps<f32>) {
    match supersample {
        Some(s) => (s.factor, s.taps_f32()),
        None => (
            1,
            Taps {
                first: 0,
                weights: vec![1.0],
            },
        ),
    }
}

/// One axis's taps for an output pixel `x`: sample `factor · x + first + t` takes weight
/// `weights[t]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Taps<T> {
    /// The offset of the first tap from `factor · x`.
    pub first: i32,
    /// The weights, summing to exactly 1 in order.
    pub weights: Vec<T>,
}

impl Supersample {
    /// The taps in f64: the filter at each sample's center, normalized so their sum, in order,
    /// is exactly 1. The reference resolves with these.
    #[must_use]
    pub fn taps(self) -> Taps<f64> {
        let s = f64::from(self.factor);
        let reach = (self.filter.radius() * s).ceil();
        #[expect(clippy::cast_possible_truncation, reason = "a few dozen taps")]
        let (lo, hi) = (
            -(reach as i32) - 1,
            reach as i32 + i32::try_from(self.factor).unwrap_or(0),
        );
        // Sample `factor · x + d` sits (d + ½)/factor − ½ output pixels from the pixel's center.
        let mut taps: Vec<(i32, f64)> = (lo..=hi)
            .map(|d| (d, self.filter.at((f64::from(d) + 0.5) / s - 0.5)))
            .filter(|&(_, w)| w != 0.0)
            .collect();
        let total: f64 = taps.iter().map(|t| t.1).sum();
        for t in &mut taps {
            t.1 /= total;
        }
        let mut weights: Vec<f64> = taps.iter().map(|t| t.1).collect();
        exact_one(&mut weights);
        Taps {
            first: taps.first().map_or(0, |t| t.0),
            weights,
        }
    }

    /// The taps in f32, as the shader takes them: the f64 weights rounded, then the middle one
    /// nudged until their f32 sum, in order, is exactly 1.
    #[must_use]
    pub fn taps_f32(self) -> Taps<f32> {
        let Taps { first, weights } = self.taps();
        #[expect(clippy::cast_possible_truncation, reason = "the shader's precision")]
        let mut weights: Vec<f32> = weights.iter().map(|&w| w as f32).collect();
        exact_one(&mut weights);
        Taps { first, weights }
    }
}

/// Sets the last weight to one minus the in-order sum of the others. That sum lies in
/// `[½, 2]`, so the subtraction is exact (Sterbenz) and the in-order sum of them all is exactly
/// 1; the last weight moves by less than an ulp of 1.
fn exact_one<T>(weights: &mut [T])
where
    T: Copy + Default + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + From<u8>,
{
    let Some((last, rest)) = weights.split_last_mut() else {
        return;
    };
    let partial = rest.iter().fold(T::default(), |a, &w| a + w);
    *last = T::from(1) - partial;
}

/// The resolve's GPU pipelines.
#[derive(Debug)]
pub(crate) struct Resolver {
    across: wgpu::ComputePipeline,
    down: wgpu::ComputePipeline,
    over: wgpu::ComputePipeline,
}

const WORKGROUP: u32 = 8;

impl Resolver {
    pub(crate) fn new(gpu: &Gpu) -> Resolver {
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("resolve"),
                source: wgpu::ShaderSource::Wgsl(include_str!("resolve.wgsl").into()),
            });
        let pipeline = |entry: &str| {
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
        Resolver {
            across: pipeline("across"),
            down: pipeline("down"),
            over: pipeline("over_resolved"),
        }
    }

    /// A fresh buffer of one f32 coverage per frame pixel.
    pub(crate) fn buffer(gpu: &Gpu, (width, height): (u32, u32)) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("resolved"),
            size: u64::from(width) * u64::from(height) * 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        })
    }

    /// A fresh buffer for the rows pass: one f32 per frame column and sample row.
    pub(crate) fn rows(gpu: &Gpu, (width, height): (u32, u32), factor: u32) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("across"),
            size: u64::from(width) * u64::from(height) * u64::from(factor) * 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        })
    }

    /// Filters one band of samples along its rows into `rows`: `texture` holds sample rows
    /// `[first_row, first_row + its height)` of the frame's `factor`-times grid. Rows are
    /// independent, so bands drawn apart meet without a seam. Submits the work, so the texture
    /// can go.
    pub(crate) fn across(
        &self,
        gpu: &Gpu,
        texture: &wgpu::Texture,
        (width, height): (u32, u32),
        (factor, taps): (u32, &Taps<f32>),
        rows: &wgpu::Buffer,
        first_row: u32,
    ) {
        let rows_in_band = texture.height();
        let params = self.params(
            gpu,
            (width, height),
            (factor, taps),
            (first_row, rows_in_band),
            (1.0, false),
        );
        let weights = weights(gpu, taps);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("across"),
            layout: &self.across.get_bind_group_layout(0),
            entries: &[
                entry(0, params.as_entire_binding()),
                entry(1, weights.as_entire_binding()),
                entry(2, wgpu::BindingResource::TextureView(&view)),
                entry(3, rows.as_entire_binding()),
            ],
        });
        let mut commands = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("across"),
            });
        dispatch(
            &mut commands,
            &self.across,
            &bind,
            (width.div_ceil(WORKGROUP), rows_in_band.div_ceil(WORKGROUP)),
        );
        gpu.queue.submit([commands.finish()]);
    }

    /// Filters `rows` down the columns into `out`: `out = weight · resolved`, or with `add`
    /// `out += weight · resolved` (an instant under the shutter, ADR 0070).
    pub(crate) fn down(
        &self,
        gpu: &Gpu,
        (width, height): (u32, u32),
        (factor, taps): (u32, &Taps<f32>),
        rows: &wgpu::Buffer,
        (out, weight, add): (&wgpu::Buffer, f32, bool),
    ) {
        let params = self.params(gpu, (width, height), (factor, taps), (0, 0), (weight, add));
        let weights = weights(gpu, taps);
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("down"),
            layout: &self.down.get_bind_group_layout(0),
            entries: &[
                entry(0, params.as_entire_binding()),
                entry(1, weights.as_entire_binding()),
                entry(4, rows.as_entire_binding()),
                entry(5, out.as_entire_binding()),
            ],
        });
        let mut commands = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("down"),
            });
        dispatch(
            &mut commands,
            &self.down,
            &bind,
            (width.div_ceil(WORKGROUP), height.div_ceil(WORKGROUP)),
        );
        gpu.queue.submit([commands.finish()]);
    }

    #[expect(
        clippy::unused_self,
        reason = "the resolve's own parameters, beside its pipelines"
    )]
    fn params(
        &self,
        gpu: &Gpu,
        (width, height): (u32, u32),
        (factor, taps): (u32, &Taps<f32>),
        (first_row, band): (u32, u32),
        (weight, add): (f32, bool),
    ) -> wgpu::Buffer {
        let mut p = Vec::with_capacity(48);
        let count = u32::try_from(taps.weights.len()).unwrap_or(u32::MAX);
        for v in [width, height, factor, count] {
            p.extend_from_slice(&v.to_le_bytes());
        }
        p.extend_from_slice(&taps.first.to_le_bytes());
        p.extend_from_slice(&u32::from(add).to_le_bytes());
        p.extend_from_slice(&weight.to_le_bytes());
        p.extend_from_slice(&first_row.to_le_bytes());
        for v in [band, 0, 0, 0] {
            p.extend_from_slice(&v.to_le_bytes());
        }
        gpu.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("resolve"),
                contents: &p,
                usage: wgpu::BufferUsages::UNIFORM,
            })
    }

    /// The source-over pipeline that reads a resolved coverage buffer.
    pub(crate) fn over(&self) -> &wgpu::ComputePipeline {
        &self.over
    }
}

fn weights(gpu: &Gpu, taps: &Taps<f32>) -> wgpu::Buffer {
    let bytes: Vec<u8> = taps.weights.iter().flat_map(|w| w.to_le_bytes()).collect();
    gpu.device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("weights"),
            contents: &bytes,
            usage: wgpu::BufferUsages::STORAGE,
        })
}

pub(crate) fn entry(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

pub(crate) fn dispatch(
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

/// Waits until the device has done everything submitted, so the supersampled textures it held
/// are freed before the next one is made.
pub(crate) fn settle(gpu: &Gpu) -> Result<(), RenderError> {
    gpu.device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map(|_| ())
        .map_err(|e| RenderError::new(RenderCode::Readback, format!("poll: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_sum_to_exactly_one_in_order() {
        for filter in [Filter::Mitchell, Filter::Lanczos3] {
            for factor in [2, 4, 8] {
                let s = Supersample { factor, filter };
                let t = s.taps();
                assert_eq!(t.weights.iter().fold(0.0, |a, w| a + w), 1.0);
                let t = s.taps_f32();
                assert_eq!(t.weights.iter().fold(0.0f32, |a, w| a + w), 1.0);
                // Symmetric about the pixel's center, one radius each side.
                let n = t.weights.len();
                let radius = match filter {
                    Filter::Mitchell => 2,
                    Filter::Lanczos3 => 3,
                };
                assert_eq!(n, 2 * radius * factor as usize, "{s:?}");
                for k in 0..n / 2 {
                    assert!(
                        (t.weights[k] - t.weights[n - 1 - k]).abs() < 1e-6,
                        "{s:?} {k}"
                    );
                }
                assert_eq!(
                    t.first,
                    -i32::try_from(n / 2).unwrap() + i32::try_from(factor / 2).unwrap()
                );
            }
        }
    }

    #[test]
    fn mitchell_is_its_published_curve() {
        // k(0) = (6 − 2B)/6 = 8/9, k(1) = (B + 6C... )/6 = 1/18, k(2) = 0; continuous at 1.
        let k = |x| Filter::Mitchell.at(x);
        assert!((k(0.0) - 8.0 / 9.0).abs() < 1e-15);
        assert!((k(1.0) - 1.0 / 18.0).abs() < 1e-15);
        assert!(k(2.0).abs() < 1e-15);
        assert!(k(1.5) < 0.0, "its negative lobe");
        assert!((k(1.0 - 1e-12) - k(1.0)).abs() < 1e-9);
    }
}
