//! The film camera (ADR 0096) through the whole pipeline: `camera-film.json` rebuilds 0001's
//! T18 (source frames 1040–1160 at 60 fps; film frame `f` is source frame `1040 + f`) with our
//! own interface: a list of steps, an accelerating pan into a cut, a cut to the approval card,
//! a decelerating pan, a click, a pull-out to 0.724 and a cut to the next shot.

use std::fmt::Write as _;

use atelier_doc::{Document, parse_document};
use atelier_eval::Transform;
use atelier_render::Assets;

use crate::text;

const DOC: &[u8] = include_bytes!("camera-film.json");
const SHAPES: [(&str, &[u8]); 3] = [
    ("card", include_bytes!("card.svg")),
    ("button", include_bytes!("button.svg")),
    ("chip", include_bytes!("chip.svg")),
];

pub(crate) fn document() -> Document {
    parse_document(DOC).unwrap()
}

/// Fraunces and the three shapes, each named by the hash the document gives it.
pub(crate) fn assets() -> Assets {
    let doc = document();
    let mut assets = Assets::new();
    assets.insert(text::font());
    let mut found = Vec::new();
    for (name, bytes) in SHAPES {
        let hash = assets.insert(bytes.to_vec());
        let declared = doc.assets[name]
            .hash
            .as_ref()
            .map(|h| h.as_str().to_owned());
        found.push((name, declared, hash));
    }
    for (name, declared, hash) in found {
        assert_eq!(declared.as_deref(), Some(hash.as_str()), "{name}.svg");
    }
    assets
}

#[test]
fn the_camera_film_names_its_shapes() {
    let _ = assets();
}

/// The document is accepted like any other: the contracts and the solver see the camera's
/// keyframes, its two cuts and the cursor's constraints.
#[test]
fn the_camera_film_is_accepted() {
    use atelier_doc::PrimitiveContracts;
    let doc = document();
    assert_eq!(atelier_doc::validate(&doc), vec![]);
    assert_eq!(atelier_motion::Contracts.check(&doc), vec![]);
    let solution = atelier_solver::solve(&doc).unwrap();
    assert_eq!(atelier_engine::film_frames(&doc).unwrap(), 0..120);
    // The cut to the card is 0001's frame 1072; the cut to the next shot, 1146.
    assert_eq!(atelier_eval::cuts(&doc, &solution), [32, 106]);
}

// 0001's T18 camera as measured (`references/product-explainer/0001-elevenlabs-agents-architect/
// motion-measurements.json`, T18 `push_to_approve_0001`): source frame, value.
/// `camera_3_3c.pan_before_cut.travel_px_by_frame` from 1048: the pan into the cut, px.
#[expect(
    clippy::approx_constant,
    reason = "1056's measured travel, 2.718 px, is not e"
)]
const PRE: [(i64, f64); 24] = [
    (1048, 0.0),
    (1049, 0.001),
    (1050, 0.011),
    (1051, 0.176),
    (1052, 0.387),
    (1053, 0.837),
    (1054, 1.304),
    (1055, 1.86),
    (1056, 2.718),
    (1057, 3.7),
    (1058, 4.689),
    (1059, 6.094),
    (1060, 7.748),
    (1061, 9.635),
    (1062, 11.866),
    (1063, 14.469),
    (1064, 17.672),
    (1065, 21.505),
    (1066, 26.181),
    (1067, 32.143),
    (1068, 39.801),
    (1069, 50.549),
    (1070, 65.27),
    (1071, 78.723),
];
/// `camera_3_3c.pan_after_cut.travel_px_by_frame`: the pan out of the cut, px.
const POST: [(i64, f64); 44] = [
    (1072, 0.0),
    (1073, 18.13),
    (1074, 46.028),
    (1075, 65.949),
    (1076, 81.974),
    (1077, 94.95),
    (1078, 105.812),
    (1079, 115.802),
    (1080, 124.396),
    (1081, 132.096),
    (1082, 138.932),
    (1083, 145.2),
    (1084, 150.263),
    (1085, 155.548),
    (1086, 160.321),
    (1087, 164.648),
    (1088, 168.63),
    (1089, 172.295),
    (1090, 175.741),
    (1091, 178.883),
    (1092, 181.767),
    (1093, 184.327),
    (1094, 186.753),
    (1095, 188.958),
    (1096, 190.9),
    (1097, 192.763),
    (1098, 194.38),
    (1099, 195.85),
    (1100, 197.155),
    (1101, 198.293),
    (1102, 199.368),
    (1103, 200.287),
    (1104, 200.946),
    (1105, 201.723),
    (1106, 202.22),
    (1107, 202.705),
    (1108, 203.011),
    (1109, 203.247),
    (1110, 203.352),
    (1111, 203.369),
    (1112, 203.372),
    (1113, 203.372),
    (1114, 203.373),
    (1115, 203.397),
];
/// `zoom_out_after_click.scale_by_frame` from 1128: the pull-out, the Approve button's width over
/// 381.25 px.
const ZOOM: [(i64, f64); 18] = [
    (1128, 0.9998),
    (1129, 1.0003),
    (1130, 1.0002),
    (1131, 0.9998),
    (1132, 0.9984),
    (1133, 0.9966),
    (1134, 0.9935),
    (1135, 0.9891),
    (1136, 0.9837),
    (1137, 0.9768),
    (1138, 0.9671),
    (1139, 0.955),
    (1140, 0.9392),
    (1141, 0.9178),
    (1142, 0.8866),
    (1143, 0.8393),
    (1144, 0.7633),
    (1145, 0.7239),
];

