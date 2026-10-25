//! The primitives' motions (ADR 0084–0086), against small films at 60 fps on a 1920 × 1080
//! canvas: what each slot writes, through which channel, on which frame.

use atelier_doc::{Document, parse_document};
use atelier_eval::{Content, Mask, Run, Scene, ShaderValue};

use crate::common::{FONT_HASH, SHAPE_HASH};

/// A 1920 × 1080, 60 fps, 120 BPM film with `nodes` under one parallel scene `s` of `ms`.
fn film(ms: i64, nodes: &str, constraints: &str) -> Document {
    let json = format!(
        r##"{{
  "schema": 1,
  "nodes": {{
    "film": {{
      "kind": "film", "genre": "brand",
      "narrative_contract": "Bir kelime değişir, zemin onunla değişir.",
      "language": "tr",
      "canvas": {{ "width_px": 1920, "height_px": 1080 }},
      "fps": {{ "num": 60, "den": 1 }},
      "background": "color.paper",
      "tempo": {{ "bpm_milli": 120000, "origin_ms": 0, "beats_per_bar": 4 }},
      "timing": {{ "mode": "hug" }},
      "arrange": "sequence"
    }},
    "s": {{
      "kind": "scene", "parent": "film", "order": "a",
      "intent": "Test", "product_truth": "Test",
      "timing": {{ "mode": "fixed", "duration": {{ "ms": {ms} }} }}, "arrange": "parallel"
    }},
    {nodes}
  }},
  "constraints": {{ {constraints} }},
  "tokens": {{
    "color.paper": {{ "kind": "color", "srgb": "#f2efe8", "source": "document" }},
    "color.ink": {{ "kind": "color", "srgb": "#141311", "source": "document" }},
    "color.accent": {{ "kind": "color", "srgb": "#b8361f", "source": "document" }},
    "palette.a": {{ "kind": "palette", "srgb": ["#101418", "#2a3440"], "source": "document" }},
    "palette.b": {{ "kind": "palette", "srgb": ["#2a3440", "#707070"], "source": "document" }},
    "palette.c": {{ "kind": "palette", "srgb": ["#707070", "#f2efe8"], "source": "document" }},
    "spring.calm": {{ "kind": "spring", "duration_ms": 550, "bounce_milli": 0, "source": "atelier.motion@1" }},
    "ease.glide": {{ "kind": "bezier", "x1_milli": 0, "y1_milli": 250, "x2_milli": 0, "y2_milli": 950, "min_ms": 360, "max_ms": 780, "source": "atelier.motion@1" }},
    "ease.exit": {{ "kind": "exp_in", "tau_ms": 125, "min_ms": 270, "max_ms": 700, "source": "atelier.motion@1" }},
    "ease.even": {{ "kind": "linear", "min_ms": 1, "max_ms": 10000, "source": "document" }},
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

/// A `text@N` layer `id` under `s`, filling it.
fn text(id: &str, primitive: &str, order: &str, words: &str, x: i64, motions: &str) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "s", "order": "{order}", "use": "{primitive}",
      "text_role": "read", "timing": {{ "mode": "fill" }},
      "props": {{
        "text": {{ "text": "{words}" }}, "style": {{ "token": "type.card" }},
        "color": {{ "token": "color.ink" }}, "align": {{ "enum": "center" }},
        "x": {{ "px": {x} }}, "y": {{ "px": 540 }}
      }},
      "motions": {{ {motions} }}, "keyframes": {{}}
    }}"#
    )
}

/// A motion member.
fn motion(slot: &str, role: &str, curve: &str, ms: Option<i64>, props: &str) -> String {
    let duration = ms.map_or(String::new(), |ms| {
        format!(r#""duration": {{ "ms": {ms} }},"#)
    });
    format!(
        r#""{slot}": {{ "role": "{role}", "curve": "{curve}", {duration}
        "cause": "Test", "props": {{ {props} }} }}"#
    )
}

