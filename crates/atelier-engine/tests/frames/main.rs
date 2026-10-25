//! The first frame (A2.1): `first-frame.json` is a mark under a color that fades in over it.
//! The text frame (A2.2): `text-frame.json` sets a Turkish pangram and a capitals block in
//! Fraunces; its font stays outside git (ADR 0020) and a missing file fails the test.
//! Graph tests need no GPU. Render tests need an adapter and fail without one: CI renders on
//! software Vulkan (ADR 0033).
//! The first film (A2.3): `first-frame.json` whole, as H.264 and ProRes; FFmpeg decodes it.
//! The quality gates (A2.4): the final-render gates on the first film and on a synthetic
//! gradient; the golden frames' hashes, and edge accuracy and hairline flicker against the CPU
//! reference. The Vello gate (A2.5): `slide-frame.json` slides a mark a pixel over four
//! seconds for the fine shader's vertical edges and the overlap finding. Vello's stray coverage
//! (A3.1b): two small shapes, a vertical chord on a tile's edge and steep chords that end inside
//! a tile, drawn alone against the reference.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

mod blur;
mod burst;
mod camera;
mod gates;
mod golden;
mod graph;
mod leak;
mod primitives;
mod render;
mod report;
mod schema2;
mod shader;
mod telemetry;
mod text;
mod video;

use atelier_doc::{Document, parse_document};
use atelier_render::{Assets, RenderGraph, compile};

const DOC: &[u8] = include_bytes!("first-frame.json");
const SPARKLE: &[u8] = include_bytes!("sparkle.svg");

/// Frame 51 at 30 fps: the fade runs over frames [42, 60) and is half way through its time.
pub(crate) const MID_FADE: i64 = 51;

pub(crate) fn document() -> Document {
    parse_document(DOC).unwrap()
}

pub(crate) fn assets() -> Assets {
    let mut assets = Assets::new();
    let hash = assets.insert(SPARKLE.to_vec());
    let doc = document();
    let declared = doc.assets["sparkle"].hash.as_ref().unwrap();
    assert_eq!(
        declared.as_str(),
        hash,
        "first-frame.json must name sparkle.svg's hash"
    );
    assets
}

pub(crate) fn graph(frame: i64) -> RenderGraph {
    let doc = document();
    let solution = atelier_solver::solve(&doc).unwrap();
    let scene = atelier_eval::evaluate(&doc, &solution, frame).unwrap();
    compile(&scene, &assets()).unwrap()
}
