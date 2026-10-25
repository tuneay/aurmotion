//! The macOS shell (ADR 0067, ADR 0068, ADR 0072, ADR 0073): the Tauri window, the engine's
//! surface installed over it, the child windows, the playhead and its clock, the frame cache,
//! the open film's session (its branch, its proof, its markers, the director moment), the
//! projection the panels subscribe to and the commands they send; the canvas's direct editing,
//! the version tree and the hash report, the panels the user hides and the question before
//! edits in memory are left (ADR 0093, ADR 0094). All of this lives on the main thread; the
//! engine renders on its own thread and the panels run in the web view.

mod ask;
mod director;
mod input;
mod menu;
mod paint;
mod post;
mod versions;

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

use atelier_doc::StateHash;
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
    NSArray, NSData, NSNumber, NSObjectNSKeyValueCoding, NSPoint, NSRect, NSSize, NSString, NSURL,
    ns_string,
};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::account::Screen;
use crate::account::worker::AccountWorker;
use crate::bridge::{
    AccountView, CacheView, CanvasState, Command, EditView, FOCUS_EVENT, FindingView, Focus,
    LAYOUT_EVENT, Layout, PROJECTION_EVENT, PlaybackView, ProblemView, Projection, ProofView,
    RecordView, SaveView, ShownFrame,
};
use crate::cache::{Cached, FrameCache};
use crate::compose::Composer;
use crate::direct::Hand;
use crate::draw::{Ground, Target, Tool};
use crate::engine::{Engine, OpenRequest, Opened, Reply};
use crate::layout::{Panels, Regions, Scale, Sheet, Size, Timeline};
use crate::leave::Leaving;
use crate::package::{self, Loaded};
use crate::present::Presenter;
use crate::session::{MomentView, Session, Source};
use crate::time::{self, Follower, Playback, float, round_frame};
use crate::view::{Cause, SurfaceView};
use crate::{chrome, dialog, telemetry};

pub(crate) use input::{
    key_down, pointer_down, pointer_drag, pointer_exit, pointer_move, pointer_up, scroll,
};
pub(crate) use paint::{accessibility, adjust, press};

thread_local! {
    static SHELL: RefCell<Option<Shell>> = const { RefCell::new(None) };
}

/// The frame on the sheet: its state and number, its texture and the cached frame.
struct Uploaded {
    state: StateHash,
    n: i64,
    texture: wgpu::Texture,
    cached: Arc<Cached>,
}

/// The open film and its playhead.
struct OpenFilm {
    session: Session,
    width: u32,
    height: u32,
    playback: Playback,
    /// The drawn playhead, following the pointer on `motion.drag`.
    follower: Follower,
    uploaded: Option<Uploaded>,
    /// How long the last upload took, in milliseconds.
    upload_ms: f64,
    /// The document's path and its asset files, for adding assets.
    paths: (PathBuf, Vec<PathBuf>),
    /// What the engine was last told: the states it keeps, the proof's frames, the bounds.
    states_sent: Vec<StateHash>,
    proof_sent: Vec<(StateHash, i64)>,
    bounds_sent: Option<(StateHash, i64)>,
    /// A click on the canvas waiting for the frame's layer bounds: film pixels.
    click: Option<[f64; 2]>,
    /// When the frame hashes noted for the package's cache were last written.
    flushed: f64,
    /// The earlier state's frame on the sheet beside the current one (ADR 0094).
    compare_uploaded: Option<Uploaded>,
    /// When the comparison was asked for, until its frame is on the sheet: the version's open.
    compare_asked: Option<f64>,
    /// Where the text tool was pressed, film pixels, and on which frame (ADR 0093).
    text_at: Option<([f64; 2], i64)>,
    /// The last change's state and when it was made, until its proof is in: the proof's
    /// duration (ADR 0093's measurement).
    proving: Option<(StateHash, f64)>,
    /// The suggestion tried and when, until every frame its proofs need is hashed (ADR 0098's
    /// measurement).
    trying_since: Option<(usize, f64)>,
}

impl OpenFilm {
    fn len(&self) -> i64 {
        (self.session.frames.end - self.session.frames.start).max(1)
    }

    fn clamp(&self, frame: i64) -> i64 {
        frame.clamp(self.session.frames.start, self.session.frames.end - 1)
    }

    /// The frame on the sheet: the uploaded one, or the playhead's while none is.
    fn shown(&self) -> i64 {
        self.uploaded
            .as_ref()
            .map_or_else(|| round_frame(self.follower.target()), |u| u.n)
    }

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

/// How a scripted run leaves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leave {
    /// The shell is torn down, then the process exits.
    Quit,
    /// The window closes; the app exits with its last window, through [`teardown`].
    Close,
}

/// A scripted run for the measurements: `ATELIER_DESKTOP_RUN=wait:2,play:8,scrub:4,stress:8,quit`.
#[derive(Clone, Debug, PartialEq)]
enum Stage {
    Wait(f64),
    Play(f64),
    Scrub(f64),
    Stress(f64),
    /// Toggles full screen: the 16 ms experiment's other setting (ADR 0019).
    FullScreen,
    /// Drags the first layer that moves through the event queue for this long (ADR 0093).
    Drag(f64),
    /// Clicks the canvas through the event queue for this long: a layer, then the ground.
    Click(f64),
    /// Presses → and ← through the event queue for this long.
    Keys(f64),
    /// Names the current state a version: this name.
    Name(String),
    /// Puts the named version beside the current state.
    Look(String),
    /// Goes back to the named version.
    Restore(String),
    /// Writes the current state's hash report to this path and waits for it.
    HashReport(PathBuf),
    /// Posts a named key through the event queue: a menu's key equivalent, an alert's key.
    Key(String),
    /// Presses the button with this title on the window's sheet.
    Answer(String),
    /// The text tool on the sheet's middle, then these words as the inspector sends them.
    Text(String),
    /// Undoes the last entry, as ⌘Z does.
    Undo,
    Quit,
    /// Closes the window as a person does; the app exits with its last window.
    Close,
    /// Lets the app go idle for this long: the display link may pause; a thread wakes it at
    /// the end (findings G5).
    Idle(f64),
    /// One edit as the inspector makes it: the first pixel parameter of the first layer, one
    /// pixel more (the package's write path, the engine's wake).
    Edit,
    /// Saves the document as a new package at this path, as the save panel would.
    SaveAs(PathBuf),
    /// Asks the director these words, as the panel does, and waits for the answer (ADR 0099).
    Ask(String),
    /// Moves one feel slider this many steps on the whole film and asks.
    Feel(crate::brain::Feel, u8),
    /// Tries this suggestion beside the current state and waits for its proofs (ADR 0098).
    Try(usize),
    /// Takes these changes of this suggestion (all when none is named) through the director
    /// moment and waits for its end.
    Take(usize, Option<Vec<usize>>),
    /// Turns this suggestion down.
    Reject(usize),
}

struct Script {
    stages: Vec<Stage>,
    index: usize,
    started: Option<f64>,
    stress_origin: Option<NSRect>,
    rng: u64,
    /// The posted input's state: what it pressed and when it last posted.
    post: post::Posting,
}