fn at(doc: &Document, frame: i64) -> Scene {
    let solution = atelier_solver::solve(doc).unwrap_or_else(|e| panic!("{:?}", e.issues));
    atelier_eval::evaluate(doc, &solution, frame).unwrap_or_else(|e| panic!("{e}"))
}

fn layer<'a>(scene: &'a Scene, id: &str) -> &'a atelier_eval::Layer {
    scene
        .layers
        .iter()
        .find(|l| l.id.as_str() == id)
        .unwrap_or_else(|| panic!("no {id}"))
}

fn runs(scene: &Scene, id: &str) -> (Vec<Run>, Option<atelier_eval::Glide>) {
    match &layer(scene, id).content {
        Content::Text { runs, glide, .. } => (runs.clone(), *glide),
        other => panic!("{other:?}"),
    }
}

/// T70: the chunk on the first frame, the rest typed at the measured pace compressed to the
/// motion, the line gliding from the first typed glyph; at the end the whole text in one run.
#[test]
fn a_reveal_types_the_rest_after_the_chunk_and_glides_home() {
    let words = "Bir kare düzelir.";
    let reveal = motion(
        "enter",
        "enter",
        "ease.glide",
        Some(780),
        r#""style": { "enum": "reveal" }"#,
    );
    let doc = film(3000, &text("card", "text@1", "a", words, 960, &reveal), "");
    // Frame 0: the chunk alone, held where it sits set alone.
    let (r, glide) = runs(&at(&doc, 0), "card");
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].bytes, 0.."Bir kare".len());
    let glide = glide.unwrap();
    assert_eq!((glide.chunk_end, glide.remaining), ("Bir kare".len(), 1.0));
    // The natural schedule (333 + 7·67 = 802 ms) is compressed into 780 ms: the first typed
    // glyph at 324 ms, frame 20 of 60 fps; on it the glide starts.
    let k = 780.0 / 802.0;
    assert_eq!((333.0 * k * 60.0 / 1000.0_f64).ceil(), 20.0);
    let first = 20;
    let (r, glide) = runs(&at(&doc, first - 1), "card");
    assert_eq!(r[0].bytes.end, "Bir kare".len());
    assert_eq!(glide.unwrap().remaining, 1.0);
    let (r, glide) = runs(&at(&doc, first), "card");
    assert_eq!(
        r[0].bytes,
        0.."Bir kare d".len(),
        "the space draws nothing; one run"
    );
    assert_eq!(glide.unwrap().remaining, 1.0, "the glide's own first frame");
    let (_, g) = runs(&at(&doc, first + 1), "card");
    let g = g.unwrap().remaining;
    // ease.glide starts vertical: a large first step.
    assert!(g < 0.85 && g > 0.0, "{g}");
    // At the motion's end, the whole text, at home.
    let (r, glide) = runs(&at(&doc, 47), "card");
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].bytes, 0..words.len());
    assert_eq!(glide, None);
    // Each glyph is whole on its frame: one opacity, the ink.
    for r in &r {
        assert_eq!((r.opacity, r.paint.mix), (1.0, 0.0));
    }
}

/// T05 (`text@2`): a glyph arrives in the accent and settles to the ink.
#[test]
fn an_accented_reveal_settles_each_glyph_to_the_ink() {
    let reveal = motion(
        "enter",
        "enter",
        "ease.glide",
        Some(780),
        r#""style": { "enum": "reveal" }, "accent": { "token": "color.accent" }"#,
    );
    let doc = film(
        3000,
        &text("card", "text@2", "a", "Bir kare düzelir.", 960, &reveal),
        "",
    );
    let (r, _) = runs(&at(&doc, 0), "card");
    assert_eq!(r[0].paint.from.as_str(), "#b8361f");
    assert_eq!(r[0].paint.to.as_str(), "#141311");
    assert_eq!(r[0].paint.mix, 0.0);
    // Later glyphs are less settled than earlier ones.
    let (r, _) = runs(&at(&doc, 40), "card");
    // How settled each run is: a run in the ink alone is wholly settled.
    let settled: Vec<f64> = r
        .iter()
        .map(|r| {
            if r.paint.from == r.paint.to {
                1.0
            } else {
                r.paint.mix
            }
        })
        .collect();
    assert!(settled.windows(2).all(|w| w[0] >= w[1]), "{settled:?}");
    assert!(settled.iter().any(|&m| m < 1.0));
    // Long after, every glyph is the ink.
    let (r, _) = runs(&at(&doc, 170), "card");
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].paint.from.as_str(), "#141311");
}

