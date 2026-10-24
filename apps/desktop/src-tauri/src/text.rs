//! Text on the surface: set with the system font through `AppKit` and `CoreText` (ADR 0024), never
//! a bundled font file, rasterized at the display's scale into a premultiplied bitmap the
//! presenter draws as an overlay. Runs are cached by their text, style, colors and scale.

use std::collections::HashMap;
use std::ptr::NonNull;
use std::rc::Rc;

use atelier_tokens::{Oklch, SystemFont, TypeStyle};
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSAttributedStringNSStringDrawing as _, NSBitmapFormat, NSBitmapImageRep,
    NSCalibratedRGBColorSpace, NSColor, NSFont, NSFontAttributeName, NSFontWeightBold,
    NSFontWeightMedium, NSFontWeightRegular, NSFontWeightSemibold, NSForegroundColorAttributeName,
    NSGraphicsContext, NSKernAttributeName,
};
use objc2_core_graphics::CGContext;
use objc2_foundation::{
    NSAttributedString, NSMutableAttributedString, NSNumber, NSPoint, NSRange, NSString,
};

use crate::draw::Segment;
use crate::present::Presenter;

/// A rasterized run: its texture and size in pixels.
pub(crate) struct Raster {
    /// The premultiplied RGBA overlay.
    pub(crate) texture: wgpu::Texture,
    /// Width in pixels.
    pub(crate) width: u32,
    /// Height in pixels.
    pub(crate) height: u32,
}

/// Runs by text, style, colors and scale; the least recently used go first past the cap.
pub(crate) struct TextCache {
    runs: HashMap<String, (u64, Rc<Raster>)>,
    tick: u64,
}

/// How many runs stay cached: the timecode changes every frame, the ruler's labels and the
/// playhead's never repeat much; a few hundred small bitmaps.
const CAP: usize = 512;

impl Default for TextCache {
    fn default() -> Self {
        Self::new()
    }
}

impl TextCache {
    /// An empty cache.
    #[must_use]
    pub(crate) fn new() -> TextCache {
        TextCache {
            runs: HashMap::new(),
            tick: 0,
        }
    }

    /// The run's raster, made if it is not cached. `None` when the run is empty or `AppKit` could
    /// not draw it.
    pub(crate) fn raster(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        segments: &[Segment],
        style: TypeStyle,
        scale: f64,
    ) -> Option<Rc<Raster>> {
        let key = key(segments, style, scale);
        self.tick += 1;
        if let Some((used, raster)) = self.runs.get_mut(&key) {
            *used = self.tick;
            return Some(Rc::clone(raster));
        }
        let (width, height, rgba) = rasterize(segments, style, scale)?;
        let texture = Presenter::overlay_texture(device, queue, width, height, &rgba);
        let raster = Rc::new(Raster {
            texture,
            width,
            height,
        });
        if self.runs.len() >= CAP
            && let Some(oldest) = self
                .runs
                .iter()
                .min_by_key(|(_, (used, _))| *used)
                .map(|(k, _)| k.clone())
        {
            self.runs.remove(&oldest);
        }
        self.runs.insert(key, (self.tick, Rc::clone(&raster)));
        Some(raster)
    }
}

thread_local! {
    static WIDTHS: std::cell::RefCell<HashMap<String, f64>> = std::cell::RefCell::new(HashMap::new());
}

/// A one-color run's width in points as `AppKit` sets it in the system font: what the surface's
/// layout reads before it rasterizes (the pill's zoom, a track's name cut to its column).
pub(crate) fn measure(text: &str, style: TypeStyle) -> f64 {
    let segments = [Segment {
        text: text.to_owned(),
        color: Oklch::new(0.0, 0.0, 0.0, 1.0),
    }];
    let k = key(&segments, style, 1.0);
    WIDTHS.with(|w| {
        if let Some(v) = w.borrow().get(&k) {
            return *v;
        }
        let width = attributed(&segments, style, 1.0).size().width;
        let mut map = w.borrow_mut();
        if map.len() > 4096 {
            map.clear();
        }
        map.insert(k, width);
        width
    })
}

fn key(segments: &[Segment], style: TypeStyle, scale: f64) -> String {
    let mut key = format!(
        "{:?}|{}|{}|{}|{}|",
        style.font,
        style.size.to_bits(),
        style.weight,
        style.tracking.to_bits(),
        scale.to_bits()
    );
    for s in segments {
        use std::fmt::Write as _;
        let _ = write!(
            key,
            "{}:{}:{}:{}:{}|{}\u{1f}",
            s.color.l.to_bits(),
            s.color.c.to_bits(),
            s.color.h.to_bits(),
            s.color.alpha.to_bits(),
            s.text.len(),
            s.text
        );
    }
    key
}

