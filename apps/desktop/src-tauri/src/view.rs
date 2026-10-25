//! The engine's surface: an `NSView` backed by one `CAMetalLayer` over the whole window,
//! transparent where the panels are and opaque over the canvas and the timeline (ADR 0068).
//! It draws in the Core Animation transaction that resizes it (ADR 0019, rule 1), acquires and
//! presents the drawable itself so `presentsWithTransaction` and `presentedTime` are in its
//! hands, and forwards input to the shell. Where the panels are, `hitTest:` passes the event
//! to the web view beneath.

use std::cell::{Cell, OnceCell};
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSAccessibility as _, NSAccessibilityButtonRole, NSAccessibilityElement,
    NSAccessibilityGroupRole, NSAccessibilityImageRole, NSAccessibilityLayoutChangedNotification,
    NSAccessibilityPostNotification, NSAccessibilitySliderRole, NSEvent, NSEventModifierFlags,
    NSResponder, NSTrackingArea, NSTrackingAreaOptions, NSView,
};
use objc2_core_graphics::{CGColorSpace, kCGColorSpaceSRGB};
use objc2_foundation::{
    NSArray, NSCopying as _, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize, NSString,
};
use objc2_metal::{MTLCommandBuffer, MTLCommandQueue, MTLDrawable, MTLPixelFormat, MTLTextureType};
use objc2_quartz_core::{
    CADisplayLink, CAFrameRateRange, CALayer, CAMetalDrawable, CAMetalLayer, kCAGravityTopLeft,
};
use serde_json::json;
use wgpu::hal::api::Metal;

use crate::shell;
use crate::telemetry;

/// The drawable's format: what the window composites, sRGB-encoded 8-bit.
pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

/// Why a frame was presented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    /// A display link tick.
    Tick,
    /// A resize, drawn inside its transaction.
    Resize,
    /// The first frame, before the window is shown.
    First,
    /// An input, drawn at once rather than at the next tick (`ATELIER_DESKTOP_EVENT_RENDER=1`).
    Event,
}

impl Cause {
    fn name(self) -> &'static str {
        match self {
            Cause::Tick => "tick",
            Cause::Resize => "resize",
            Cause::First => "first",
            Cause::Event => "event",
        }
    }
}

/// A pointer event in the view, in points from the window's top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pointer {
    /// x.
    pub(crate) x: f64,
    /// y, downwards.
    pub(crate) y: f64,
    /// `NSEvent.timestamp`, on the presentation clock.
    pub(crate) timestamp: f64,
}

/// A key press in the view.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Key {
    /// The characters without modifiers.
    pub(crate) chars: String,
    /// The key code.
    pub(crate) code: u16,
    /// ⇧ held.
    pub(crate) shift: bool,
    /// ⌘ held.
    pub(crate) command: bool,
    /// `NSEvent.timestamp`.
    pub(crate) timestamp: f64,
}

/// What the view keeps.
pub(crate) struct Ivars {
    layer: OnceCell<Retained<CAMetalLayer>>,
    link: OnceCell<Retained<CADisplayLink>>,
    /// Draw synchronously inside the resize transaction (rule 1); always on in the app.
    sync_resize: Cell<bool>,
    /// `CADisplayLink.targetTimestamp` of the current tick.
    target: Cell<f64>,
    /// Frames presented.
    frames: Cell<u64>,
    /// When the paused display link was let run again (0: it was not paused), for the first
    /// tick's delay.
    resumed: Cell<f64>,
}

/// The opaque surface experiment's knob (`ATELIER_DESKTOP_OPAQUE=1`): a measurement only.
fn opaque_probe() -> bool {
    std::env::var("ATELIER_DESKTOP_OPAQUE").is_ok_and(|v| v == "1")
}

define_class!(
    /// An accessibility element for one of the surface's own controls: a tool, a marker, a
    /// clip, a key, the ruler; pressing it presses the control.
    #[unsafe(super(NSAccessibilityElement))]
    #[thread_kind = MainThreadOnly]
    #[name = "AtelierSurfaceElement"]
    #[ivars = Cell<usize>]
    pub(crate) struct SurfaceElement;

    impl SurfaceElement {
        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_perform_press(&self) -> bool {
            shell::press(self.ivars().get());
            true
        }

        #[unsafe(method(accessibilityPerformIncrement))]
        fn accessibility_perform_increment(&self) -> bool {
            shell::adjust(self.ivars().get(), 1);
            true
        }

        #[unsafe(method(accessibilityPerformDecrement))]
        fn accessibility_perform_decrement(&self) -> bool {
            shell::adjust(self.ivars().get(), -1);
            true
        }
    }
);