/// T69: the exit speeds up against the reading direction by 0.83 % of the canvas's height,
/// scale to 0.99; the cut is its last, fastest frame.
#[test]
fn a_momentum_exit_accelerates_left_and_shrinks_a_hundredth() {
    let out = motion(
        "exit",
        "exit",
        "ease.exit",
        Some(300),
        r#""style": { "enum": "accelerate_out" }"#,
    );
    let doc = film(
        2000,
        &text("card", "text@1", "a", "Gerisi aynı kalır.", 960, &out),
        "",
    );
    // The exit runs over frames 102–120.
    let x = |f| layer(&at(&doc, f), "card").transform.translate[0];
    let s = |f| layer(&at(&doc, f), "card").transform.scale;
    assert_eq!(x(102), 960.0);
    let steps: Vec<f64> = (102..119).map(|f| x(f) - x(f + 1)).collect();
    assert!(
        steps.windows(2).all(|w| w[1] > w[0]),
        "it never slows: {steps:?}"
    );
    let travel = 960.0 - x(119);
    assert!(travel < 17.98 / 2160.0 * 1080.0 && travel > 5.0, "{travel}");
    assert!(s(119) > 0.99 && s(119) < 1.0);
}

/// T17: the text is masked shut from both edges toward the `into` layer's anchor.
#[test]
fn a_collapse_masks_the_edges_toward_its_target() {
    let out = motion(
        "exit",
        "exit",
        "ease.exit",
        Some(300),
        r#""style": { "enum": "collapse_edges" }, "into": { "node": "mark" }"#,
    );
    let mark = r#""mark": {
      "kind": "layer", "parent": "s", "order": "b", "use": "mark@1",
      "text_role": "none", "timing": { "mode": "fill" },
      "props": {
        "shape": { "asset": "shape" }, "color": { "token": "color.ink" },
        "size": { "px": 48 }, "scale": { "milli": 1000 }, "x": { "px": 1000 }, "y": { "px": 600 }
      },
      "motions": {}, "keyframes": {}
    }"#;
    let nodes = format!(
        "{},{mark}",
        text("card", "text@1", "a", "Gerisi aynı kalır.", 960, &out)
    );
    let doc = film(2000, &nodes, "");
    assert_eq!(layer(&at(&doc, 101), "card").mask, None);
    let Some(Mask::Edges {
        toward,
        open,
        glyphs,
    }) = layer(&at(&doc, 110), "card").mask
    else {
        panic!("an edges mask");
    };
    assert_eq!(toward, 1000.0);
    assert!(open > 0.0 && open < 1.0);
    assert!(glyphs, "T17's edges hop from glyph to glyph");
    // The text itself neither moves nor scales (0001).
    let t = layer(&at(&doc, 110), "card").transform;
    assert_eq!((t.translate, t.scale), ([960.0, 540.0], 1.0));
}

