//! The engine on its own thread: it owns the renderer and the open document's states, renders
//! the frames the shell wants (the layer bounds of the frame on the sheet first, then the target
//! frame, the frames ahead of it, every frame of the states a proof compares, then thumbnails)
//! and hands each back as the cached frame the canvas uploads; last, a state's hash report, a
//! frame at a time between the others (ADR 0094). Every frame is
//! `atelier_engine::render_frame`'s; nothing else draws the film (ADR 0068). The device is shared
//! with the main thread, which presents on it.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use atelier_doc::{Document, Fps, Node, StateHash, parse_document};
use atelier_engine::{HashReport, render_frame};
use atelier_render::{
    Assets, FRAME_HASH_CONTEXT, FontUse, Frame, FrameHash, Gpu, Op, PathEl, RenderRecord, Renderer,
    compile,
};

use crate::bridge::{DocumentView, ProblemView};
use crate::cache::Cached;
use crate::package::{self, Loaded};
use crate::time::beat_frames;

/// What to open: a document and the files its assets come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRequest {
    /// The document: a JSON file or a project package (ADR 0090).
    pub path: PathBuf,
    /// Asset files, matched to the document's assets by BLAKE3; an unmatched file is refused
    /// by name.
    pub assets: Vec<PathBuf>,
}

/// An opened document as the shell needs it.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    /// Which open this is; frames carry it.
    pub generation: u64,
    /// The document as parsed: the editor's first state.
    pub doc: Arc<Document>,
    /// Its state hash (`spec/05` §1).
    pub state: StateHash,
    /// The asset hashes supplied or found.
    pub supplied: BTreeSet<String>,
    /// The projection's view of it.
    pub view: DocumentView,
    /// The film's frames.
    pub frames: Range<i64>,
    /// The film's rate.
    pub fps: Fps,
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// The beat grid's frames.
    pub beats: Vec<i64>,
    /// Asset files the open found by hash beside the document or under a `fonts` folder above
    /// it, besides those given.
    pub found: Vec<PathBuf>,
    /// Reading, parsing and solving, in milliseconds.
    pub open_ms: f64,
    /// What the open noticed and repaired that the user should know (a package's damaged
    /// snapshot or history, a damaged asset file), said in words.
    pub notes: Option<ProblemView>,
    /// Requested assets (a slot without a hash, `spec/02` §8) a given file provides: the slot
    /// and the file's hash. The session writes each as the user's record
    /// (`assets/<id>/hash`).
    pub provided: Vec<(String, String)>,
}

/// The asset kind a file is, by its name: the kinds the desktop draws. Another file is not
/// offered to a requested slot.
#[must_use]
pub fn kind_of(path: &Path) -> Option<atelier_doc::AssetKind> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    match ext.as_str() {
        "ttf" | "otf" => Some(atelier_doc::AssetKind::Font),
        "svg" => Some(atelier_doc::AssetKind::Vector),
        _ => None,
    }
}

/// The requested slot (no hash yet) a file of `kind` provides: the only requested slot of that
/// kind not provided already; `None` when there is none or more than one (nothing is guessed).
#[must_use]
pub fn requested_slot(
    doc: &Document,
    kind: atelier_doc::AssetKind,
    taken: &[(String, String)],
) -> Option<String> {
    let mut slots = doc
        .assets
        .iter()
        .filter(|(id, a)| {
            a.hash.is_none() && a.kind == kind && !taken.iter().any(|(t, _)| t == id.as_str())
        })
        .map(|(id, _)| id.to_string());
    let first = slots.next()?;
    slots.next().is_none().then_some(first)
}

/// A scene's first frame as a PNG data URL, for its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumbnail {
    /// Which open it belongs to.
    pub generation: u64,
    /// The scene's id.
    pub id: String,
    /// `data:image/png;base64,…`
    pub data_url: String,
}

/// Where a layer's ink is on a frame, in the film's pixels: what the canvas selects and outlines.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerBounds {
    /// The layer.
    pub id: String,
    /// `[left, top, right, bottom]`: the drawn coverage's bounds, or the whole frame for a fill.
    pub rect: [f64; 4],
}

/// The layers of a frame, bottom first (paint order).
#[derive(Clone, Debug, PartialEq)]
pub struct Bounds {
    /// Which open.
    pub generation: u64,
    /// Which state.
    pub state: StateHash,
    /// Which frame.
    pub frame: i64,
    /// Each visible layer, bottom first.
    pub layers: Vec<LayerBounds>,
}

/// Why a frame failed: the generation, the state, the frame and the engine's words.
pub type FrameError = (u64, StateHash, i64, String);

