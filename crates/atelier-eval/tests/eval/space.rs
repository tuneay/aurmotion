//! The spatial solution as the evaluator reads it (ADR 0088, 3.3b): a layer's position at rest
//! is where the solver places it, its motions add to that, and a layer that reads another's
//! anchor reads the same rest. Schema 2 films at 60 fps.

use atelier_doc::{Document, parse_document};
use atelier_eval::{Mask, Scene};

use crate::common::{FONT_HASH, SHAPE_HASH};

/// A `width` × 1080 schema 2 film with `nodes` under one parallel scene `s` of 2 s.
fn film(width: i64, nodes: &str, constraints: &str) -> Document {
    let json = format!(
        r##"{{
  "schema": 2,
  "nodes": {{
    "film": {{
      "kind": "film", "genre": "brand",
      "narrative_contract": "Bir başlık ortada durur, işaret güvenli alanın içinde kalır.",
      "language": "tr",
      "canvas": {{ "width_px": {width}, "height_px": 1080 }},
      "fps": {{ "num": 60, "den": 1 }},
      "background": "color.paper",
      "timing": {{ "mode": "hug" }},
      "arrange": "sequence"
    }},
    "s": {{
      "kind": "scene", "parent": "film", "order": "a",
      "intent": "Test", "product_truth": "Test",
      "timing": {{ "mode": "fixed", "duration": {{ "ms": 2000 }} }}, "arrange": "parallel"
    }},
    {nodes}
  }},
  "constraints": {{ {constraints} }},
  "tokens": {{
    "color.paper": {{ "kind": "color", "srgb": "#f2efe8", "source": "document" }},
    "color.ink": {{ "kind": "color", "srgb": "#141311", "source": "document" }},
    "spring.calm": {{ "kind": "spring", "duration_ms": 550, "bounce_milli": 0, "source": "atelier.motion@1" }},
    "ease.glide": {{ "kind": "bezier", "x1_milli": 0, "y1_milli": 250, "x2_milli": 0, "y2_milli": 950, "min_ms": 360, "max_ms": 780, "source": "atelier.motion@1" }},
    "ease.exit": {{ "kind": "exp_in", "tau_ms": 125, "min_ms": 270, "max_ms": 700, "source": "atelier.motion@1" }},
    "type.card": {{ "kind": "type", "font": "serif", "size_px": 132, "weight": 600, "tracking_milli_em": -12, "line_height_milli": 1040, "source": "document" }}
  }},
  "assets": {{
    "shape": {{ "kind": "vector", "hash": "{SHAPE_HASH}", "note": "Test şekli" }},
    "serif": {{ "kind": "font", "hash": "{FONT_HASH}", "note": "Test fontu" }}
  }},
  "locks": {{}}
}}"##
    );
    parse_document(json.as_bytes()).unwrap_or_else(|e| panic!("{e:?}\n{json}"))
}

/// A `mark@1` under `s` at (`x`, `y`) as written.
fn mark(id: &str, order: &str, x: i64, y: i64) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "s", "order": "{order}", "use": "mark@1",
      "text_role": "none", "timing": {{ "mode": "fill" }},
      "props": {{
        "shape": {{ "asset": "shape" }}, "color": {{ "token": "color.ink" }},
        "size": {{ "px": 48 }}, "scale": {{ "milli": 1000 }}, "x": {{ "px": {x} }}, "y": {{ "px": {y} }}
      }},
      "motions": {{}}, "keyframes": {{}}
    }}"#
    )
}

/// A `text@1` under `s` at (`x`, 540) as written, with `motions`.
fn text(id: &str, order: &str, x: i64, motions: &str) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "s", "order": "{order}", "use": "text@1",
      "text_role": "read", "timing": {{ "mode": "fill" }},
      "props": {{
        "text": {{ "text": "Gerisi aynı kalır." }}, "style": {{ "token": "type.card" }},
        "color": {{ "token": "color.ink" }}, "align": {{ "enum": "center" }},
        "x": {{ "px": {x} }}, "y": {{ "px": 540 }}
      }},
      "motions": {{ {motions} }}, "keyframes": {{}}
    }}"#
    )
}

fn motion(slot: &str, role: &str, curve: &str, ms: Option<i64>, props: &str) -> String {
    let duration = ms.map_or(String::new(), |ms| {
        format!(r#""duration": {{ "ms": {ms} }},"#)
    });
    format!(
        r#""{slot}": {{ "role": "{role}", "curve": "{curve}", {duration}
        "cause": "Test", "props": {{ {props} }} }}"#
    )
}

/// An `align` from `from` to `to` by `delta` px.
fn align(id: &str, from: &str, to: &str, delta: i64) -> String {
    format!(
        r#""{id}": {{ "kind": "align", "from": "{from}", "to": "{to}", "delta_px": {delta}, "cause": "Test" }}"#
    )
}