/// T01's mask: the text opens from the `source` layer's anchor.
#[test]
fn a_bridge_opens_the_text_from_its_source() {
    let enter = motion(
        "enter",
        "enter",
        "ease.glide",
        Some(600),
        r#""style": { "enum": "bridge_from" }, "source": { "node": "mark" }"#,
    );
    let mark = r#""mark": {
      "kind": "layer", "parent": "s", "order": "a", "use": "mark@1",
      "text_role": "none", "timing": { "mode": "fill" },
      "props": {
        "shape": { "asset": "shape" }, "color": { "token": "color.ink" },
        "size": { "px": 48 }, "scale": { "milli": 1000 }, "x": { "px": 900 }, "y": { "px": 540 }
      },
      "motions": {}, "keyframes": {}
    }"#;
    let nodes = format!(
        "{mark},{}",
        text("word", "text@1", "b", "aurmotion", 960, &enter)
    );
    let doc = film(2000, &nodes, "");
    let edges = |f| layer(&at(&doc, f), "word").mask;
    let x = |f| layer(&at(&doc, f), "word").transform.translate[0];
    assert_eq!(
        edges(0),
        Some(Mask::Edges {
            toward: 900.0,
            open: 0.0,
            glyphs: false,
        })
    );
    // It starts where the source is and slides to its own place.
    assert_eq!(x(0), 900.0);
    let Some(Mask::Edges { open, .. }) = edges(10) else {
        panic!("an edges mask");
    };
    assert!(open > 0.5, "ease.glide starts fast: {open}");
    assert!(x(10) > 900.0 && x(10) < 960.0);
    assert_eq!(edges(36), None, "the motion is over");
    assert_eq!(x(36), 960.0);
}

