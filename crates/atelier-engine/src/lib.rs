//! Engine API that composes the document, solver, renderer, text, audio, media and perception crates.
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/teknoloji-yigini.md` §5.

pub mod apply;
pub mod exposure;
pub mod gate;
pub mod reference;
mod report;

use std::collections::BTreeSet;
use std::fmt;
use std::ops::Range;
use std::path::Path;

use atelier_doc::{Document, Node, Unsolvable};
use atelier_eval::EvalError;
use atelier_media::{Codec, Encoder, Ffmpeg, MediaError, Rate, VideoFormat, VideoRecord};
use atelier_render::{Assets, Frame, RenderError, RenderGraph, RenderRecord, Renderer};

use exposure::{Shutter, frame_graph, frame_graph_with};
use serde::Serialize;

pub use report::HashReport;

/// Why a frame could not be produced.
#[derive(Clone, Debug, PartialEq)]
pub enum EngineError {
    /// The document does not solve.
    Unsolvable(Unsolvable),
    /// The frame does not evaluate.
    Eval(EvalError),
    /// The scene does not render.
    Render(RenderError),
    /// The video could not be written.
    Media(MediaError),
    /// The document has no film, or no frames were asked for.
    Frames(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Unsolvable(u) => write!(f, "unsolvable: {:?}", u.issues),
            EngineError::Eval(e) => e.fmt(f),
            EngineError::Render(e) => e.fmt(f),
            EngineError::Media(e) => e.fmt(f),
            EngineError::Frames(m) => write!(f, "frames: {m}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// A rendered frame and the record of how it was made.
#[derive(Clone, Debug, PartialEq)]
pub struct Rendered {
    /// The frame.
    pub frame: Frame,
    /// Its determinism constants, the fonts it sets text in among them.
    pub record: RenderRecord,
}

/// One frame of `doc`: solve, evaluate, compile the render graph, render; under the document's
/// shutter (closed without `film.shutter`) and with its grain (ADR 0070, 0095).
///
/// # Errors
///
/// The first stage that fails, with its coded error.
pub fn render_frame(
    doc: &Document,
    frame: i64,
    assets: &Assets,
    renderer: &mut Renderer,
) -> Result<Rendered, EngineError> {
    render_frame_with(doc, frame, assets, renderer, Shutter::of(doc))
}

/// [`render_frame`] with `shutter` in place of the document's: moving layers blurred over the
/// instants it is open (ADR 0070). For measuring a film that carries no shutter.
///
/// # Errors
///
/// The first stage that fails, with its coded error.
pub fn render_frame_with(
    doc: &Document,
    frame: i64,
    assets: &Assets,
    renderer: &mut Renderer,
    shutter: Shutter,
) -> Result<Rendered, EngineError> {
    let solution = atelier_solver::solve(doc).map_err(EngineError::Unsolvable)?;
    let graph = frame_graph_with(doc, &solution, frame, assets, shutter)?;
    let frame = renderer.render(&graph).map_err(EngineError::Render)?;
    Ok(Rendered {
        frame,
        record: renderer.record(&graph),
    })
}

/// The film's frames at its frame rate: `[n(film.start), n(film.end))`.
///
/// # Errors
///
/// The document does not solve, or has no film.
pub fn film_frames(doc: &Document) -> Result<Range<i64>, EngineError> {
    let solution = atelier_solver::solve(doc).map_err(EngineError::Unsolvable)?;
    let fps = film(doc)?.fps;
    let at = |anchor: &str| {
        solution
            .frame(anchor, fps)
            .ok_or_else(|| EngineError::Frames(format!("the solution has no {anchor}")))
    };
    Ok(at("film.start")?..at("film.end")?)
}

pub(crate) fn film(doc: &Document) -> Result<&atelier_doc::Film, EngineError> {
    match doc.nodes.get("film") {
        Some(Node::Film(film)) => Ok(film),
        _ => Err(EngineError::Frames("the document has no film".into())),
    }
}

/// How a video was made: the frames' hashes, the renderer's determinism constants and the
/// encoder's. The encoded file's bytes are not hashed; its frames are (ADR 0050).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VideoRendered {
    /// The frames rendered, their hashes and the render record. The record's output is the
    /// codec.
    pub report: HashReport,
    /// The encoder, its version and settings (ADR 0040).
    pub video: VideoRecord,
}

impl VideoRendered {
    /// As pretty JSON, keys in byte order.
    ///
    /// # Errors
    ///
    /// A string the document's text rules refuse.
    pub fn to_json(&self) -> Result<String, EngineError> {
        atelier_doc::to_value(self)
            .map(|v| atelier_doc::encode_pretty(&v))
            .map_err(|e| EngineError::Frames(format!("video record: {e:?}")))
    }
}

/// Frames `frames` of `doc`, rendered in order: their hash report. Nothing is written.
///
/// # Errors
///
/// An empty range, or the first stage that fails, with its coded error.
pub fn hash_report(
    doc: &Document,
    frames: Range<i64>,
    assets: &Assets,
    renderer: &mut Renderer,
) -> Result<HashReport, EngineError> {
    render_frames(doc, frames, assets, renderer, |_, _, _| Ok(()))
}

/// Frame `n` of `doc` and its hash report.
///
/// # Errors
///
/// The first stage that fails, with its coded error.
pub fn render_still(
    doc: &Document,
    n: i64,
    assets: &Assets,
    renderer: &mut Renderer,
) -> Result<(Frame, HashReport), EngineError> {
    let mut still = None;
    let report = render_frames(doc, n..n + 1, assets, renderer, |_, frame, _| {
        still = Some(frame.clone());
        Ok(())
    })?;
    let frame = still.ok_or_else(|| EngineError::Frames(format!("frame {n} did not render")))?;
    Ok((frame, report))
}

/// Frames `frames` of `doc` as a `codec` video at `out`: solve once, then evaluate, render and
/// encode each frame in order.
///
/// # Errors
///
/// An empty range, or the first stage that fails, with its coded error.
pub fn render_video(
    doc: &Document,
    frames: Range<i64>,
    assets: &Assets,
    renderer: &mut Renderer,
    ffmpeg: &Ffmpeg,
    codec: Codec,
    out: &Path,
) -> Result<VideoRendered, EngineError> {
    let target = VideoTarget { ffmpeg, codec, out };
    video(doc, frames, assets, renderer, target, |_, _, _| Ok(()))
}

/// Where and how a video is written.
#[derive(Clone, Copy)]
pub(crate) struct VideoTarget<'a> {
    pub(crate) ffmpeg: &'a Ffmpeg,
    pub(crate) codec: Codec,
    pub(crate) out: &'a Path,
}

/// [`render_video`], handing each frame to `each` after it is encoded.
pub(crate) fn video(
    doc: &Document,
    frames: Range<i64>,
    assets: &Assets,
    renderer: &mut Renderer,
    target: VideoTarget<'_>,
    mut each: impl FnMut(i64, &Frame, &RenderGraph) -> Result<(), EngineError>,
) -> Result<VideoRendered, EngineError> {
    let fps = film(doc)?.fps;
    let rate = Rate::new(fps.num, fps.den).map_err(EngineError::Media)?;
    let mut encoder: Option<Encoder> = None;
    let mut report = render_frames(doc, frames, assets, renderer, |n, frame, graph| {
        if encoder.is_none() {
            let format = VideoFormat {
                width: frame.width,
                height: frame.height,
                rate,
                codec: target.codec,
            };
            encoder = Some(
                Encoder::start(target.ffmpeg, format, target.out).map_err(EngineError::Media)?,
            );
        }
        if let Some(e) = encoder.as_mut() {
            e.push(&frame.rgb16()).map_err(EngineError::Media)?;
        }
        each(n, frame, graph)
    })?;
    let encoder = encoder.ok_or_else(|| EngineError::Frames("no frames encoded".into()))?;
    let video = encoder.finish().map_err(EngineError::Media)?;
    report.render.output = target.codec.name().into();
    Ok(VideoRendered { report, video })
}

/// Solves once, then evaluates, renders and hands each frame to `each` in order; the hash
/// report of them all. The record's fonts are every frame's, merged.
pub(crate) fn render_frames(
    doc: &Document,
    frames: Range<i64>,
    assets: &Assets,
    renderer: &mut Renderer,
    mut each: impl FnMut(i64, &Frame, &RenderGraph) -> Result<(), EngineError>,
) -> Result<HashReport, EngineError> {
    if frames.is_empty() {
        return Err(EngineError::Frames(format!("no frames in {frames:?}")));
    }
    let solution = atelier_solver::solve(doc).map_err(EngineError::Unsolvable)?;
    let mut record: Option<RenderRecord> = None;
    let mut fonts = BTreeSet::new();
    let mut hashes = Vec::new();
    for n in frames.clone() {
        let (frame, graph) = render_at(doc, &solution, n, assets, renderer)?;
        if record.is_none() {
            record = Some(renderer.record(&graph));
        }
        fonts.extend(graph.fonts.iter().cloned());
        hashes.push(frame.hash());
        each(n, &frame, &graph)?;
    }
    let mut record = record.ok_or_else(|| EngineError::Frames("no frames rendered".into()))?;
    record.fonts = fonts.into_iter().collect();
    HashReport::new(doc, [frames.start, frames.end], hashes, record)
}

fn render_at(
    doc: &Document,
    solution: &atelier_solver::Solution,
    n: i64,
    assets: &Assets,
    renderer: &mut Renderer,
) -> Result<(Frame, RenderGraph), EngineError> {
    let graph = frame_graph(doc, solution, n, assets)?;
    let frame = renderer.render(&graph).map_err(EngineError::Render)?;
    Ok((frame, graph))
}
