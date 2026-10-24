//! A headless wgpu device and what the render record says about it; frame textures for a
//! viewer and their readback (ADR 0068).

use std::sync::mpsc;

use crate::{RenderCode, RenderError};

/// Bytes of one RGBA16 texel.
const TEXEL: u32 = 8;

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

    /// An `Rgba16Uint` texture of `width` × `height` holding `texels`, four `u16` a pixel, rows
    /// top to bottom, for loading and copying. A viewer's frame cache uploads through this
    /// (ADR 0068); [`crate::Frame::texture`] is the same call on a frame's own codes. The
    /// integer format holds the codes themselves and needs no optional device feature.
    ///
    /// # Errors
    ///
    /// `texels` is not `width · height · 4` samples, or a side is zero or beyond the device's
    /// texture limit.
    pub fn texture_rgba16(
        &self,
        width: u32,
        height: u32,
        texels: &[u16],
    ) -> Result<wgpu::Texture, RenderError> {
        let failed = |message: String| RenderError::new(RenderCode::Texture, message);
        let limit = self.device.limits().max_texture_dimension_2d;
        if width == 0 || height == 0 || width > limit || height > limit {
            return Err(failed(format!(
                "{width} × {height}: a texture side is 1 to {limit} on this device"
            )));
        }
        let expected = width as usize * height as usize * 4;
        if texels.len() != expected {
            return Err(failed(format!(
                "{width} × {height} takes {expected} samples, got {}",
                texels.len()
            )));
        }
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("frame"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Uint,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let bytes: Vec<u8> = texels.iter().flat_map(|t| t.to_le_bytes()).collect();
        self.queue.write_texture(
            texture.as_image_copy(),
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * TEXEL),
                rows_per_image: Some(height),
            },
            size,
        );
        Ok(texture)
    }

    /// The texels of an `Rgba16Uint` texture, four `u16` a pixel, rows top to bottom: a
    /// viewer's proof that the texture it loads holds the frame's codes (ADR 0068).
    ///
    /// # Errors
    ///
    /// The texture is not `Rgba16Uint`, or the copy could not be read.
    pub fn read_rgba16(&self, texture: &wgpu::Texture) -> Result<Vec<u16>, RenderError> {
        let failed = |message: String| RenderError::new(RenderCode::Readback, message);
        if texture.format() != wgpu::TextureFormat::Rgba16Uint {
            return Err(failed(format!("{:?} is not Rgba16Uint", texture.format())));
        }
        let (width, height) = (texture.width(), texture.height());
        // A buffer copy's rows are padded to 256 bytes.
        let row = width * TEXEL;
        let padded =
            row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("read frame texture"),
            size: u64::from(padded) * u64::from(height),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut commands = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("read frame texture"),
            });
        commands.copy_texture_to_buffer(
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
        self.queue.submit([commands.finish()]);
        let (tx, rx) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |r| {
            // The receiver outlives the poll below; a closed channel cannot happen.
            let _ = tx.send(r);
        });
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|e| failed(format!("poll: {e}")))?;
        rx.recv()
            .map_err(|e| failed(format!("map: {e}")))?
            .map_err(|e| failed(format!("map: {e}")))?;
        let texels = {
            let mapped = buffer
                .get_mapped_range(..)
                .map_err(|e| failed(format!("map: {e}")))?;
            mapped
                .chunks_exact(padded as usize)
                .flat_map(|line| {
                    line[..row as usize]
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|b| u16::from_le_bytes(*b))
                })
                .collect()
        };
        buffer.unmap();
        Ok(texels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Frame;

    /// A frame's codes go into a texture and come back bit for bit, so what a viewer loads
    /// hashes to the frame's hash (ADR 0068). Three pixels a row: the copy's row padding is
    /// exercised.
    #[test]
    fn a_frame_uploads_and_reads_back_bit_for_bit() {
        let gpu = Gpu::new().unwrap();
        let encoded = vec![
            0.0, 0.5, 1.0, 1.0, 0.25, 0.75, 0.125, 1.0, -0.5, 1.5, 0.999_99, 1.0, //
            0.1, 0.2, 0.3, 1.0, 0.4, 0.5, 0.6, 1.0, 0.7, 0.8, 0.9, 1.0,
        ];
        let frame = Frame {
            width: 3,
            height: 2,
            linear: vec![0.0; encoded.len()],
            encoded,
        };
        let texture = frame.texture(&gpu).unwrap();
        let back = gpu.read_rgba16(&texture).unwrap();
        assert_eq!(back, frame.rgba16());
        let rgb: Vec<u16> = back
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        assert_eq!(rgb, frame.rgb16());
        assert!(back.iter().skip(3).step_by(4).all(|&a| a == u16::MAX));
        assert_eq!(
            gpu.texture_rgba16(3, 2, &back[1..]).unwrap_err().code,
            RenderCode::Texture
        );
        assert_eq!(
            gpu.texture_rgba16(0, 2, &[]).unwrap_err().code,
            RenderCode::Texture
        );
    }
}
