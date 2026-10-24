//! The macOS shell (ADR 0067, ADR 0068): the Tauri window, the engine's surface installed over
//! it, the playhead and its clock, the frame cache, the projection the panels subscribe to and
//! the commands they send. All of this lives on the main thread; the engine renders on its own
//! thread and the panels run in the web view.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use atelier_tokens::{DARK, LIGHT, Motion, Palette, Spring, motion};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, msg_send};
use objc2_app_kit::{
    NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSAutoresizingMaskOptions,
    NSBackingStoreType, NSColor, NSImage, NSView, NSWindow, NSWindowButton, NSWindowOcclusionState,
    NSWindowOrderingMode, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSData, NSNumber, NSObjectNSKeyValueCoding, NSPoint, NSRect, NSSize, ns_string,
};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::bridge::{
    CacheView, Command, LAYOUT_EVENT, Layout, PROJECTION_EVENT, PlaybackView, Projection,
    RecordView, ShownFrame,
};
use crate::cache::{Cached, FrameCache};
use crate::draw::{self, Anchor, Film, Text, View};
use crate::engine::{Engine, OpenRequest, Opened, Reply};
use crate::layout::{Hit, PxRect, Regions, Size, Timeline};
use crate::present::{Batch, Presenter, Quad};
use crate::text::{Raster, TextCache};
use crate::time::{self, Follower, Playback, float, round_frame};
use crate::view::{Cause, FORMAT, Key, Pointer, SurfaceView};
use crate::{dialog, telemetry};

thread_local! {
    static SHELL: RefCell<Option<Shell>> = const { RefCell::new(None) };
}

/// The open film and its playhead.
struct OpenFilm {
    generation: u64,
    opened: Opened,
    playback: Playback,
    /// The drawn playhead, following the pointer on `motion.drag`.
    follower: Follower,
    /// The frame on the sheet: its number, its texture and the cached frame.
    uploaded: Option<(i64, wgpu::Texture, Arc<Cached>)>,
    /// How long the last upload took, in milliseconds.
    upload_ms: f64,
    /// The document's path and its asset files, for adding assets.
    paths: (PathBuf, Vec<PathBuf>),
}

impl OpenFilm {
    fn len(&self) -> i64 {
        (self.opened.frames.end - self.opened.frames.start).max(1)
    }

    fn clamp(&self, frame: i64) -> i64 {
        frame.clamp(self.opened.frames.start, self.opened.frames.end - 1)
    }
}

/// A scripted run for the measurements: `ATELIER_DESKTOP_RUN=wait:2,play:8,scrub:4,stress:8,quit`.
#[derive(Clone, Debug, PartialEq)]
enum Stage {
    Wait(f64),
    Play(f64),
    Scrub(f64),
    Stress(f64),
    Quit,
}

struct Script {
    stages: Vec<Stage>,
    index: usize,
    started: Option<f64>,
    stress_origin: Option<NSRect>,
    rng: u64,
}

impl Script {
    fn from_env() -> Script {
        let stages = std::env::var("ATELIER_DESKTOP_RUN")
            .ok()
            .map(|v| {
                v.split(',')
                    .filter_map(|s| {
                        let (name, arg) = s.split_once(':').unwrap_or((s, ""));
                        let seconds = arg.parse::<f64>().ok();
                        match name.trim() {
                            "wait" => Some(Stage::Wait(seconds.unwrap_or(1.0))),
                            "play" => Some(Stage::Play(seconds.unwrap_or(5.0))),
                            "scrub" => Some(Stage::Scrub(seconds.unwrap_or(4.0))),
                            "stress" => Some(Stage::Stress(seconds.unwrap_or(8.0))),
                            "quit" => Some(Stage::Quit),
                            _ => None,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        Script {
            stages,
            index: 0,
            started: None,
            stress_origin: None,
            rng: 0x9E37_79B9_7F4A_7C15,
        }
    }

    /// xorshift64: seeded, so a run is reproducible.
    fn random(&mut self) -> f64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        #[expect(
            clippy::cast_precision_loss,
            reason = "53 random bits as a fraction of one"
        )]
        let unit = (x >> 11) as f64 / (1u64 << 53) as f64;
        unit
    }
}

/// The shell's state, on the main thread.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags: the motion setting, a drag, a redraw, the window, a quit"
)]
struct Shell {
    window: WebviewWindow,
    ns_window: Retained<NSWindow>,
    view: Retained<SurfaceView>,
    engine: Engine,
    presenter: Presenter,
    text: TextCache,
    cache: FrameCache,
    film: Option<OpenFilm>,
    /// An open in flight: its generation and paths.
    pending: Option<(u64, PathBuf, Vec<PathBuf>)>,
    /// The open came from the picker: a document with missing assets asks for them at once.
    picked: bool,
    projection: Projection,
    emitted: Option<Projection>,
    palette: &'static Palette,
    reduced_motion: bool,
    scrubbing: bool,
    /// The oldest input not yet on screen: its kind and `NSEvent.timestamp`.
    pending_input: Option<(&'static str, f64)>,
    dirty: bool,
    shown: bool,
    wanted: (Option<i64>, Vec<i64>),
    layout_sent: Option<Layout>,
    script: Script,
    /// The scripted run asked to quit: the shell is torn down outside its own borrow.
    quit: bool,
    /// Projections emitted so far, and the last one's size in bytes.
    emits: u64,
    emit_bytes: usize,
    /// Display link ticks so far.
    ticks: u64,
    /// A window frame the scripted stress asks for; set outside the shell's borrow, so the
    /// resize's synchronous present reaches the shell.
    pending_frame: Option<NSRect>,
    /// The panel has mounted and painted its first layout (its `ready` command).
    panel_ready: bool,
    /// When the shell was installed, for the cap on waiting for the panel.
    installed_at: f64,
}

/// Runs `f` on the shell unless the shell is busy (a re-entrant `AppKit` call) or not installed.
fn with<R>(f: impl FnOnce(&mut Shell) -> R) -> Option<R> {
    SHELL
        .try_with(|cell| {
            let mut slot = cell.try_borrow_mut().ok()?;
            slot.as_mut().map(f)
        })
        .ok()
        .flatten()
}

/// Arrow keys arrive as `AppKit`'s private-use characters; Home and End too.
const LEFT: char = '\u{f702}';
const RIGHT: char = '\u{f703}';
const HOME: char = '\u{f729}';
const END: char = '\u{f72b}';

/// The drag spring for the playhead: `motion.drag`.
fn drag_spring() -> Spring {
    match motion::DRAG {
        Motion::Spring(s) => s,
        _ => Spring {
            response: 0.15,
            bounce: 0.14,
        },
    }
}

/// Frames to render ahead of the playhead: one second of the film, but never more than the
/// cache holds beside the frame on the sheet and the next, so prefetching does not evict what
/// it just rendered.
fn prefetch(film: &OpenFilm) -> i64 {
    let fps = film.opened.fps;
    let second = ((fps.num + fps.den - 1) / fps.den).clamp(8, 120);
    let frame_bytes = u64::from(film.opened.width) * u64::from(film.opened.height) * 8;
    let fit = i64::try_from(crate::cache::BUDGET as u64 / frame_bytes.max(1)).unwrap_or(i64::MAX);
    second.min((fit - 2).max(1))
}

/// The app: the window, the surface over it, the engine; then the Tauri run loop.
pub fn run() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let _ = telemetry::open_from_env();
    let outcome = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![command])
        .setup(move |app| {
            let window = app
                .get_webview_window("main")
                .ok_or("the main window is missing")?;
            let shell_window = window.clone();
            let handle = app.handle().clone();
            window.with_webview(move |webview| {
                // SAFETY: Tauri runs this on the main thread with the window's own WKWebView and
                // NSWindow pointers.
                unsafe {
                    install(
                        webview.inner().cast(),
                        webview.ns_window().cast(),
                        shell_window,
                        handle,
                        &args,
                    );
                }
            })?;
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(e) = outcome {
        telemetry::event("fatal", json!({ "error": e.to_string() }));
        std::process::exit(1);
    }
}

/// The panels' one command (`bridge::COMMAND`); it runs on the main thread.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands a command its arguments by value"
)]
fn command(app: AppHandle, command: Command) {
    let _ = app.run_on_main_thread(move || {
        with(|s| s.handle(command));
    });
}