/// The source frame a film frame shows.
const SOURCE: i64 = 1040;

fn transform(
    doc: &Document,
    solution: &atelier_solver::Solution,
    frame: i64,
    id: &str,
) -> Transform {
    atelier_eval::evaluate(doc, solution, frame)
        .unwrap()
        .layers
        .into_iter()
        .find(|l| l.id.as_str() == id)
        .unwrap()
        .transform
}

/// The film's camera against the measurement, frame by frame (no GPU): the pan into the cut
/// on the list (its label), the pan out of it and the pull-out on the Approve button. The
/// table is written to `target/tmp/camera-t18.txt`.
#[test]
fn the_t18_camera_matches_its_measurement() {
    let doc = document();
    let solution = atelier_solver::solve(&doc).unwrap();
    let mut table = String::from("source frame | measured | engine | difference\n");
    let mut rows = |what: &str, measured: &[(i64, f64)], engine: &dyn Fn(i64) -> f64| {
        let _ = writeln!(table, "{what}");
        let mut worst: f64 = 0.0;
        let mut sum = 0.0;
        for &(source, m) in measured {
            let e = engine(source - SOURCE);
            worst = worst.max((e - m).abs());
            sum += (e - m) * (e - m);
            let _ = writeln!(table, "{source} | {m:.4} | {e:.4} | {:+.4}", e - m);
        }
        #[expect(clippy::cast_precision_loss, reason = "a short table")]
        let rmse = (sum / measured.len() as f64).sqrt();
        let _ = writeln!(table, "rmse {rmse:.4}, worst {worst:.4}\n");
        (rmse, worst)
    };
    let at = |frame: i64, id: &str| transform(&doc, &solution, frame, id);
    let travel = |from: [f64; 2], to: [f64; 2]| (to[0] - from[0]).hypot(to[1] - from[1]);
    let list = at(8, "label").translate;
    let pre = rows("pan into the cut (px)", &PRE, &|f| {
        travel(list, at(f, "label").translate)
    });
    let card = at(32, "approve").translate;
    let post = rows("pan out of the cut (px)", &POST, &|f| {
        travel(card, at(f, "approve").translate)
    });
    let zoom = rows("pull-out (scale)", &ZOOM, &|f| at(f, "approve").scale);
    std::fs::write(crate::gates::tmp().join("camera-t18.txt"), &table).unwrap();
    // The pan: 60 px on each axis (85 px at the cut, the measurement's 85.4); 78.2 px by 1071.
    assert!(pre.0 < 0.5 && pre.1 < 1.0, "{table}");
    // Out of the cut: 163 and 122 px, 203.6 (measured 203.4 at rest).
    assert!(post.0 < 1.0 && post.1 < 2.5, "{table}");
    // The pull-out ends on 0.724; its last steep frame is half a frame off the grid.
    assert!(zoom.0 < 0.013 && zoom.1 < 0.041, "{table}");
    assert_eq!(at(105, "approve").scale, 0.724);
    // The button stays put while the camera pulls out (measured: drifts under 2 px).
    let settled = at(88, "approve").translate;
    for f in 88..=105 {
        assert!(
            travel(settled, at(f, "approve").translate) < 2.0,
            "frame {f}"
        );
    }
    // Where it sits: 1105, 665 at the cut, 942, 543 at rest (measured 941.9, 543.8 at 1110).
    assert_eq!(card, [1105.0, 665.0]);
    assert_eq!(at(70, "approve").translate, [942.0, 543.0]);
}