define_class!(
    #[unsafe(super(NSView, NSResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "AtelierSurfaceView"]
    #[ivars = Ivars]
    pub(crate) struct SurfaceView;

    impl SurfaceView {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            shell::focus_changed(true);
            true
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            shell::focus_changed(false);
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(isOpaque))]
        fn is_opaque(&self) -> bool {
            opaque_probe()
        }

        #[unsafe(method_id(makeBackingLayer))]
        fn make_backing_layer(&self) -> Retained<CALayer> {
            let layer = CAMetalLayer::new();
            layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
            layer.setFramebufferOnly(true);
            // The surface is see-through where the panels are (ADR 0068). The measurement knob
            // `ATELIER_DESKTOP_OPAQUE=1` makes it opaque everywhere, as a canvas on its own opaque
            // layer would be: the panels go black under it, the first present after rest is
            // what is measured (A7.4, ADR 0099 §7).
            layer.setOpaque(opaque_probe());
            // Our codes are sRGB-encoded: tell the compositor so, and it matches the display.
            // SAFETY: reading Core Graphics' color space name constant.
            let srgb = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
            layer.setColorspace(srgb.as_deref());
            // A stale frame leaves a gap instead of stretching, so a recording can count it.
            // SAFETY: a Core Animation gravity constant.
            unsafe { layer.setContentsGravity(kCAGravityTopLeft) };
            layer.setNeedsDisplayOnBoundsChange(false);
            // A measurement knob, as P1 had: fewer drawables in flight, less latency to the screen.
            if let Some(count) = std::env::var("ATELIER_DESKTOP_DRAWABLES")
                .ok()
                .and_then(|v| v.parse().ok())
            {
                layer.setMaximumDrawableCount(count);
            }
            // The other knob P1 measured: no wait for the display's refresh at present. The app
            // turns it off only while an input drags (`set_interactive`); this forces it off.
            if std::env::var("ATELIER_DESKTOP_SYNC").is_ok_and(|v| v == "0") {
                layer.setDisplaySyncEnabled(false);
            }
            let _ = self.ivars().layer.set(layer.clone());
            Retained::into_super(layer)
        }

        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, point: NSPoint) -> Option<Retained<NSView>> {
            // `point` is in the superview's coordinates, bottom-left origin.
            // SAFETY: the superview, if any, is a live view of the same window.
            let superview = unsafe { self.superview() };
            let local = self.convertPoint_fromView(point, superview.as_deref());
            let (x, y) = self.top_left(local);
            if shell::is_native(x, y) {
                Some(Retained::into_super(self.retain()))
            } else {
                None
            }
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: calling the superclass's own implementation.
            let _: () = unsafe { msg_send![super(self), setFrameSize: size] };
            self.on_resize();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn view_did_change_backing_properties(&self) {
            self.update_scale();
            shell::layout_changed();
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn view_did_change_effective_appearance(&self) {
            shell::appearance_changed();
        }

        #[unsafe(method(viewWillStartLiveResize))]
        fn view_will_start_live_resize(&self) {
            // SAFETY: calling the superclass's own implementation.
            let _: () = unsafe { msg_send![super(self), viewWillStartLiveResize] };
            telemetry::event("live_resize", json!({ "phase": "start", "sync": self.ivars().sync_resize.get() }));
            self.set_transactional(self.ivars().sync_resize.get());
        }

        #[unsafe(method(viewDidEndLiveResize))]
        fn view_did_end_live_resize(&self) {
            // SAFETY: calling the superclass's own implementation.
            let _: () = unsafe { msg_send![super(self), viewDidEndLiveResize] };
            telemetry::event("live_resize", json!({ "phase": "end" }));
            self.set_transactional(false);
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            if let Some(window) = self.window() {
                window.makeFirstResponder(Some(self));
            }
            shell::pointer_down(self.pointer(event));
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            shell::pointer_drag(self.pointer(event));
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            shell::pointer_up(self.pointer(event));
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            shell::pointer_move(self.pointer(event));
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            shell::pointer_exit();
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            shell::scroll(self.pointer(event), event.scrollingDeltaX(), event.scrollingDeltaY());
        }

        #[unsafe(method(isAccessibilityElement))]
        fn is_accessibility_element(&self) -> bool {
            true
        }

        #[unsafe(method_id(accessibilityRole))]
        fn accessibility_role(&self) -> Option<Retained<NSString>> {
            // SAFETY: AppKit's role constant.
            Some(unsafe { NSAccessibilityGroupRole }.copy())
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str("Tuval ve zaman çizelgesi"))
        }

        #[unsafe(method_id(accessibilityChildren))]
        fn accessibility_children(&self) -> Option<Retained<NSArray>> {
            Some(self.elements())
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let flags = event.modifierFlags();
            let key = Key {
                chars: event
                    .charactersIgnoringModifiers()
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
                code: event.keyCode(),
                shift: flags.contains(NSEventModifierFlags::Shift),
                command: flags.contains(NSEventModifierFlags::Command),
                timestamp: event.timestamp(),
            };
            if !shell::key_down(&key) {
                // SAFETY: the superclass passes the key along the responder chain.
                let _: () = unsafe { msg_send![super(self), keyDown: event] };
            }
        }

        #[unsafe(method(step:))]
        fn step(&self, link: &CADisplayLink) {
            self.ivars().target.set(link.targetTimestamp());
            let resumed = self.ivars().resumed.replace(0.0);
            if resumed > 0.0 {
                let ms = (telemetry::now() - resumed) * 1e3;
                telemetry::event("link", serde_json::json!({ "first_tick_ms": ms }));
            }
            shell::tick(link.targetTimestamp());
        }
    }
);