/// Installs the surface over the window and starts the engine. Main thread only.
///
/// # Safety
///
/// `webview` is the window's `WKWebView` and `window` its `NSWindow`.
unsafe fn install(
    webview: *mut AnyObject,
    window: *mut AnyObject,
    tauri_window: WebviewWindow,
    handle: AppHandle,
    args: &[PathBuf],
) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    // SAFETY: the caller promises the pointers are the window's live WKWebView and NSWindow.
    let (webview, ns_window): (Retained<NSView>, Retained<NSWindow>) = unsafe {
        (
            Retained::retain(webview.cast()).expect("a WKWebView"),
            Retained::retain(window.cast()).expect("an NSWindow"),
        )
    };
    let palette = palette(mtm);
    let seam = std::env::var("ATELIER_DESKTOP_SEAM").ok();
    let view = place(mtm, &webview, &ns_window, palette, seam.as_deref());
    let seam = seam.is_some();
    let engine = match Engine::start() {
        Ok(engine) => engine,
        Err(e) => {
            telemetry::event("fatal", json!({ "error": e }));
            #[expect(clippy::print_stderr, reason = "the app cannot start without a GPU")]
            {
                eprintln!("atelier-desktop: {e}");
            }
            std::process::exit(1);
        }
    };
    let presenter = Presenter::new(&engine.device, FORMAT);
    view.start(&engine.device);
    let app = NSApplication::sharedApplication(mtm);
    if let Some(icon) = NSImage::initWithData(
        NSImage::alloc(),
        &NSData::with_bytes(include_bytes!("../icons/icon.png")),
    ) {
        // SAFETY: the shared application on the main thread.
        unsafe { app.setApplicationIconImage(Some(&icon)) };
    }
    log_install(&ns_window, &view, &engine.adapter, seam, args);
    let mut shell = Shell {
        window: tauri_window,
        ns_window,
        view,
        engine,
        presenter,
        text: TextCache::new(),
        cache: FrameCache::new(),
        film: None,
        pending: None,
        picked: false,
        projection: Projection::default(),
        emitted: None,
        palette,
        reduced_motion: reduced_motion(),
        scrubbing: false,
        pending_input: None,
        dirty: true,
        shown: false,
        wanted: (None, Vec::new()),
        layout_sent: None,
        script: Script::from_env(),
        quit: false,
        emits: 0,
        emit_bytes: 0,
        ticks: 0,
        pending_frame: None,
        panel_ready: false,
        installed_at: telemetry::now(),
    };
    let held = match args.split_first() {
        Some((doc, assets)) => {
            shell.open(doc.clone(), assets.to_vec());
            true
        }
        None => false,
    };
    shell.first_frame(held);
    SHELL.with(|cell| *cell.borrow_mut() = Some(shell));
    with(|s| {
        s.send_layout();
        s.show();
    });
    // The window waits for the panel's `ready`; without one it shows after the cap anyway.
    // The display link may not tick while the window is hidden, so a thread asks.
    let app = handle;
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(3100));
        let _ = app.run_on_main_thread(|| {
            with(Shell::show);
        });
    });
}

