//! Icons on the surface (ADR 0042, ADR 0072): `icons.json`'s paths stroked and filled by
//! CoreGraphics at the display's scale into a premultiplied bitmap the presenter draws as an
//! overlay, the way text comes (`text`). Cached by icon, size and color. A Kutup-painted icon is
//! drawn white and used as a mask the presenter fills with the gradient. Also the same paths as
//! an `NSBezierPath`, for the child windows' views.

use std::collections::HashMap;
use std::rc::Rc;

use atelier_tokens::Oklch;
use objc2_app_kit::NSBezierPath;
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo, CGLineCap, CGLineJoin,
    kCGColorSpaceSRGB,
};
use objc2_foundation::NSPoint;

use crate::icons::{Icon, Seg, icon};
use crate::present::Presenter;
use crate::text::Raster;

/// An icon's name, side in pixels and color bits (`None`: a white mask).
type GlyphKey = (String, i64, Option<[u32; 4]>);

/// Icons by name, size in pixels and color.
#[derive(Default)]
pub(crate) struct GlyphCache {
    glyphs: HashMap<GlyphKey, Rc<Raster>>,
}

fn key_of(color: Option<Oklch>) -> Option<[u32; 4]> {
    color.map(|c| {
        [
            c.l.to_bits(),
            c.c.to_bits(),
            c.h.to_bits(),
            c.alpha.to_bits(),
        ]
    })
}

impl GlyphCache {
    /// The icon `name` `side` pixels square in `color`, or as a white mask without one; made
    /// if it is not cached. `None` for an icon `icons.json` does not have.
    pub(crate) fn raster(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        name: &str,
        side: i64,
        color: Option<Oklch>,
    ) -> Option<Rc<Raster>> {
        let key = (name.to_owned(), side, key_of(color));
        if let Some(r) = self.glyphs.get(&key) {
            return Some(Rc::clone(r));
        }
        let icon = icon(name)?;
        let side_u = u32::try_from(side).ok().filter(|s| *s > 0)?;
        let rgba = rasterize(icon, side_u, color.map_or([1.0, 1.0, 1.0, 1.0], rgba_of))?;
        let texture = Presenter::overlay_texture(device, queue, side_u, side_u, &rgba);
        let raster = Rc::new(Raster {
            texture,
            width: side_u,
            height: side_u,
        });
        if self.glyphs.len() > 256 {
            self.glyphs.clear();
        }
        self.glyphs.insert(key, Rc::clone(&raster));
        Some(raster)
    }
}

/// Unpremultiplied sRGB and alpha.
fn rgba_of(c: Oklch) -> [f64; 4] {
    let [r, g, b] = c.to_srgb();
    [r, g, b, f64::from(c.alpha)]
}

/// Strokes (and fills) `icon` into a `side × side` premultiplied RGBA bitmap, rows top to
/// bottom: the 16 px grid scaled to the side, round caps and joins, its stroke width scaled
/// with it.
#[expect(
    clippy::many_single_char_names,
    reason = "w and h the bitmap, k the grid's scale, x and y a point"
)]
fn rasterize(icon: &Icon, side: u32, color: [f64; 4]) -> Option<Vec<u8>> {
    let (w, h) = (side as usize, side as usize);
    let mut data = vec![0u8; w * h * 4];
    // SAFETY: reading Core Graphics' color space name constant.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    // SAFETY: `data` holds `h` rows of `w · 4` bytes and outlives the context, which draws
    // premultiplied RGBA into it (8 bits a component, the alpha last).
    let context = unsafe {
        CGBitmapContextCreate(
            data.as_mut_ptr().cast(),
            w,
            h,
            8,
            w * 4,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }?;
    let cg = Some(&*context);
    let k = f64::from(side) / 16.0;
    // Core Graphics' origin is the bottom-left corner; the icons' is the top-left.
    CGContext::translate_ctm(cg, 0.0, f64::from(side));
    CGContext::scale_ctm(cg, k, -k);
    CGContext::set_rgb_stroke_color(cg, color[0], color[1], color[2], color[3]);
    CGContext::set_rgb_fill_color(cg, color[0], color[1], color[2], color[3]);
    CGContext::set_line_width(cg, icon.stroke);
    CGContext::set_line_cap(cg, CGLineCap::Round);
    CGContext::set_line_join(cg, CGLineJoin::Round);
    for path in &icon.paths {
        let trace = || {
            CGContext::begin_path(cg);
            for seg in path {
                match *seg {
                    Seg::Move([x, y]) => CGContext::move_to_point(cg, x, y),
                    Seg::Line([x, y]) => CGContext::add_line_to_point(cg, x, y),
                    Seg::Cubic([ax, ay], [bx, by], [x, y]) => {
                        CGContext::add_curve_to_point(cg, ax, ay, bx, by, x, y);
                    }
                    Seg::Close => CGContext::close_path(cg),
                }
            }
        };
        if icon.filled {
            trace();
            CGContext::fill_path(cg);
        }
        trace();
        CGContext::stroke_path(cg);
    }
    CGContext::flush(cg);
    drop(context);
    Some(data)
}

/// The icon as an `NSBezierPath` in a `side`-point square at `origin` (a flipped view's
/// coordinates), with its stroke width scaled; `None` for an unknown icon. Whether to fill it
/// too is the icon's `filled`.
pub(crate) fn path(
    name: &str,
    origin: NSPoint,
    side: f64,
) -> Option<(objc2::rc::Retained<NSBezierPath>, bool)> {
    let icon = icon(name)?;
    let k = side / 16.0;
    let at = |[x, y]: [f64; 2]| NSPoint::new(origin.x + x * k, origin.y + y * k);
    let bezier = NSBezierPath::bezierPath();
    for path in &icon.paths {
        for seg in path {
            match *seg {
                Seg::Move(point) => bezier.moveToPoint(at(point)),
                Seg::Line(point) => bezier.lineToPoint(at(point)),
                Seg::Cubic(first, second, end) => {
                    bezier.curveToPoint_controlPoint1_controlPoint2(at(end), at(first), at(second));
                }
                Seg::Close => bezier.closePath(),
            }
        }
    }
    bezier.setLineWidth(icon.stroke * k);
    bezier.setLineCapStyle(objc2_app_kit::NSLineCapStyle::Round);
    bezier.setLineJoinStyle(objc2_app_kit::NSLineJoinStyle::Round);
    Some((bezier, icon.filled))
}