/// A fill's bounds, `[x0, y0, x1, y1]`, over every point of its paths.
fn bounds(fills: &[atelier_render::Fill]) -> [f64; 4] {
    use atelier_render::PathEl;
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for fill in fills {
        for el in &fill.path {
            let points = match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => vec![p],
                PathEl::QuadTo(c, p) => vec![c, p],
                PathEl::CubicTo(c1, c2, p) => vec![c1, c2, p],
                PathEl::Close => vec![],
            };
            for p in points {
                b = [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ];
            }
        }
    }
    b
}

/// The vector node of `id` and its instants' bounds.
fn instants(graph: &atelier_render::RenderGraph, id: &str) -> ([f64; 4], Vec<[f64; 4]>) {
    let node = graph
        .nodes
        .iter()
        .find(|n| n.id.as_str() == format!("{id}/vector"))
        .unwrap();
    let atelier_render::Op::Vector { fills, moments, .. } = &node.op else {
        panic!("{id}: not a vector node");
    };
    (
        bounds(fills),
        moments.iter().map(|m| bounds(&m.fills)).collect(),
    )
}

/// With the shutter open, the camera's move blurs every layer it moves; at the cut, the
/// instants before it see the framing after it: the frame does not hold the shot before.
#[test]
fn the_shutter_blurs_the_camera_and_not_its_cut() {
    use atelier_engine::exposure::{Shutter, frame_graph_with};
    let (doc, assets) = (document(), assets());
    let solution = atelier_solver::solve(&doc).unwrap();
    let half = |n| frame_graph_with(&doc, &solution, n, &assets, Shutter::HALF).unwrap();
    // Frame 40 (0001's 1080): the pan out of the cut moves the button ~8 px a frame.
    let (own, moments) = instants(&half(40), "approve");
    assert!(moments.len() >= 2, "{moments:?}");
    let reach = moments
        .iter()
        .map(|m| (m[0] - own[0]).abs())
        .fold(0.0, f64::max);
    assert!(reach > 1.0 && reach < 10.0, "{reach}");
    // Frame 32 is the cut: the shot before it framed the button 300 px away. Every instant
    // stays within the frame's own neighbourhood.
    let (own, moments) = instants(&half(32), "approve");
    assert_ne!(moments, Vec::<[f64; 4]>::new());
    for m in &moments {
        assert!(
            (m[0] - own[0]).abs() < 20.0 && (m[1] - own[1]).abs() < 20.0,
            "{m:?} {own:?}"
        );
    }
    // Closed, as the document has it, no layer takes an instant.
    let closed = atelier_engine::exposure::frame_graph(&doc, &solution, 40, &assets).unwrap();
    assert_eq!(instants(&closed, "approve").1, Vec::<[f64; 4]>::new());
}