/// Lays the window out: the ground color, the web view as tall as the screen and pinned to
/// the top (ADR 0019, rule 2), and the surface over the whole window above it.
fn place(
    mtm: MainThreadMarker,
    webview: &NSView,
    ns_window: &NSWindow,
    palette: &Palette,
    seam: Option<&str>,
) -> Retained<SurfaceView> {
    // SAFETY: the web view sits in the window's content view, a live view.
    let parent = unsafe { webview.superview() }.expect("the web view has a parent");
    let bounds = parent.bounds();
    // The window's own ground: the frame color, or magenta for a recording that counts gaps.
    let background = if seam.is_some() {
        NSColor::magentaColor()
    } else {
        let [r, g, b] = palette.frame.to_srgb();
        NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0)
    };
    ns_window.setBackgroundColor(Some(&background));
    // `ATELIER_DESKTOP_SEAM=1`: the web view also shows magenta where it has not painted, as
    // P1 had it (`drawsBackground` off, the under-page color magenta); `=window` keeps the web
    // view opaque and counts only the window's own gaps.
    if seam == Some("1") {
        // SAFETY: WKWebView's drawsBackground and underPageBackgroundColor through key-value
        // coding and a selector it answers.
        unsafe {
            webview.setValue_forKey(
                Some(&NSNumber::new_bool(false)),
                ns_string!("drawsBackground"),
            );
            let _: () = msg_send![webview, setUnderPageBackgroundColor: &*background];
        }
    }
    // Rule 2, both axes: the web view is the screen's size, pinned to the window's top-left
    // corner and clipped by it; it never resizes with the window, so WebKit has nothing to
    // lay out again while the window moves. The page lays itself out to the visible size the
    // `layout` event tells it.
    let screen = ns_window.screen().map(|s| s.frame().size);
    let web_w = screen.map_or(bounds.size.width, |s| s.width.max(bounds.size.width));
    let web_h = screen.map_or(bounds.size.height, |s| s.height.max(bounds.size.height));
    webview.setFrame(NSRect::new(
        NSPoint::new(0.0, bounds.size.height - web_h),
        NSSize::new(web_w, web_h),
    ));
    webview.setAutoresizingMask(NSAutoresizingMaskOptions::ViewMinYMargin);
    let view = SurfaceView::new(mtm, NSRect::new(NSPoint::ZERO, bounds.size));
    view.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    parent.addSubview(&view);
    view
}

/// The install event: the window, its frame and screen, the content view's subviews in order
/// (the web view, then the surface above it: that the canvas has no HTML over it is this
/// order, ADR 0019 rule 4), the adapter and the arguments.
fn log_install(
    ns_window: &NSWindow,
    view: &SurfaceView,
    adapter: &str,
    seam: bool,
    args: &[PathBuf],
) {
    let bounds = view.size();
    let frame = ns_window.frame();
    let screen = ns_window.screen().map(|s| s.frame());
    let hierarchy: Vec<String> = ns_window.contentView().map_or_else(Vec::new, |content| {
        content
            .subviews()
            .iter()
            .flat_map(|v| {
                let inner: Vec<String> = v
                    .subviews()
                    .iter()
                    .map(|w| w.class().name().to_string_lossy().into_owned())
                    .collect();
                std::iter::once(v.class().name().to_string_lossy().into_owned())
                    .chain(inner.into_iter().map(|n| format!("  {n}")))
            })
            .collect()
    });
    telemetry::event(
        "install",
        json!({
            "window": [bounds.0, bounds.1],
            "frame": [frame.origin.x, frame.origin.y, frame.size.width, frame.size.height],
            "screen": screen.map(|s| [s.origin.x, s.origin.y, s.size.width, s.size.height]),
            "scale": ns_window.backingScaleFactor(),
            "window_number": ns_window.windowNumber(),
            "hierarchy": hierarchy,
            "adapter": adapter,
            "seam": seam,
            "args": args.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        }),
    );
}

/// A black window the size of the screen behind the app, for the seam recording: nothing but
/// the app's own gaps can then be magenta in the recorded region.
fn backdrop(mtm: MainThreadMarker, main: &NSWindow) {
    let Some(screen) = main.screen() else {
        return;
    };
    // SAFETY: a borderless window on the main thread, kept alive by AppKit once ordered in.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            screen.frame(),
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    window.setBackgroundColor(Some(&NSColor::blackColor()));
    // SAFETY: the window is kept in BACKDROP, so AppKit must not release it on close.
    unsafe { window.setReleasedWhenClosed(false) };
    window.orderWindow_relativeTo(NSWindowOrderingMode::Below, main.windowNumber());
    BACKDROP.with(|cell| *cell.borrow_mut() = Some(window));
}

thread_local! {
    static BACKDROP: RefCell<Option<Retained<NSWindow>>> = const { RefCell::new(None) };
}

/// The words for a document whose asset files were not all supplied, or none.
fn missing_assets(doc: &crate::bridge::DocumentView) -> Option<String> {
    let missing: Vec<String> = doc
        .assets
        .iter()
        .filter(|a| !a.supplied && a.hash.is_some())
        .map(|a| format!("{} ({}): {}", a.id, kind_name(&a.kind), a.note))
        .collect();
    if missing.is_empty() {
        None
    } else {
        Some(format!(
            "Eksik varlık, kareler çizilemiyor: {}. Varlık ekle… ile dosyayı seç.",
            missing.join("; ")
        ))
    }
}

/// An asset kind in words.
fn kind_name(kind: &str) -> &str {
    match kind {
        "font" => "font",
        "vector" => "vektör",
        "image" => "görsel",
        "video" => "video",
        "audio" => "ses",
        other => other,
    }
}

/// The theme the system is in.
fn palette(mtm: MainThreadMarker) -> &'static Palette {
    let appearance = NSApplication::sharedApplication(mtm).effectiveAppearance();
    // SAFETY: AppKit's appearance name constants.
    let (aqua, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
    let names = NSArray::from_slice(&[aqua, dark]);
    match appearance.bestMatchFromAppearancesWithNames(&names) {
        Some(name) if &*name == dark => &DARK,
        _ => &LIGHT,
    }
}