fn at(doc: &Document, frame: i64) -> Scene {
    let solution = atelier_solver::solve(doc).unwrap_or_else(|e| panic!("{:?}", e.issues));
    atelier_eval::evaluate(doc, &solution, frame).unwrap_or_else(|e| panic!("{e}"))
}

fn place(scene: &Scene, id: &str) -> [f64; 2] {
    scene
        .layers
        .iter()
        .find(|l| l.id.as_str() == id)
        .unwrap_or_else(|| panic!("no {id}"))
        .transform
        .translate
}

/// `align` places a position whatever its parameter says; `gap` pushes a written one past its
/// bound. The mark's written (0, 0) counts for neither axis's result here.
#[test]
fn a_constrained_position_rests_where_the_solution_places_it() {
    let constraints = format!(
        r#"{},
        "below_safe": {{ "kind": "gap", "from": "film.safe_top", "to": "mark.y", "min_px": 40, "cause": "Test" }}"#,
        align("centered", "film.center_x", "mark.x", 0)
    );
    let doc = film(1920, &mark("mark", "a", 0, 0), &constraints);
    // Center 960; the title-safe top is 1080 / 20 = 54, and 40 below it 94.
    assert_eq!(place(&at(&doc, 0), "mark"), [960.0, 94.0]);
    // A position no constraint names is its written value.
    let free = film(1920, &mark("mark", "a", 300, 200), "");
    assert_eq!(place(&at(&free, 0), "mark"), [300.0, 200.0]);
}

/// On a 1366 px canvas the title-safe left is 68.3 px: the rest is that exact ratio, not a
/// rounded pixel.
#[test]
fn a_position_between_pixels_is_the_exact_ratio() {
    let doc = film(
        1366,
        &mark("mark", "a", 0, 540),
        &align("safe", "film.safe_left", "mark.x", 0),
    );
    assert_eq!(place(&at(&doc, 0), "mark")[0], 683.0 / 10.0);
}

/// T69's exit moves the text by its `translate`: from the placed rest exactly as from the same
/// rest written, on every frame, and the whole scene is the same.
#[test]
fn a_motion_adds_its_translate_to_the_placed_rest() {
    let out = motion(
        "exit",
        "exit",
        "ease.exit",
        Some(300),
        r#""style": { "enum": "accelerate_out" }"#,
    );
    let placed = film(
        1920,
        &text("card", "a", 0, &out),
        &align("centered", "film.center_x", "card.x", 0),
    );
    let written = film(1920, &text("card", "a", 960, &out), "");
    for frame in 0..120 {
        assert_eq!(at(&placed, frame), at(&written, frame), "frame {frame}");
    }
    // The exit runs over frames 102–120 and moves it.
    assert_eq!(place(&at(&placed, 102), "card")[0], 960.0);
    assert!(place(&at(&placed, 119), "card")[0] < 960.0);
}

/// A bridge opens from its source's anchor, an iris closes on its own: both the placed rest.
#[test]
fn layers_that_read_an_anchor_read_the_placed_rest() {
    let enter = motion(
        "enter",
        "enter",
        "ease.glide",
        Some(600),
        r#""style": { "enum": "bridge_from" }, "source": { "node": "mark" }"#,
    );
    let iris = format!(
        r#""iris": {{
      "kind": "layer", "parent": "s", "order": "c", "use": "iris@1",
      "text_role": "none", "timing": {{ "mode": "hug" }},
      "props": {{ "x": {{ "px": 0 }}, "y": {{ "px": 0 }}, "end_size": {{ "px": 220 }} }},
      "motions": {{ {} }}, "keyframes": {{}}
    }}"#,
        motion("close", "exit", "spring.calm", None, "")
    );
    let nodes = format!(
        "{},{},{iris}",
        mark("mark", "a", 0, 540),
        text("word", "b", 960, &enter)
    );
    let constraints = format!(
        r#"{},{},{},
        "late": {{ "kind": "offset", "from": "s.start", "to": "iris.close.start", "delta": {{ "ms": 600 }}, "cause": "Test" }}"#,
        align("left_of_center", "film.center_x", "mark.x", -60),
        align("iris_x", "film.center_x", "iris.x", 0),
        align("iris_y", "film.center_y", "iris.y", 100)
    );
    let doc = film(1920, &nodes, &constraints);
    let scene = at(&doc, 0);
    let word = scene
        .layers
        .iter()
        .find(|l| l.id.as_str() == "word")
        .unwrap();
    assert_eq!(
        word.mask,
        Some(Mask::Edges {
            toward: 900.0,
            open: 0.0,
            glyphs: false,
        })
    );
    assert_eq!(word.transform.translate[0], 900.0);
    let Mask::Circle { center, .. } = at(&doc, 40).clips[0].mask else {
        panic!("a circle");
    };
    assert_eq!(center, [960.0, 640.0]);
}