/// A shader ground is placed by the camera: panned 100 px, the frame shows its plane 100 px
/// further on, bit for bit, as the pixel's center moves by a whole number.
#[test]
fn a_shader_ground_moves_with_the_camera() {
    use atelier_doc::{Camera, Node, from_value, parse};
    let mut renderer = atelier_render::Renderer::new().unwrap();
    let still = crate::shader::film(0, 0, r##"["#101418", "#2a3440"]"##);
    let mut panned = still.clone();
    panned.schema = 3;
    let camera: Camera = from_value(
        &parse(br#"{"keyframes":{"x":{"property":"x","at":{"anchor":"film.start","offset":{"ms":0}},"value":{"px":740}}}}"#)
            .unwrap(),
    )
    .unwrap();
    let Some(Node::Film(film)) = panned.nodes.get_mut("film") else {
        unreachable!()
    };
    film.camera = Some(camera);
    let render = |doc: &Document, renderer: &mut atelier_render::Renderer| {
        atelier_engine::render_frame(doc, 0, &Assets::new(), renderer)
            .unwrap()
            .frame
    };
    let (a, b) = (
        render(&still, &mut renderer),
        render(&panned, &mut renderer),
    );
    let (a_px, b_px) = (a.rgb16(), b.rgb16());
    let w = a.width as usize;
    for y in [0, 359, 719] {
        for x in 0..w - 100 {
            let at = |px: &[u16], x: usize| px[3 * (y * w + x)..3 * (y * w + x) + 3].to_vec();
            assert_eq!(at(&b_px, x), at(&a_px, x + 100), "({x}, {y})");
        }
    }
}

/// ADR 0097's measurement: A3.3's T18 scene (`primitives-film.json`, s8) as written, its
/// `focus@1` pushing the context 1.3× about (640, 300) over frames 516–537 with depth blur, the
/// sharp line above it; and the same push written as the film camera (`x`, `y`, `zoom` on
/// `ease.glide` over the same frames, back to rest with the next scene), the focus layer left
/// with its handles. Written to `target/tmp/camera-focus.txt`.
#[test]
fn a_focus_push_against_the_film_camera() {
    use atelier_doc::{Camera, Node, from_value, parse};
    let pushed = crate::primitives::document();
    let mut framed = pushed.clone();
    framed.schema = 3;
    let Some(Node::Layer(focus)) = framed.nodes.get_mut("camera") else {
        unreachable!()
    };
    focus.motions.clear();
    framed.constraints.remove("focus_late");
    let key = |id: &str, p: &str, at: &str, ms: i64, v: &str, from: &str| {
        let from = if from.is_empty() {
            String::new()
        } else {
            format!(r#","from":"{from}","curve":"ease.glide""#)
        };
        format!(
            r#""{id}":{{"property":"{p}","at":{{"anchor":"{at}","offset":{{"ms":{ms}}}}},"value":{v}{from}}}"#
        )
    };
    let keys = [
        key("x0", "x", "s8.start", 400, r#"{"px":640}"#, ""),
        key("y0", "y", "s8.start", 400, r#"{"px":360}"#, ""),
        key("z0", "zoom", "s8.start", 400, r#"{"milli":1000}"#, ""),
        key("y1", "y", "s8.start", 1100, r#"{"px":300}"#, "y0"),
        key("z1", "zoom", "s8.start", 1100, r#"{"milli":1300}"#, "z0"),
        key("y2", "y", "s9.start", 0, r#"{"px":360}"#, ""),
        key("z2", "zoom", "s9.start", 0, r#"{"milli":1000}"#, ""),
    ];
    let camera: Camera = from_value(
        &parse(format!(r#"{{"keyframes":{{{}}}}}"#, keys.join(",")).as_bytes()).unwrap(),
    )
    .unwrap();
    let Some(Node::Film(film)) = framed.nodes.get_mut("film") else {
        unreachable!()
    };
    film.camera = Some(camera);
    let assets = crate::primitives::assets();
    let (a, b) = (
        atelier_solver::solve(&pushed).unwrap(),
        atelier_solver::solve(&framed).unwrap(),
    );
    let mut renderer = atelier_render::Renderer::new().unwrap();
    let mut report = String::new();
    for frame in [525, 537] {
        let at =
            |doc: &Document, s: &atelier_solver::Solution, id: &str| transform(doc, s, frame, id);
        let (ca, cb) = (at(&pushed, &a, "context"), at(&framed, &b, "context"));
        // The context's anchor is the focus point, (640, 300): where it lands, each way.
        let gap = (ca.translate[0] - cb.translate[0]).hypot(ca.translate[1] - cb.translate[1]);
        let mut render = |doc: &Document| {
            let s = atelier_solver::solve(doc).unwrap();
            let g = atelier_engine::exposure::frame_graph(doc, &s, frame, &assets).unwrap();
            renderer.render(&g).unwrap().rgb16()
        };
        let (pa, pb) = (render(&pushed), render(&framed));
        let differ = pa
            .chunks(3)
            .zip(pb.chunks(3))
            .filter(|(x, y)| x != y)
            .count();
        let worst = pa
            .iter()
            .zip(&pb)
            .map(|(x, y)| x.abs_diff(*y))
            .max()
            .unwrap_or(0);
        let _ = writeln!(
            report,
            "frame {frame}: context focus@1 {:?} x{} | camera {:?} x{}; anchor gap {:.3} px; \
             {differ} of {} pixels differ, worst {:.2} 8-bit codes",
            ca.translate,
            ca.scale,
            cb.translate,
            cb.scale,
            gap,
            pa.len() / 3,
            f64::from(worst) / 257.0,
        );
        if frame == 537 {
            // The push's end: the camera frames the context exactly as the push left it.
            assert_eq!(ca, cb);
            // The pixels still differ: the camera also moves the sharp line above the focus,
            // and the context is not softened (the lens is P7's).
            assert!(differ > 0);
        }
    }
    std::fs::write(crate::gates::tmp().join("camera-focus.txt"), &report).unwrap();
}
