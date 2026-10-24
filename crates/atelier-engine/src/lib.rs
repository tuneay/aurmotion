//! Engine API that composes the document, solver, renderer, text, audio, media and perception crates.
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/teknoloji-yigini.md` §5.

use std::collections::BTreeSet;
use std::fmt;
use std::ops::Range;
use std::path::Path;

use atelier_doc::{Document, Node, Unsolvable};
use atelier_eval::{EvalError, evaluate};
use atelier_media::{Codec, Encoder, Ffmpeg, MediaError, Rate, VideoFormat, VideoRecord};
use atelier_render::{Assets, Frame, RenderError, RenderRecord, Renderer, compile};
use serde::Serialize;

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

/// One frame of `doc`: solve, evaluate, compile the render graph, render.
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
    let solution = atelier_solver::solve(doc).map_err(EngineError::Unsolvable)?;
    let scene = evaluate(doc, &solution, frame).map_err(EngineError::Eval)?;
    let graph = compile(&scene, assets).map_err(EngineError::Render)?;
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

fn film(doc: &Document) -> Result<&atelier_doc::Film, EngineError> {
    match doc.nodes.get("film") {
        Some(Node::Film(film)) => Ok(film),
        _ => Err(EngineError::Frames("the document has no film".into())),
    }
}

/// How a video was made: the frames, the renderer's determinism constants and the encoder's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VideoRendered {
    /// The frames rendered, `[first, end)`.
    pub frames: [i64; 2],
    /// The renderer's record. Its fonts are every frame's, merged; its output is the codec.
    pub render: RenderRecord,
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
    let fps = film(doc)?.fps;
    let rate = Rate::new(fps.num, fps.den).map_err(EngineError::Media)?;
    let solution = atelier_solver::solve(doc).map_err(EngineError::Unsolvable)?;
    let mut numbers = frames.clone();
    let first = numbers
        .next()
        .ok_or_else(|| EngineError::Frames(format!("no frames in {frames:?}")))?;
    let (frame, graph) = render_at(doc, &solution, first, assets, renderer)?;
    let format = VideoFormat {
        width: frame.width,
        height: frame.height,
        rate,
        codec,
    };
    let mut encoder = Encoder::start(ffmpeg, format, out).map_err(EngineError::Media)?;
    let mut render = renderer.record(&graph);
    let mut fonts: BTreeSet<_> = graph.fonts.into_iter().collect();
    encoder.push(&frame.rgb16()).map_err(EngineError::Media)?;
    for n in numbers {
        let (frame, graph) = render_at(doc, &solution, n, assets, renderer)?;
        fonts.extend(graph.fonts);
        encoder.push(&frame.rgb16()).map_err(EngineError::Media)?;
    }
    let video = encoder.finish().map_err(EngineError::Media)?;
    render.fonts = fonts.into_iter().collect();
    render.output = codec.name().into();
    Ok(VideoRendered {
        frames: [frames.start, frames.end],
        render,
        video,
    })
}

fn render_at(
    doc: &Document,
    solution: &atelier_solver::Solution,
    n: i64,
    assets: &Assets,
    renderer: &mut Renderer,
) -> Result<(Frame, atelier_render::RenderGraph), EngineError> {
    let scene = evaluate(doc, solution, n).map_err(EngineError::Eval)?;
    let graph = compile(&scene, assets).map_err(EngineError::Render)?;
    let frame = renderer.render(&graph).map_err(EngineError::Render)?;
    Ok((frame, graph))
}