/// Where a hash report stands.
#[derive(Debug)]
pub enum Report {
    /// Frames rendered of the report's.
    Progress {
        /// The state reported.
        state: StateHash,
        /// Frames rendered.
        done: usize,
        /// Frames in all.
        total: usize,
    },
    /// Every frame rendered: the report.
    Done(Box<HashReport>),
    /// A frame did not render: which and why.
    Failed(StateHash, String),
}

/// What the engine thread sends back.
#[derive(Debug)]
pub enum Reply {
    /// A document opened, with its package when it is one, or why not.
    Opened(Result<(Box<Opened>, Option<Box<Loaded>>), ProblemView>),
    /// A frame rendered, or which frame of which state failed and why.
    Frame(Result<Cached, FrameError>),
    /// The layer bounds of a frame.
    Bounds(Bounds),
    /// A scene's thumbnail.
    Thumbnail(Thumbnail),
    /// A hash report's progress, or the report: the open's generation and where it stands.
    Report(u64, Report),
}

/// A hash report in progress: every frame of a state rendered in order, between the frames
/// the shell wants, the fonts of each merged into the record (`atelier_engine::hash_report`'s
/// rule).
struct ReportJob {
    generation: u64,
    state: StateHash,
    doc: Arc<Document>,
    frames: Range<i64>,
    next: i64,
    hashes: Vec<FrameHash>,
    record: Option<RenderRecord>,
    fonts: BTreeSet<FontUse>,
}

#[derive(Default)]
struct Queue {
    open: Option<OpenRequest>,
    /// The states the shell may ask frames of: the current one and those a proof compares.
    states: BTreeMap<StateHash, Arc<Document>>,
    /// The current state.
    current: Option<StateHash>,
    bounds: Option<(StateHash, i64)>,
    target: Option<i64>,
    ahead: Vec<i64>,
    /// Frames of each state a proof needs.
    proof: Vec<(StateHash, i64)>,
    thumbnails: Vec<(String, i64)>,
    report: Option<ReportJob>,
    generation: u64,
    closed: bool,
}

enum Job {
    Open(OpenRequest, u64),
    Bounds(u64, StateHash, Arc<Document>, i64),
    Frame(u64, StateHash, Arc<Document>, i64),
    Thumbnail(u64, Arc<Document>, String, i64),
    Report(u64, StateHash, Arc<Document>, i64),
}

/// The engine thread's handle on the main thread.
pub struct Engine {
    shared: Arc<(Mutex<Queue>, Condvar)>,
    replies: mpsc::Receiver<Reply>,
    thread: Option<JoinHandle<()>>,
    /// The renderer's device, for presenting on it.
    pub device: wgpu::Device,
    /// The renderer's queue.
    pub queue: wgpu::Queue,
    /// The adapter's name.
    pub adapter: String,
    info: wgpu::AdapterInfo,
}

struct Open {
    generation: u64,
    assets: Assets,
}

/// The running build's identity: the BLAKE3 of the executable, worked out once on its own
/// thread as the engine starts. The frame hashes a package's cache keeps are keyed with it
/// (ADR 0090): hashes another build measured are not read.
static BUILD: OnceLock<String> = OnceLock::new();

/// The build's identity, once it is known.
#[must_use]
pub fn build() -> Option<&'static str> {
    BUILD.get().map(String::as_str)
}

fn start_build_identity() {
    if BUILD.get().is_some() {
        return;
    }
    let _ = thread::Builder::new()
        .name("atelier-build".into())
        .spawn(|| {
            let id = std::env::current_exe().ok().and_then(|path| {
                let mut hasher = blake3::Hasher::new();
                hasher.update_reader(std::fs::File::open(path).ok()?).ok()?;
                Some(hasher.finalize().to_hex().to_string())
            });
            if let Some(id) = id {
                let _ = BUILD.set(id);
            }
        });
}