impl Script {
    /// Whether the display link may pause: no scripted run, or its current stage is an idle
    /// one that has started (its thread wakes the link at its end).
    fn lets_idle(&self) -> bool {
        match self.stages.get(self.index) {
            None => true,
            Some(Stage::Idle(_)) => self.started.is_some(),
            Some(_) => false,
        }
    }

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
                            "fullscreen" => Some(Stage::FullScreen),
                            "quit" => Some(Stage::Quit),
                            "close" => Some(Stage::Close),
                            "idle" => Some(Stage::Idle(seconds.unwrap_or(10.0))),
                            "edit" => Some(Stage::Edit),
                            "save" => Some(Stage::SaveAs(PathBuf::from(arg))),
                            "drag" => Some(Stage::Drag(seconds.unwrap_or(4.0))),
                            "click" => Some(Stage::Click(seconds.unwrap_or(4.0))),
                            "keys" => Some(Stage::Keys(seconds.unwrap_or(4.0))),
                            "name" => Some(Stage::Name(arg.to_owned())),
                            "look" => Some(Stage::Look(arg.to_owned())),
                            "restore" => Some(Stage::Restore(arg.to_owned())),
                            "report" => Some(Stage::HashReport(PathBuf::from(arg))),
                            "key" => Some(Stage::Key(arg.to_owned())),
                            "answer" => Some(Stage::Answer(arg.to_owned())),
                            "text" => Some(Stage::Text(arg.to_owned())),
                            "undo" => Some(Stage::Undo),
                            "ask" => Some(Stage::Ask(arg.to_owned())),
                            "feel" => {
                                let (feel, steps) = arg.split_once(':').unwrap_or((arg, "1"));
                                let feel = match feel {
                                    "premium" => crate::brain::Feel::Premium,
                                    "energetic" => crate::brain::Feel::Energetic,
                                    _ => crate::brain::Feel::Calm,
                                };
                                Some(Stage::Feel(feel, steps.parse().unwrap_or(1)))
                            }
                            "try" => suggestion_of(arg).map(Stage::Try),
                            "take" => {
                                let (n, pieces) = arg.split_once(':').unwrap_or((arg, ""));
                                let pieces = (!pieces.is_empty()).then(|| {
                                    pieces.split('+').filter_map(|p| p.parse().ok()).collect()
                                });
                                suggestion_of(n).map(|n| Stage::Take(n, pieces))
                            }
                            "reject" => suggestion_of(arg).map(Stage::Reject),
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
            post: post::Posting::default(),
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

/// A scripted stage's suggestion: its index, or `last`, the newest ([`LAST`]).
fn suggestion_of(arg: &str) -> Option<usize> {
    if arg == "last" {
        Some(LAST)
    } else {
        arg.parse().ok()
    }
}

/// The newest suggestion, in a scripted stage: worked out when the stage runs.
const LAST: usize = usize::MAX;

/// What a press-and-drag on the surface does.
#[derive(Clone, Debug, PartialEq)]
enum Drag {
    /// Nothing.
    None,
    /// Scrubbing the playhead.
    Scrub,
    /// Moving the sheet: where the drag began (points) and the pan then (pixels).
    Pan { x: f64, y: f64, pan: [i64; 2] },
    /// Moving or resizing a layer (ADR 0093): the hand, the frame it is on, where the ink is,
    /// and the drag's pace: one step at the engine at a time.
    Layer {
        hand: Box<Hand>,
        frame: i64,
        ink: [f64; 4],
        pace: crate::direct::Pace,
    },
    /// A press on a layer the hand cannot take: a drag says why.
    Refused(String),
    /// Moving the curtain between two states (ADR 0094).
    Curtain,
}

/// The canvas's view state: not the document's.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CanvasModel {
    ground: Ground,
    tool: Tool,
    zoom: Option<Scale>,
    pan: [i64; 2],
}

/// How the surface holds the keyboard: not at all, from a click, or from the keyboard (Tab or
/// esc in the panels), which draws the focus ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SurfaceFocus {
    None,
    Pointer,
    Keyboard,
}