/// T13: the word changes on the swap's fastest frame, its ground takes the word's palette on
/// the same frame; the outgoing word exits, the incoming one settles in.
#[test]
fn a_word_swap_changes_word_and_ground_on_one_frame() {
    let ground = r#""ground": {
      "kind": "layer", "parent": "s", "order": "a", "use": "grain_gradient@1",
      "text_role": "none", "timing": { "mode": "fill" },
      "props": { "palette": { "token": "palette.a" }, "grain": { "milli": 350 }, "flow": { "milli": 40 } },
      "motions": {}, "keyframes": {}
    }"#;
    let swap = format!(
        r#""word": {{
      "kind": "layer", "parent": "s", "order": "b", "use": "word_swap@1",
      "text_role": "read", "timing": {{ "mode": "fill" }},
      "props": {{
        "words": {{ "list": [{{ "text": "ProRes" }}, {{ "text": "H.264" }}, {{ "text": "WebM" }}] }},
        "every": {{ "time": {{ "beats": 2, "div": 1 }} }},
        "palettes": {{ "list": [{{ "token": "palette.a" }}, {{ "token": "palette.b" }}, {{ "token": "palette.c" }}] }},
        "bg_sync": {{ "node": "ground" }},
        "style": {{ "token": "type.card" }}, "color": {{ "token": "color.ink" }},
        "align": {{ "enum": "start" }}, "x": {{ "px": 990 }}, "y": {{ "px": 540 }}
      }},
      "motions": {{ {}, {} }}, "keyframes": {{}}
    }}"#,
        motion("swap_out", "standard", "ease.exit", Some(270), ""),
        motion("swap_in", "standard", "ease.glide", Some(360), "")
    );
    let doc = film(3000, &format!("{ground},{swap}"), "");
    let word = |f| match &layer(&at(&doc, f), "word").content {
        Content::Text { text, .. } => text.clone(),
        other => panic!("{other:?}"),
    };
    let palette = |f| match &layer(&at(&doc, f), "ground").content {
        Content::Shader { values, .. } => match &values[2] {
            ShaderValue::Palette(p) => p[0].as_str().to_owned(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    };
    // Two beats at 120 BPM are 1000 ms: the first swap ends at frame 60, the second at 120.
    assert_eq!(
        (word(59).as_str(), palette(59).as_str()),
        ("ProRes", "#101418")
    );
    assert_eq!(
        (word(60).as_str(), palette(60).as_str()),
        ("H.264", "#2a3440")
    );
    assert_eq!(
        (word(120).as_str(), palette(120).as_str()),
        ("WebM", "#707070")
    );
    let x = |f| layer(&at(&doc, f), "word").transform.translate[0];
    // Out: left, speeding up; in: from the right, settling.
    assert!(x(59) < x(58) && x(58) < 990.0);
    assert!(x(60) > 990.0 + 20.0, "{}", x(60));
    assert!(x(61) < x(60));
    assert_eq!(x(85), 990.0);
    let s = |f| layer(&at(&doc, f), "word").transform.scale;
    assert!((s(60) - 0.963).abs() < 1e-12);
}

/// T14: the layers before the iris in its parent are clipped by a circle that closes from the
/// farthest corner; once closed it stays closed until the parent ends.
#[test]
fn an_iris_clips_the_layers_below_it_and_stays_shut() {
    let iris = format!(
        r#""iris": {{
      "kind": "layer", "parent": "s", "order": "c", "use": "iris@1",
      "text_role": "none", "timing": {{ "mode": "hug" }},
      "props": {{ "x": {{ "px": 960 }}, "y": {{ "px": 640 }}, "end_size": {{ "px": 220 }} }},
      "motions": {{ {} }}, "keyframes": {{}}
    }}"#,
        motion("close", "exit", "spring.calm", None, "")
    );
    let nodes = format!(
        "{},{},{iris}",
        text("a", "text@1", "a", "Bir", 400, ""),
        text("b", "text@1", "b", "kare", 1400, "")
    );
    let doc = film(
        2400,
        &nodes,
        r#""late": { "kind": "offset", "from": "s.start", "to": "iris.close.start", "delta": { "ms": 600 }, "cause": "Test" }"#,
    );
    assert!(at(&doc, 35).clips.is_empty(), "not closing yet");
    let clip = |f: i64| at(&doc, f).clips[0].clone();
    assert_eq!(clip(37).layers, 0..2);
    let Mask::Circle { center, radius } = clip(40).mask else {
        panic!("a circle");
    };
    assert_eq!(center, [960.0, 640.0]);
    let far = (960.0f64 * 960.0 + 640.0 * 640.0).sqrt();
    assert!(radius < far && radius > 110.0);
    // The iris ends with its motion (hug), the clip holds to the scene's end.
    let late = at(&doc, 140);
    assert!(late.layers.iter().all(|l| l.id.as_str() != "iris"));
    let Mask::Circle { radius, .. } = late.clips[0].mask else {
        panic!("a circle");
    };
    assert!((radius - 110.0).abs() < 2.0, "{radius}");
}

/// `mark@1`'s cover grows it to `to_size`; a push parts its target's words.
#[test]
fn a_mark_covers_and_pushes() {
    let mark = format!(
        r#""mark": {{
      "kind": "layer", "parent": "s", "order": "b", "use": "mark@1",
      "text_role": "none", "timing": {{ "mode": "fill" }},
      "props": {{
        "shape": {{ "asset": "shape" }}, "color": {{ "token": "color.ink" }},
        "size": {{ "px": 48 }}, "scale": {{ "milli": 1000 }}, "x": {{ "px": 960 }}, "y": {{ "px": 540 }}
      }},
      "motions": {{ {} }}, "keyframes": {{}}
    }}"#,
        motion(
            "push",
            "standard",
            "ease.glide",
            Some(600),
            r#""target": { "node": "line" }, "split_after_word": { "int": 1 }, "to_size": { "px": 220 }"#
        )
    );
    let nodes = format!(
        "{},{mark}",
        text("line", "text@1", "a", "Measure each frame", 960, "")
    );
    let doc = film(1000, &nodes, "");
    let end = at(&doc, 40);
    assert!((layer(&end, "mark").transform.scale - 220.0 / 48.0).abs() < 1e-12);
    // The words part around the mark: the renderer lays out the gap (`Parting`).
    let Content::Text { parting, .. } = &layer(&end, "line").content else {
        panic!("text");
    };
    assert_eq!(
        *parting,
        Some(atelier_eval::Parting {
            split: "Measure".len(),
            center: 960.0,
            width: 220.0,
            amount: 1.0,
        })
    );
    let start = at(&doc, 0);
    let Content::Text { parting, .. } = &layer(&start, "line").content else {
        panic!("text");
    };
    assert_eq!(*parting, None, "before the push");
}

