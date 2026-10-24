//! A drawing into the presenter's batches (ADR 0072): every text run and icon rasterized by the
//! platform (`text`, `glyph`), each batch with its item's clip; a Kutup-painted icon is its
//! white coverage filled with the gradient. The window's present and the offscreen snapshots
//! share this one path.

use std::rc::Rc;

use atelier_tokens::{Palette, size};

use crate::draw::{self, Anchor, Drawing, Item, Paint, Text};
use crate::glyph::GlyphCache;
use crate::layout::PxRect;
use crate::present::{Batch, Quad, oklab};
use crate::text::{Raster, TextCache};
use crate::time::float;

/// The platform's rasters, cached across frames.
#[derive(Default)]
pub(crate) struct Composer {
    pub(crate) text: TextCache,
    pub(crate) glyphs: GlyphCache,
}

/// A batch to be made once every raster is alive.
enum Planned<'a> {
    Quads(Vec<Quad>, Option<PxRect>),
    Film(&'a wgpu::Texture, Quad, Option<PxRect>),
    Overlay(usize, Quad, Option<PxRect>),
}

impl Composer {
    /// Rasterizes the drawing's text and icons and hands its batches, in paint order, to `use_`.
    pub(crate) fn compose<R>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        drawing: &Drawing<'_>,
        scale: f64,
        palette: &Palette,
        use_: impl FnOnce(&[Batch<'_>]) -> R,
    ) -> R {
        let mut keep: Vec<Rc<Raster>> = Vec::new();
        let mut plan: Vec<Planned<'_>> = Vec::new();
        for (clip, item) in &drawing.items {
            match item {
                Item::Quads(q) => plan.push(Planned::Quads(q.clone(), *clip)),
                Item::Film(texture, q) => plan.push(Planned::Film(texture, *q, *clip)),
                Item::Text(t) => {
                    if let Some(r) = self.text.raster(device, queue, &t.segments, t.style, scale) {
                        let (chip, quad) = place(&r, t, scale);
                        if !chip.is_empty() {
                            plan.push(Planned::Quads(chip, *clip));
                        }
                        keep.push(r);
                        plan.push(Planned::Overlay(keep.len() - 1, quad, *clip));
                    }
                }
                Item::Icon(run) => {
                    let color = match run.paint {
                        Paint::Solid(c) => Some(c),
                        Paint::Kutup => None,
                    };
                    if let Some(r) = self
                        .glyphs
                        .raster(device, queue, run.name, run.rect.w, color)
                    {
                        keep.push(r);
                        let quad = match run.paint {
                            Paint::Solid(_) => Quad::overlay(run.rect, 0, 0),
                            Paint::Kutup => {
                                let (x0, y0) = (float(run.rect.x), float(run.rect.y));
                                Quad::gradient_icon(
                                    run.rect,
                                    oklab(palette.ai_start, 1.0),
                                    oklab(palette.ai_end, 1.0),
                                    [x0, y0],
                                    [x0 + float(run.rect.w), y0 + float(run.rect.h)],
                                )
                            }
                        };
                        plan.push(Planned::Overlay(keep.len() - 1, quad, *clip));
                    }
                }
            }
        }
        let batches: Vec<Batch<'_>> = plan
            .into_iter()
            .map(|p| match p {
                Planned::Quads(quads, clip) => Batch {
                    clip,
                    ..Batch::of(quads)
                },
                Planned::Film(texture, quad, clip) => Batch {
                    frame: Some(texture),
                    overlay: None,
                    quads: vec![quad],
                    clip,
                },
                Planned::Overlay(i, quad, clip) => Batch {
                    frame: None,
                    overlay: Some(&keep[i].texture),
                    quads: vec![quad],
                    clip,
                },
            })
            .collect();
        use_(&batches)
    }
}

/// Places a rasterized run by its anchor: the chip behind it (its edge, then its fill) and the
/// overlay quad.
fn place(raster: &Raster, text: &Text, scale: f64) -> (Vec<Quad>, Quad) {
    let mut chip_quads = Vec::new();
    let (w, h) = (f64::from(raster.width), f64::from(raster.height));
    let mut x = match text.anchor {
        Anchor::Left => text.x,
        Anchor::Center => text.x - w / 2.0,
    };
    let mut y = text.y - h / 2.0;
    if let Some((lo, hi)) = text.within {
        x = x.clamp(lo, (hi - w).max(lo));
    }
    if let Some(chip) = text.chip {
        let (lo, hi) = chip.within;
        x = x.clamp(lo + chip.pad_x, (hi - chip.pad_x - w).max(lo + chip.pad_x));
        x = x.round();
        y = y.round();
        let rect = PxRect {
            x: draw::px(x - chip.pad_x),
            y: draw::px(y - chip.pad_y),
            w: draw::px(w + 2.0 * chip.pad_x),
            h: draw::px(h + 2.0 * chip.pad_y),
        };
        if let Some(edge) = chip.edge {
            let hair = draw::px(f64::from(size::HAIRLINE) * scale).max(1);
            let grow = f32::from(u16::try_from(hair).unwrap_or(1));
            chip_quads.push(Quad::solid(
                PxRect {
                    x: rect.x - hair,
                    y: rect.y - hair,
                    w: rect.w + 2 * hair,
                    h: rect.h + 2 * hair,
                },
                draw::rgba(edge),
                chip.radius + grow,
            ));
        }
        chip_quads.push(Quad::solid(rect, draw::rgba(chip.fill), chip.radius));
    }
    (
        chip_quads,
        Quad::overlay(
            PxRect {
                x: draw::px(x),
                y: draw::px(y),
                w: raster.width.into(),
                h: raster.height.into(),
            },
            0,
            0,
        ),
    )
}
