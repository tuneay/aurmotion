//! A3.3's primitives through the whole pipeline (ADR 0084–0086): `primitives-film.json` holds
//! one scene per technique, in Fraunces on paper, 1280 × 720 at 30 fps. Its frames are in the
//! golden set (their hashes and the edge gate, `golden`); here, what each frame's graph holds
//! and that three renders agree bit for bit.

use std::fmt::Write as _;

use atelier_doc::{Document, parse_document};
use atelier_render::{Assets, Layering, Op, Renderer};

use crate::golden::exposed;
use crate::text;

const DOC: &[u8] = include_bytes!("primitives-film.json");

/// One frame per technique, by scene (each scene's frames: s1 0–90, s2 90–150, s3 150–210,
/// s4 210–300, s5 300–372, s6 372–444, s7 444–504, s8 504–576, s9 576–648):
/// - `typing 12`: T70's typing and glide; T05's accent settling (`text@2`).
/// - `leaving 145`: T69's momentum exit; T17's collapse into the mark.
/// - `bridge 156`: T01's mask, the name opening from the mark.
/// - `swap 240`: T13's cut: the next word and its ground's palette on one frame, the word
///   settling in (T69).
/// - `iris 325`: T14, the strip clipped by the closing circle.
/// - `push 390`: T15, the sentence parting around the growing mark.
/// - `cover 425`: the mark covering the frame.
/// - `cursor 452`: T06, the cursor on its way in.
/// - `turn 458`: T06, the named cursor's arrow swinging round its tag (`rotate`).
/// - `press 473`: T06, the press's jab at its reach.
/// - `focus 525`: T18, the camera pushing, the context soft, the handles moving with it.
/// - `list 600`: T09, a list's rows typing themselves ten frames apart.
pub(crate) const FRAMES: [(&str, i64); 12] = [
    ("typing", 12),
    ("leaving", 145),
    ("bridge", 156),
    ("swap", 240),
    ("iris", 325),
    ("push", 390),
    ("cover", 425),
    ("cursor", 452),
    ("turn", 458),
    ("press", 473),
    ("focus", 525),
    ("list", 600),
];

const SPARKLE_HASH: &str = "22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec";

pub(crate) fn document() -> Document {
    parse_document(DOC).unwrap()
}

/// Fraunces and the sparkle, each named by the hash the document gives it.
pub(crate) fn assets() -> Assets {
    let mut assets = Assets::new();
    assets.insert(text::font());
    assert_eq!(assets.insert(crate::SPARKLE.to_vec()), SPARKLE_HASH);
    assets
}

fn graph(frame: i64) -> atelier_render::RenderGraph {
    exposed(&document(), &assets(), frame)
}

fn ids(frame: i64) -> Vec<String> {
    graph(frame)
        .nodes
        .iter()
        .map(|n| n.id.to_string())
        .collect()
}

/// The document is accepted like any other: the contracts and the solver see the new
/// primitives as they see the old.
#[test]
fn the_primitives_film_is_accepted() {
    use atelier_doc::PrimitiveContracts;
    let doc = document();
    assert_eq!(atelier_doc::validate(&doc), vec![]);
    assert_eq!(atelier_motion::Contracts.check(&doc), vec![]);
    let frames = atelier_engine::film_frames(&doc).unwrap();
    assert_eq!(frames, 0..648);
}

/// What each technique adds to the graph.
#[test]
fn each_technique_compiles_to_its_nodes() {
    // T05: the settling glyphs are runs of their own, each a vector node and a composite.
    let typing = ids(12);
    assert!(typing.contains(&"typed/vector".to_owned()), "{typing:?}");
    assert!(
        typing
            .iter()
            .filter(|i| i.starts_with("accented/vector@"))
            .count()
            > 1,
        "{typing:?}"
    );
    // T17: the collapsing line is masked; its composite reads the mask.
    let g = graph(145);
    let masked = g
        .nodes
        .iter()
        .find(|n| n.id.as_str() == "closing/composite")
        .unwrap();
    assert!(
        matches!(&masked.op, Op::Composite { mask: Some(m), .. } if m.as_str() == "closing/mask")
    );
    // T14: the strip is drawn on its own frame and merged under the circle.
    assert_eq!(
        ids(325),
        [
            "background",
            "iris/group",
            "field/composite",
            "codes/vector",
            "codes/composite",
            "iris/mask",
            "iris/merge"
        ]
    );
    let g = graph(325);
    assert!(g.nodes.iter().any(|n| matches!(
        n.op,
        Op::Composite {
            layering: Layering::Merge,
            ..
        }
    )));
    // T18: the context is blurred, the point above it is not.
    let g = graph(525);
    let blur = |id: &str| match &g.nodes.iter().find(|n| n.id.as_str() == id).unwrap().op {
        Op::Vector { blur, .. } => *blur,
        _ => panic!("{id}"),
    };
    assert!(blur("context/vector") > 0.0);
    assert_eq!(blur("point/vector"), 0.0);
    // T06: a cursor draws its rim and its arrow; a named one its tag and its name too.
    let cursor = ids(452);
    let count = |layer: &str| {
        cursor
            .iter()
            .filter(|i| i.starts_with(&format!("{layer}/vector@")))
            .count()
    };
    assert_eq!((count("pointer"), count("guest")), (2, 4), "{cursor:?}");
    // T18's handles: guides, frame and corners, three inks.
    assert_eq!(
        ids(525)
            .iter()
            .filter(|i| i.starts_with("camera/vector@"))
            .count(),
        3
    );
}