/// The shell's state, on the main thread.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags: the motion setting, a redraw, the window, the panel, the tints"
)]
struct Shell {
    window: WebviewWindow,
    ns_window: Retained<NSWindow>,
    view: Retained<SurfaceView>,
    /// The panels' web view: the first responder when the keyboard leaves the surface.
    webview: Retained<NSView>,
    focus: SurfaceFocus,
    engine: Engine,
    presenter: Presenter,
    composer: Composer,
    cache: FrameCache,
    film: Option<OpenFilm>,
    /// An open in flight: its generation and paths.
    pending: Option<(u64, PathBuf, Vec<PathBuf>)>,
    /// The critiques given with the open in flight, if not beside the document.
    critiques: Option<PathBuf>,
    /// The open came from the picker: a document with missing assets asks for them at once.
    picked: bool,
    projection: Projection,
    emitted: Option<Projection>,
    palette: &'static Palette,
    reduced_motion: bool,
    drag: Drag,
    /// The oldest input not yet on screen: its kind and `NSEvent.timestamp`.
    pending_input: Option<(&'static str, f64)>,
    /// The last input noted, on screen or not: what a drag step's record follows.
    last_input: Option<(&'static str, f64)>,
    dirty: bool,
    shown: bool,
    wanted: (Option<i64>, Vec<i64>),
    layout_sent: Option<Layout>,
    script: Script,
    /// The scripted run asked to leave: done outside the shell's own borrow.
    leave: Option<Leave>,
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
    canvas: CanvasModel,
    role_tints: bool,
    /// What the pointer is over, and where (points).
    hover: Option<crate::draw::What>,
    pointer: Option<(f64, f64)>,
    /// The last drawing's targets, sheet and timeline: what the pointer and the accessibility
    /// elements act on.
    targets: Vec<Target>,
    sheet: Option<Sheet>,
    timeline: Option<Timeline>,
    /// How far the tracks are scrolled, in points.
    scroll: f64,
    /// What the director moment shows now.
    moment: MomentView,
    /// The chrome is animating: present every tick.
    animating: bool,
    /// Until when the drawables skip the display's refresh after an input (0: they do not).
    interactive_until: f64,
    /// Signing in (ADR 0079); absent when the build has no WorkOS client id.
    account: Option<AccountWorker>,
    /// Which side panels are shown (ADR 0091 §3): the user's, remembered with the window.
    panels: Panels,
    /// A hash report on its way (ADR 0094).
    reporting: Option<versions::Reporting>,
    /// The question before edits in memory are left is on the window.
    asking: bool,
    /// What waits for the package to be saved: the question's first answer.
    after_save: Option<Leaving>,
    /// The window is closing or the app quitting after the question: no second question.
    closing: bool,
    /// The director in the brain (ADR 0099): its carrier and the request on its way.
    director: crate::brain::Director,
}

/// The process's processor time so far, every thread, seconds: the scripted idle stage's CPU
/// (findings G5).
fn cpu_seconds() -> f64 {
    unsafe extern "C" {
        fn clock() -> std::ffi::c_ulong;
    }
    // SAFETY: the C library's `clock` takes nothing and only reads the process's times.
    let ticks = unsafe { clock() };
    // CLOCKS_PER_SEC is 1 000 000 on macOS.
    #[expect(clippy::cast_precision_loss, reason = "microseconds of processor time")]
    let seconds = ticks as f64 / 1e6;
    seconds
}

/// How often the frame hashes noted for a package's cache are written, seconds: a write is one
/// transaction for every hash since the last.
const FLUSH_S: f64 = 0.5;

/// Where the window remembers its panels (ADR 0091 §3), beside its frame's autosave name.
const PANEL_KEYS: [&str; 2] = ["main.panels.sidebar", "main.panels.inspector"];

/// The panels the user left shown, as the window remembers them; both on a first launch and
/// in a scripted run, whose measurements start from the same layout.
fn remembered_panels() -> Panels {
    if std::env::var_os("ATELIER_DESKTOP_RUN").is_some() {
        return Panels::BOTH;
    }
    let defaults = objc2_foundation::NSUserDefaults::standardUserDefaults();
    let read = |key: &str| {
        let key = NSString::from_str(key);
        defaults.objectForKey(&key).is_none() || defaults.boolForKey(&key)
    };
    Panels {
        sidebar: read(PANEL_KEYS[0]),
        inspector: read(PANEL_KEYS[1]),
    }
}

/// Remembers the panels with the window, outside a scripted run.
fn remember_panels(panels: Panels) {
    if std::env::var_os("ATELIER_DESKTOP_RUN").is_some() {
        return;
    }
    let defaults = objc2_foundation::NSUserDefaults::standardUserDefaults();
    defaults.setBool_forKey(panels.sidebar, &NSString::from_str(PANEL_KEYS[0]));
    defaults.setBool_forKey(panels.inspector, &NSString::from_str(PANEL_KEYS[1]));
}

/// Runs `f` on the shell unless the shell is busy (a re-entrant `AppKit` call) or not installed;
/// afterwards the display link runs for at least one tick, which pauses it again if nothing
/// waits (findings G5). Whatever came in, an input, a command or a menu item, is answered on
/// that tick at the latest.
fn with<R>(f: impl FnOnce(&mut Shell) -> R) -> Option<R> {
    with_shell(f, true)
}

fn with_shell<R>(f: impl FnOnce(&mut Shell) -> R, wake: bool) -> Option<R> {
    SHELL
        .try_with(|cell| {
            let mut slot = cell.try_borrow_mut().ok()?;
            let shell = slot.as_mut()?;
            let out = f(shell);
            if wake {
                shell.view.set_paused(false);
            }
            Some(out)
        })
        .ok()
        .flatten()
}

/// Lets the display link run again: a child window's input or an engine reply may want the
/// next tick. Does nothing while the shell is busy (it is ticking, or an `AppKit` call re-entered
/// it): the tick or the outer call decides.
pub(crate) fn wake() {
    let _ = SHELL.try_with(|cell| {
        if let Ok(slot) = cell.try_borrow()
            && let Some(shell) = slot.as_ref()
        {
            shell.view.set_paused(false);
        }
    });
}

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
    let fps = film.session.fps;
    let second = ((fps.num + fps.den - 1) / fps.den).clamp(8, 120);
    let frame_bytes = u64::from(film.width) * u64::from(film.height) * 8;
    let fit = i64::try_from(crate::cache::BUDGET as u64 / frame_bytes.max(1)).unwrap_or(i64::MAX);
    second.min((fit - 2).max(1))
}

/// The app: the window, the surface over it, the engine; then the Tauri run loop. When the loop
/// ends (the last window closed, the app quit) the shell is torn down before the process exits.
pub fn run() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let _ = telemetry::open_from_env();
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![command])
        .menu(menu::build)
        .on_menu_event(|_, event| {
            let id = event.id().as_ref().to_owned();
            with(|s| s.run(&id, Shell::now()));
        })
        .on_window_event(|_, event| {
            // A plain JSON document with edits asks before the window goes (ADR 0093).
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && with(Shell::close_requested).unwrap_or(false)
            {
                api.prevent_close();
            }
        })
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
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|_, event| {
            if let tauri::RunEvent::Exit = event {
                teardown("exit");
            }
        }),
        Err(e) => {
            telemetry::event("fatal", json!({ "error": e.to_string() }));
            std::process::exit(1);
        }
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
#[expect(clippy::too_many_lines, reason = "the shell's state, field by field")]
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
    // An engine reply wakes an idle shell: at most one wake waits on the main thread at once.
    let waiting = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let waker = handle.clone();
    let engine = match Engine::start(move || {
        use std::sync::atomic::Ordering;
        if !waiting.swap(true, Ordering::AcqRel) {
            let waiting = Arc::clone(&waiting);
            let _ = waker.run_on_main_thread(move || {
                waiting.store(false, Ordering::Release);
                wake();
            });
        }
    }) {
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
    let presenter = Presenter::new(&engine.device, crate::view::FORMAT);
    view.start(&engine.device);
    let app = NSApplication::sharedApplication(mtm);
    if let Some(icon) = NSImage::initWithData(
        NSImage::alloc(),
        &NSData::with_bytes(include_bytes!("../icons/icon.png")),
    ) {
        // SAFETY: the shared application on the main thread.
        unsafe { app.setApplicationIconImage(Some(&icon)) };
    }
    // The window keeps its place and size between launches (findings P3); AppKit fits a saved
    // frame back onto the screens there are. A scripted run starts from the configured frame,
    // so its measurements repeat.
    if std::env::var_os("ATELIER_DESKTOP_RUN").is_none() {
        ns_window.setFrameAutosaveName(&NSString::from_str("main"));
    }
    log_install(&ns_window, &view, &engine.adapter, seam, args);
    let reduced = reduced_motion();
    observe_display_options();
    chrome::install(
        mtm,
        ns_window.clone(),
        palette,
        crate::draw::popover(palette),
        reduced,
    );
    // The account's thread pushes each new view to the main thread itself: the window may be
    // behind the browser, where the display link does not tick.
    let account = crate::account::Config::from_env().map(|config| {
        let app = handle.clone();
        AccountWorker::start(config, move || {
            let _ = app.run_on_main_thread(|| {
                with(Shell::account_changed);
            });
        })
    });
    // The director's thread pushes its reply to the main thread itself, as the account's does.
    let director = {
        let app = handle.clone();
        crate::brain::Director::new(crate::brain::Carrier::from_env(), move || {
            let _ = app.run_on_main_thread(director::replied);
        })
    };
    let mut projection = Projection::default();
    if account.is_some() {
        projection.account = AccountView::SignedOut { problem: None };
    }
    let mut shell = Shell {
        window: tauri_window,
        ns_window,
        view,
        webview,
        focus: SurfaceFocus::None,
        engine,
        presenter,
        composer: Composer::default(),
        cache: FrameCache::new(),
        film: None,
        pending: None,
        critiques: None,
        picked: false,
        projection,
        emitted: None,
        palette,
        reduced_motion: reduced,
        drag: Drag::None,
        pending_input: None,
        last_input: None,
        dirty: true,
        shown: false,
        wanted: (None, Vec::new()),
        layout_sent: None,
        script: Script::from_env(),
        leave: None,
        emits: 0,
        emit_bytes: 0,
        ticks: 0,
        pending_frame: None,
        panel_ready: false,
        installed_at: telemetry::now(),
        canvas: CanvasModel {
            ground: Ground::Black,
            tool: Tool::Select,
            zoom: None,
            pan: [0, 0],
        },
        role_tints: true,
        hover: None,
        pointer: None,
        targets: Vec::new(),
        sheet: None,
        timeline: None,
        scroll: 0.0,
        moment: MomentView::default(),
        animating: false,
        interactive_until: 0.0,
        account,
        panels: remembered_panels(),
        reporting: None,
        asking: false,
        after_save: None,
        closing: false,
        director,
    };
    let held = match args.split_first() {
        Some((doc, assets)) => {
            shell.open_now(doc.clone(), assets.to_vec());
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
fn missing_assets(doc: &crate::bridge::DocumentView) -> Option<ProblemView> {
    let missing: Vec<&crate::bridge::AssetView> =
        doc.assets.iter().filter(|a| !a.supplied).collect();
    if missing.is_empty() {
        return None;
    }
    let names: Vec<String> = missing
        .iter()
        .map(|a| format!("{} ({})", a.id, kind_name(&a.kind)))
        .collect();
    // The document's own note and the hash are the detail, not the sentence (findings G2).
    let detail: Vec<String> = missing
        .iter()
        .map(|a| {
            format!(
                "{}: {} {}",
                a.id,
                a.hash.as_deref().unwrap_or_default(),
                a.note
            )
        })
        .collect();
    Some(ProblemView::new(
        format!(
            "Eksik varlık, kareler çizilemiyor: {}. Varlık ekle… ile dosyayı seç.",
            names.join(", ")
        ),
        detail.join("; "),
    ))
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
/// Reads the motion setting again when the accessibility display options change while the app
/// runs (findings E4); a change of appearance already does.
fn observe_display_options() {
    let block = block2::RcBlock::new(|_: std::ptr::NonNull<objc2_foundation::NSNotification>| {
        appearance_changed();
    });
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: AppKit's notification name and the main queue; the center holds the block and its
    // registration for the app's life.
    let _ = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(objc2_app_kit::NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
            None,
            Some(&objc2_foundation::NSOperationQueue::mainQueue()),
            &block,
        )
    };
}

fn reduced_motion() -> bool {
    let workspace = NSWorkspace::sharedWorkspace();
    // SAFETY: a property NSWorkspace answers with a BOOL.
    unsafe { msg_send![&*workspace, accessibilityDisplayShouldReduceMotion] }
}

/// Whether `(x, y)` (points, top-left origin) is the surface's: the canvas or the timeline.
pub(crate) fn is_native(x: f64, y: f64) -> bool {
    with(|s| {
        let regions = Regions::with(s.size(), s.panels);
        regions.canvas.contains(x, y) || regions.timeline.contains(x, y)
    })
    .unwrap_or(false)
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

/// The surface became the first responder (`on`) or resigned it: a click keeps no ring, the
/// keyboard's own move ([`Shell::focus_surface`]) set its state already.
pub(crate) fn focus_changed(on: bool) {
    with(|s| {
        let focus = match (on, s.focus) {
            (false, _) => SurfaceFocus::None,
            (true, SurfaceFocus::None) => SurfaceFocus::Pointer,
            (true, held) => held,
        };
        if focus != s.focus {
            s.focus = focus;
            s.dirty = true;
        }
    });
}

/// The system appearance changed.
pub(crate) fn appearance_changed() {
    with(|s| {
        if let Some(mtm) = MainThreadMarker::new() {
            s.palette = palette(mtm);
        }
        s.reduced_motion = reduced_motion();
        let (p, r) = (s.palette, s.reduced_motion);
        chrome::with(|c| c.set_theme(p, crate::draw::popover(p), r));
        s.dirty = true;
    });
}

/// A display link tick. A scripted quit or close happens here, outside the shell's borrow.
pub(crate) fn tick(target: f64) {
    let outcome = with_shell(
        |s| {
            s.tick(target);
            (
                s.leave.take().map(|l| (l, s.window.clone())),
                s.pending_frame.take().map(|f| (s.ns_window.clone(), f)),
            )
        },
        false,
    );
    let Some((leave, resize)) = outcome else {
        return;
    };
    if let Some((window, frame)) = resize {
        // AppKit resizes the views synchronously here; the surface presents inside it.
        window.setFrame_display(frame, true);
    }
    match leave {
        Some((Leave::Quit, _)) => {
            teardown("quit");
            telemetry::event("script", json!({ "phase": "end", "stage": "quit" }));
            std::process::exit(0);
        }
        Some((Leave::Close, window)) => {
            let _ = window.close();
        }
        None => {}
    }
}

/// Releases the shell, the child windows and the backdrop on the main thread while `AppKit`
/// still runs, so no thread-local destructor drops an `AppKit` object at exit: the display link stops,
/// the engine thread joins, the windows leave the screen. `how` names the way out.
pub(crate) fn teardown(how: &str) {
    let shell = SHELL
        .try_with(|cell| cell.try_borrow_mut().ok().and_then(|mut s| s.take()))
        .ok()
        .flatten();
    let released = shell.is_some();
    if let Some(mut shell) = shell {
        shell.view.stop();
        if let Some(film) = &mut shell.film {
            film.session.save();
            film.session.flush_frames();
        }
        drop(shell);
    }
    let chrome = chrome::teardown();
    let backdrop = BACKDROP
        .try_with(|cell| cell.borrow_mut().take())
        .ok()
        .flatten();
    if let Some(window) = &backdrop {
        window.orderOut(None);
    }
    telemetry::event(
        "teardown",
        json!({ "how": how, "shell": released, "chrome": chrome, "backdrop": backdrop.is_some() }),
    );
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

    /// The timeline's geometry for the window's size and the open film.
    fn timeline(&self) -> Timeline {
        let regions = Regions::with(self.size(), self.panels);
        let (first, end) = self
            .film
            .as_ref()
            .map_or((0, 1), |f| (f.session.frames.start, f.session.frames.end));
        Timeline::of(regions.timeline, first, end)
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
            sidebar: self.panels.sidebar,
            inspector: self.panels.inspector,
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

    /// Opens a document with its asset files once the open one's edits in memory are saved or
    /// let go (ADR 0093).
    fn open(&mut self, doc: PathBuf, assets: Vec<PathBuf>) {
        self.leave(Leaving::Open(doc, assets));
    }

    /// Shows or hides a side panel (ADR 0091 §3): `sidebar` or `inspector`. Its column goes to
    /// the canvas or comes back; the window remembers it.
    fn toggle_panel(&mut self, panel: &str) {
        match panel {
            "sidebar" => self.panels.sidebar = !self.panels.sidebar,
            "inspector" => self.panels.inspector = !self.panels.inspector,
            _ => return,
        }
        remember_panels(self.panels);
        telemetry::event(
            "ui",
            json!({ "panels": [self.panels.sidebar, self.panels.inspector] }),
        );
        self.send_layout();
        self.dirty = true;
    }

    /// Opens a document with its asset files; a `*.critiques.json` among them is the director's
    /// critiques of it (A4.1's schema) rather than an asset.
    fn open_now(&mut self, doc: PathBuf, mut assets: Vec<PathBuf>) {
        let is_critiques = |p: &PathBuf| p.to_string_lossy().ends_with(".critiques.json");
        self.critiques = assets.iter().find(|p| is_critiques(p)).cloned();
        assets.retain(|p| !is_critiques(p));
        // The open film lets its package go before the engine opens one: the package holds its
        // file, and reopening it (more assets, the same package again) would find it held.
        if let Some(mut film) = self.film.take() {
            film.session.save();
            film.session.flush_frames();
        }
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
        self.scroll = 0.0;
        self.canvas.zoom = None;
        self.canvas.pan = [0, 0];
        chrome::with(|c| {
            let now = Self::now();
            c.close_card(now);
            c.hide_tip(now);
        });
        self.dirty = true;
    }

    /// The paths the open panel chose: the first `.json` is the document, the rest its assets.
    fn open_paths(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let Some(index) = paths.iter().position(|p| {
            package::is_package(p)
                || (p
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                    && !p.to_string_lossy().ends_with(".critiques.json"))
        }) else {
            self.projection.error = Some(ProblemView::said(
                "Belge seçilmedi: bir proje paketi (.aurmotion) ya da niyet belgesi (.json) seç.",
            ));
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
            .filter(|a| !a.supplied)
            .map(|a| format!("{} ({}): {}", a.id, kind_name(&a.kind), a.note))
            .collect();
        if names.is_empty() {
            return;
        }
        let message = format!(
            "Belgenin eksik varlık dosyalarını seç: {}",
            names.join("; ")
        );
        dialog::pick(&self.ns_window, &message, false, |paths| {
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

    /// Saves the document: a package saves every record as it is accepted, so this writes what
    /// a failed save left and the frame hashes; a plain JSON document asks where its package
    /// goes (ADR 0090).
    fn save(&mut self) {
        let Some(film) = &mut self.film else {
            return;
        };
        if film.session.package.is_none() {
            self.prompt_save_as();
            return;
        }
        film.session.save();
        film.session.flush_frames();
        self.projection.error = film
            .session
            .save_error
            .as_ref()
            .map(|e| ProblemView::new(e.text.clone(), e.detail.clone()));
        self.dirty = true;
    }

    /// Asks where to save the document as a new package.
    fn prompt_save_as(&mut self) {
        let Some(film) = &self.film else {
            return;
        };
        let stem = film
            .paths
            .0
            .file_stem()
            .map_or_else(|| "film".into(), |s| s.to_string_lossy().into_owned());
        let directory = film.paths.0.parent().map(std::path::Path::to_path_buf);
        dialog::save(
            &self.ns_window,
            &format!("{stem}.{}", package::EXTENSION),
            directory.as_deref(),
            "Proje paketi: günlük, anlık görüntüler ve varlıklar tek klasörde",
            |path| {
                with(|s| match path {
                    Some(path) => s.save_as(&path),
                    // A cancelled save panel stays: nothing the question asked for goes on.
                    None => s.after_save = None,
                });
            },
        );
    }

    /// Saves the document as a new package at `path` (the extension added if missing); the
    /// window goes on in it. A package already there was confirmed by the save panel and goes
    /// to the Trash, never deleted.
    fn save_as(&mut self, path: &std::path::Path) {
        let Some(film) = &mut self.film else {
            return;
        };
        let dir = if path.extension().is_some_and(|e| e == package::EXTENSION) {
            path.to_owned()
        } else {
            path.with_extension(package::EXTENSION)
        };
        if dir.exists() && dir != film.paths.0 {
            let url = NSURL::fileURLWithPath(&NSString::from_str(&dir.to_string_lossy()));
            let trashed = objc2_foundation::NSFileManager::defaultManager()
                .trashItemAtURL_resultingItemURL_error(&url, None);
            if let Err(e) = trashed {
                self.projection.error = Some(ProblemView::new(
                    "Aynı adlı paket çöpe taşınamadı; başka bir ad seç.",
                    format!("{}: {e:?}", dir.display()),
                ));
                self.dirty = true;
                return;
            }
        }
        let assets = film.paths.1.clone();
        match film.session.save_as(&dir, &assets) {
            Ok(()) => {
                telemetry::event(
                    "save_as",
                    json!({ "path": dir.display().to_string(), "seq": film.session.editor.seq() }),
                );
                film.paths = (dir.clone(), Vec::new());
                self.projection.document = Some(film.session.view.clone());
                self.projection.error = None;
                self.ns_window
                    .setTitle(&NSString::from_str(&film.session.view.name));
                let url = NSURL::fileURLWithPath(&NSString::from_str(&dir.to_string_lossy()));
                self.ns_window.setRepresentedURL(Some(&url));
                // The question asked to save first: now what it was asked for goes on.
                if let Some(leaving) = self.after_save.take() {
                    self.go(leaving);
                }
            }
            Err(e) => {
                self.after_save = None;
                self.projection.error = Some(ProblemView::new(e.text, e.detail));
            }
        }
        self.dirty = true;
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
                "Bir proje paketi ya da niyet belgesini varlık dosyalarıyla birlikte seç",
                true,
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
                false,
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
                if let Some(first) = self.film.as_ref().map(|f| f.session.frames.start) {
                    self.seek(first, true, now);
                }
            }
            Command::End => {
                if let Some(last) = self.film.as_ref().map(|f| f.session.frames.end - 1) {
                    self.seek(last, true, now);
                }
            }
            Command::Select { layer } => {
                if let Some(film) = &mut self.film {
                    film.session.select(layer);
                    self.dirty = true;
                }
            }
            Command::SetProp { layer, prop, value } => {
                self.edit(|s, now| s.set_prop(&layer, &prop, &value, now));
            }
            Command::SetDuration { node, ms } => {
                self.edit(|s, now| s.set_duration(&node, ms, now));
            }
            Command::SetCurve { layer, slot, curve } => {
                self.edit(|s, now| s.set_curve(&layer, &slot, &curve, now));
            }
            Command::FocusSurface => self.focus_surface(),
            Command::TitleDoubleClick => self.title_double_click(),
            Command::Undo => self.edit(|s, _| s.undo()),
            Command::Redo => self.edit(|s, _| s.redo()),
            Command::OpenPalette => self.open_palette(now),
            Command::SetGround { ground } => self.set_ground(&ground),
            Command::SetTool { tool } => self.set_tool(&tool),
            Command::SetRoleTints { on } => {
                self.role_tints = on;
                self.dirty = true;
            }
            Command::Zoom { by } => self.zoom(by),
            other => self.handle_document(other),
        }
    }

    /// The commands about the document as a whole and the panels: saving, versions, the
    /// comparison, the hash report, the text tool's words, the side panels; and the account's
    /// and the panel's own reports.
    fn handle_document(&mut self, command: Command) {
        match command {
            Command::SaveAs => self.prompt_save_as(),
            Command::NameVersion { name } => self.name_version(name.as_deref()),
            Command::CompareVersion { name } => self.compare_version(&name),
            Command::CompareLast => self.compare_last(),
            Command::CloseCompare => self.close_compare(),
            Command::RestoreVersion { name } => self.restore_version(&name),
            Command::HashReport => self.prompt_report(),
            Command::TogglePanel { panel } => self.toggle_panel(&panel),
            Command::InsertText { text } => self.insert_text(&text),
            Command::CancelText => self.cancel_text(),
            Command::AskDirector { words } => self.ask_director(&words),
            Command::AskFeel { feels, scope } => self.ask_feel(feels, scope),
            Command::StopAsking => self.stop_asking(),
            Command::TrySuggestion { index } => self.try_suggestion(index),
            Command::TakeSuggestion { index, changes } => self.take_suggestion(index, changes),
            Command::RejectSuggestion { index } => self.reject_suggestion(index),
            Command::SignIn => self.with_account(|a| a.sign_in(Screen::SignIn)),
            Command::SignUp => self.with_account(|a| a.sign_in(Screen::SignUp)),
            Command::CancelSignIn => self.with_account(AccountWorker::cancel),
            Command::SignOut => self.with_account(AccountWorker::sign_out),
            Command::Latency { what, ms } => {
                telemetry::event(
                    "panel_latency",
                    json!({ "what": what, "ms": ms, "playing": self.film.as_ref().is_some_and(|f| f.playback.playing()) }),
                );
            }
            Command::Report {
                what,
                width,
                height,
            } => telemetry::event("web_raf", json!({ "what": what, "w": width, "h": height })),
            // The playback, selection and edit commands are `handle`'s.
            _ => {}
        }
    }

    /// Adds a text layer saying `text` where the text tool was pressed; the tool goes back to
    /// select, so the next press selects.
    fn insert_text(&mut self, text: &str) {
        let Some((at, frame, before)) = self
            .film
            .as_ref()
            .and_then(|f| f.text_at.map(|(at, frame)| (at, frame, f.session.state)))
        else {
            return;
        };
        let text = text.to_owned();
        self.edit(move |s, _| s.insert_text(&text, at, frame).map(|_| ()));
        if let Some(film) = &mut self.film
            && film.session.state != before
        {
            film.text_at = None;
            self.canvas.tool = Tool::Select;
        }
    }

    /// Forgets where the text tool was pressed.
    fn cancel_text(&mut self) {
        if let Some(film) = &mut self.film {
            film.text_at = None;
            self.dirty = true;
        }
    }

    /// Picks the canvas ground named by the palette or the menu; an unknown name changes nothing.
    fn set_ground(&mut self, ground: &str) {
        if let Some(g) = Ground::of(ground) {
            self.canvas.ground = g;
            self.dirty = true;
        }
    }

    /// Picks the canvas tool named by the palette or the tool pill; an unknown name changes nothing.
    fn set_tool(&mut self, tool: &str) {
        if let Some(t) = Tool::of(tool) {
            self.canvas.tool = t;
            self.dirty = true;
        }
    }

    /// Hands a job to the account's thread; without one (no client id) nothing happens.
    fn with_account(&self, f: impl FnOnce(&AccountWorker)) {
        if let Some(account) = &self.account {
            f(account);
        }
    }

    /// The account's thread asked: its new views go out now, even while the window is behind
    /// the browser and the display link does not tick.
    fn account_changed(&mut self) {
        self.take_account();
        self.update_projection();
    }

    /// Takes in the account's new views (also on every tick, so a view sent while the shell was
    /// busy is not lost); a finished sign in brings the app back to the front from the browser.
    fn take_account(&mut self) {
        let Some(account) = &self.account else {
            return;
        };
        let mut front = false;
        for update in account.poll() {
            front |= update.signed_in;
            self.projection.account = update.view;
        }
        if front && let Some(mtm) = MainThreadMarker::new() {
            #[expect(
                deprecated,
                reason = "the browser holds the focus; cooperative activate() does not take it back"
            )]
            NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        }
    }

    /// A double click on the title bar, as the system setting says (`AppleActionOnDoubleClick`):
    /// minimize, nothing, or zoom (the default, and "fill").
    fn title_double_click(&mut self) {
        let defaults = objc2_foundation::NSUserDefaults::standardUserDefaults();
        let action = defaults
            .stringForKey(ns_string!("AppleActionOnDoubleClick"))
            .map(|s| s.to_string());
        telemetry::event("ui", json!({ "title_double_click": action }));
        match action.as_deref() {
            Some("Minimize") => self.ns_window.miniaturize(None),
            Some("None") => {}
            _ => self.ns_window.zoom(None),
        }
    }

    /// The keyboard comes to the surface from the panels: the surface becomes the first
    /// responder and draws the focus ring. Its own `becomeFirstResponder` runs inside this
    /// borrow and is skipped, so the state is set here.
    fn focus_surface(&mut self) {
        self.focus = SurfaceFocus::Keyboard;
        self.ns_window.makeFirstResponder(Some(&self.view));
        self.dirty = true;
    }

    /// The keyboard leaves the surface for the panels (Tab, or ⇧Tab when `back`): the web view
    /// becomes the first responder and the panel focuses its control after the surface, or
    /// before it.
    fn focus_panels(&mut self, back: bool) {
        self.focus = SurfaceFocus::None;
        self.ns_window.makeFirstResponder(Some(&self.webview));
        let _ = self.window.emit(FOCUS_EVENT, Focus { back });
        self.dirty = true;
    }

    /// Runs an edit on the session: the projection and the engine follow; a refusal is said in
    /// the status bar; a value that is already there writes nothing.
    fn edit(&mut self, f: impl FnOnce(&mut Session, f64) -> Result<(), crate::edit::EditError>) {
        let now = Self::now();
        let Some(film) = &mut self.film else {
            return;
        };
        let result = f(&mut film.session, now);
        let edit_ms = (Self::now() - now) * 1e3;
        match result {
            Ok(()) => {
                film.proving = Some((film.session.state, now));
                self.projection.document = Some(film.session.view.clone());
                self.projection.error = film
                    .session
                    .save_error
                    .as_ref()
                    .map(|e| ProblemView::new(e.text.clone(), e.detail.clone()));
                let thumbnails = film
                    .session
                    .view
                    .scenes
                    .iter()
                    .map(|s| (s.id.clone(), s.first_frame))
                    .collect();
                self.engine.want_thumbnails(thumbnails);
                telemetry::event(
                    "edit",
                    json!({
                        "label": film.session.last.as_ref().map(|l| l.label.clone()),
                        "state": film.session.state.to_hex(),
                        "seq": film.session.editor.seq(),
                        "save_ms": film.session.save_ms,
                        "edit_ms": edit_ms,
                    }),
                );
            }
            Err(crate::edit::EditError::Unchanged) => {}
            Err(e) => self.projection.error = Some(ProblemView::new(e.words(), format!("{e:?}"))),
        }
        self.dirty = true;
    }

    /// Zooms the sheet `by` steps (positive larger), or fits it (0).
    fn zoom(&mut self, by: i64) {
        let backing = self.view.scale();
        if by == 0 {
            self.canvas.zoom = None;
            self.canvas.pan = [0, 0];
        } else {
            let current = self
                .canvas
                .zoom
                .or_else(|| self.sheet.map(|s| s.scale))
                .unwrap_or_else(|| Scale::hundred(backing));
            self.canvas.zoom = Some(current.step(by, backing));
        }
        telemetry::event(
            "ui",
            json!({ "zoom": by, "scale": self.canvas.zoom.map(crate::draw::scale_name) }),
        );
        self.dirty = true;
    }

    /// Shows the sheet at `scale`, centered: 100 % (a film pixel a point) or pixel for pixel.
    fn zoom_to(&mut self, scale: Scale) {
        self.canvas.zoom = Some(scale);
        self.canvas.pan = [0, 0];
        self.dirty = true;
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

    /// Takes in what the engine sent.
    fn drain(&mut self) {
        for reply in self.engine.poll() {
            match reply {
                Reply::Opened(Ok((opened, loaded))) => self.opened(&opened, loaded),
                Reply::Opened(Err(e)) => {
                    self.pending = None;
                    self.projection.error = Some(e);
                    self.dirty = true;
                }
                Reply::Frame(Ok(cached)) => {
                    if let Some(film) = &mut self.film
                        && film.session.generation == cached.generation
                    {
                        // The frame hashes a package keeps are this build's on this renderer.
                        if film.session.render_key.is_none()
                            && film.session.package.is_some()
                            && let Some(build) = crate::engine::build()
                        {
                            film.session
                                .set_render_key(package::render_key(&cached.record, build));
                        }
                        film.session.hashed(cached.state, cached.n, cached.hash);
                        let now = Self::now();
                        if now - film.flushed > FLUSH_S {
                            film.session.flush_frames();
                            film.flushed = now;
                        }
                        let playhead = round_frame(film.follower.target());
                        let current = film.session.state;
                        if cached.state == current
                            || film.session.hashes.contains_key(&cached.state)
                        {
                            self.cache.insert(cached, current, playhead);
                        }
                    }
                }
                Reply::Frame(Err((generation, state, n, e))) => {
                    // A drag step whose frame failed does not hold the next ones back.
                    if let Drag::Layer { pace, .. } = &mut self.drag {
                        pace.failed(state);
                    }
                    if self.film.as_ref().is_some_and(|f| {
                        f.session.generation == generation && f.session.state == state
                    }) {
                        let missing = self.projection.document.as_ref().and_then(missing_assets);
                        if missing.is_some() {
                            // The words already say which file is missing; the code adds nothing.
                            self.projection.error = missing;
                            continue;
                        }
                        let problem = ProblemView::new(
                            format!("Kare {n} çizilemedi. Ayrıntıyı kopyalayıp bildir."),
                            format!("kare {n}: {e}"),
                        );
                        if self.projection.error.as_ref() != Some(&problem) {
                            self.projection.error = Some(problem);
                            self.dirty = true;
                        }
                    }
                }
                Reply::Bounds(b) => {
                    if let Some(film) = &mut self.film
                        && film.session.generation == b.generation
                        && film.session.state == b.state
                    {
                        let frame = b.frame;
                        film.session.bounds = Some(b);
                        if let Some([x, y]) = film.click.take()
                            && frame == film.shown()
                        {
                            let layer = film.session.layer_at(x, y);
                            film.session.select(layer);
                        }
                        self.dirty = true;
                    }
                }
                Reply::Report(generation, report) => self.report_reply(generation, report),
                Reply::Thumbnail(t) => {
                    if let Some(film) = &mut self.film
                        && film.session.generation == t.generation
                    {
                        if let Some(scene) =
                            film.session.view.scenes.iter_mut().find(|s| s.id == t.id)
                        {
                            scene.thumbnail = Some(t.data_url.clone());
                        }
                        if let Some(doc) = &mut self.projection.document
                            && let Some(scene) = doc.scenes.iter_mut().find(|s| s.id == t.id)
                        {
                            scene.thumbnail = Some(t.data_url);
                        }
                    }
                }
            }
        }
    }

    /// A document opened: its session (on its package when it is one), its critiques, its first
    /// frames.
    fn opened(&mut self, opened: &Opened, loaded: Option<Box<Loaded>>) {
        let Some((generation, doc, mut assets)) = self.pending.take() else {
            return;
        };
        if generation != opened.generation {
            return;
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
                "package": loaded.as_ref().map(|l| json!({
                    "seq": l.editor.seq(),
                    "snapshot": l.stats.snapshot,
                    "replayed": l.stats.replayed,
                    "replay_ms": l.stats.ms,
                    "damaged": l.stats.damaged.len(),
                })),
            }),
        );
        let critiques_path = self.critiques.take();
        let (critiques, critique_error) =
            match crate::session::critiques(critiques_path.as_deref(), &doc) {
                Ok(c) => (c, None),
                Err(e) => (
                    Vec::new(),
                    Some(ProblemView::new(
                        "Yönetmenin önerileri okunamadı; belge önerisiz açıldı.",
                        format!("eleştiriler: {e}"),
                    )),
                ),
            };
        let session = match Session::open(opened, &doc, critiques, loaded) {
            Ok(s) => s,
            Err(e) => {
                self.projection.error = Some(ProblemView::new(
                    "Belge açılamadı: düzenleme günlüğü kurulamadı. Ayrıntıyı kopyalayıp bildir.",
                    e,
                ));
                self.dirty = true;
                return;
            }
        };
        let first = opened.frames.start;
        let thumbnails: Vec<(String, i64)> = opened
            .view
            .scenes
            .iter()
            .map(|s| (s.id.clone(), s.first_frame))
            .collect();
        // The session's view, not the open's: a requested asset a given file provided is the
        // session's first record (`spec/02` §8), and the open's view still lacks its hash.
        self.projection.document = Some(session.view.clone());
        self.projection.error = missing_assets(&session.view)
            .or_else(|| opened.notes.clone())
            .or(critique_error);
        // The window carries the document: its name in the Window menu and Mission Control, its
        // file as the represented one (findings V1). The title bar itself stays hidden.
        self.ns_window
            .setTitle(&NSString::from_str(&opened.view.name));
        let url = NSURL::fileURLWithPath(&NSString::from_str(&doc.to_string_lossy()));
        self.ns_window.setRepresentedURL(Some(&url));
        let prompt = self.picked && self.projection.error.is_some();
        self.picked = false;
        self.film = Some(OpenFilm {
            playback: Playback::new(first, opened.frames.end, opened.fps),
            follower: Follower::new(drag_spring(), float(first)),
            width: opened.width,
            height: opened.height,
            session,
            uploaded: None,
            upload_ms: 0.0,
            paths: (doc, assets),
            states_sent: Vec::new(),
            proof_sent: Vec::new(),
            bounds_sent: None,
            click: None,
            flushed: Self::now(),
            compare_uploaded: None,
            compare_asked: None,
            text_at: None,
            proving: None,
            trying_since: None,
        });
        self.reporting = None;
        self.projection.report = crate::bridge::ReportView::None;
        self.sync_engine();
        self.engine.want_thumbnails(thumbnails);
        self.dirty = true;
        if prompt {
            self.prompt_assets();
        }
    }

    /// Tells the engine the states it keeps, the proof's frames and the bounds the sheet needs,
    /// each when it changed.
    fn sync_engine(&mut self) {
        let Some(film) = &mut self.film else {
            return;
        };
        // The suggestions follow the state once it rests from a drag (ADR 0098).
        if !matches!(self.drag, Drag::Layer { .. }) && film.session.settle() {
            self.dirty = true;
        }
        let (current, others) = film.session.states();
        let keys: Vec<StateHash> = std::iter::once(current.0)
            .chain(others.iter().map(|o| o.0))
            .collect();
        if keys != film.states_sent {
            self.engine.states(current, others);
            film.states_sent = keys;
            // The frames wanted were of the old state.
            self.wanted = (None, Vec::new());
        }
        let shown = film.shown();
        // While the hand drags a layer the engine draws only the hand's newest state: the
        // outline is the hand's, the proof waits for the drag's last state (ADR 0093).
        let dragging = matches!(self.drag, Drag::Layer { .. });
        // The earlier state's frame on the sheet comes before the proofs' frames (ADR 0094).
        let mut proof = if dragging {
            Vec::new()
        } else {
            film.session.proof_frames()
        };
        if let Some(c) = &film.session.compare
            && !self.cache.has(c.before, shown)
        {
            proof.retain(|f| *f != (c.before, shown));
            proof.insert(0, (c.before, shown));
        }
        if proof != film.proof_sent {
            self.engine.want_proof(proof.clone());
            film.proof_sent = proof;
        }
        let rests = !film.playback.playing() && !film.follower.moving() && self.drag == Drag::None;
        let want = crate::session::bounds_wanted(
            film.session.selected.is_some() || film.click.is_some(),
            rests,
            dragging,
        )
        .then_some((film.session.state, shown))
        .filter(|&(state, frame)| {
            !film
                .session
                .bounds
                .as_ref()
                .is_some_and(|b| b.state == state && b.frame == frame)
        });
        if let Some(w) = want
            && film.bounds_sent != Some(w)
        {
            self.engine.want_bounds(w.0, w.1);
            film.bounds_sent = Some(w);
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
    /// cached, once per change. While the hand drags a layer only the frame on the playhead:
    /// each step is a new state, the frames ahead of an old one are not shown.
    fn want(&mut self, frame: i64) {
        let Some(film) = &self.film else {
            return;
        };
        let state = film.session.state;
        let (first, len) = (film.session.frames.start, film.len());
        let ahead_n = if matches!(self.drag, Drag::Layer { .. }) {
            0
        } else {
            prefetch(film)
        };
        let ahead: Vec<i64> = (1..=ahead_n)
            .map(|k| first + (frame - first + k).rem_euclid(len))
            .filter(|n| !self.cache.has(state, *n))
            .collect();
        let target = (!self.cache.has(state, frame)).then_some(frame);
        if (target, &ahead) != (self.wanted.0, &self.wanted.1) {
            self.engine.want(target, ahead.clone());
            self.wanted = (target, ahead);
        }
    }

    /// Puts the playhead's frame of the current state on the sheet if it is cached and not
    /// there yet; until it is, the sheet keeps the frame it has.
    fn upload(&mut self, frame: i64) {
        let Some(film) = &mut self.film else {
            return;
        };
        let state = film.session.state;
        if film
            .uploaded
            .as_ref()
            .is_some_and(|u| u.n == frame && u.state == state)
        {
            return;
        }
        let Some(cached) = self.cache.get(state, frame) else {
            return;
        };
        let started = Self::now();
        if let Ok(texture) =
            self.engine
                .device_gpu()
                .texture_rgba16(cached.width, cached.height, &cached.texels)
        {
            film.upload_ms = (Self::now() - started) * 1e3;
            if let Drag::Layer { pace, .. } = &mut self.drag
                && let Some(input) = pace.arrived(state)
            {
                telemetry::event(
                    "drag_frame",
                    json!({ "ms": (Self::now() - input) * 1e3, "render_ms": cached.render_ms }),
                );
            }
            film.uploaded = Some(Uploaded {
                state,
                n: frame,
                texture,
                cached: Arc::clone(cached),
            });
            self.dirty = true;
        }
    }

    #[expect(clippy::too_many_lines, reason = "the projection, part by part")]
    fn update_projection(&mut self) {
        if let Some(film) = &self.film {
            let frame = film.shown();
            let fps = film.session.fps;
            self.projection.playback = PlaybackView {
                playing: film.playback.playing(),
                frame,
                timecode: time::timecode(frame, fps),
                clock: time::clock(frame, fps),
            };
            self.projection.shown = film.uploaded.as_ref().map(|u| ShownFrame {
                frame: u.n,
                hash: u.cached.hash.to_string(),
                record: RecordView::of(&u.cached.record),
                render_ms: u.cached.render_ms,
            });
            let s = &film.session;
            let proof = match &s.last {
                None => ProofView::None,
                Some(last) => match &last.proof {
                    None => {
                        let (done, total) = s.proof_progress();
                        ProofView::Computing {
                            label: last.label.clone(),
                            done,
                            total,
                        }
                    }
                    Some(p) => ProofView::Ready {
                        label: last.label.clone(),
                        kind: match last.kind {
                            crate::edit::ChangeKind::Edit => "edit",
                            crate::edit::ChangeKind::Undo => "undo",
                            crate::edit::ChangeKind::Redo => "redo",
                        }
                        .into(),
                        changed: p.changed,
                        unchanged: p.unchanged,
                        mismatched: p.mismatched,
                    },
                },
            };
            self.projection.edit = EditView {
                selected: s.selected.clone(),
                can_undo: s.editor.can_undo(),
                can_redo: s.editor.can_redo(),
                entries: s.editor.history().len(),
                seq: s.editor.seq(),
                proof,
                save: match &s.package {
                    Some(p) => SaveView::Package {
                        name: p
                            .dir()
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        written: p.written(),
                        versions: s.versions.len(),
                    },
                    None => SaveView::Memory {
                        records: i64::try_from(s.editor.edits()).unwrap_or(i64::MAX),
                    },
                },
                versions: Vec::new(),
            };
            self.projection.text = film
                .text_at
                .map(|([x, y], _)| crate::bridge::TextPoint { x, y });
            self.projection.findings = s
                .suggestions
                .iter()
                .filter(|x| x.status == crate::session::Status::Open)
                .map(|x| match &x.source {
                    Source::Director { rule, level, .. } => FindingView {
                        source: "director".into(),
                        rule: rule.clone(),
                        level: level.clone(),
                        text: x.text(),
                        frame: x.frame,
                    },
                    Source::Lint(f) => FindingView {
                        source: "lint".into(),
                        rule: f.rule.into(),
                        level: match f.level {
                            atelier_perception::Level::Warning => "warning",
                            atelier_perception::Level::Error => "error",
                        }
                        .into(),
                        text: f.detail.clone(),
                        frame: x.frame,
                    },
                })
                .collect();
        } else {
            self.projection.playback = PlaybackView::default();
            self.projection.shown = None;
            self.projection.edit = EditView::default();
            self.projection.findings = Vec::new();
            self.projection.text = None;
        }
        self.projection.edit.versions = self.versions_view();
        self.projection.compare = self.compare_view();
        self.projection.director = self.director_view();
        let zoom = self
            .sheet
            .map_or(100.0, |s| s.scale.percent(self.view.scale()));
        self.projection.canvas = CanvasState {
            ground: self.canvas.ground.name().into(),
            tool: self.canvas.tool.name().into(),
            zoom: format!("%{}", crate::draw::px(zoom)),
            fit: self.canvas.zoom.is_none(),
            role_tints: self.role_tints,
        };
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
        self.log_proof(now);
        self.log_trying();
        self.take_account();
        self.act(now);
        self.settle_input(now);
        self.send_layout();
        self.step_moment(now);
        self.sync_engine();
        if let Some(frame) = self.playhead(target, now) {
            self.want(frame);
            self.upload(frame);
            self.upload_compare(frame);
        }
        self.drag_on();
        self.update_projection();
        let moving = chrome::with(|c| c.tick(now)).unwrap_or(false);
        let moment = self
            .film
            .as_ref()
            .is_some_and(|f| f.session.moment.is_some());
        if self.dirty || moving || moment || self.animating {
            self.animating = moving;
            self.present(Cause::Tick);
        }
        self.script(now);
        if self.idle() {
            self.view.set_paused(true);
        }
    }

    /// Whether nothing moves and nothing waits for a tick: no playback, no settling playhead,
    /// no drag, no motion in the child windows or the director moment, nothing left to draw,
    /// the window shown and no scripted run. Inputs, commands and engine replies wake the link
    /// (`with`, `wake`).
    fn idle(&self) -> bool {
        let film_still = self.film.as_ref().is_none_or(|f| {
            !f.playback.playing() && !f.follower.moving() && f.session.moment.is_none()
        });
        film_still
            && !self.dirty
            && !self.animating
            && self.drag == Drag::None
            && self.pending_input.is_none()
            && self.interactive_until == 0.0
            && self.pending_frame.is_none()
            && self.leave.is_none()
            && self.shown
            && self.panel_ready
            && self.script.lets_idle()
            && !std::env::var("ATELIER_DESKTOP_IDLE").is_ok_and(|v| v == "0")
    }

    /// The last change's proof is in: how long it took from the change, every frame of both
    /// states rendered or read from the cache (ADR 0093's measurement).
    fn log_proof(&mut self, now: f64) {
        let Some(film) = &mut self.film else {
            return;
        };
        let Some((state, since)) = film.proving else {
            return;
        };
        let Some(last) = film.session.last.as_ref().filter(|l| l.after == state) else {
            film.proving = None;
            return;
        };
        if let Some(proof) = &last.proof {
            let (_, frames) = film.session.proof_progress();
            telemetry::event(
                "proof",
                json!({
                    "ms": (now - since) * 1e3,
                    "frames": frames,
                    "changed": proof.changed,
                    "label": last.label,
                }),
            );
            film.proving = None;
        }
    }

    /// Steps the director moment: the card's close, the line, the move, the glow.
    fn step_moment(&mut self, now: f64) {
        let Some(film) = &mut self.film else {
            self.moment = MomentView::default();
            return;
        };
        if film.session.moment.is_none() {
            self.moment = MomentView::default();
            return;
        }
        let before = film.session.state;
        let started = Self::now();
        let ticked = film.session.tick_moment(now);
        let tick_ms = (Self::now() - started) * 1e3;
        match ticked {
            Ok(view) => {
                if let Some(open) = view.card {
                    chrome::with(|c| c.card_closing(open));
                } else if film
                    .session
                    .moment
                    .as_ref()
                    .is_some_and(|m| m.phase != crate::session::Phase::Closing)
                {
                    chrome::with(|c| c.card_closing(0.0));
                }
                self.moment = view;
            }
            Err(e) => {
                self.projection.error = Some(ProblemView::new(e.words(), format!("{e:?}")));
                self.moment = MomentView::default();
                chrome::with(|c| c.card_closing(0.0));
            }
        }
        if film.session.state != before {
            self.projection.document = Some(film.session.view.clone());
            self.projection.error = None;
            film.proving = Some((film.session.state, now));
            telemetry::event(
                "edit",
                json!({
                    "label": film.session.last.as_ref().map(|l| l.label.clone()),
                    "state": film.session.state.to_hex(),
                    "seq": film.session.editor.seq(),
                    "moment": true,
                    "ms": tick_ms,
                }),
            );
        }
        self.dirty = true;
    }

    /// Before the window shows: the first frame, drawn and presented in a transaction (ADR
    /// 0019, rule 3). With a document on the command line, the window waits for its first
    /// frame, up to three seconds.
    fn first_frame(&mut self, held: bool) {
        let started = Self::now();
        loop {
            self.drain();
            self.sync_engine();
            if let Some(frame) = self.film.as_ref().map(|f| f.session.frames.start) {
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

    /// Drives the scripted run, one stage after another.
    /// The script's edit: the first pixel parameter of the first layer, one pixel more, as the
    /// inspector writes it.
    fn script_edit(&mut self) {
        let param = self.film.as_ref().and_then(|f| {
            f.session.view.layers.iter().find_map(|l| {
                l.props.iter().find_map(|(name, value)| match value {
                    atelier_doc::PropValue::Px(v) => Some((l.id.clone(), name.clone(), v + 1)),
                    _ => None,
                })
            })
        });
        if let Some((layer, prop, v)) = param {
            self.edit(|s, now| s.set_prop(&layer, &prop, &atelier_doc::PropValue::Px(v), now));
        }
    }

    /// The scripted stages of A7.3's measurements (ADR 0093, ADR 0094): posted input, the
    /// version tree, the hash report. `true` when the stage is done.
    fn script_editing(&mut self, stage: &Stage, elapsed: f64, now: f64) -> bool {
        match stage {
            Stage::Drag(s) => self.post_drag(elapsed, *s),
            Stage::Click(s) => self.post_click(elapsed, *s, now),
            Stage::Keys(s) => self.post_keys(elapsed, *s, now),
            Stage::Name(name) => {
                self.name_version(Some(name));
                true
            }
            Stage::Look(name) => {
                if elapsed == 0.0 {
                    self.compare_version(name);
                }
                // Done once the version's frame is on the sheet and both states are hashed.
                let ready = self.film.as_ref().is_some_and(|f| {
                    f.compare_uploaded.is_some() && f.session.compare_proof().is_some()
                });
                ready || elapsed > 60.0
            }
            Stage::Restore(name) => {
                self.restore_version(name);
                true
            }
            Stage::HashReport(path) => {
                if elapsed == 0.0 {
                    self.start_report(path.clone());
                }
                self.reporting.is_none() || elapsed > 120.0
            }
            Stage::Key(name) => {
                self.post_named_key(name);
                true
            }
            Stage::Answer(title) => self.press_sheet_button(title) || elapsed > 3.0,
            Stage::Text(words) => self.post_text(words, elapsed),
            Stage::Undo => {
                self.handle(Command::Undo);
                true
            }
            other => self.script_director(other, elapsed),
        }
    }

    /// The scripted run's director stages (ADR 0098–0099): with recorded replies
    /// (`ATELIER_BRAIN_REPLAY`) they cost nothing.
    fn script_director(&mut self, stage: &Stage, elapsed: f64) -> bool {
        let newest = self
            .film
            .as_ref()
            .map_or(0, |f| f.session.branches.len().saturating_sub(1));
        let index = |n: usize| if n == LAST { newest } else { n };
        match stage {
            Stage::Ask(words) => {
                if elapsed == 0.0 {
                    self.ask_director(words);
                }
                let waiting = self
                    .film
                    .as_ref()
                    .is_some_and(|f| f.session.asked.is_some());
                !waiting || elapsed > crate::brain::TIMEOUT.as_secs_f64()
            }
            Stage::Feel(feel, steps) => {
                if elapsed == 0.0 {
                    self.ask_feel(
                        vec![crate::brain::FeelStep {
                            feel: *feel,
                            steps: *steps,
                        }],
                        "film".into(),
                    );
                }
                let waiting = self
                    .film
                    .as_ref()
                    .is_some_and(|f| f.session.asked.is_some());
                !waiting || elapsed > crate::brain::TIMEOUT.as_secs_f64()
            }
            Stage::Try(n) => {
                if elapsed == 0.0 {
                    self.try_suggestion(index(*n));
                }
                let proved = self.film.as_ref().is_some_and(|f| f.trying_since.is_none());
                proved || elapsed > 60.0
            }
            Stage::Take(n, pieces) => {
                if elapsed == 0.0 {
                    let n = index(*n);
                    let all = self
                        .film
                        .as_ref()
                        .and_then(|f| f.session.branches.get(n))
                        .map_or(0, |b| b.pieces.len());
                    let changes = pieces
                        .clone()
                        .map(|p| p.into_iter().filter(|&i| i < all).collect::<Vec<_>>())
                        .filter(|p| !p.is_empty())
                        .unwrap_or_else(|| (0..all).collect());
                    self.take_suggestion(n, changes);
                }
                let moving = self
                    .film
                    .as_ref()
                    .is_some_and(|f| f.session.moment.is_some());
                !moving || elapsed > 30.0
            }
            Stage::Reject(n) => {
                self.reject_suggestion(index(*n));
                true
            }
            _ => true,
        }
    }

    fn script(&mut self, now: f64) {
        let Some(stage) = self.script.stages.get(self.script.index).cloned() else {
            return;
        };
        let started = *self.script.started.get_or_insert_with(|| {
            telemetry::event(
                "script",
                json!({ "phase": "start", "stage": format!("{stage:?}"), "cpu_s": cpu_seconds() }),
            );
            now
        });
        let elapsed = now - started;
        let done = match stage {
            Stage::Wait(s) => elapsed >= s,
            Stage::Idle(s) => {
                if elapsed == 0.0 {
                    let app = self.window.app_handle().clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs_f64(s));
                        let _ = app.run_on_main_thread(wake);
                    });
                }
                elapsed >= s
            }
            Stage::Edit => {
                self.script_edit();
                true
            }
            Stage::SaveAs(ref path) => {
                let started = telemetry::now();
                self.save_as(path);
                telemetry::event(
                    "save_as_ms",
                    json!({ "ms": (telemetry::now() - started) * 1e3 }),
                );
                true
            }
            Stage::FullScreen => {
                self.ns_window.toggleFullScreen(None);
                true
            }
            Stage::Quit => {
                self.leave = Some(Leave::Quit);
                false
            }
            Stage::Close => {
                self.leave = Some(Leave::Close);
                true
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
            ref other => self.script_editing(other, elapsed, now),
        };
        if done {
            telemetry::event(
                "script",
                json!({ "phase": "end", "stage": format!("{stage:?}"), "cpu_s": cpu_seconds() }),
            );
            self.script.index += 1;
            self.script.started = None;
        }
    }
}
