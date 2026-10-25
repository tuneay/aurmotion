//! The film's camera (ADR 0096): framing by keyframes, a far plane's parallax, a cut the
//! shutter does not cross, shader grounds in the view, and `focus@1`'s push as the camera's view
//! on the layers below it (ADR 0097). 640 × 360 at 30 fps: the frame's center is (320, 180).

use atelier_doc::{Document, parse_document};
use atelier_eval::{Content, EvalCode, Layer, Offset, Scene, Transform, cuts, evaluate_at};
use atelier_solver::solve;

use crate::common::SHAPE_HASH;

/// A schema 3 film of 2000 ms holding a mark on the design plane and one `depth_milli` behind
/// it, both at (420, 180), and `extra` layers; `camera` its camera (JSON), or none.
fn film(camera: Option<&str>, depth_milli: i64, extra: &str) -> Document {
    let camera = camera.map_or(String::new(), |c| format!(r#""camera": {c},"#));
    let (schema, depth) = match (camera.is_empty(), depth_milli) {
        (true, 0) => (1, String::new()),
        (_, d) => (3, format!(r#", "depth_milli": {d}"#)),
    };
    let mark = |id: &str, order: &str, depth: &str| {
        format!(
            r#""{id}": {{
      "kind": "layer", "parent": "film", "order": "{order}", "use": "mark@1",
      "text_role": "none", "timing": {{ "mode": "fill" }},
      "props": {{
        "shape": {{ "asset": "shape" }}, "color": {{ "token": "color.ink" }},
        "size": {{ "px": 120 }}, "scale": {{ "milli": 1500 }},
        "x": {{ "px": 420 }}, "y": {{ "px": 180 }}
      }},
      "motions": {{}}, "keyframes": {{}}{depth}
    }}"#
        )
    };
    let json = format!(
        r##"{{
  "schema": {schema},
  "nodes": {{
    "film": {{
      "kind": "film", "genre": "feature",
      "narrative_contract": "Kamera düğmeye geçer, kesilir, geri çekilir.",
      "language": "tr",
      "canvas": {{ "width_px": 640, "height_px": 360 }},
      "fps": {{ "num": 30, "den": 1 }},
      "background": "color.paper",
      {camera}
      "timing": {{ "mode": "fixed", "duration": {{ "ms": 2000 }} }},
      "arrange": "parallel"
    }},
    {near},
    {far}{extra}
  }},
  "constraints": {{}},
  "tokens": {{
    "color.paper": {{ "kind": "color", "srgb": "#f2efe8", "source": "document" }},
    "color.ink": {{ "kind": "color", "srgb": "#141311", "source": "document" }},
    "palette.dusk": {{ "kind": "palette", "srgb": ["#101418", "#2a3440"], "source": "document" }},
    "ease.even": {{ "kind": "linear", "min_ms": 1, "max_ms": 10000, "source": "document" }}
  }},
  "assets": {{
    "shape": {{ "kind": "vector", "hash": "{SHAPE_HASH}", "note": "Test şekli" }}
  }},
  "locks": {{}}
}}"##,
        near = mark("near", "b", ""),
        far = mark("far", "c", &depth),
    );
    parse_document(json.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// A camera keyframe member: `id` on `property` at `ms`, `value` (JSON), reached `from` another
/// on the linear curve if given.
fn key(id: &str, property: &str, ms: i64, value: &str, from: Option<&str>) -> String {
    let from = from.map_or(String::new(), |f| {
        format!(r#", "from": "{f}", "curve": "ease.even""#)
    });
    format!(
        r#""{id}": {{ "property": "{property}", "at": {{ "anchor": "film.start", "offset": {{ "ms": {ms} }} }}, "value": {value}{from} }}"#
    )
}

fn camera(keys: &[String]) -> String {
    format!(r#"{{ "keyframes": {{ {} }} }}"#, keys.join(", "))
}

fn scene(doc: &Document, frame: i64, offset: Offset) -> Scene {
    evaluate_at(doc, &solve(doc).unwrap(), frame, offset).unwrap()
}

fn layer<'a>(scene: &'a Scene, id: &str) -> &'a Layer {
    scene.layers.iter().find(|l| l.id.as_str() == id).unwrap()
}

fn placed(doc: &Document, frame: i64, id: &str) -> Transform {
    layer(&scene(doc, frame, Offset::ZERO), id).transform
}

/// A camera with no keyframes, or keyframed at rest, frames the canvas as designed: every
/// frame and every instant is the camera-less film's, bit for bit.
#[test]
fn a_camera_at_rest_is_no_camera() {
    let bare = film(None, 0, "");
    let empty = film(Some(&camera(&[])), 0, "");
    let rest = film(
        Some(&camera(&[
            key("x", "x", 0, r#"{"px": 320}"#, None),
            key("y", "y", 500, r#"{"px": 180}"#, None),
            key("z", "zoom", 1000, r#"{"milli": 1000}"#, None),
        ])),
        2000,
        "",
    );
    for frame in [0, 15, 59] {
        for offset in [Offset::ZERO, Offset { num: 1, den: 4 }] {
            let a = scene(&bare, frame, offset);
            assert_eq!(scene(&empty, frame, offset), a, "frame {frame}");
            assert_eq!(scene(&rest, frame, offset), a, "frame {frame}");
        }
    }
    assert_eq!(cuts(&rest, &solve(&rest).unwrap()), Vec::<i64>::new());
}

/// A pan moves the design plane by the camera's travel and a plane one camera distance behind
/// it by half (`Δ / (1 + d)`).
#[test]
fn a_pan_moves_a_far_plane_less() {
    let doc = film(
        Some(&camera(&[
            key("a", "x", 0, r#"{"px": 320}"#, None),
            key("b", "x", 1000, r#"{"px": 420}"#, Some("a")),
        ])),
        1000,
        "",
    );
    // Halfway the camera looks at 370: the design plane moved 50 px left, the far one 25.
    assert_eq!(placed(&doc, 15, "near").translate, [370.0, 180.0]);
    assert_eq!(placed(&doc, 15, "far").translate, [395.0, 180.0]);
    // At the end the near mark is in the frame's center; scale unchanged.
    let near = placed(&doc, 30, "near");
    assert_eq!(near.translate, [320.0, 180.0]);
    assert_eq!(near.scale, 1.5);
    assert_eq!(placed(&doc, 30, "far").translate, [370.0, 180.0]);
}

/// A zoom shows the design plane `z` times larger about the frame's center, and a plane `d`
/// behind it `z (1 + d) / (1 + d z)` times.
#[test]
fn a_zoom_grows_a_far_plane_less() {
    let doc = film(
        Some(&camera(&[
            key("a", "zoom", 0, r#"{"milli": 1000}"#, None),
            key("b", "zoom", 1000, r#"{"milli": 2000}"#, Some("a")),
        ])),
        1000,
        "",
    );
    let near = placed(&doc, 30, "near");
    assert_eq!(near.translate, [520.0, 180.0]);
    assert_eq!(near.scale, 3.0);
    let far = placed(&doc, 30, "far");
    let s = 2.0 * 2.0 / 3.0;
    assert_eq!(far.scale, 1.5 * s);
    assert!(
        (far.translate[0] - (320.0 + 100.0 * s)).abs() < 1e-12,
        "{far:?}"
    );
}

/// A cut changes the framing on its frame. The frame before the cut is on the arrival's path;
/// an instant of the cut's frame before the cut sees the framing after it, so the shutter does
/// not blur across; an instant of the frame before it stays on the path.
#[test]
fn a_cut_changes_the_framing_on_one_frame() {
    let doc = film(
        Some(&camera(&[
            key("hold", "x", 0, r#"{"px": 320}"#, None),
            key("into", "x", 500, r#"{"px": 400}"#, Some("hold")),
            key("cut", "x", 500, r#"{"px": 100}"#, None),
        ])),
        0,
        "",
    );
    let at = |frame, offset| {
        layer(&scene(&doc, frame, offset), "near")
            .transform
            .translate[0]
    };
    // Frame 14 of the 15-frame path: the camera looks at 320 + 80 · 14/15.
    let look = 320.0 + 80.0 * (14.0 / 15.0);
    assert!((at(14, Offset::ZERO) - (320.0 + (420.0 - look))).abs() < 1e-9);
    // Frame 15 is the cut: the camera looks at 100.
    assert_eq!(at(15, Offset::ZERO), 640.0);
    assert_eq!(at(15, Offset { num: -1, den: 4 }), 640.0);
    assert_eq!(at(15, Offset { num: -1, den: 2 }), 640.0);
    let look = 320.0 + 80.0 * (14.5 / 15.0);
    assert!((at(14, Offset { num: 1, den: 2 }) - (320.0 + (420.0 - look))).abs() < 1e-9);
    assert_eq!(cuts(&doc, &solve(&doc).unwrap()), [15]);
    // A keyframe without `from` that keeps the held value marks a hold, not a cut.
    let held = film(
        Some(&camera(&[
            key("a", "x", 0, r#"{"px": 320}"#, None),
            key("b", "x", 500, r#"{"px": 320}"#, None),
            key("c", "x", 1000, r#"{"px": 420}"#, Some("b")),
        ])),
        0,
        "",
    );
    assert_eq!(cuts(&held, &solve(&held).unwrap()), Vec::<i64>::new());
    assert_eq!(placed(&held, 15, "near").translate[0], 420.0);
}

/// A shader ground takes the view as its placement; its grain refuses the camera, which would
/// grow it with the plane: the film's grain is per output pixel.
#[test]
fn a_shader_ground_is_framed_and_its_grain_refuses_the_camera() {
    let ground = |grain: i64| {
        format!(
            r#",
    "ground": {{
      "kind": "layer", "parent": "film", "order": "a", "use": "grain_gradient@2",
      "text_role": "none", "timing": {{ "mode": "fill" }},
      "props": {{ "palette": {{ "token": "palette.dusk" }}, "grain": {{ "milli": {grain} }},
        "flow": {{ "milli": 0 }}, "seed": {{ "int": 7 }} }},
      "motions": {{}}, "keyframes": {{}}
    }}"#
        )
    };
    let zoom = camera(&[key("z", "zoom", 0, r#"{"milli": 1250}"#, None)]);
    let doc = film(Some(&zoom), 0, &ground(0));
    let s = scene(&doc, 0, Offset::ZERO);
    let g = layer(&s, "ground");
    assert!(matches!(g.content, Content::Shader { .. }));
    // The canvas's center stays; the plane shows 1.25 times larger about it.
    assert_eq!(
        g.transform.translate,
        [320.0 - 1.25 * 320.0, 180.0 - 1.25 * 180.0]
    );
    assert_eq!(g.transform.scale, 1.25);
    let grainy = film(Some(&zoom), 0, &ground(770));
    let e = evaluate_at(&grainy, &solve(&grainy).unwrap(), 0, Offset::ZERO).unwrap_err();
    assert_eq!(e.code, EvalCode::UnsupportedChannel);
    assert_eq!(e.path, "nodes/ground/props/grain");
    // Without a camera the grain draws as it always has.
    let bare = film(None, 0, &ground(770));
    assert!(evaluate_at(&bare, &solve(&bare).unwrap(), 0, Offset::ZERO).is_ok());
}

/// `focus@1`'s push ends where the camera, looking at its point at its scale, frames the layers
/// below it: the same transform, bit for bit (ADR 0097).
#[test]
fn a_focus_push_ends_where_the_camera_frames_it() {
    let focus = r#",
    "push": {
      "kind": "layer", "parent": "film", "order": "d", "use": "focus@1",
      "text_role": "none", "timing": { "mode": "fill" },
      "props": { "x": { "px": 400 }, "y": { "px": 200 }, "depth": { "enum": "none" },
        "handles": { "enum": "none" } },
      "motions": { "push": { "role": "standard", "curve": "ease.even", "duration": { "ms": 500 },
        "cause": "Test", "props": { "to_scale": { "milli": 1600 } } } },
      "keyframes": {}
    }"#;
    let pushed = film(None, 0, focus);
    let framed = film(
        Some(&camera(&[
            key("x", "x", 0, r#"{"px": 400}"#, None),
            key("y", "y", 0, r#"{"px": 200}"#, None),
            key("z", "zoom", 0, r#"{"milli": 1600}"#, None),
        ])),
        0,
        "",
    );
    for frame in [15, 30, 59] {
        assert_eq!(
            placed(&pushed, frame, "near"),
            placed(&framed, frame, "near"),
            "frame {frame}"
        );
    }
}

/// A focus's handles are in the world: under the film camera they scale with it, as 0001's do
/// (T18: 12 px squares become 8 px when the camera pulls out to 0.675×).
#[test]
fn a_focus_s_handles_scale_with_the_camera() {
    let handles = r#",
    "frame": {
      "kind": "layer", "parent": "film", "order": "d", "use": "focus@1",
      "text_role": "none", "timing": { "mode": "fill" },
      "props": { "x": { "px": 420 }, "y": { "px": 180 }, "depth": { "enum": "none" },
        "handles": { "enum": "frame" }, "w": { "px": 150 }, "h": { "px": 150 },
        "ink": { "token": "color.ink" }, "guide": { "token": "color.ink" } },
      "motions": {}, "keyframes": {}
    }"#;
    let out = camera(&[key("z", "zoom", 0, r#"{"milli": 675}"#, None)]);
    let doc = film(Some(&out), 0, handles);
    let frame = placed(&doc, 0, "frame");
    assert_eq!(frame.scale, 0.675);
    // 12 / 1080 of the frame's height: 12 px at 1080p, 8.1 on the frame.
    let side = 12.0 / 1080.0 * 1080.0 * frame.scale;
    assert!((side - 8.1).abs() < 1e-9, "{side}");
}