/// Every technique's frame renders to the same bits three times over (`render-mimarisi.md`
/// §12): groups, masks, blur and runs add nothing that varies.
#[test]
fn every_technique_renders_bit_identically_three_times() {
    let doc = document();
    let assets = assets();
    for (name, frame) in FRAMES {
        let graph = exposed(&doc, &assets, frame);
        let hashes: Vec<String> = (0..3)
            .map(|_| {
                let mut renderer = Renderer::new().unwrap();
                renderer.render(&graph).unwrap().hash().to_string()
            })
            .collect();
        assert!(
            hashes.windows(2).all(|w| w[0] == w[1]),
            "{name} {frame}: {hashes:?}"
        );
    }
}

/// The `rotate` channel (ADR 0084): no A3.3 technique turns a layer, so the scene is turned by
/// hand: a text, a mark and a named cursor at 12°, −30° and 90°. The renderer places them by
/// the exact sine and cosine, the CPU reference rasterizes the same turned geometry, and the
/// frame passes the edge gate; three renders agree.
#[test]
fn a_turned_layer_is_drawn_and_passes_the_edge_gate() {
    use atelier_engine::gate::{EDGE_MAX, EDGE_MEAN, edge_error};
    use atelier_engine::reference::reference;
    let doc = document();
    let assets = assets();
    let solution = atelier_solver::solve(&doc).unwrap();
    for (frame, turns) in [
        (60, [("typed", 12.0), ("accented", -30.0)]),
        (480, [("button", 90.0), ("guest", -12.0)]),
    ] {
        let mut scene = atelier_eval::evaluate(&doc, &solution, frame).unwrap();
        for (id, degrees) in turns {
            let layer = scene
                .layers
                .iter_mut()
                .find(|l| l.id.as_str() == id)
                .unwrap();
            layer.transform.rotate = degrees;
        }
        let graph = atelier_render::compile(&scene, &assets).unwrap();
        let hashes: Vec<String> = (0..3)
            .map(|_| {
                let mut renderer = Renderer::new().unwrap();
                renderer.render(&graph).unwrap().hash().to_string()
            })
            .collect();
        assert!(hashes.windows(2).all(|w| w[0] == w[1]), "{hashes:?}");
        let mut renderer = Renderer::new().unwrap();
        let e = edge_error(&renderer.render(&graph).unwrap(), &reference(&graph));
        assert!(
            e.linear_mean <= EDGE_MEAN && e.linear_max <= EDGE_MAX,
            "frame {frame}: {e:?}"
        );
    }
}

/// The grain in P6's unit (ADR 0048: the 8-bit luma code, limited range), which ADR 0049's
/// numbers are in, on a flat mid gray: `grain_gradient@1`'s 500‰ is half its range's top, 1.9
/// codes; T04's ground in the test film, `grain_gradient@2` at 848, is ADR 0049's 0.77-code
/// target (`target/tmp/a3.3-grain.txt`).
#[test]
fn grain_reads_in_the_look_measurements_unit() {
    let mut renderer = Renderer::new().unwrap();
    let mut report = String::new();
    for (primitive, props, want) in [
        ("grain_gradient@1", r#""grain":{"milli":500}"#, 1.9),
        (
            "grain_gradient@2",
            r#""grain":{"milli":848},"seed":{"int":7}"#,
            0.77,
        ),
    ] {
        let json = format!(
            r##"{{"schema":1,"nodes":{{"film":{{"kind":"film","genre":"brand","narrative_contract":"Kullanıcı zemini açar, motor greni ölçülmüş biriminde çizer.","language":"tr","canvas":{{"width_px":1280,"height_px":720}},"fps":{{"num":30,"den":1}},"background":"color.paper","timing":{{"mode":"hug"}},"arrange":"parallel"}},"ground":{{"kind":"layer","parent":"film","order":"a","use":"{primitive}","text_role":"none","timing":{{"mode":"fixed","duration":{{"ms":1000}}}},"props":{{"palette":{{"token":"palette.gray"}},"flow":{{"milli":0}},{props}}},"motions":{{}},"keyframes":{{}}}}}},"constraints":{{}},"tokens":{{"color.paper":{{"kind":"color","srgb":"#f2efe8","source":"document"}},"palette.gray":{{"kind":"palette","srgb":["#808080"],"source":"document"}}}},"assets":{{}},"locks":{{}}}}"##
        );
        let doc = parse_document(json.as_bytes()).unwrap();
        let frame = atelier_engine::render_frame(&doc, 0, &Assets::new(), &mut renderer)
            .unwrap()
            .frame;
        // Rec. 709 luma of the 8-bit codes, then the limited range's 219 codes.
        let luma: Vec<f64> = frame
            .rgb16()
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| {
                let [r, g, b] = p.map(|v| f64::from(v) / 257.0);
                219.0 / 255.0 * (0.2126 * r + 0.7152 * g + 0.0722 * b)
            })
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "a frame's pixel count")]
        let n = luma.len() as f64;
        let mean = luma.iter().sum::<f64>() / n;
        let sigma = (luma.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
        let _ = writeln!(
            report,
            "{primitive} {props}: σ {sigma:.4} luma codes (limited range), want {want}"
        );
        assert!((sigma / want - 1.0).abs() < 0.03, "{report}");
    }
    std::fs::write(crate::gates::tmp().join("a3.3-grain.txt"), &report).unwrap();
}