/// `grain_gradient@1` is drawn by `@2`'s shader: its grain read against ADR 0049's range, in
/// P6's unit (8-bit luma, limited range), turned into `@2`'s (each channel, full range).
#[test]
fn the_first_grain_field_is_drawn_by_its_successor() {
    let ground = r#""ground": {
      "kind": "layer", "parent": "s", "order": "a", "use": "grain_gradient@1",
      "text_role": "none", "timing": { "mode": "fill" },
      "props": { "palette": { "token": "palette.a" }, "grain": { "milli": 350 }, "flow": { "milli": 40 } },
      "motions": {}, "keyframes": {}
    }"#;
    let doc = film(1000, ground, "");
    let scene = at(&doc, 3);
    let Content::Shader {
        program, values, ..
    } = &layer(&scene, "ground").content
    else {
        panic!("a shader");
    };
    assert!(program.contains("fn shade("));
    assert_eq!(values[0], ShaderValue::Number(0.04));
    // σ on a channel σ_c gives Rec. 709 luma σ_c · √(1 + 0.46² Σ w²), times 219/255.
    let luma = 219.0 / 255.0 * (1.0f64 + 0.2116 * (0.045_199 + 0.511_511 + 0.005_213)).sqrt();
    let ShaderValue::Number(grain) = values[1] else {
        panic!("a number");
    };
    assert!((luma - 0.9084).abs() < 1e-4, "{luma}");
    assert!((grain * luma - 0.35 * 3.8).abs() < 1e-6, "{grain}");
    assert_eq!(values[3], ShaderValue::Number(0.0));
}

/// A `cursor@1` layer `id` under `s`.
fn cursor(id: &str, order: &str, named: bool, motions: &str) -> String {
    let label = if named {
        r#""label": { "enum": "name" }, "name": { "text": "Deniz" }, "style": { "token": "type.card" },
        "tag": { "token": "color.accent" }, "tag_ink": { "token": "color.paper" }"#
    } else {
        r#""label": { "enum": "none" }"#
    };
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "s", "order": "{order}", "use": "cursor@1",
      "text_role": "none", "timing": {{ "mode": "fill" }},
      "props": {{
        "x": {{ "px": 1000 }}, "y": {{ "px": 600 }}, "size": {{ "px": 54 }},
        "color": {{ "token": "color.ink" }}, "rim": {{ "token": "color.paper" }}, {label}
      }},
      "motions": {{ {motions} }}, "keyframes": {{}}
    }}"#
    )
}