/// The system's reduce motion setting.
fn reduced_motion() -> bool {
    let workspace = NSWorkspace::sharedWorkspace();
    // SAFETY: a property NSWorkspace answers with a BOOL.
    unsafe { msg_send![&*workspace, accessibilityDisplayShouldReduceMotion] }
}

/// Whether `(x, y)` (points, top-left origin) is the surface's: the canvas or the timeline.
pub(crate) fn is_native(x: f64, y: f64) -> bool {
    with(|s| s.hit(x, y) != Hit::Panel).unwrap_or(false)
}

/// Whether the shell is installed and can present.
pub(crate) fn ready() -> bool {
    with(|_| ()).is_some()
}

/// The view's size or scale changed.
pub(crate) fn layout_changed() {
    with(|s| {
        s.dirty = true;
        s.send_layout();
    });
}

/// The system appearance changed.
pub(crate) fn appearance_changed() {
    with(|s| {
        if let Some(mtm) = MainThreadMarker::new() {
            s.palette = palette(mtm);
        }
        s.reduced_motion = reduced_motion();
        s.dirty = true;
    });
}

/// A press in the surface.
pub(crate) fn pointer_down(p: Pointer) {
    with(|s| s.pointer_down(p));
}

/// A drag in the surface.
pub(crate) fn pointer_drag(p: Pointer) {
    with(|s| s.pointer_drag(p));
}

/// A release in the surface.
pub(crate) fn pointer_up(p: Pointer) {
    with(|s| s.pointer_up(p));
}

/// The pointer moved over the surface.
pub(crate) fn pointer_move(_p: Pointer) {}

/// A key in the surface; `false` when the shell leaves it to the responder chain.
pub(crate) fn key_down(key: &Key) -> bool {
    with(|s| s.key_down(key)).unwrap_or(false)
}

/// A display link tick. A scripted quit tears the shell down here, outside its borrow: the
/// display link stops, the engine thread joins, then the process exits.
pub(crate) fn tick(target: f64) {
    let outcome = with(|s| {
        s.tick(target);
        (
            s.quit,
            s.pending_frame.take().map(|f| (s.ns_window.clone(), f)),
        )
    });
    let Some((quit, resize)) = outcome else {
        return;
    };
    if let Some((window, frame)) = resize {
        // AppKit resizes the views synchronously here; the surface presents inside it.
        window.setFrame_display(frame, true);
    }
    if quit {
        let shell = SHELL
            .try_with(|cell| cell.borrow_mut().take())
            .ok()
            .flatten();
        if let Some(shell) = shell {
            shell.view.stop();
            drop(shell);
        }
        telemetry::event("script", json!({ "phase": "end", "stage": "quit" }));
        std::process::exit(0);
    }
}

/// Presents a frame now (the resize path).
pub(crate) fn present(cause: Cause) {
    with(|s| s.present(cause));
}

impl Shell {
    fn now() -> f64 {
        telemetry::now()
    }

    fn size(&self) -> Size {
        let (width, height) = self.view.size();
        Size { width, height }
    }

    fn timeline(&self) -> Timeline {
        let regions = Regions::of(self.size());
        let (first, end) = self
            .film
            .as_ref()
            .map_or((0, 1), |f| (f.opened.frames.start, f.opened.frames.end));
        Timeline::of(regions.timeline, first, end)
    }

    fn hit(&self, x: f64, y: f64) -> Hit {
        let regions = Regions::of(self.size());
        crate::layout::hit(&regions, &self.timeline(), x, y)
    }

    /// The window's visible size to the panel, when it changed (ADR 0019, rule 2).
    fn send_layout(&mut self) {
        let size = self.size();
        let lights_width = self
            .ns_window
            .standardWindowButton(NSWindowButton::ZoomButton)
            .map_or(0.0, |b| {
                let f = b.frame();
                f.origin.x + f.size.width
            });
        let layout = Layout {
            width: size.width,
            visible_height: size.height,
            scale: self.view.scale(),
            lights_width,
        };
        if self.layout_sent != Some(layout) {
            self.layout_sent = Some(layout);
            let _ = self.window.emit(LAYOUT_EVENT, layout);
            telemetry::event(
                "layout",
                json!({ "w": size.width, "h": size.height, "scale": layout.scale, "lights": lights_width }),
            );
        }
    }

    /// Opens a document with its asset files.
    fn open(&mut self, doc: PathBuf, assets: Vec<PathBuf>) {
        let generation = self.engine.open(OpenRequest {
            path: doc.clone(),
            assets: assets.clone(),
        });
        self.pending = Some((generation, doc, assets));
        self.cache.clear();
        self.film = None;
        self.wanted = (None, Vec::new());
        self.projection.document = None;
        self.projection.shown = None;
        self.projection.error = None;
        self.dirty = true;
    }

    /// The paths the open panel chose: the first `.json` is the document, the rest its assets.
    fn open_paths(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let Some(index) = paths.iter().position(|p| {
            p.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        }) else {
            self.projection.error = Some("belge seçilmedi: niyet belgesi .json dosyasıdır".into());
            self.dirty = true;
            return;
        };
        let mut assets = paths;
        let doc = assets.remove(index);
        self.open(doc, assets);
        self.picked = true;
    }

    /// Asks for the open document's missing asset files, naming them.
    fn prompt_assets(&mut self) {
        let Some(doc) = &self.projection.document else {
            return;
        };
        let names: Vec<String> = doc
            .assets
            .iter()
            .filter(|a| !a.supplied && a.hash.is_some())
            .map(|a| format!("{} ({}): {}", a.id, kind_name(&a.kind), a.note))
            .collect();
        if names.is_empty() {
            return;
        }
        let message = format!(
            "Belgenin eksik varlık dosyalarını seç: {}",
            names.join("; ")
        );
        dialog::pick(&self.ns_window, &message, |paths| {
            with(|s| s.add_assets(paths));
        });
    }