impl SurfaceView {
    /// A view of `frame` (points, in its superview's coordinates), layer-backed.
    pub(crate) fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            layer: OnceCell::new(),
            link: OnceCell::new(),
            sync_resize: Cell::new(true),
            target: Cell::new(0.0),
            frames: Cell::new(0),
            resumed: Cell::new(0.0),
        });
        // SAFETY: NSView's designated initializer on a freshly allocated instance.
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        this.setWantsLayer(true);
        this
    }

    fn layer_ref(&self) -> &CAMetalLayer {
        self.ivars()
            .layer
            .get()
            .expect("the backing layer exists once wantsLayer is set")
    }

    /// The display's scale.
    #[must_use]
    pub(crate) fn scale(&self) -> f64 {
        self.window().map_or(2.0, |w| w.backingScaleFactor())
    }

    /// The view's size in points.
    #[must_use]
    pub(crate) fn size(&self) -> (f64, f64) {
        let b = self.bounds().size;
        (b.width, b.height)
    }

    /// The display link's target timestamp of the current tick.
    #[must_use]
    pub(crate) fn target_timestamp(&self) -> f64 {
        self.ivars().target.get()
    }

    /// Frames presented so far.
    #[must_use]
    pub(crate) fn frames(&self) -> u64 {
        self.ivars().frames.get()
    }

    fn drawable_size(&self) -> NSSize {
        let size = self.bounds().size;
        let scale = self.scale();
        NSSize::new((size.width * scale).round(), (size.height * scale).round())
    }

    /// A point in the view's coordinates (bottom-left origin) as top-left-origin points.
    fn top_left(&self, local: NSPoint) -> (f64, f64) {
        (local.x, self.bounds().size.height - local.y)
    }

    /// A top-left-origin point of the view in the window's coordinates: where an event posted
    /// for the measurements lands on it.
    pub(crate) fn window_point(&self, x: f64, y: f64) -> NSPoint {
        let local = NSPoint::new(x, self.bounds().size.height - y);
        self.convertPoint_toView(local, None)
    }

    fn pointer(&self, event: &NSEvent) -> Pointer {
        let local = self.convertPoint_fromView(event.locationInWindow(), None);
        let (x, y) = self.top_left(local);
        Pointer {
            x,
            y,
            timestamp: event.timestamp(),
        }
    }

    fn update_scale(&self) {
        let Some(layer) = self.ivars().layer.get() else {
            return;
        };
        let scale = self.scale();
        layer.setContentsScale(scale);
        layer.setDrawableSize(self.drawable_size());
        let screen = self.window().and_then(|w| w.screen());
        telemetry::event(
            "backing",
            json!({
                "scale": scale,
                "bounds": [self.bounds().size.width, self.bounds().size.height],
                "drawable": [self.drawable_size().width, self.drawable_size().height],
                "screen_max_fps": screen.as_ref().map(|s| s.maximumFramesPerSecond()),
            }),
        );
    }

    fn set_transactional(&self, on: bool) {
        if let Some(layer) = self.ivars().layer.get() {
            layer.setPresentsWithTransaction(on);
        }
    }

    fn on_resize(&self) {
        let Some(layer) = self.ivars().layer.get() else {
            return;
        };
        layer.setDrawableSize(self.drawable_size());
        shell::layout_changed();
        // Rule 1: the new frame is drawn now, inside the Core Animation transaction that
        // resizes the views, not at the next vsync.
        if self.ivars().sync_resize.get() && shell::ready() {
            let manual = !self.inLiveResize() && !layer.presentsWithTransaction();
            if manual {
                layer.setPresentsWithTransaction(true);
            }
            shell::present(Cause::Resize);
            if manual {
                layer.setPresentsWithTransaction(false);
            }
        }
    }

    /// Hands the layer the engine's Metal device, starts tracking the pointer and the display
    /// link at the screen's rate.
    pub(crate) fn start(&self, device: &wgpu::Device) {
        // SAFETY: the device was made on the Metal backend; the hal handle lives for the call.
        let hal_device = unsafe { device.as_hal::<Metal>() }.expect("a Metal device");
        self.layer_ref().setDevice(Some(hal_device.raw_device()));
        drop(hal_device);
        self.update_scale();
        // SAFETY: a tracking area over the whole view owned by it.
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                NSTrackingAreaOptions::MouseMoved
                    | NSTrackingAreaOptions::MouseEnteredAndExited
                    | NSTrackingAreaOptions::ActiveAlways
                    | NSTrackingAreaOptions::InVisibleRect,
                Some(self),
                None,
            )
        };
        self.addTrackingArea(&area);
        // SAFETY: `step:` is defined on this class; the link retains its target.
        let link = unsafe { self.displayLinkWithTarget_selector(self, sel!(step:)) };
        link.setPreferredFrameRateRange(CAFrameRateRange {
            minimum: 60.0,
            maximum: 120.0,
            preferred: 120.0,
        });
        // SAFETY: the main run loop and a standard mode constant.
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        let _ = self.ivars().link.set(link);
    }

    /// The surface's controls as accessibility elements, from the shell's targets: their frames
    /// in this view's coordinates, their roles and the panels' names for them.
    fn elements(&self) -> Retained<NSArray> {
        let Some(mtm) = MainThreadMarker::new() else {
            return NSArray::new();
        };
        let height = self.bounds().size.height;
        let elements: Vec<Retained<SurfaceElement>> = shell::accessibility()
            .into_iter()
            .map(|e| {
                let element = SurfaceElement::alloc(mtm).set_ivars(Cell::new(e.index));
                // SAFETY: NSAccessibilityElement's initializer on a freshly allocated instance.
                let element: Retained<SurfaceElement> = unsafe { msg_send![super(element), init] };
                // SAFETY: AppKit's role constants.
                let role = unsafe {
                    match e.role {
                        "AXSlider" => NSAccessibilitySliderRole,
                        "AXImage" => NSAccessibilityImageRole,
                        _ => NSAccessibilityButtonRole,
                    }
                };
                element.setAccessibilityRole(Some(role));
                element.setAccessibilityLabel(Some(&NSString::from_str(&e.label)));
                if let Some(value) = &e.value {
                    // SAFETY: an NSString is an object, as the value property takes.
                    unsafe { element.setAccessibilityValue(Some(&NSString::from_str(value))) };
                }
                // The parent's space has its origin at the bottom-left.
                element.setAccessibilityFrameInParentSpace(NSRect::new(
                    NSPoint::new(e.rect.x, height - e.rect.y - e.rect.h),
                    NSSize::new(e.rect.w, e.rect.h),
                ));
                // SAFETY: the parent is this live view, which outlives the elements it hands out.
                unsafe { element.setAccessibilityParent(Some(self)) };
                element
            })
            .collect();
        let array = NSArray::from_retained_slice(&elements);
        // SAFETY: an array of NSAccessibilityElement subclasses is an array of objects.
        unsafe { Retained::cast_unchecked(array) }
    }

    /// The controls changed: assistive technology reads the children again.
    pub(crate) fn accessibility_changed(&self) {
        // SAFETY: AppKit's notification name; the element is this live view.
        unsafe { NSAccessibilityPostNotification(self, NSAccessibilityLayoutChangedNotification) };
    }

    /// While an input drags (a scrub, the hand), drawables are presented without waiting for
    /// the display's refresh: the input is on screen a frame sooner (ADR 0072). Off again for
    /// playback, whose cadence the refresh keeps. `ATELIER_DESKTOP_SYNC=0` keeps it off.
    pub(crate) fn set_interactive(&self, on: bool) {
        if std::env::var("ATELIER_DESKTOP_SYNC").is_ok_and(|v| v == "0") {
            return;
        }
        if let Some(layer) = self.ivars().layer.get() {
            layer.setDisplaySyncEnabled(!on);
        }
    }

    /// Pauses the display link (`true`) while nothing moves and nothing waits for a tick, or
    /// lets it run again (findings G5): an idle app does not wake at the screen's rate.
    pub(crate) fn set_paused(&self, paused: bool) {
        if let Some(link) = self.ivars().link.get()
            && link.isPaused() != paused
        {
            link.setPaused(paused);
            if !paused {
                self.ivars().resumed.set(telemetry::now());
            }
            telemetry::event("link", serde_json::json!({ "paused": paused }));
        }
    }

    /// Stops the display link; no tick fires after this.
    pub(crate) fn stop(&self) {
        if let Some(link) = self.ivars().link.get() {
            link.invalidate();
        }
    }

    /// Acquires the next drawable, hands its texture to `draw`, and presents it: inside the
    /// transaction when the layer presents with one (resize), otherwise through the queue.
    /// Returns the acquire time in milliseconds, or `None` when no drawable came.
    pub(crate) fn present(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        cause: Cause,
        input: Option<(&'static str, f64)>,
        details: serde_json::Map<String, serde_json::Value>,
        draw: impl FnOnce(&wgpu::TextureView, (u32, u32)),
    ) -> Option<f64> {
        let layer = self.layer_ref();
        let size = layer.drawableSize();
        if size.width < 1.0 || size.height < 1.0 {
            return None;
        }
        let acquire_start = telemetry::now();
        let drawable = layer.nextDrawable()?;
        let acquired = telemetry::now();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a drawable's size in pixels is a small positive whole number"
        )]
        let (width, height) = (size.width as u32, size.height as u32);
        let raw = drawable.texture();
        // SAFETY: the drawable's texture is a 2D BGRA8 texture of the drawable's size, alive
        // until the drawable is presented; wgpu takes it as an uninitialized render target.
        let hal_texture = unsafe {
            wgpu::hal::metal::Device::texture_from_raw(
                raw,
                FORMAT,
                MTLTextureType::Type2D,
                1,
                1,
                wgpu::hal::CopyExtent {
                    width,
                    height,
                    depth: 1,
                },
                None,
            )
        };
        let extent = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        // SAFETY: the hal texture above describes this descriptor's texture exactly.
        let texture = unsafe {
            device.create_texture_from_hal::<Metal>(
                hal_texture,
                &wgpu::TextureDescriptor {
                    label: Some("drawable"),
                    size: extent,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                },
                wgpu::TextureUses::UNINITIALIZED,
            )
        };
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let draw_start = telemetry::now();
        draw(&view, (width, height));
        let drawn = telemetry::now();

        let frame = self.ivars().frames.get() + 1;
        self.ivars().frames.set(frame);
        let transactional = layer.presentsWithTransaction();
        let target = self.ivars().target.get();
        let view_size = self.bounds().size;
        let handler = RcBlock::new(move |presented: NonNull<ProtocolObject<dyn MTLDrawable>>| {
            // SAFETY: Core Animation hands the presented drawable, alive for the call.
            let presented_at = unsafe { presented.as_ref() }.presentedTime();
            let mut line = details.clone();
            line.insert("frame".into(), frame.into());
            line.insert("cause".into(), cause.name().into());
            line.insert("transaction".into(), transactional.into());
            line.insert("presented".into(), presented_at.into());
            line.insert("input_kind".into(), input.map(|i| i.0).into());
            line.insert("input_ts".into(), input.map(|i| i.1).into());
            line.insert("drawable".into(), json!([width, height]));
            line.insert("view".into(), json!([view_size.width, view_size.height]));
            line.insert(
                "acquire_ms".into(),
                ((acquired - acquire_start) * 1e3).into(),
            );
            line.insert("draw_ms".into(), ((drawn - draw_start) * 1e3).into());
            line.insert("rendered".into(), acquire_start.into());
            line.insert("target".into(), target.into());
            telemetry::event("present", serde_json::Value::Object(line));
        });
        // SAFETY: the block is retained for the drawable's lifetime by Core Animation.
        unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(&handler)) };

        // SAFETY: the queue was made on the Metal backend; the hal handle lives for the call.
        let hal_queue = unsafe { queue.as_hal::<Metal>() }.expect("a Metal queue");
        let command_buffer = hal_queue
            .as_raw()
            .commandBuffer()
            .expect("a command buffer");
        if transactional {
            // Apple's sequence for presentsWithTransaction: commit, wait until scheduled, present.
            command_buffer.commit();
            command_buffer.waitUntilScheduled();
            drawable.present();
        } else {
            command_buffer.presentDrawable(ProtocolObject::from_ref(&*drawable));
            command_buffer.commit();
        }
        Some((acquired - acquire_start) * 1e3)
    }
}
