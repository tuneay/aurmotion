//! The native canvas: an `NSView` backed by a `CAMetalLayer` that wgpu draws into.
//!
//! wgpu renders into the layer's drawable texture; this module acquires and presents
//! the drawable itself. That is what gives us the two things the spike has to measure:
//! `presentsWithTransaction` during resize, and `MTLDrawable.presentedTime` for
//! input-to-photon latency.

use std::cell::{Cell, OnceCell, RefCell};
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSColor, NSEvent, NSEventModifierFlags, NSEventPhase, NSMenu,
    NSMenuItem, NSResponder, NSTrackingArea, NSTrackingAreaOptions, NSView, NSWindow,
};
use objc2_foundation::{
    NSNumber, NSObjectNSKeyValueCoding, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize,
    ns_string,
};
use objc2_metal::{MTLCommandBuffer, MTLCommandQueue, MTLDrawable, MTLPixelFormat, MTLTextureType};
use objc2_quartz_core::{
    CADisplayLink, CAFrameRateRange, CALayer, CAMetalDrawable, CAMetalLayer, kCAGravityTopLeft,
};
use serde_json::json;
use wgpu::hal::api::Metal;

use crate::log;

/// Fixed width of the web panel, in points.
pub const PANEL_WIDTH: f64 = 320.0;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

#[repr(C)]
#[derive(Clone, Copy)]
struct Uniforms {
    size: [f32; 2],
    pointer: [f32; 2],
    pan: [f32; 2],
    time: f32,
    zoom: f32,
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

/// Why a frame was drawn. Logged with every present.
#[derive(Clone, Copy)]
enum Cause {
    Tick,
    Resize,
}

/// Instance state of [`MetalView`].
pub struct Ivars {
    layer: OnceCell<Retained<CAMetalLayer>>,
    gpu: OnceCell<Gpu>,
    link: OnceCell<Retained<CADisplayLink>>,
    started: f64,
    frame: Cell<u64>,
    /// Pointer in device pixels, top-left origin.
    pointer: Cell<[f32; 2]>,
    pan: Cell<[f32; 2]>,
    zoom: Cell<f32>,
    /// Oldest input event not yet drawn: (kind, NSEvent.timestamp).
    pending_input: Cell<Option<(&'static str, f64)>>,
    /// Draw synchronously inside the resize transaction.
    sync_resize: Cell<bool>,
    /// Programmatic resize stress: start time, if running.
    stress: Cell<Option<f64>>,
    /// `P1_AUTORUN=1`: next scripted stage and when it may start.
    autorun: Cell<Option<u8>>,
    autorun_at: Cell<f64>,
    /// Synthetic input until this time: one virtual event per tick at a random phase.
    synthetic_until: Cell<f64>,
    rng: Cell<u64>,
    tick: Cell<u64>,
    /// `CADisplayLink.targetTimestamp` of the current tick.
    target: Cell<f64>,
    stress_origin: Cell<NSRect>,
    drawn_this_tick: Cell<bool>,
    webview: RefCell<Option<Retained<NSView>>>,
}

define_class!(
    #[unsafe(super(NSView, NSResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "P1MetalView"]
    #[ivars = Ivars]
    pub struct MetalView;

    impl MetalView {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(isOpaque))]
        fn is_opaque(&self) -> bool {
            true
        }

        #[unsafe(method_id(makeBackingLayer))]
        fn make_backing_layer(&self) -> Retained<CALayer> {
            let layer = CAMetalLayer::new();
            layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
            layer.setFramebufferOnly(true);
            // Stale frames leave the magenta window background visible instead of stretching,
            // so a screen recording can count them.
            unsafe { layer.setContentsGravity(kCAGravityTopLeft) };
            layer.setNeedsDisplayOnBoundsChange(false);
            if let Some(count) = std::env::var("P1_DRAWABLES").ok().and_then(|v| v.parse().ok()) {
                layer.setMaximumDrawableCount(count);
            }
            if std::env::var_os("P1_NO_VSYNC").is_some() {
                // In a composited window this hands frames to WindowServer without waiting
                // for vsync; WindowServer still composites on vsync, so nothing tears.
                layer.setDisplaySyncEnabled(false);
            }
            log::event(
                "layer",
                json!({ "max_drawables": layer.maximumDrawableCount(), "display_sync": layer.displaySyncEnabled() }),
            );
            let _ = self.ivars().layer.set(layer.clone());
            Retained::into_super(layer)
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            log::event("native_focus", json!({ "focused": true }));
            true
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            log::event("native_focus", json!({ "focused": false }));
            true
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            let _: () = unsafe { msg_send![super(self), setFrameSize: size] };
            self.on_resize();
        }