    /// More asset files for the open document: it is reopened with them.
    fn add_assets(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let Some((doc, mut assets)) = self.film.as_ref().map(|f| f.paths.clone()).or_else(|| {
            self.pending
                .as_ref()
                .map(|(_, d, a)| (d.clone(), a.clone()))
        }) else {
            return;
        };
        assets.extend(paths);
        self.open(doc, assets);
        self.picked = true;
    }

    fn handle(&mut self, command: Command) {
        let now = Self::now();
        match command {
            Command::Ready => {
                self.layout_sent = None;
                self.emitted = None;
                self.send_layout();
                self.update_projection();
                self.panel_ready = true;
                self.show();
            }
            Command::OpenDialog => dialog::pick(
                &self.ns_window,
                "Niyet belgesini ve varlık dosyalarını birlikte seç",
                |paths| {
                    with(|s| s.open_paths(paths));
                },
            ),
            Command::Open { path, assets } => {
                self.open(
                    PathBuf::from(path),
                    assets.into_iter().map(PathBuf::from).collect(),
                );
            }
            Command::AddAssetsDialog => dialog::pick(
                &self.ns_window,
                "Belgenin varlık dosyalarını seç",
                |paths| {
                    with(|s| s.add_assets(paths));
                },
            ),
            Command::Play => self.play(now),
            Command::Pause => self.pause(now),
            Command::TogglePlay => self.toggle_play(now),
            Command::GoTo { frame } => self.seek(frame, true, now),
            Command::Step { frames } => self.step(frames, now),
            Command::Home => {
                if let Some(first) = self.film.as_ref().map(|f| f.opened.frames.start) {
                    self.seek(first, true, now);
                }
            }
            Command::End => {
                if let Some(last) = self.film.as_ref().map(|f| f.opened.frames.end - 1) {
                    self.seek(last, true, now);
                }
            }
            Command::Report {
                what,
                width,
                height,
            } => telemetry::event("web_raf", json!({ "what": what, "w": width, "h": height })),
        }
    }

    fn play(&mut self, now: f64) {
        if let Some(film) = &mut self.film {
            let frame = round_frame(film.follower.at(now));
            film.playback.seek(frame, now);
            film.playback.play(now);
            film.follower.reset(float(film.playback.frame_at(now)));
            self.dirty = true;
        }
    }

    fn pause(&mut self, now: f64) {
        if let Some(film) = &mut self.film {
            film.playback.pause(now);
            film.follower.reset(float(film.playback.frame_at(now)));
            self.dirty = true;
        }
    }

    fn toggle_play(&mut self, now: f64) {
        if self.film.as_ref().is_some_and(|f| f.playback.playing()) {
            self.pause(now);
        } else {
            self.play(now);
        }
    }

    /// Moves the playhead; `immediate` jumps, otherwise it follows on `motion.drag`.
    fn seek(&mut self, frame: i64, immediate: bool, now: f64) {
        let reduced = self.reduced_motion;
        if let Some(film) = &mut self.film {
            let frame = film.clamp(frame);
            film.playback.seek(frame, now);
            film.follower.to(float(frame), immediate || reduced, now);
            self.dirty = true;
        }
    }

    fn step(&mut self, frames: i64, now: f64) {
        if let Some(film) = &mut self.film {
            if film.playback.playing() {
                film.playback.pause(now);
            }
            let at = round_frame(film.follower.target());
            let target = film.clamp(at + frames);
            film.playback.seek(target, now);
            film.follower.reset(float(target));
            self.dirty = true;
        }
    }

    fn pointer_down(&mut self, p: Pointer) {
        match self.hit(p.x, p.y) {
            Hit::Ruler | Hit::Lanes => {
                self.scrubbing = true;
                let now = Self::now();
                if self.film.as_ref().is_some_and(|f| f.playback.playing()) {
                    self.pause(now);
                }
                self.note_input("scrub", p.timestamp);
                self.scrub_to(p.x, now);
            }
            _ => {}
        }
    }

    fn pointer_drag(&mut self, p: Pointer) {
        if self.scrubbing {
            self.note_input("scrub", p.timestamp);
            self.scrub_to(p.x, Self::now());
        }
    }

    fn pointer_up(&mut self, _p: Pointer) {
        self.scrubbing = false;
    }

    /// Scrubs to the frame under `x`: the clock goes there at once, the drawn playhead follows.
    fn scrub_to(&mut self, x: f64, now: f64) {
        let frame = self.timeline().x_to_frame(x);
        let reduced = self.reduced_motion;
        if let Some(film) = &mut self.film {
            let target = film.clamp(round_frame(frame));
            film.playback.seek(target, now);
            film.follower.to(float(target), reduced, now);
            self.dirty = true;
        }
    }

    fn note_input(&mut self, kind: &'static str, timestamp: f64) {
        if self.pending_input.is_none() {
            self.pending_input = Some((kind, timestamp));
        }
    }

    fn key_down(&mut self, key: &Key) -> bool {
        let now = Self::now();
        let step = if key.shift { 10 } else { 1 };
        match key.chars.chars().next() {
            Some(' ') => self.toggle_play(now),
            Some(LEFT) => self.step(-step, now),
            Some(RIGHT) => self.step(step, now),
            Some(HOME) => {
                if let Some(first) = self.film.as_ref().map(|f| f.opened.frames.start) {
                    self.seek(first, true, now);
                }
            }
            Some(END) => {
                if let Some(last) = self.film.as_ref().map(|f| f.opened.frames.end - 1) {
                    self.seek(last, true, now);
                }
            }
            Some('o' | 'O') if key.command => self.handle(Command::OpenDialog),
            _ => return false,
        }
        self.note_input("key", key.timestamp);
        true
    }