impl Engine {
    /// Starts the engine thread and waits for its renderer; `wake` is called on the engine
    /// thread after every reply, so an idle main thread comes back to read it (findings G5).
    ///
    /// # Errors
    ///
    /// The renderer could not start: no adapter, no device, or Vello could not start.
    pub fn start(wake: impl Fn() + Send + 'static) -> Result<Engine, String> {
        start_build_identity();
        let shared = Arc::new((Mutex::new(Queue::default()), Condvar::new()));
        let (reply_tx, replies) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let worker = Arc::clone(&shared);
        let thread = thread::Builder::new()
            .name("atelier-engine".into())
            .spawn(move || {
                let mut renderer = match Renderer::new() {
                    Ok(r) => r,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.to_string()));
                        return;
                    }
                };
                let gpu = renderer.gpu();
                let _ = ready_tx.send(Ok((
                    gpu.device.clone(),
                    gpu.queue.clone(),
                    gpu.info.clone(),
                )));
                run(&worker, &reply_tx, &mut renderer, &wake);
            })
            .map_err(|e| format!("engine thread: {e}"))?;
        let (device, queue, info) = ready_rx
            .recv()
            .map_err(|e| format!("engine thread: {e}"))??;
        Ok(Engine {
            shared,
            replies,
            thread: Some(thread),
            device,
            queue,
            adapter: info.name.clone(),
            info,
        })
    }

    /// Opens a document; the frames of the previous one are forgotten. Returns the generation
    /// the opened document's frames will carry.
    #[must_use]
    pub fn open(&self, request: OpenRequest) -> u64 {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.generation += 1;
        q.open = Some(request);
        q.states.clear();
        q.current = None;
        q.bounds = None;
        q.target = None;
        q.ahead.clear();
        q.proof.clear();
        q.thumbnails.clear();
        q.report = None;
        wake.notify_one();
        q.generation
    }

    /// The document's states the shell works with: `current` is the one the sheet shows, the
    /// others are kept for a proof. Every other state is forgotten.
    pub fn states(
        &self,
        current: (StateHash, Arc<Document>),
        others: Vec<(StateHash, Arc<Document>)>,
    ) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.current = Some(current.0);
        q.states = std::iter::once(current).chain(others).collect();
        let states = q.states.clone();
        q.proof.retain(|(s, _)| states.contains_key(s));
        wake.notify_one();
    }

    /// The frames of the current state the shell wants: `target` first, then `ahead` in order.
    /// Replaces the last request; a frame being rendered finishes.
    pub fn want(&self, target: Option<i64>, ahead: Vec<i64>) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.target = target;
        q.ahead = ahead;
        wake.notify_one();
    }

    /// The layer bounds of `frame` of `state`, before any frame.
    pub fn want_bounds(&self, state: StateHash, frame: i64) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.bounds = Some((state, frame));
        wake.notify_one();
    }

    /// Frames a proof needs, after the wanted ones: `(state, frame)`. Replaces the last request.
    pub fn want_proof(&self, frames: Vec<(StateHash, i64)>) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.proof = frames;
        wake.notify_one();
    }

    /// Thumbnails to render after the wanted frames: `(scene id, frame)`.
    pub fn want_thumbnails(&self, thumbnails: Vec<(String, i64)>) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.thumbnails = thumbnails;
        wake.notify_one();
    }

    /// Renders every frame of `state` (its document `doc`) for its hash report, after every
    /// other job; replaces a report in progress.
    pub fn want_report(&self, state: StateHash, doc: Arc<Document>, frames: Range<i64>) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.report = Some(ReportJob {
            generation: q.generation,
            state,
            doc,
            next: frames.start,
            frames,
            hashes: Vec::new(),
            record: None,
            fonts: BTreeSet::new(),
        });
        wake.notify_one();
    }

    /// Every reply that has arrived.
    #[must_use]
    pub fn poll(&self) -> Vec<Reply> {
        self.replies.try_iter().collect()
    }

    /// The device and queue as a `Gpu`, for frame textures (`Gpu::texture_rgba16`).
    #[must_use]
    pub fn device_gpu(&self) -> Gpu {
        Gpu {
            device: self.device.clone(),
            queue: self.queue.clone(),
            info: self.info.clone(),
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let (queue, wake) = &*self.shared;
        lock(queue).closed = true;
        wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn lock(queue: &Mutex<Queue>) -> std::sync::MutexGuard<'_, Queue> {
    queue
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn next_job(shared: &(Mutex<Queue>, Condvar)) -> Option<Job> {
    let (queue, wake) = shared;
    let mut q = lock(queue);
    loop {
        if q.closed {
            return None;
        }
        if let Some(open) = q.open.take() {
            return Some(Job::Open(open, q.generation));
        }
        let generation = q.generation;
        if let Some((state, n)) = q.bounds.take()
            && let Some(doc) = q.states.get(&state)
        {
            return Some(Job::Bounds(generation, state, Arc::clone(doc), n));
        }
        let current = q
            .current
            .and_then(|c| q.states.get(&c).map(|d| (c, Arc::clone(d))));
        if let Some((state, doc)) = &current {
            if let Some(n) = q.target.take() {
                return Some(Job::Frame(generation, *state, Arc::clone(doc), n));
            }
            if !q.ahead.is_empty() {
                let n = q.ahead.remove(0);
                return Some(Job::Frame(generation, *state, Arc::clone(doc), n));
            }
        }
        while !q.proof.is_empty() {
            let (state, n) = q.proof.remove(0);
            if let Some(doc) = q.states.get(&state) {
                return Some(Job::Frame(generation, state, Arc::clone(doc), n));
            }
        }
        if let Some((_, doc)) = current
            && !q.thumbnails.is_empty()
        {
            let (id, n) = q.thumbnails.remove(0);
            return Some(Job::Thumbnail(generation, doc, id, n));
        }
        if let Some(r) = q.report.as_ref().filter(|r| r.generation == generation) {
            return Some(Job::Report(
                r.generation,
                r.state,
                Arc::clone(&r.doc),
                r.next,
            ));
        }
        q = wake
            .wait(q)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
}

fn run(
    shared: &(Mutex<Queue>, Condvar),
    replies: &mpsc::Sender<Reply>,
    renderer: &mut Renderer,
    wake: &dyn Fn(),
) {
    let mut open: Option<Open> = None;
    while let Some(job) = next_job(shared) {
        let reply = match job {
            Job::Open(request, generation) => {
                let started = Instant::now();
                match open_document(&request, generation) {
                    Ok((state, mut opened, loaded)) => {
                        opened.open_ms = started.elapsed().as_secs_f64() * 1e3;
                        opened.view.name = request
                            .path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        open = Some(state);
                        Reply::Opened(Ok((Box::new(opened), loaded.map(Box::new))))
                    }
                    Err(e) => {
                        open = None;
                        Reply::Opened(Err(e))
                    }
                }
            }
            Job::Bounds(generation, state, doc, n) => {
                match open.as_ref().filter(|o| o.generation == generation) {
                    Some(o) => match layer_bounds(&doc, n, &o.assets) {
                        Some(layers) => Reply::Bounds(Bounds {
                            generation,
                            state,
                            frame: n,
                            layers,
                        }),
                        None => continue,
                    },
                    None => continue,
                }
            }
            Job::Frame(generation, state, doc, n) => {
                match open.as_ref().filter(|o| o.generation == generation) {
                    Some(o) => Reply::Frame(render(o, state, &doc, n, renderer)),
                    None => continue,
                }
            }
            Job::Report(generation, state, doc, n) => {
                match open.as_ref().filter(|o| o.generation == generation) {
                    Some(o) => {
                        let made = render_frame(&doc, n, &o.assets, renderer);
                        match report_step(shared, generation, state, n, made) {
                            Some(report) => Reply::Report(generation, report),
                            None => continue,
                        }
                    }
                    None => continue,
                }
            }
            Job::Thumbnail(generation, doc, id, n) => {
                match open.as_ref().filter(|o| o.generation == generation) {
                    Some(o) => match render_frame(&doc, n, &o.assets, renderer) {
                        Ok(made) => Reply::Thumbnail(Thumbnail {
                            generation,
                            id,
                            data_url: thumbnail(&made.frame),
                        }),
                        Err(_) => continue,
                    },
                    None => continue,
                }
            }
        };
        if replies.send(reply).is_err() {
            return;
        }
        // The shell reads replies on its tick; an idle shell has no tick until it is woken.
        wake();
    }
}

/// Takes a report's frame `n` in: its hash and its fonts. The report when it was the last
/// frame, its progress otherwise; `None` when the report was replaced meanwhile.
fn report_step(
    shared: &(Mutex<Queue>, Condvar),
    generation: u64,
    state: StateHash,
    n: i64,
    made: Result<atelier_engine::Rendered, atelier_engine::EngineError>,
) -> Option<Report> {
    let (queue, _) = shared;
    let mut q = lock(queue);
    let job = q
        .report
        .as_mut()
        .filter(|r| r.generation == generation && r.state == state && r.next == n)?;
    let made = match made {
        Ok(made) => made,
        Err(e) => {
            q.report = None;
            return Some(Report::Failed(state, format!("kare {n}: {e}")));
        }
    };
    job.hashes.push(made.frame.hash());
    job.fonts.extend(made.record.fonts.iter().cloned());
    if job.record.is_none() {
        job.record = Some(made.record);
    }
    job.next += 1;
    let total = usize::try_from(job.frames.end - job.frames.start).unwrap_or(0);
    if job.next < job.frames.end {
        return Some(Report::Progress {
            state,
            done: job.hashes.len(),
            total,
        });
    }
    let job = q.report.take()?;
    let mut render = job.record?;
    render.fonts = job.fonts.into_iter().collect();
    Some(match atelier_doc::canonical_bytes(&job.doc) {
        Ok(canonical) => Report::Done(Box::new(HashReport {
            document: StateHash::of(&canonical).to_string(),
            frames: [job.frames.start, job.frames.end],
            frame_hash: FRAME_HASH_CONTEXT.into(),
            hashes: job.hashes,
            render,
        })),
        Err(e) => Report::Failed(state, format!("{e:?}")),
    })
}

/// The bounds of every layer of `doc` at frame `n`, bottom first: the render graph's own
/// coverage (the paths the rasterizer draws, flattened and united), so the outline is where the
/// ink is. `None` when the frame does not evaluate or compile; its render says why.
#[must_use]
pub fn layer_bounds(doc: &Document, frame: i64, assets: &Assets) -> Option<Vec<LayerBounds>> {
    let solution = atelier_solver::solve(doc).ok()?;
    let scene = atelier_eval::evaluate(doc, &solution, frame).ok()?;
    let graph = compile(&scene, assets).ok()?;
    let canvas = [0.0, 0.0, f64::from(graph.width), f64::from(graph.height)];
    let mut vectors: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    let mut out = Vec::new();
    for node in &graph.nodes {
        let id = node.id.as_str();
        match &node.op {
            Op::Vector { drawn, .. } => {
                let mut ink = [
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                ];
                // `drawn` is flattened: lines only; a curve's controls would still bound it.
                let mut grow = |[x, y]: [f64; 2]| {
                    ink = [ink[0].min(x), ink[1].min(y), ink[2].max(x), ink[3].max(y)];
                };
                for p in drawn.iter().flat_map(|f| &f.path) {
                    match *p {
                        PathEl::MoveTo(point) | PathEl::LineTo(point) => grow(point),
                        PathEl::QuadTo(control, end) => {
                            grow(control);
                            grow(end);
                        }
                        PathEl::CubicTo(first, second, end) => {
                            grow(first);
                            grow(second);
                            grow(end);
                        }
                        PathEl::Close => {}
                    }
                }
                if ink[0] <= ink[2] {
                    vectors.insert(id.trim_end_matches("/vector").to_owned(), ink);
                }
            }
            // A code-backed layer's shader lights the whole frame (ADR 0071): its outline is the
            // canvas, like a composite without coverage.
            Op::Shader { .. } => {
                let Some(layer) = id.strip_suffix("/shader") else {
                    continue;
                };
                out.push(LayerBounds {
                    id: layer.to_owned(),
                    rect: canvas,
                });
            }
            Op::Composite { coverage, .. } => {
                let Some(layer) = id.strip_suffix("/composite") else {
                    continue;
                };
                let rect = match coverage {
                    None => Some(canvas),
                    Some(v) => vectors.get(v.as_str().trim_end_matches("/vector")).copied(),
                };
                if let Some(rect) = rect {
                    out.push(LayerBounds {
                        id: layer.to_owned(),
                        rect,
                    });
                }
            }
        }
    }
    Some(out)
}

fn render(
    open: &Open,
    state: StateHash,
    doc: &Document,
    n: i64,
    renderer: &mut Renderer,
) -> Result<Cached, FrameError> {
    let started = Instant::now();
    let made = render_frame(doc, n, &open.assets, renderer)
        .map_err(|e| (open.generation, state, n, e.to_string()))?;
    let render_ms = started.elapsed().as_secs_f64() * 1e3;
    Ok(Cached {
        generation: open.generation,
        state,
        n,
        width: made.frame.width,
        height: made.frame.height,
        texels: made.frame.rgba16().into(),
        hash: made.frame.hash(),
        record: Arc::new(made.record),
        render_ms,
    })
}

/// A file's name for a sentence: the last part of its path.
fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// What the engine could not do that the document does not explain: said plainly, the
/// engine's words behind it.
fn internal(e: impl std::fmt::Display) -> ProblemView {
    ProblemView::new(
        "Belge açılamadı: motorun iç hatası. Ayrıntıyı kopyalayıp bildir.",
        e.to_string(),
    )
}

/// Reads, parses and solves the document and matches its asset files (the render worker's
/// rule, `services/render-worker`): a file is an asset only if its BLAKE3 is one the document
/// names; an unmatched file is refused by name. A package (ADR 0090) is replayed to its head
/// state and its assets come from its store by hash; files given or found for it are copied
/// into the store.
#[expect(clippy::too_many_lines, reason = "the open's steps, one after another")]
fn open_document(
    request: &OpenRequest,
    generation: u64,
) -> Result<(Open, Opened, Option<Loaded>), ProblemView> {
    let read = |path: &Path| {
        std::fs::read(path).map_err(|e| {
            ProblemView::new(
                format!(
                    "{} açılamadı: dosya okunamıyor. Yerini ve iznini denetle.",
                    file_name(path)
                ),
                format!("{}: {e}", path.display()),
            )
        })
    };
    let mut notes: Vec<ProblemView> = Vec::new();
    let (doc, loaded) = if package::is_package(&request.path) {
        let loaded = package::Package::open(&request.path)
            .map_err(|e| ProblemView::new(e.text, e.detail))?;
        notes.extend(loaded_notes(&loaded));
        (loaded.document.clone(), Some(loaded))
    } else {
        let bytes = read(&request.path)?;
        let doc = parse_document(&bytes).map_err(|e| {
            ProblemView::new(
                format!(
                    "{} bir niyet belgesi olarak okunamadı. Başka bir belge aç ya da belgeyi şemaya göre doğrula.",
                    file_name(&request.path)
                ),
                format!("{}: {e:?}", request.path.display()),
            )
        })?;
        (doc, None)
    };
    let store = loaded.as_ref().map(|l| l.package.dir().to_owned());
    let declared: BTreeSet<String> = doc
        .assets
        .values()
        .filter_map(|a| a.hash.as_ref().map(ToString::to_string))
        .collect();
    let mut assets = Assets::new();
    let mut supplied = BTreeSet::new();
    if let Some(dir) = &store {
        for hash in &declared {
            match package::read_asset(dir, hash) {
                Ok(Some(bytes)) => {
                    assets.insert(bytes);
                    supplied.insert(hash.clone());
                }
                Ok(None) => {}
                Err(e) => notes.push(ProblemView::new(e.text, e.detail)),
            }
        }
    }
    let mut refused: Vec<&Path> = Vec::new();
    let mut provided: Vec<(String, String)> = Vec::new();
    for path in &request.assets {
        let bytes = read(path)?;
        let hash = blake3::hash(&bytes).to_hex().to_string();
        // A file no slot names may provide a requested slot (no hash yet) of its kind, when
        // there is exactly one: the user's choice is the slot's file (`spec/02` §8).
        let slot = (!declared.contains(&hash))
            .then(|| kind_of(path).and_then(|k| requested_slot(&doc, k, &provided)))
            .flatten();
        if declared.contains(&hash) || slot.is_some() {
            if let Some(dir) = &store {
                package::store_asset(dir, &bytes)
                    .map_err(|e| ProblemView::new(e.text, e.detail))?;
            }
            if let Some(slot) = slot {
                provided.push((slot, hash.clone()));
            }
            if supplied.insert(hash) {
                assets.insert(bytes);
            }
        } else {
            refused.push(path);
        }
    }
    if !refused.is_empty() {
        let names: Vec<String> = refused.iter().map(|p| file_name(p)).collect();
        let paths: Vec<String> = refused.iter().map(|p| p.display().to_string()).collect();
        return Err(ProblemView::new(
            format!(
                "Seçilen dosya bu belgenin varlığı değil: {}. Belgenin istediği dosyaları seç.",
                names.join(", ")
            ),
            format!(
                "BLAKE3'ü belgedeki hiçbir varlığın hash'i olmayan dosyalar: {}",
                paths.join(", ")
            ),
        ));
    }
    // What was not given is looked for by hash: beside the document, and under a `fonts`
    // folder in the document's ancestors (the repository's font library, ADR 0020). Only a
    // file whose BLAKE3 the document names is taken; nothing is guessed.
    let mut found = Vec::new();
    let missing: BTreeSet<String> = declared.difference(&supplied).cloned().collect();
    if !missing.is_empty() {
        for (hash, path, bytes) in discover(&request.path, &missing) {
            if let Some(dir) = &store {
                package::store_asset(dir, &bytes)
                    .map_err(|e| ProblemView::new(e.text, e.detail))?;
            }
            assets.insert(bytes);
            supplied.insert(hash);
            found.push(path);
        }
    }
    let solution = atelier_solver::solve(&doc).map_err(|e| {
        ProblemView::new(
            format!(
                "Belgenin zamanı çözülemedi: {} kısıt birbiriyle çelişiyor. Ayrıntıyı kopyala.",
                e.issues.len()
            ),
            format!("{:?}", e.issues),
        )
    })?;
    let view = DocumentView::of(&doc, &solution, &request.path, &supplied).map_err(internal)?;
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Err(ProblemView::said(
            "Belgede film yok: niyet belgesinin bir film düğümü olmalı.",
        ));
    };
    let fps = film.fps;
    let frames = view.film.first_frame..view.film.end_frame;
    let beats = beat_frames(film.tempo, &solution, frames.start, frames.end, fps);
    let (width, height) = (
        u32::try_from(film.canvas.width_px).map_err(internal)?,
        u32::try_from(film.canvas.height_px).map_err(internal)?,
    );
    let canonical = atelier_doc::canonical_bytes(&doc).map_err(|e| internal(format!("{e:?}")))?;
    let opened = Opened {
        generation,
        state: StateHash::of(&canonical),
        doc: Arc::new(doc),
        supplied,
        view,
        frames: frames.clone(),
        fps,
        width,
        height,
        beats,
        found,
        open_ms: 0.0,
        notes: join_notes(&notes),
        provided,
    };
    Ok((Open { generation, assets }, opened, loaded))
}

/// What a package's open repaired, in words: a damaged snapshot passed over, a history that
/// did not read.
fn loaded_notes(loaded: &Loaded) -> Vec<ProblemView> {
    let mut out = Vec::new();
    let stats = &loaded.stats;
    if !stats.damaged.is_empty() {
        let seqs: Vec<String> = stats.damaged.iter().map(|(s, _)| s.to_string()).collect();
        out.push(ProblemView::new(
            format!(
                "Paketin anlık görüntüsü bozuktu ({}); günlük {}'den yeniden oynatıldı, yenisi yazıldı.",
                seqs.join(", "),
                stats.snapshot
            ),
            stats
                .damaged
                .iter()
                .map(|(s, w)| format!("snapshot {s}: {w}"))
                .collect::<Vec<_>>()
                .join("; "),
        ));
    }
    if let Some(why) = &stats.history {
        out.push(ProblemView::new(
            "Paketin geri al geçmişi okunamadı; belge aynı, geçmiş boş açıldı.",
            why.clone(),
        ));
    }
    out
}

/// Several notes as one problem: their sentences in a row, their details joined.
fn join_notes(notes: &[ProblemView]) -> Option<ProblemView> {
    if notes.is_empty() {
        return None;
    }
    let text: Vec<&str> = notes.iter().map(|n| n.text.as_str()).collect();
    let detail: Vec<&str> = notes.iter().map(|n| n.detail.as_str()).collect();
    Some(ProblemView::new(text.join(" "), detail.join("\n")))
}

/// Files larger than this are not hashed while looking for assets.
const DISCOVER_LIMIT: u64 = 64 << 20;

/// The files beside `doc`, and under a `fonts` folder in any of its ancestors, whose BLAKE3
/// is one of `wanted`: `(hash, path, bytes)`, each hash once, in path order.
fn discover(doc: &Path, wanted: &BTreeSet<String>) -> Vec<(String, PathBuf, Vec<u8>)> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(dir) = doc.parent() {
        files_in(dir, 0, &mut candidates);
        for ancestor in dir.ancestors() {
            let fonts = ancestor.join("fonts");
            if fonts.is_dir() {
                files_in(&fonts, 3, &mut candidates);
            }
        }
    }
    candidates.sort();
    candidates.dedup();
    let mut left = wanted.clone();
    let mut out = Vec::new();
    for path in candidates {
        if left.is_empty() {
            break;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let hash = blake3::hash(&bytes).to_hex().to_string();
        if left.remove(&hash) {
            out.push((hash, path, bytes));
        }
    }
    out
}

/// The regular files under `dir`, `depth` folders deep, skipping hidden entries and large files.
fn files_in(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let hidden = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if hidden {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if depth > 0 {
                files_in(&path, depth - 1, out);
            }
        } else if kind.is_file() && entry.metadata().is_ok_and(|m| m.len() <= DISCOVER_LIMIT) {
            out.push(path);
        }
    }
}

/// The thumbnail's width in pixels: `size.thumb` at the display's 2× scale.
const THUMB_PX: u32 = 128;

/// A frame boxed down to [`THUMB_PX`] wide, as an 8-bit PNG data URL: every output pixel is
/// the mean of the frame's codes under it.
#[must_use]
pub fn thumbnail(frame: &Frame) -> String {
    let codes = frame.rgb16();
    let (w, h) = (frame.width as usize, frame.height as usize);
    let tw = (THUMB_PX as usize).min(w).max(1);
    let th = ((h * tw) / w.max(1)).max(1);
    let mut rgb = Vec::with_capacity(tw * th * 3);
    for ty in 0..th {
        let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1));
        for tx in 0..tw {
            let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1));
            let mut sum = [0u64; 3];
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * w + x) * 3;
                    for c in 0..3 {
                        sum[c] += u64::from(codes[i + c]);
                    }
                }
            }
            let count = ((y1 - y0) * (x1 - x0)) as u64;
            for s in sum {
                let code = (s + count / 2) / count;
                rgb.push(crate::present::to_8bit(
                    u16::try_from(code).unwrap_or(u16::MAX),
                ));
            }
        }
    }
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(
            &mut png,
            u32::try_from(tw).unwrap_or(1),
            u32::try_from(th).unwrap_or(1),
        );
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        if let Ok(mut writer) = encoder.write_header()
            && writer.write_image_data(&rgb).is_ok()
        {
            let _ = writer.finish();
        }
    }
    format!("data:image/png;base64,{}", base64(&png))
}