/// T06 (0001): the cursor comes in a straight line and jabs up and left when it presses; it
/// never scales. Named (0002), its arrow swings round its tag and the tag stays level.
#[test]
fn a_cursor_moves_straight_jabs_and_turns_round_its_tag() {
    let moves = format!(
        "{}, {}",
        motion(
            "move",
            "standard",
            "ease.glide",
            Some(780),
            r#""from_x": { "px": 400 }, "from_y": { "px": 900 }"#
        ),
        motion("press", "standard", "ease.even", Some(183), "")
    );
    let turn = motion(
        "turn",
        "standard",
        "ease.glide",
        Some(500),
        r#""by": { "mdeg": 90000 }"#,
    );
    let nodes = format!(
        "{},{}",
        cursor("pointer", "a", false, &moves),
        cursor("guest", "b", true, &turn)
    );
    let doc = film(
        2000,
        &nodes,
        r#""press_late": { "kind": "offset", "from": "s.start", "to": "pointer.press.start", "delta": { "ms": 1000 }, "cause": "Test" }"#,
    );
    let tip = |f| layer(&at(&doc, f), "pointer").transform;
    // From (400, 900) to (1000, 600) on a straight line.
    assert_eq!(tip(0).translate, [400.0, 900.0]);
    let mid = tip(10).translate;
    let along = (mid[0] - 400.0) / 600.0;
    assert!((mid[1] - (900.0 - 300.0 * along)).abs() < 1e-9, "{mid:?}");
    assert_eq!(tip(47).translate, [1000.0, 600.0]);
    // The press at 1000 ms (frame 60): out by 3/11 of 183 ms, up and left, never scaled.
    let reach = tip(63);
    assert!(reach.translate[0] < 1000.0 && reach.translate[1] < 600.0);
    let jab = (1000.0 - reach.translate[0]) * std::f64::consts::SQRT_2;
    assert!((jab / 54.0 - 0.3155).abs() < 0.01, "{jab}");
    assert_eq!(reach.scale, 1.0);
    assert_eq!(reach.rotate, 0.0);
    assert_eq!(
        tip(72).translate,
        [1000.0, 600.0],
        "back by the press's end"
    );
    // The guest turns 90°; its origin is its tag's center, so the tip orbits it.
    let guest = |f| layer(&at(&doc, f), "guest").transform;
    assert_eq!(guest(0).rotate, 0.0);
    assert_eq!(guest(40).rotate, 90.0);
    assert!(guest(0).translate[0] > 1000.0 && guest(0).translate[1] > 600.0);
}

/// T18: a focus pushes the layers below it toward the canvas's center and softens them; the
/// layer above it stays sharp; its handles move with the camera.
#[test]
fn a_focus_pushes_and_softens_what_lies_below() {
    let focus = format!(
        r#""camera": {{
      "kind": "layer", "parent": "s", "order": "b", "use": "focus@1",
      "text_role": "none", "timing": {{ "mode": "fill" }},
      "props": {{
        "x": {{ "px": 600 }}, "y": {{ "px": 400 }}, "depth": {{ "enum": "blur" }},
        "handles": {{ "enum": "frame" }}, "w": {{ "px": 300 }}, "h": {{ "px": 80 }},
        "ink": {{ "token": "color.ink" }}, "guide": {{ "token": "color.accent" }}
      }},
      "motions": {{ {} }}, "keyframes": {{}}
    }}"#,
        motion(
            "push",
            "standard",
            "ease.glide",
            Some(700),
            r#""to_scale": { "milli": 1300 }"#
        )
    );
    let nodes = format!(
        "{},{focus},{}",
        text("context", "text@1", "a", "a3f9", 600, ""),
        text("point", "text@1", "c", "Tek", 960, "")
    );
    let doc = film(2000, &nodes, "");
    let end = at(&doc, 60);
    let ctx = layer(&end, "context");
    // Its anchor (600, 540) is 140 px below the focus point: pushed, the point is centered.
    assert!((ctx.transform.scale - 1.3).abs() < 1e-12);
    assert!((ctx.transform.translate[0] - 960.0).abs() < 1e-9);
    assert!((ctx.transform.translate[1] - (540.0 + 1.3 * 140.0)).abs() < 1e-9);
    assert!((ctx.blur - 4.7).abs() < 1e-9, "{}", ctx.blur);
    let point = layer(&end, "point");
    assert_eq!((point.transform.scale, point.blur), (1.0, 0.0));
    let camera = layer(&end, "camera");
    assert!(matches!(camera.content, Content::Drawing(ref parts) if parts.len() == 3));
    assert!((camera.transform.scale - 1.3).abs() < 1e-12);
    // Before the push nothing moves.
    let start = at(&doc, 0);
    assert_eq!(layer(&start, "context").transform.scale, 1.0);
}