        #[unsafe(method(viewDidChangeBackingProperties))]
        fn view_did_change_backing_properties(&self) {
            self.update_scale();
        }

        #[unsafe(method(viewWillStartLiveResize))]
        fn view_will_start_live_resize(&self) {
            let _: () = unsafe { msg_send![super(self), viewWillStartLiveResize] };
            log::event("live_resize", json!({ "phase": "start", "sync": self.ivars().sync_resize.get() }));
            self.set_transactional(self.ivars().sync_resize.get());
        }

        #[unsafe(method(viewDidEndLiveResize))]
        fn view_did_end_live_resize(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidEndLiveResize] };
            log::event("live_resize", json!({ "phase": "end" }));
            self.set_transactional(false);
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            if let Some(window) = self.window() {
                window.makeFirstResponder(Some(self));
            }
            log::event("native_mouse", json!({ "type": "down", "ts": event.timestamp(), "clicks": event.clickCount() }));
            self.pointer_event("down", event);
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            self.pointer_event("move", event);
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            self.pointer_event("drag", event);
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            let mtm = self.mtm();
            let menu = NSMenu::new(mtm);
            for title in ["Native context menu", "It must draw above the canvas", "and above the web panel"] {
                let item = unsafe {
                    NSMenuItem::initWithTitle_action_keyEquivalent(
                        NSMenuItem::alloc(mtm),
                        &objc2_foundation::NSString::from_str(title),
                        None,
                        ns_string!(""),
                    )
                };
                menu.addItem(&item);
            }
            log::event("native_context_menu", json!({ "ts": event.timestamp() }));
            NSMenu::popUpContextMenu_withEvent_forView(&menu, event, self);
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            let scale = self.scale() as f32;
            let [x, y] = self.ivars().pan.get();
            let (dx, dy) = (event.scrollingDeltaX() as f32, event.scrollingDeltaY() as f32);
            let factor = if event.hasPreciseScrollingDeltas() { scale } else { 10.0 * scale };
            self.ivars().pan.set([x + dx * factor, y + dy * factor]);
            log::event(
                "native_scroll",
                json!({
                    "ts": event.timestamp(),
                    "dx": dx,
                    "dy": dy,
                    "precise": event.hasPreciseScrollingDeltas(),
                    "phase": phase_name(event.phase()),
                    "momentum": phase_name(event.momentumPhase()),
                }),
            );
            self.note_input("scroll", event.timestamp());
        }

        #[unsafe(method(magnifyWithEvent:))]
        fn magnify_with_event(&self, event: &NSEvent) {
            let m = event.magnification() as f32;
            let zoom = (self.ivars().zoom.get() * (1.0 + m)).clamp(0.1, 20.0);
            self.ivars().zoom.set(zoom);
            log::event(
                "native_magnify",
                json!({ "ts": event.timestamp(), "m": m, "zoom": zoom, "phase": phase_name(event.phase()) }),
            );
            self.note_input("magnify", event.timestamp());
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let chars = event.charactersIgnoringModifiers().map(|s| s.to_string()).unwrap_or_default();
            log::event(
                "native_key",
                json!({
                    "ts": event.timestamp(),
                    "key": chars,
                    "code": event.keyCode(),
                    "repeat": event.isARepeat(),
                    "cmd": event.modifierFlags().contains(NSEventModifierFlags::Command),
                }),
            );
            match chars.as_str() {
                "\t" => {
                    if let (Some(window), Some(next)) = (self.window(), unsafe { self.nextKeyView() }) {
                        window.makeFirstResponder(Some(&next));
                    }
                }
                "s" => {
                    let sync = !self.ivars().sync_resize.get();
                    self.ivars().sync_resize.set(sync);
                    log::event("mode", json!({ "sync_resize": sync }));
                }
                "r" => self.start_stress(),
                _ => {}
            }
        }

        #[unsafe(method(step:))]
        fn step(&self, link: &CADisplayLink) {
            self.ivars().drawn_this_tick.set(false);
            self.ivars().tick.set(self.ivars().tick.get() + 1);
            self.ivars().target.set(link.targetTimestamp());
            if self.ivars().tick.get() % 30 == 1 {
                self.log_environment();
            }
            self.drive_synthetic();
            self.drive_autorun();
            self.drive_stress();
            if !self.ivars().drawn_this_tick.get() {
                self.render(Cause::Tick);
            }
        }
    }
);