    /// Takes in what the engine sent.
    fn drain(&mut self) {
        for reply in self.engine.poll() {
            match reply {
                Reply::Opened(Ok(opened)) => {
                    let Some((generation, doc, mut assets)) = self.pending.take() else {
                        continue;
                    };
                    if generation != opened.generation {
                        continue;
                    }
                    assets.extend(opened.found.iter().cloned());
                    telemetry::event(
                        "open",
                        json!({
                            "path": doc.display().to_string(),
                            "frames": [opened.frames.start, opened.frames.end],
                            "size": [opened.width, opened.height],
                            "open_ms": opened.open_ms,
                            "found": opened.found.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
                        }),
                    );
                    let first = opened.frames.start;
                    let thumbnails: Vec<(String, i64)> = opened
                        .view
                        .scenes
                        .iter()
                        .map(|s| (s.id.clone(), s.first_frame))
                        .collect();
                    self.projection.document = Some(opened.view.clone());
                    self.projection.error = missing_assets(&opened.view);
                    let prompt = self.picked && self.projection.error.is_some();
                    self.picked = false;
                    let fps = opened.fps;
                    let end = opened.frames.end;
                    self.film = Some(OpenFilm {
                        generation,
                        opened: *opened,
                        playback: Playback::new(first, end, fps),
                        follower: Follower::new(drag_spring(), float(first)),
                        uploaded: None,
                        upload_ms: 0.0,
                        paths: (doc, assets),
                    });
                    self.engine.want_thumbnails(thumbnails);
                    self.dirty = true;
                    if prompt {
                        self.prompt_assets();
                    }
                }
                Reply::Opened(Err(e)) => {
                    self.pending = None;
                    self.projection.error = Some(e);
                    self.dirty = true;
                }
                Reply::Frame(Ok(cached)) => {
                    if let Some(film) = &self.film
                        && film.generation == cached.generation
                    {
                        let playhead = round_frame(film.follower.target());
                        self.cache.insert(cached, playhead);
                    }
                }
                Reply::Frame(Err((generation, n, e))) => {
                    if self
                        .film
                        .as_ref()
                        .is_some_and(|f| f.generation == generation)
                    {
                        let missing = self.projection.document.as_ref().and_then(missing_assets);
                        if missing.is_some() {
                            // The words already say which file is missing; the code adds nothing.
                            self.projection.error = missing;
                            continue;
                        }
                        let message = format!("kare {n} çizilemedi: {e}");
                        if self.projection.error.as_deref() != Some(&message) {
                            self.projection.error = Some(message);
                            self.dirty = true;
                        }
                    }
                }
                Reply::Thumbnail(t) => {
                    if self
                        .film
                        .as_ref()
                        .is_some_and(|f| f.generation == t.generation)
                        && let Some(doc) = &mut self.projection.document
                        && let Some(scene) = doc.scenes.iter_mut().find(|s| s.id == t.id)
                    {
                        scene.thumbnail = Some(t.data_url);
                    }
                }
            }
        }
    }

    /// The frame the playhead is on at `now` (the clock's while playing, the follower's
    /// otherwise), and whether the drawn playhead is still moving.
    fn playhead(&mut self, target: f64, now: f64) -> Option<i64> {
        let film = self.film.as_mut()?;
        if film.playback.playing() {
            let frame = film.playback.frame_at(target);
            if round_frame(film.follower.target()) != frame {
                film.follower.reset(float(frame));
                self.dirty = true;
            }
            Some(frame)
        } else {
            let value = film.follower.at(now);
            if film.follower.moving() {
                self.dirty = true;
            }
            Some(film.clamp(round_frame(value)))
        }
    }

    /// Asks the engine for the frame on the playhead and the second ahead of it, those not
    /// cached, once per change.
    fn want(&mut self, frame: i64) {
        let Some(film) = &self.film else {
            return;
        };
        let (first, len) = (film.opened.frames.start, film.len());
        let ahead: Vec<i64> = (1..=prefetch(film))
            .map(|k| first + (frame - first + k).rem_euclid(len))
            .filter(|n| !self.cache.has(*n))
            .collect();
        let target = (!self.cache.has(frame)).then_some(frame);
        if (target, &ahead) != (self.wanted.0, &self.wanted.1) {
            self.engine.want(target, ahead.clone());
            self.wanted = (target, ahead);
        }
    }

    /// Puts the playhead's frame on the sheet if it is cached and not there yet.
    fn upload(&mut self, frame: i64) {
        let Some(film) = &mut self.film else {
            return;
        };
        if film.uploaded.as_ref().is_some_and(|(n, _, _)| *n == frame) {
            return;
        }
        let Some(cached) = self.cache.get(frame) else {
            return;
        };
        let started = Self::now();
        if let Ok(texture) =
            self.engine
                .device_gpu()
                .texture_rgba16(cached.width, cached.height, &cached.texels)
        {
            film.upload_ms = (Self::now() - started) * 1e3;
            film.uploaded = Some((frame, texture, Arc::clone(cached)));
            self.dirty = true;
        }
    }

    fn update_projection(&mut self) {
        if let Some(film) = &self.film {
            let frame = film
                .uploaded
                .as_ref()
                .map_or_else(|| round_frame(film.follower.target()), |(n, _, _)| *n);
            let fps = film.opened.fps;
            self.projection.playback = PlaybackView {
                playing: film.playback.playing(),
                frame,
                timecode: time::timecode(frame, fps),
                clock: time::clock(frame, fps),
            };
            self.projection.shown = film.uploaded.as_ref().map(|(n, _, c)| ShownFrame {
                frame: *n,
                hash: c.hash.to_string(),
                record: RecordView::of(&c.record),
                render_ms: c.render_ms,
            });
        } else {
            self.projection.playback = PlaybackView::default();
            self.projection.shown = None;
        }
        self.projection.cached = CacheView {
            frames: self.cache.len(),
            bytes: self.cache.bytes(),
        };
        if self.emitted.as_ref() != Some(&self.projection) {
            let _ = self.window.emit(PROJECTION_EVENT, &self.projection);
            self.emits += 1;
            self.emit_bytes = serde_json::to_vec(&self.projection).map_or(0, |v| v.len());
            self.emitted = Some(self.projection.clone());
        }
    }

