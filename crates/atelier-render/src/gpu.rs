//! A headless wgpu device and what the render record says about it.

use crate::{RenderCode, RenderError};

/// A device on the first primary backend (Metal, Vulkan or DX12; never GL), with its adapter.
#[derive(Debug)]
pub struct Gpu {
    /// The device.
    pub device: wgpu::Device,
    /// Its queue.
    pub queue: wgpu::Queue,
    /// The adapter, for the render record.
    pub info: wgpu::AdapterInfo,
}

impl Gpu {
    /// A fresh instance, adapter and device. `WGPU_ADAPTER_NAME` picks an adapter by name.
    ///
    /// # Errors
    ///
    /// No adapter on a primary backend, or the device could not be created.
    pub fn new() -> Result<Gpu, RenderError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = pollster::block_on(wgpu::util::initialize_adapter_from_env_or_default(
            &instance, None,
        ))
        .map_err(|e| {
            RenderError::new(
                RenderCode::NoAdapter,
                format!("no GPU adapter on Metal, Vulkan or DX12: {e}"),
            )
        })?;
        // A 4K f32 frame is 133 MB; the default binding limit is 128 MiB. A 4K frame's 4 × 4
        // samples are 15 360 px wide; the default texture side is 8 192 (ADR 0069).
        let limits = adapter.limits();
        let required_limits = wgpu::Limits {
            max_storage_buffer_binding_size: limits.max_storage_buffer_binding_size,
            max_buffer_size: limits.max_buffer_size,
            max_texture_dimension_2d: limits.max_texture_dimension_2d,
            ..wgpu::Limits::defaults()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("atelier-render"),
            required_features: wgpu::Features::empty(),
            required_limits,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| RenderError::new(RenderCode::Device, format!("no device: {e}")))?;
        Ok(Gpu {
            device,
            queue,
            info: adapter.get_info(),
        })
    }
}