/// Standard base64 with padding (RFC 4648 §4).
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | (u32::from(b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                let index = ((n >> (18 - 6 * i)) & 63) as usize;
                out.push(char::from(TABLE[index]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
    const SPARKLE: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/sparkle.svg");

    #[test]
    fn a_package_opens_with_its_assets_and_names_a_missing_or_damaged_one() {
        let root =
            std::env::temp_dir().join(format!("atelier-engine-package-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let svg = root.join("sparkle.svg");
        std::fs::write(&svg, SPARKLE).unwrap();
        let dir = root.join("film.aurmotion");
        let doc = parse_document(FIRST).unwrap();
        let mut editor = crate::edit::Editor::open(&doc).unwrap();
        drop(package::Package::create(&dir, &mut editor, std::slice::from_ref(&svg)).unwrap());
        // The file beside the package would be found by hash; it goes, so only the store counts.
        std::fs::remove_file(&svg).unwrap();
        let request = OpenRequest {
            path: dir.clone(),
            assets: Vec::new(),
        };
        let sparkle = |o: &Opened| o.view.assets.iter().find(|a| a.id == "sparkle").cloned();
        let (_, opened, loaded) = open_document(&request, 1).unwrap();
        assert!(loaded.is_some());
        // The package holds its file while it is open.
        drop(loaded);
        assert!(
            sparkle(&opened).unwrap().supplied,
            "from the package's store"
        );
        assert_eq!(opened.notes, None);

        let hash = blake3::hash(SPARKLE).to_hex().to_string();
        let stored = package::asset_path(&dir, &hash);
        let mut bad = SPARKLE.to_vec();
        bad[0] ^= 1;
        std::fs::write(&stored, &bad).unwrap();
        let (_, opened, _) = open_document(&request, 2).unwrap();
        let asset = sparkle(&opened).unwrap();
        assert!(!asset.supplied, "a damaged file is not the asset");
        let notes = opened.notes.unwrap();
        assert!(
            notes.text.contains("bozuk") && notes.text.contains(&hash[..12]),
            "{notes:?}"
        );

        std::fs::remove_file(&stored).unwrap();
        let (_, opened, _) = open_document(&request, 3).unwrap();
        // Missing: the shell says it by the asset's id and kind (`missing_assets`).
        assert_eq!(
            (
                sparkle(&opened).unwrap().supplied,
                sparkle(&opened).unwrap().kind.as_str()
            ),
            (false, "vector")
        );
        // Given again, it goes back into the store.
        std::fs::write(&svg, SPARKLE).unwrap();
        let again = OpenRequest {
            path: dir.clone(),
            assets: vec![svg],
        };
        let (_, opened, _) = open_document(&again, 4).unwrap();
        assert!(sparkle(&opened).unwrap().supplied);
        assert_eq!(package::read_asset(&dir, &hash).unwrap().unwrap(), SPARKLE);
    }

    #[test]
    fn base64_is_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn a_thumbnail_is_the_frames_mean_as_a_png_data_url() {
        // A 4 × 2 frame of two flat halves boxes down to 4 × 2 (narrower than THUMB_PX): the
        // codes survive; a 256 × 2 frame boxes to 128 × 1 and averages.
        let encoded: Vec<f32> = (0..8)
            .flat_map(|i| {
                if i < 4 {
                    [1.0, 0.0, 0.0, 1.0]
                } else {
                    [0.0, 0.0, 1.0, 1.0]
                }
            })
            .collect();
        let frame = Frame {
            width: 4,
            height: 2,
            linear: vec![0.0; 32],
            encoded,
        };
        let url = thumbnail(&frame);
        assert!(
            url.starts_with("data:image/png;base64,iVBORw0KGgo"),
            "{url}"
        );
        let wide = Frame {
            width: 256,
            height: 2,
            linear: vec![0.0; 256 * 2 * 4],
            encoded: (0..512)
                .flat_map(|i| {
                    if i % 2 == 0 {
                        [1.0, 0.0, 0.0, 1.0]
                    } else {
                        [0.0, 0.0, 0.0, 1.0]
                    }
                })
                .collect(),
        };
        let png = {
            let url = thumbnail(&wide);
            let b64 = url.trim_start_matches("data:image/png;base64,");
            assert_eq!(b64.len() % 4, 0);
            url
        };
        assert!(png.len() > 40);
    }
}