    /// Whether this moment's numbers are valid, as P1 checked them: an occluded or inactive
    /// window is composited differently. Every thirtieth tick.
    fn log_environment(&mut self) {
        self.ticks += 1;
        if self.ticks % 30 != 1 {
            return;
        }
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let app = NSApplication::sharedApplication(mtm);
        telemetry::event(
            "env",
            json!({
                "visible": self.ns_window.occlusionState().contains(NSWindowOcclusionState::Visible),
                "key": self.ns_window.isKeyWindow(),
                "active": app.isActive(),
                "on_screen": self.ns_window.isOnActiveSpace() && self.ns_window.isVisible(),
            }),
        );
    }

    fn tick(&mut self, target: f64) {
        let now = Self::now();
        self.log_environment();
        self.drain();
        self.send_layout();
        if let Some(frame) = self.playhead(target, now) {
            self.want(frame);
            self.upload(frame);
        }
        self.update_projection();
        if self.dirty {
            self.present(Cause::Tick);
        }
        self.script(now);
    }

    /// Before the window shows: the first frame, drawn and presented in a transaction (ADR
    /// 0019, rule 3). With a document on the command line, the window waits for its first
    /// frame, up to three seconds.
    fn first_frame(&mut self, held: bool) {
        let started = Self::now();
        loop {
            self.drain();
            if let Some(frame) = self.film.as_ref().map(|f| f.opened.frames.start) {
                self.want(frame);
                self.upload(frame);
            }
            let have_frame = self.film.as_ref().is_some_and(|f| f.uploaded.is_some());
            let failed = self.projection.error.is_some();
            if !held || have_frame || failed || Self::now() - started > 3.0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        self.update_projection();
        self.present(Cause::First);
    }

    /// Shows the window once a frame has been presented and the panel has mounted (ADR 0019,
    /// rule 3: no blank window at launch), or after three seconds without the panel.
    fn show(&mut self) {
        if self.shown || self.view.frames() == 0 {
            return;
        }
        let waited = telemetry::now() - self.installed_at;
        if !self.panel_ready && waited < 3.0 {
            return;
        }
        self.shown = true;
        let _ = self.window.show();
        // Launched from a shell the app is not frontmost; an occluded window's layer is not
        // composited and its drawables report no presentedTime, so the app brings itself up.
        if let Some(mtm) = MainThreadMarker::new() {
            // Cooperative activation (`activate`) is refused for a process the user did not
            // launch; the older call still brings the app up, which the measurements need.
            #[expect(
                deprecated,
                reason = "activate() does not bring a shell-launched process to the front"
            )]
            NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        }
        self.ns_window.makeKeyAndOrderFront(None);
        if std::env::var_os("ATELIER_DESKTOP_SEAM").is_some()
            && let Some(mtm) = MainThreadMarker::new()
        {
            backdrop(mtm, &self.ns_window);
        }
        telemetry::event(
            "shown",
            json!({
                "frames_presented": self.view.frames(),
                "document": self.film.is_some(),
                "panel_ready": self.panel_ready,
                "after_install_ms": waited * 1e3,
            }),
        );
    }

    /// Draws and presents the surface.
    fn present(&mut self, cause: Cause) {
        self.dirty = false;
        let size = self.size();
        let scale = self.view.scale();
        let strings = self.film.as_ref().map(|f| {
            let frame = f
                .uploaded
                .as_ref()
                .map_or_else(|| round_frame(f.follower.target()), |(n, _, _)| *n);
            (
                time::timecode(frame, f.opened.fps),
                f.opened.view.film.duration.clone(),
                time::clock(round_frame(f.follower_value_now()), f.opened.fps),
            )
        });
        let (timecode, duration, clock) = strings.unwrap_or_default();
        let film = self.film.as_ref().map(|f| Film {
            width: f.opened.width,
            height: f.opened.height,
            texture: f.uploaded.as_ref().map(|(_, t, _)| t),
        });
        let (first, end, fps, beats) =
            self.film
                .as_ref()
                .map_or((0, 1, atelier_doc::Fps { num: 30, den: 1 }, &[][..]), |f| {
                    (
                        f.opened.frames.start,
                        f.opened.frames.end,
                        f.opened.fps,
                        f.opened.beats.as_slice(),
                    )
                });
        let playhead = self.film.as_ref().map_or(0.0, OpenFilm::follower_value_now);
        let view = View {
            window: size,
            scale,
            palette: self.palette,
            film,
            playhead,
            first,
            end,
            fps,
            beats,
            timecode: &timecode,
            duration: &duration,
            clock: &clock,
        };
        let drawing = draw::draw(&view);
        let rasters = rasters(
            &mut self.text,
            &self.engine.device,
            &self.engine.queue,
            &drawing.texts,
            scale,
        );
        let (chips, overlays) = place_texts(&rasters);
        let mut batches = vec![Batch {
            frame: None,
            overlay: None,
            quads: drawing.solids,
        }];
        if let Some((texture, quad)) = drawing.film {
            batches.push(Batch {
                frame: Some(texture),
                overlay: None,
                quads: vec![quad],
            });
        }
        batches.push(Batch {
            frame: None,
            overlay: None,
            quads: drawing.lines,
        });
        // Each run's chip right before the run, so a chip covers what is under it.
        for (chip, (texture, quad)) in chips.iter().zip(&overlays) {
            if let Some(chip) = chip {
                batches.push(Batch {
                    frame: None,
                    overlay: None,
                    quads: vec![*chip],
                });
            }
            batches.push(Batch {
                frame: None,
                overlay: Some(texture),
                quads: vec![*quad],
            });
        }
        let input = self.pending_input.take();
        let scale_name = drawing.sheet.map(|s| draw::scale_name(s.scale));
        let details = self.details(scale_name.as_deref());
        let presenter = &self.presenter;
        let (device, queue) = (&self.engine.device, &self.engine.queue);
        let clear = drawing.clear;
        self.view
            .present(device, queue, cause, input, details, |target, size| {
                presenter.draw(device, queue, target, size, clear, &batches);
            });
    }

    /// What a present line carries about the film.
    fn details(&self, scale: Option<&str>) -> serde_json::Map<String, serde_json::Value> {
        let mut details = serde_json::Map::new();
        if let Some(f) = &self.film {
            details.insert("n".into(), json!(f.uploaded.as_ref().map(|(n, _, _)| *n)));
            details.insert(
                "clock".into(),
                json!(f.playback.frame_at(self.view.target_timestamp())),
            );
            details.insert("playing".into(), json!(f.playback.playing()));
            details.insert(
                "render_ms".into(),
                json!(f.uploaded.as_ref().map(|(_, _, c)| c.render_ms)),
            );
            details.insert("upload_ms".into(), json!(f.upload_ms));
            details.insert("cached".into(), json!(self.cache.len()));
            details.insert("scale".into(), json!(scale));
        }
        details.insert("emits".into(), json!(self.emits));
        details.insert("emit_bytes".into(), json!(self.emit_bytes));
        details
    }

    /// Drives the scripted run, one stage after another.
    fn script(&mut self, now: f64) {
        let Some(stage) = self.script.stages.get(self.script.index).cloned() else {
            return;
        };
        let started = *self.script.started.get_or_insert_with(|| {
            telemetry::event(
                "script",
                json!({ "phase": "start", "stage": format!("{stage:?}") }),
            );
            now
        });
        let elapsed = now - started;
        let done = match stage {
            Stage::Wait(s) => elapsed >= s,
            Stage::Quit => {
                self.quit = true;
                false
            }
            Stage::Play(s) => {
                if elapsed == 0.0
                    || !self.film.as_ref().is_some_and(|f| f.playback.playing()) && elapsed < s
                {
                    self.play(now);
                }
                if elapsed >= s {
                    self.pause(now);
                    true
                } else {
                    false
                }
            }
            Stage::Scrub(s) => {
                // One virtual scrub per tick, placed uniformly in the last frame interval, as
                // if it had come from the HID system; it measures our pipeline only.
                let phase = self.script.random();
                let t = self.timeline();
                let x = t.lane_x0 + self.script.random() * (t.lane_x1 - t.lane_x0);
                self.note_input("synthetic", now - phase / 120.0);
                self.scrub_to(x, now);
                elapsed >= s
            }
            Stage::Stress(s) => {
                // Programmatic resizing, one step per tick: the whole window's frame moves.
                let origin = *self
                    .script
                    .stress_origin
                    .get_or_insert_with(|| self.ns_window.frame());
                if elapsed >= s {
                    self.pending_frame = Some(origin);
                    self.script.stress_origin = None;
                    true
                } else {
                    let phase = elapsed * std::f64::consts::TAU / 2.0;
                    let width = (origin.size.width + 300.0 * phase.sin()).round();
                    let height = (origin.size.height - 160.0 + 160.0 * (phase * 0.5).cos()).round();
                    let top = origin.origin.y + origin.size.height;
                    self.pending_frame = Some(NSRect::new(
                        NSPoint::new(origin.origin.x, top - height),
                        NSSize::new(width, height),
                    ));
                    false
                }
            }
        };
        if done {
            telemetry::event(
                "script",
                json!({ "phase": "end", "stage": format!("{stage:?}") }),
            );
            self.script.index += 1;
            self.script.started = None;
        }
    }
}