impl MetalView {
    fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            layer: OnceCell::new(),
            gpu: OnceCell::new(),
            link: OnceCell::new(),
            started: log::now(),
            frame: Cell::new(0),
            pointer: Cell::new([-100.0, -100.0]),
            pan: Cell::new([0.0, 0.0]),
            zoom: Cell::new(1.0),
            pending_input: Cell::new(None),
            sync_resize: Cell::new(std::env::var("P1_SYNC").map_or(true, |v| v != "0")),
            stress: Cell::new(None),
            autorun: Cell::new(std::env::var_os("P1_AUTORUN").map(|_| 0)),
            autorun_at: Cell::new(log::now() + 2.0),
            synthetic_until: Cell::new(0.0),
            rng: Cell::new(0x9E37_79B9_7F4A_7C15),
            tick: Cell::new(0),
            target: Cell::new(0.0),
            stress_origin: Cell::new(NSRect::ZERO),
            drawn_this_tick: Cell::new(false),
            webview: RefCell::new(None),
        });
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        this.setWantsLayer(true);
        this
    }

    fn layer_ref(&self) -> &CAMetalLayer {
        self.ivars()
            .layer
            .get()
            .expect("backing layer exists once wantsLayer is set")
    }

    fn scale(&self) -> f64 {
        self.window().map_or(2.0, |w| w.backingScaleFactor())
    }

    fn drawable_size(&self) -> NSSize {
        let size = self.bounds().size;
        let scale = self.scale();
        NSSize::new((size.width * scale).round(), (size.height * scale).round())
    }

    fn update_scale(&self) {
        let Some(layer) = self.ivars().layer.get() else {
            return;
        };
        let scale = self.scale();
        layer.setContentsScale(scale);
        layer.setDrawableSize(self.drawable_size());
        let screen = self.window().and_then(|w| w.screen());
        log::event(
            "backing",
            json!({
                "scale": scale,
                "bounds": [self.bounds().size.width, self.bounds().size.height],
                "drawable": [self.drawable_size().width, self.drawable_size().height],
                "screen_max_fps": screen.as_ref().map(|s| s.maximumFramesPerSecond()),
                "screen_frame": screen.as_ref().map(|s| [s.frame().size.width, s.frame().size.height]),
            }),
        );
    }

    /// Whether the numbers of this second are valid: an occluded or inactive window
    /// is composited differently.
    fn log_environment(&self) {
        let Some(window) = self.window() else { return };
        const VISIBLE: usize = 1 << 1;
        let occlusion: usize = unsafe { msg_send![&*window, occlusionState] };
        let app = objc2_app_kit::NSApplication::sharedApplication(self.mtm());
        let low_power = objc2_foundation::NSProcessInfo::processInfo().isLowPowerModeEnabled();
        log::event(
            "env",
            json!({
                "visible": occlusion & VISIBLE != 0,
                "key": window.isKeyWindow(),
                "active": app.isActive(),
                "low_power": low_power,
                "frame": [window.frame().origin.x, window.frame().origin.y, window.frame().size.width, window.frame().size.height],
                "on_screen": window.isOnActiveSpace() && window.isVisible(),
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
        // In sync mode the new frame is drawn now, inside the same Core Animation
        // transaction that moves the views. Otherwise it waits for the next vsync tick.
        if self.ivars().sync_resize.get() && self.ivars().gpu.get().is_some() {
            let manual = !self.inLiveResize() && !layer.presentsWithTransaction();
            if manual {
                layer.setPresentsWithTransaction(true);
            }
            self.render(Cause::Resize);
            if manual {
                layer.setPresentsWithTransaction(false);
            }
        }
    }

    fn pointer_event(&self, kind: &'static str, event: &NSEvent) {
        let local = self.convertPoint_fromView(event.locationInWindow(), None);
        let scale = self.scale();
        let height = self.bounds().size.height;
        self.ivars().pointer.set([
            (local.x * scale) as f32,
            ((height - local.y) * scale) as f32,
        ]);
        self.note_input(kind, event.timestamp());
    }

    fn note_input(&self, kind: &'static str, ts: f64) {
        if self.ivars().pending_input.get().is_none() {
            self.ivars().pending_input.set(Some((kind, ts)));
        }
    }

    /// Scripted run for screen recordings: stress with sync on, then with sync off, then quit.
    fn drive_autorun(&self) {
        let ivars = self.ivars();
        let Some(stage) = ivars.autorun.get() else {
            return;
        };
        if ivars.stress.get().is_some() || log::now() < ivars.autorun_at.get() {
            return;
        }
        match stage {
            0 => {
                ivars.synthetic_until.set(log::now() + 4.0);
                ivars.autorun_at.set(log::now() + 5.0);
                log::event("synthetic", json!({ "phase": "start" }));
            }
            1 | 2 => {
                ivars.sync_resize.set(stage == 1);
                self.start_stress();
            }
            _ => {
                log::event("autorun", json!({ "phase": "end" }));
                std::process::exit(0);
            }
        }
        ivars.autorun.set(Some(stage + 1));
    }

    /// A virtual input event uniformly placed in the last frame interval, as if it had
    /// arrived from the HID system at a random moment. Measures our pipeline only.
    fn drive_synthetic(&self) {
        let ivars = self.ivars();
        let now = log::now();
        if now > ivars.synthetic_until.get() {
            return;
        }
        // xorshift64: seeded, so a run is reproducible.
        let mut x = ivars.rng.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        ivars.rng.set(x);
        let phase = (x >> 11) as f64 / (1u64 << 53) as f64;
        self.note_input("synthetic", now - phase / 120.0);
    }

    fn start_stress(&self) {
        let Some(window) = self.window() else { return };
        self.ivars().stress_origin.set(window.frame());
        self.ivars().stress.set(Some(log::now()));
        log::event(
            "stress",
            json!({ "phase": "start", "sync": self.ivars().sync_resize.get() }),
        );
    }

    /// Eight seconds of programmatic window resizing, one step per vsync.
    fn drive_stress(&self) {
        let Some(start) = self.ivars().stress.get() else {
            return;
        };
        let Some(window) = self.window() else { return };
        let origin = self.ivars().stress_origin.get();
        let t = log::now() - start;
        if t > 8.0 {
            self.ivars().stress.set(None);
            window.setFrame_display(origin, true);
            log::event("stress", json!({ "phase": "end" }));
            self.ivars().autorun_at.set(log::now() + 1.5);
            return;
        }
        let every = std::env::var("P1_STRESS_EVERY")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1u64);
        if !self.ivars().tick.get().is_multiple_of(every) {
            return;
        }
        let phase = t * std::f64::consts::TAU / 2.0;
        let width = (origin.size.width + 300.0 * phase.sin()).round();
        let height = (origin.size.height - 160.0 + 160.0 * (phase * 0.5).cos()).round();
        let top = origin.origin.y + origin.size.height;
        let frame = NSRect::new(
            NSPoint::new(origin.origin.x, top - height),
            NSSize::new(width, height),
        );
        window.setFrame_display(frame, true);
    }

    fn start(&self) {
        let gpu = pollster::block_on(Gpu::new());
        let hal_device = unsafe { gpu.device.as_hal::<Metal>() }.expect("Metal device");
        self.layer_ref().setDevice(Some(hal_device.raw_device()));
        drop(hal_device);
        let _ = self.ivars().gpu.set(gpu);
        self.update_scale();

        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                NSTrackingAreaOptions::MouseMoved
                    | NSTrackingAreaOptions::ActiveAlways
                    | NSTrackingAreaOptions::InVisibleRect,
                Some(self),
                None,
            )
        };
        self.addTrackingArea(&area);

        let link = unsafe { self.displayLinkWithTarget_selector(self, sel!(step:)) };
        link.setPreferredFrameRateRange(CAFrameRateRange {
            minimum: 60.0,
            maximum: 120.0,
            preferred: 120.0,
        });
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        let _ = self.ivars().link.set(link);
    }

    fn render(&self, cause: Cause) {
        let Some(gpu) = self.ivars().gpu.get() else {
            return;
        };
        let layer = self.layer_ref();
        let size = layer.drawableSize();
        if size.width < 1.0 || size.height < 1.0 {
            return;
        }
        let acquire_start = log::now();
        let Some(drawable) = layer.nextDrawable() else {
            log::event("drawable_timeout", json!({}));
            return;
        };
        let acquired = log::now();
        let (width, height) = (size.width as u32, size.height as u32);
        let ivars = self.ivars();
        let uniforms = Uniforms {
            size: [width as f32, height as f32],
            pointer: ivars.pointer.get(),
            pan: ivars.pan.get(),
            time: (log::now() - ivars.started) as f32,
            zoom: ivars.zoom.get(),
        };
        gpu.draw(&drawable, width, height, uniforms);

        let frame = ivars.frame.get() + 1;
        ivars.frame.set(frame);
        let input = ivars.pending_input.take();
        let transactional = layer.presentsWithTransaction();
        let cause = match cause {
            Cause::Tick => "tick",
            Cause::Resize => "resize",
        };
        let view_size = self.bounds().size;
        let target = ivars.target.get();
        let handler = RcBlock::new(move |presented: NonNull<ProtocolObject<dyn MTLDrawable>>| {
            let presented_at = unsafe { presented.as_ref() }.presentedTime();
            log::event(
                "present",
                json!({
                    "frame": frame,
                    "cause": cause,
                    "transaction": transactional,
                    "presented": presented_at,
                    "input_kind": input.map(|i| i.0),
                    "input_ts": input.map(|i| i.1),
                    "drawable": [width, height],
                    "view": [view_size.width, view_size.height],
                    "acquire_ms": (acquired - acquire_start) * 1e3,
                    "rendered": acquire_start,
                    "target": target,
                }),
            );
        });
        unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(&handler)) };

        let hal_queue = unsafe { gpu.queue.as_hal::<Metal>() }.expect("Metal queue");
        let command_buffer = hal_queue.as_raw().commandBuffer().expect("command buffer");
        if transactional {
            // Apple's documented sequence for presentsWithTransaction.
            command_buffer.commit();
            command_buffer.waitUntilScheduled();
            drawable.present();
        } else {
            command_buffer.presentDrawable(ProtocolObject::from_ref(&*drawable));
            command_buffer.commit();
        }
        ivars.drawn_this_tick.set(true);
    }
}

