//! Engine API that composes the document, solver, renderer, text, audio, media and perception crates.
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/teknoloji-yigini.md` §5.

use std::fmt;

use atelier_doc::{Document, Unsolvable};
use atelier_eval::{EvalError, evaluate};
use atelier_render::{Assets, Frame, RenderError, RenderRecord, Renderer, compile};

/// Why a frame could not be produced.
#[derive(Clone, Debug, PartialEq)]
pub enum EngineError {
    /// The document does not solve.
    Unsolvable(Unsolvable),
    /// The frame does not evaluate.
    Eval(EvalError),
    /// The scene does not render.
    Render(RenderError),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Unsolvable(u) => write!(f, "unsolvable: {:?}", u.issues),
            EngineError::Eval(e) => e.fmt(f),
            EngineError::Render(e) => e.fmt(f),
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
