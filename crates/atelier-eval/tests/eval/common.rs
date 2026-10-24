//! A small film to put layers in: 640 × 360 at 30 fps, parallel, hugging its content.

use atelier_doc::{Document, parse_document};
use atelier_eval::{EvalError, Scene, evaluate};
use atelier_solver::{Solution, solve};

/// A hash for a provided asset; the evaluator does not read the bytes.
pub(crate) const SHAPE_HASH: &str =
    "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262";

/// A document with `nodes` (JSON members, without braces) under the film.
pub(crate) fn film(nodes: &str, constraints: &str) -> Document {
    let json = format!(
        r##"{{
  "schema": 1,
  "nodes": {{
    "film": {{
      "kind": "film", "genre": "brand",
      "narrative_contract": "Bir şekil belirir, renk onu örter.",
      "language": "tr",
      "canvas": {{ "width_px": 640, "height_px": 360 }},
      "fps": {{ "num": 30, "den": 1 }},
      "background": "color.paper",
      "timing": {{ "mode": "hug" }},
      "arrange": "parallel"
    }}{sep}{nodes}
  }},
  "constraints": {{ {constraints} }},
  "tokens": {{
    "color.paper": {{ "kind": "color", "srgb": "#f2efe8", "source": "document" }},
    "color.ink": {{ "kind": "color", "srgb": "#141311", "source": "document" }},
    "spring.smooth": {{ "kind": "spring", "duration_ms": 500, "bounce_milli": 0, "source": "atelier.motion@1" }},
    "ease.glide": {{ "kind": "bezier", "x1_milli": 0, "y1_milli": 250, "x2_milli": 0, "y2_milli": 950, "min_ms": 360, "max_ms": 780, "source": "atelier.motion@1" }},
    "ease.even": {{ "kind": "linear", "min_ms": 1, "max_ms": 10000, "source": "document" }}
  }},
  "assets": {{
    "shape": {{ "kind": "vector", "hash": "{SHAPE_HASH}", "note": "Test şekli" }},
    "asked": {{ "kind": "vector", "note": "İstendi, henüz sağlanmadı" }}
  }},
  "locks": {{}}
}}"##,
        sep = if nodes.is_empty() { "" } else { "," },
    );
    parse_document(json.as_bytes()).unwrap()
}

/// A `solid@1` layer under the film: fixed `ms`, with `motions` (JSON members).
pub(crate) fn solid(id: &str, order: &str, ms: i64, motions: &str) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "film", "order": "{order}", "use": "solid@1",
      "text_role": "none", "timing": {{ "mode": "fixed", "duration": {{ "ms": {ms} }} }},
      "props": {{ "color": {{ "token": "color.ink" }} }},
      "motions": {{ {motions} }}, "keyframes": {{}}
    }}"#
    )
}

/// A `mark@1` layer under the film: fixed `ms`, with `motions` and `keyframes`.
pub(crate) fn mark(id: &str, asset: &str, ms: i64, motions: &str, keyframes: &str) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "film", "order": "m", "use": "mark@1",
      "text_role": "none", "timing": {{ "mode": "fixed", "duration": {{ "ms": {ms} }} }},
      "props": {{
        "shape": {{ "asset": "{asset}" }}, "color": {{ "token": "color.ink" }},
        "size": {{ "px": 120 }}, "scale": {{ "milli": 1500 }},
        "x": {{ "px": 320 }}, "y": {{ "px": 180 }}
      }},
      "motions": {{ {motions} }}, "keyframes": {{ {keyframes} }}
    }}"#
    )
}

/// A motion member: `slot` with `role`, `curve` and, unless a spring, `ms`.
pub(crate) fn motion(slot: &str, role: &str, curve: &str, ms: Option<i64>, props: &str) -> String {
    let duration = ms.map_or(String::new(), |ms| {
        format!(r#""duration": {{ "ms": {ms} }},"#)
    });
    format!(
        r#""{slot}": {{ "role": "{role}", "curve": "{curve}", {duration}
        "cause": "Test", "props": {{ {props} }} }}"#
    )
}

pub(crate) fn solved(doc: &Document) -> Solution {
    solve(doc).unwrap()
}

pub(crate) fn at(doc: &Document, frame: i64) -> Result<Scene, EvalError> {
    evaluate(doc, &solved(doc), frame)
}