/// The text runs rasterized through `AppKit`, paired with their runs.
fn rasters<'a>(
    cache: &mut TextCache,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texts: &'a [Text],
    scale: f64,
) -> Vec<(Rc<Raster>, &'a Text)> {
    texts
        .iter()
        .filter_map(|text| {
            cache
                .raster(device, queue, &text.segments, text.style, scale)
                .map(|r| (r, text))
        })
        .collect()
}

/// Places rasterized runs by their anchors: the chips behind them and the overlay quads.
fn place_texts<'a>(
    rasters: &'a [(Rc<Raster>, &Text)],
) -> (Vec<Option<Quad>>, Vec<(&'a wgpu::Texture, Quad)>) {
    let mut chips = Vec::new();
    let mut overlays = Vec::new();
    for (raster, text) in rasters {
        let mut chip_quad = None;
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
            y = y.round();
            chip_quad = Some(Quad::solid(
                PxRect {
                    x: draw::px(x - chip.pad_x),
                    y: draw::px(y - chip.pad_y),
                    w: draw::px(w + 2.0 * chip.pad_x),
                    h: draw::px(h + 2.0 * chip.pad_y),
                },
                draw::rgba(chip.fill),
                chip.radius,
            ));
        }
        chips.push(chip_quad);
        overlays.push((
            &raster.texture,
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
        ));
    }
    (chips, overlays)
}

impl OpenFilm {
    /// The drawn playhead's value now: the follower's position, the clock's frame while playing.
    fn follower_value_now(&self) -> f64 {
        if self.playback.playing() {
            float(self.playback.frame_at(telemetry::now()))
        } else {
            let mut f = self.follower.clone();
            f.at(telemetry::now())
        }
    }
}