impl Gpu {
    async fn new() -> Self {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = wgpu::Backends::METAL;
        let instance = wgpu::Instance::new(descriptor);
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .expect("Metal adapter");
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("Metal device");
        let shader = device.create_shader_module(wgpu::include_wgsl!("canvas.wgsl"));
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("uniforms"),
            size: size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("canvas"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(FORMAT.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            device,
            queue,
            pipeline,
            uniforms,
            bind_group,
        }
    }

    fn draw(
        &self,
        drawable: &ProtocolObject<dyn CAMetalDrawable>,
        width: u32,
        height: u32,
        uniforms: Uniforms,
    ) {
        let raw = drawable.texture();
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
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = unsafe {
            self.device.create_texture_from_hal::<Metal>(
                hal_texture,
                &wgpu::TextureDescriptor {
                    label: Some("drawable"),
                    size,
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
        self.queue
            .write_buffer(&self.uniforms, 0, bytes_of(&uniforms));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("canvas"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }
}

fn bytes_of(u: &Uniforms) -> &[u8] {
    // SAFETY: `Uniforms` is `repr(C)`, made only of `f32`, and has no padding.
    unsafe {
        std::slice::from_raw_parts((u as *const Uniforms).cast::<u8>(), size_of::<Uniforms>())
    }
}

fn phase_name(phase: NSEventPhase) -> &'static str {
    match phase {
        NSEventPhase::Began => "began",
        NSEventPhase::Stationary => "stationary",
        NSEventPhase::Changed => "changed",
        NSEventPhase::Ended => "ended",
        NSEventPhase::Cancelled => "cancelled",
        NSEventPhase::MayBegin => "may_begin",
        _ => "none",
    }
}

thread_local! {
    static CANVAS: RefCell<Option<Retained<MetalView>>> = const { RefCell::new(None) };
}

/// Splits the window: the canvas on the left, the web panel at a fixed width on the right.
///
/// # Safety
/// `webview` must be the window's `WKWebView` and `window` its `NSWindow`. Main thread only.
pub unsafe fn install(webview: *mut AnyObject, window: *mut AnyObject) {
    let mtm = MainThreadMarker::new().expect("install runs on the main thread");
    let webview: Retained<NSView> =
        unsafe { Retained::retain(webview.cast()) }.expect("WKWebView pointer");
    let window: Retained<NSWindow> =
        unsafe { Retained::retain(window.cast()) }.expect("NSWindow pointer");
    let parent = unsafe { webview.superview() }.expect("webview has a parent view");
    let bounds = parent.bounds();

    // Magenta is the "gap" colour: it can only appear where neither surface drew.
    let magenta = NSColor::magentaColor();
    window.setBackgroundColor(Some(&magenta));
    unsafe {
        webview.setValue_forKey(
            Some(&NSNumber::new_bool(false)),
            ns_string!("drawsBackground"),
        );
        let _: () = msg_send![&webview, setUnderPageBackgroundColor: &*magenta];
    }

    // Control condition: the same window without a visible web view.
    let control = std::env::var_os("P1_NO_WEBVIEW").is_some();
    let panel = if control { 0.0 } else { PANEL_WIDTH };
    webview.setHidden(control);
    // Mitigation: a web view as tall as the screen, pinned to the top and clipped by the
    // window, never changes height while the window does, so WebKit has nothing to re-lay out.
    let tall = std::env::var_os("P1_TALL_WEBVIEW").is_some();
    let web_height = if tall {
        window.screen().map_or(bounds.size.height, |s| {
            s.frame().size.height.max(bounds.size.height)
        })
    } else {
        bounds.size.height
    };
    webview.setFrame(NSRect::new(
        NSPoint::new(bounds.size.width - panel, bounds.size.height - web_height),
        NSSize::new(PANEL_WIDTH, web_height),
    ));
    webview.setAutoresizingMask(if tall {
        NSAutoresizingMaskOptions::ViewMinXMargin | NSAutoresizingMaskOptions::ViewMinYMargin
    } else {
        NSAutoresizingMaskOptions::ViewMinXMargin | NSAutoresizingMaskOptions::ViewHeightSizable
    });

    let canvas = MetalView::new(
        mtm,
        NSRect::new(
            NSPoint::ZERO,
            NSSize::new(bounds.size.width - panel, bounds.size.height),
        ),
    );
    canvas.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    parent.addSubview(&canvas);
    unsafe {
        canvas.setNextKeyView(Some(&webview));
        webview.setNextKeyView(Some(&canvas));
    }
    *canvas.ivars().webview.borrow_mut() = Some(webview.clone());
    canvas.start();

    log::event(
        "install",
        json!({
            "window": [window.frame().size.width, window.frame().size.height],
            "scale": window.backingScaleFactor(),
            "window_number": window.windowNumber(),
            "panel_width": panel,
            "control_no_webview": control,
            "tall_webview": tall,
        }),
    );
    CANVAS.with(|c| *c.borrow_mut() = Some(canvas));
}

/// Gives keyboard focus to the canvas. Main thread only.
pub fn focus() {
    CANVAS.with(|c| {
        if let Some(canvas) = c.borrow().as_ref()
            && let Some(window) = canvas.window()
        {
            let ok = window.makeFirstResponder(Some(canvas));
            log::event("focus_canvas_request", json!({ "ok": ok }));
        }
    });
}
