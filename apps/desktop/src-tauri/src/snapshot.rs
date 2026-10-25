//! Offscreen snapshots of the surface and the child windows, for the tests and the report: the
//! same drawing, the same presenter and the same `AppKit` views as the window, drawn into an
//! offscreen target and an offscreen bitmap, never put on screen. Main thread only for the child
//! windows (`AppKit`).

use atelier_tokens::{Palette, TypeStyle};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly as _};
use objc2_app_kit::{NSBackingStoreType, NSBitmapImageFileType, NSWindow, NSWindowStyleMask};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize};

use crate::chrome::{self, CardSpec, Command, Item, Kind};
use crate::compose::Composer;
use crate::draw::{self, View};
use crate::present::{Presenter, offscreen, read_rgba8};

/// A run's width in points as the platform sets it: the `measure` a [`View`] takes.
#[must_use]
pub fn measure(text: &str, style: TypeStyle) -> f64 {
    crate::text::measure(text, style)
}

/// An image: its size in pixels and its RGBA rows, premultiplied.
pub struct Image {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA, rows top to bottom.
    pub rgba: Vec<u8>,
}

/// Draws `view` as the window's surface would, into an offscreen 8-bit target of the window's
/// pixel size: text and icons through `AppKit`, the film as its frame quad.
///
/// # Errors
///
/// The target could not be read back.
pub fn surface(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &View<'_>,
) -> Result<Image, String> {
    let drawing = draw::draw(view);
    let w = draw::px(view.window.width * view.scale);
    let h = draw::px(view.window.height * view.scale);
    let (width, height) = (
        u32::try_from(w).map_err(|e| e.to_string())?,
        u32::try_from(h).map_err(|e| e.to_string())?,
    );
    let format = crate::view::FORMAT;
    let presenter = Presenter::new(device, format);
    let target = offscreen(device, format, width, height);
    let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut composer = Composer::default();
    composer.compose(
        device,
        queue,
        &drawing,
        view.scale,
        view.palette,
        |batches| {
            presenter.draw(
                device,
                queue,
                &target_view,
                (width, height),
                drawing.clear,
                batches,
            );
        },
    );
    let mut rgba = read_rgba8(device, queue, &target)?;
    // The drawable is BGRA.
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    Ok(Image {
        width,
        height,
        rgba,
    })
}

/// Which child window to draw.
#[derive(Clone, Debug, PartialEq)]
pub enum Window {
    /// A tip saying this.
    Tip(String),
    /// The card: the director's or a linter's, with an action to apply or without.
    Card {
        /// The director's.
        director: bool,
        /// What it says.
        body: String,
        /// The primary action's words.
        apply: Option<String>,
        /// The words of trying it as a branch.
        try_branch: Option<String>,
    },
    /// The palette with these commands: id, label, group, icon, shortcut.
    Palette(
        Vec<(
            String,
            String,
            &'static str,
            &'static str,
            &'static [&'static str],
        )>,
    ),
    /// The ground menu: id, label, checked.
    Menu(Vec<(String, String, bool)>),
}

/// Draws a child window's content offscreen in `palette`, as PNG bytes: the window is made as
/// the app makes it, never shown.
///
/// # Errors
///
/// Not on the main thread, or the view could not be cached into a bitmap.
pub fn window(which: &Window, palette: &'static Palette) -> Result<Vec<u8>, String> {
    let mtm = MainThreadMarker::new().ok_or("child windows draw on the main thread")?;
    // SAFETY: a titled window that is never ordered in, kept by the chrome while it draws.
    let parent = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1200.0, 760.0)),
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            true,
        )
    };
    // SAFETY: the window is dropped by the chrome's owner, not released on close.
    unsafe { parent.setReleasedWhenClosed(false) };
    chrome::install_offscreen(mtm, parent, palette, draw::popover(palette));
    let now = crate::telemetry::now();
    let kind = match which {
        Window::Tip(text) => {
            chrome::with(|c| c.show_tip(text, NSPoint::new(400.0, 400.0), now, true));
            Kind::Tip
        }
        Window::Card {
            director,
            body,
            apply,
            try_branch,
        } => {
            let spec = CardSpec {
                suggestion: 0,
                director: *director,
                title: if *director { "Yönetmen" } else { "Uyarı" }.into(),
                body: body.clone(),
                apply: apply.clone(),
                try_branch: try_branch.clone(),
            };
            chrome::with(|c| c.open_card(spec, NSPoint::new(300.0, 500.0), now));
            Kind::Card
        }
        Window::Palette(commands) => {
            let commands = commands
                .iter()
                .map(|(id, label, group, icon, shortcut)| Command {
                    id: id.clone(),
                    label: label.clone(),
                    group,
                    icon,
                    shortcut,
                })
                .collect();
            chrome::with(|c| c.open_palette(commands, now));
            Kind::Palette
        }
        Window::Menu(items) => {
            let items = items
                .iter()
                .map(|(id, label, checked)| Item {
                    id: id.clone(),
                    label: label.clone(),
                    checked: *checked,
                })
                .collect();
            chrome::with(|c| c.open_menu(items, NSPoint::new(600.0, 600.0), now));
            Kind::Menu
        }
    };
    let view: Retained<objc2_app_kit::NSView> =
        chrome::view_of(kind).ok_or("the window was not made")?;
    let bounds = view.bounds();
    let rep = view
        .bitmapImageRepForCachingDisplayInRect(bounds)
        .ok_or("no bitmap for the view")?;
    view.cacheDisplayInRect_toBitmapImageRep(bounds, &rep);
    // SAFETY: an empty property dictionary for the PNG representation.
    let png = unsafe {
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }
    .ok_or("no PNG")?;
    Ok(png.to_vec())
}

/// Writes RGBA rows as an 8-bit PNG.
///
/// # Errors
///
/// The file could not be written.
pub fn write_png(path: &std::path::Path, image: &Image) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&image.rgba)
        .map_err(|e| e.to_string())
}