/// The system font for a style at `scale`: SF Pro or SF Mono, through the operating system.
pub(crate) fn font(style: TypeStyle, scale: f64) -> Retained<NSFont> {
    // SAFETY: reading AppKit's font weight constants.
    let weight = unsafe {
        match style.weight {
            w if w >= 700 => NSFontWeightBold,
            w if w >= 600 => NSFontWeightSemibold,
            w if w >= 500 => NSFontWeightMedium,
            _ => NSFontWeightRegular,
        }
    };
    let size = f64::from(style.size) * scale;
    match style.font {
        SystemFont::Ui => NSFont::systemFontOfSize_weight(size, weight),
        SystemFont::Monospace => NSFont::monospacedSystemFontOfSize_weight(size, weight),
    }
}

pub(crate) fn color(c: Oklch) -> Retained<NSColor> {
    let [r, g, b] = c.to_srgb();
    NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, f64::from(c.alpha))
}

/// The attributed string of a run: the font, the tracking and each segment's color.
pub(crate) fn attributed(
    segments: &[Segment],
    style: TypeStyle,
    scale: f64,
) -> Retained<NSAttributedString> {
    let whole = NSMutableAttributedString::from_nsstring(&NSString::from_str(""));
    let font = font(style, scale);
    let kern = NSNumber::new_f64(f64::from(style.tracking) * scale);
    for segment in segments {
        let text = NSString::from_str(&segment.text);
        let piece = NSMutableAttributedString::from_nsstring(&text);
        let range = NSRange::new(0, text.length());
        let fill = color(segment.color);
        // SAFETY: the attribute names are AppKit's; the values are the objects AppKit expects
        // for them (a font, a color, a number) and outlive the call.
        unsafe {
            let font_name: &objc2_foundation::NSAttributedStringKey = NSFontAttributeName;
            let color_name: &objc2_foundation::NSAttributedStringKey =
                NSForegroundColorAttributeName;
            let kern_name: &objc2_foundation::NSAttributedStringKey = NSKernAttributeName;
            let font_value: &AnyObject = &font;
            let color_value: &AnyObject = &fill;
            let kern_value: &AnyObject = &kern;
            piece.addAttribute_value_range(font_name, font_value, range);
            piece.addAttribute_value_range(color_name, color_value, range);
            piece.addAttribute_value_range(kern_name, kern_value, range);
        }
        whole.appendAttributedString(&piece);
    }
    Retained::into_super(whole)
}

/// Rasterizes a run into premultiplied RGBA, rows top to bottom: the bitmap is the run's
/// layout size, the text drawn from its top-left corner.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a text run's size in pixels, rounded up, is small and positive"
)]
fn rasterize(segments: &[Segment], style: TypeStyle, scale: f64) -> Option<(u32, u32, Vec<u8>)> {
    if segments.iter().all(|s| s.text.is_empty()) {
        return None;
    }
    let text = attributed(segments, style, scale);
    let size = text.size();
    let width = size.width.ceil().max(1.0) as u32;
    let height = (f64::from(style.line_height) * scale)
        .round()
        .max(size.height.ceil()) as u32;
    let rep = {
        // SAFETY: a fresh non-planar 8-bit RGBA bitmap AppKit allocates (planes null,
        // bytesPerRow and bitsPerPixel 0 let it choose), in the calibrated RGB space.
        unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                isize::try_from(width).unwrap_or(isize::MAX),
                isize::try_from(height).unwrap_or(isize::MAX),
                8,
                4,
                true,
                false,
                NSCalibratedRGBColorSpace,
                NSBitmapFormat(0),
                0,
                0,
            )?
        }
    };
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
    let cg: Retained<CGContext> = context.CGContext();
    // Flip the context so the run draws from its top-left corner; the line box is centered
    // in the bitmap's height.
    CGContext::translate_ctm(Some(&cg), 0.0, f64::from(height));
    CGContext::scale_ctm(Some(&cg), 1.0, -1.0);
    let flipped = NSGraphicsContext::graphicsContextWithCGContext_flipped(&cg, true);
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&flipped));
    let top = (f64::from(height) - size.height) / 2.0;
    text.drawAtPoint(NSPoint::new(0.0, top.max(0.0)));
    NSGraphicsContext::restoreGraphicsState_class();
    context.flushGraphics();
    let bytes_per_row = rep.bytesPerRow() as usize;
    let data = NonNull::new(rep.bitmapData())?;
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for row in 0..height as usize {
        // SAFETY: the bitmap holds `height` rows of `bytesPerRow` bytes, each starting with
        // `width · 4` RGBA bytes; it stays alive while `rep` does.
        let line = unsafe {
            std::slice::from_raw_parts(data.as_ptr().add(row * bytes_per_row), width as usize * 4)
        };
        rgba.extend_from_slice(line);
    }
    Some((width, height, rgba))
}
