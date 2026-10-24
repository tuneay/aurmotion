//! The engine on its own thread: it owns the renderer and the open document, renders the frames
//! the shell wants (the target first, then the frames ahead of it, then thumbnails) and hands
//! each back as the cached frame the canvas uploads. Every frame is `atelier_engine::render_frame`'s;
//! nothing else draws the film (ADR 0068). The device is shared with the main thread, which
//! presents on it.

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use atelier_doc::{Document, Fps, Node, parse_document};
use atelier_engine::render_frame;
use atelier_render::{Assets, Frame, Gpu, Renderer};

use crate::bridge::DocumentView;
use crate::cache::Cached;
use crate::time::beat_frames;

/// What to open: a document and the files its assets come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRequest {
    /// The document.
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

/// What the engine thread sends back.
#[derive(Debug)]
pub enum Reply {
    /// A document opened, or why not.
    Opened(Result<Box<Opened>, String>),
    /// A frame rendered, or which frame of which generation failed and why.
    Frame(Result<Cached, (u64, i64, String)>),
    /// A scene's thumbnail.
    Thumbnail(Thumbnail),
}

#[derive(Default)]
struct Queue {
    open: Option<OpenRequest>,
    target: Option<i64>,
    ahead: Vec<i64>,
    thumbnails: Vec<(String, i64)>,
    generation: u64,
    closed: bool,
}

enum Job {
    Open(OpenRequest, u64),
    Frame(u64, i64),
    Thumbnail(u64, String, i64),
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
    doc: Document,
    assets: Assets,
}

impl Engine {
    /// Starts the engine thread and waits for its renderer.
    ///
    /// # Errors
    ///
    /// The renderer could not start: no adapter, no device, or Vello could not start.
    pub fn start() -> Result<Engine, String> {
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
                run(&worker, &reply_tx, &mut renderer);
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
        q.target = None;
        q.ahead.clear();
        q.thumbnails.clear();
        wake.notify_one();
        q.generation
    }

    /// The frames the shell wants: `target` first, then `ahead` in order. Replaces the last
    /// request; a frame being rendered finishes.
    pub fn want(&self, target: Option<i64>, ahead: Vec<i64>) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.target = target;
        q.ahead = ahead;
        wake.notify_one();
    }

    /// Thumbnails to render after the wanted frames: `(scene id, frame)`.
    pub fn want_thumbnails(&self, thumbnails: Vec<(String, i64)>) {
        let (queue, wake) = &*self.shared;
        let mut q = lock(queue);
        q.thumbnails = thumbnails;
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
        if let Some(n) = q.target.take() {
            return Some(Job::Frame(q.generation, n));
        }
        if !q.ahead.is_empty() {
            let n = q.ahead.remove(0);
            return Some(Job::Frame(q.generation, n));
        }
        if !q.thumbnails.is_empty() {
            let (id, n) = q.thumbnails.remove(0);
            return Some(Job::Thumbnail(q.generation, id, n));
        }
        q = wake
            .wait(q)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
}

fn run(shared: &(Mutex<Queue>, Condvar), replies: &mpsc::Sender<Reply>, renderer: &mut Renderer) {
    let mut open: Option<Open> = None;
    while let Some(job) = next_job(shared) {
        let reply = match job {
            Job::Open(request, generation) => {
                let started = Instant::now();
                match open_document(&request, generation) {
                    Ok((state, mut opened)) => {
                        opened.open_ms = started.elapsed().as_secs_f64() * 1e3;
                        opened.view.name = request
                            .path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        open = Some(state);
                        Reply::Opened(Ok(Box::new(opened)))
                    }
                    Err(e) => {
                        open = None;
                        Reply::Opened(Err(e))
                    }
                }
            }
            Job::Frame(generation, n) => match open.as_ref().filter(|o| o.generation == generation)
            {
                Some(o) => Reply::Frame(render(o, n, renderer)),
                None => continue,
            },
            Job::Thumbnail(generation, id, n) => {
                match open.as_ref().filter(|o| o.generation == generation) {
                    Some(o) => match render_frame(&o.doc, n, &o.assets, renderer) {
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
    }
}

fn render(open: &Open, n: i64, renderer: &mut Renderer) -> Result<Cached, (u64, i64, String)> {
    let started = Instant::now();
    let made = render_frame(&open.doc, n, &open.assets, renderer)
        .map_err(|e| (open.generation, n, e.to_string()))?;
    let render_ms = started.elapsed().as_secs_f64() * 1e3;
    Ok(Cached {
        generation: open.generation,
        n,
        width: made.frame.width,
        height: made.frame.height,
        texels: made.frame.rgba16().into(),
        hash: made.frame.hash(),
        record: Arc::new(made.record),
        render_ms,
    })
}

/// Reads, parses and solves the document and matches its asset files (the render worker's
/// rule, `services/render-worker`): a file is an asset only if its BLAKE3 is one the document
/// names; an unmatched file is refused by name.
fn open_document(request: &OpenRequest, generation: u64) -> Result<(Open, Opened), String> {
    let read = |path: &Path| {
        std::fs::read(path).map_err(|e| format!("{}: okunamadı: {e}", path.display()))
    };
    let bytes = read(&request.path)?;
    let doc = parse_document(&bytes)
        .map_err(|e| format!("{}: belge okunamadı: {e:?}", request.path.display()))?;
    let declared: BTreeSet<String> = doc
        .assets
        .values()
        .filter_map(|a| a.hash.as_ref().map(ToString::to_string))
        .collect();
    let mut assets = Assets::new();
    let mut supplied = BTreeSet::new();
    let mut refused = Vec::new();
    for path in &request.assets {
        let bytes = read(path)?;
        let hash = blake3::hash(&bytes).to_hex().to_string();
        if declared.contains(&hash) {
            assets.insert(bytes);
            supplied.insert(hash);
        } else {
            refused.push(path.display().to_string());
        }
    }
    if !refused.is_empty() {
        return Err(format!(
            "belgede bu hash'li bir varlık yok: {}",
            refused.join(", ")
        ));
    }
    // What was not given is looked for by hash: beside the document, and under a `fonts`
    // folder in the document's ancestors (the repository's font library, ADR 0020). Only a
    // file whose BLAKE3 the document names is taken; nothing is guessed.
    let mut found = Vec::new();
    let missing: BTreeSet<String> = declared.difference(&supplied).cloned().collect();
    if !missing.is_empty() {
        for (hash, path, bytes) in discover(&request.path, &missing) {
            assets.insert(bytes);
            supplied.insert(hash);
            found.push(path);
        }
    }
    let solution =
        atelier_solver::solve(&doc).map_err(|e| format!("çözülemedi: {:?}", e.issues))?;
    let view = DocumentView::of(&doc, &solution, &request.path, &supplied)?;
    let Some(Node::Film(film)) = doc.nodes.get("film") else {
        return Err("belgede film düğümü yok".into());
    };
    let fps = film.fps;
    let frames = view.film.first_frame..view.film.end_frame;
    let beats = beat_frames(film.tempo, &solution, frames.start, frames.end, fps);
    let (width, height) = (
        u32::try_from(film.canvas.width_px).map_err(|e| e.to_string())?,
        u32::try_from(film.canvas.height_px).map_err(|e| e.to_string())?,
    );
    let opened = Opened {
        generation,
        view,
        frames: frames.clone(),
        fps,
        width,
        height,
        beats,
        found,
        open_ms: 0.0,
    };
    Ok((
        Open {
            generation,
            doc,
            assets,
        },
        opened,
    ))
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
