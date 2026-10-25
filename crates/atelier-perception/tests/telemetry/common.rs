//! Small films to measure: 1920 × 1080 at 30 fps, parallel, hugging their content, so the
//! research table's 1080p pixel thresholds read as written. The font is Fraunces from the
//! repository's font library (outside git, ADR 0020); its hash is read from its bytes.

use atelier_doc::{Document, parse_document};
use atelier_perception::agent::Critique;
use atelier_perception::analyze::{Analysis, analyze};
use atelier_perception::rules::check;
use atelier_perception::sample::{Assets, telemetry};
use atelier_perception::telemetry::Telemetry;
use atelier_solver::solve;

/// A 2 : 1 rectangle: a mark's bounds are its larger side wide and half as tall.
pub(crate) const RECT: &[u8] =
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><path d="M0 0H100V50H0Z"/></svg>"#;

pub(crate) const FONT: &str = "fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf";

/// The test assets and their hashes: the font and the rectangle.
pub(crate) fn assets() -> (Assets, String, String) {
    let path = format!("{}/../../fonts/{FONT}", env!("CARGO_MANIFEST_DIR"));
    let font = std::fs::read(&path).unwrap_or_else(|e| {
        panic!("{path}: {e}; fetch it with `python3 -I fonts/_tools/fetch.py fraunces`")
    });
    let mut assets = Assets::new();
    let font = assets.insert(font);
    let rect = assets.insert(RECT.to_vec());
    (assets, font, rect)
}

/// A document with `nodes` (JSON members, without braces) under the film, at `fps`.
pub(crate) fn film_at(nodes: &str, fps: i64) -> Document {
    film_with(nodes, fps, None)
}

/// A schema 3 document at 30 fps whose film has `camera` (JSON), with `nodes` under it.
pub(crate) fn camera_film(nodes: &str, camera: &str) -> Document {
    film_with(nodes, 30, Some(camera))
}

fn film_with(nodes: &str, fps: i64, camera: Option<&str>) -> Document {
    let (_, font, rect) = assets();
    let (schema, camera) = camera.map_or((1, String::new()), |c| (3, format!(r#""camera": {c},"#)));
    let json = format!(
        r##"{{
  "schema": {schema},
  "nodes": {{
    "film": {{
      "kind": "film", "genre": "brand",
      "narrative_contract": "Bir şekil belirir, renk onu örter.",
      "language": "tr",
      "canvas": {{ "width_px": 1920, "height_px": 1080 }},
      "fps": {{ "num": {fps}, "den": 1 }},
      "background": "color.paper",
      {camera}
      "timing": {{ "mode": "hug" }},
      "arrange": "parallel"
    }}{sep}{nodes}
  }},
  "constraints": {{}},
  "tokens": {{
    "color.paper": {{ "kind": "color", "srgb": "#f2efe8", "source": "document" }},
    "color.ink": {{ "kind": "color", "srgb": "#141311", "source": "document" }},
    "color.mist": {{ "kind": "color", "srgb": "#e4e0d8", "source": "document" }},
    "color.night": {{ "kind": "color", "srgb": "#000000", "source": "document" }},
    "color.day": {{ "kind": "color", "srgb": "#ffffff", "source": "document" }},
    "color.grey": {{ "kind": "color", "srgb": "#808080", "source": "document" }},
    "spring.smooth": {{ "kind": "spring", "duration_ms": 500, "bounce_milli": 0, "source": "atelier.motion@1" }},
    "ease.glide": {{ "kind": "bezier", "x1_milli": 0, "y1_milli": 250, "x2_milli": 0, "y2_milli": 950, "min_ms": 360, "max_ms": 780, "source": "atelier.motion@1" }},
    "ease.system_standard": {{ "kind": "bezier", "x1_milli": 420, "y1_milli": 0, "x2_milli": 580, "y2_milli": 1000, "min_ms": 100, "max_ms": 500, "source": "atelier.motion@1" }},
    "ease.even": {{ "kind": "linear", "min_ms": 1, "max_ms": 10000, "source": "document" }},
    "type.title": {{ "kind": "type", "font": "serif", "size_px": 72, "weight": 600, "tracking_milli_em": 0, "line_height_milli": 1100, "source": "document" }}
  }},
  "assets": {{
    "rect": {{ "kind": "vector", "hash": "{rect}", "note": "Test dikdörtgeni" }},
    "photo": {{ "kind": "image", "hash": "{rect}", "note": "Bir fotoğraf: görüntü düğümünü bekler" }},
    "serif": {{ "kind": "font", "hash": "{font}", "note": "Fraunces" }}
  }},
  "locks": {{}}
}}"##,
        sep = if nodes.is_empty() { "" } else { "," },
    );
    parse_document(json.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// [`film_at`] at 30 fps.
pub(crate) fn film(nodes: &str) -> Document {
    film_at(nodes, 30)
}

/// A `mark@1` layer of the rectangle under `parent`: `size` px, at (`x`, `y`), with keyframes.
pub(crate) fn mark(
    id: &str,
    parent: &str,
    ms: i64,
    (x, y, size): (i64, i64, i64),
    keyframes: &str,
) -> String {
    // Order keys are letters: the id's digits become letters.
    let order: String = id
        .chars()
        .map(|c| {
            c.to_digit(10)
                .map_or(c, |d| char::from(b'a' + u8::try_from(d).unwrap()))
        })
        .collect();
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "{parent}", "order": "{order}", "use": "mark@1",
      "text_role": "none", "timing": {{ "mode": "fixed", "duration": {{ "ms": {ms} }} }},
      "props": {{
        "shape": {{ "asset": "rect" }}, "color": {{ "token": "color.ink" }},
        "size": {{ "px": {size} }}, "scale": {{ "milli": 1000 }},
        "x": {{ "px": {x} }}, "y": {{ "px": {y} }}
      }},
      "motions": {{}}, "keyframes": {{ {keyframes} }}
    }}"#
    )
}

/// A read `text@1` layer under the film: `ms` long, `words` at (`x`, `y`) in `color`, with
/// `motions`.
pub(crate) fn text(
    id: &str,
    ms: i64,
    words: &str,
    (x, y): (i64, i64),
    color: &str,
    motions: &str,
) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "film", "order": "t{id}", "use": "text@1",
      "text_role": "read", "timing": {{ "mode": "fixed", "duration": {{ "ms": {ms} }} }},
      "props": {{
        "text": {{ "text": "{words}" }}, "style": {{ "token": "type.title" }},
        "color": {{ "token": "{color}" }}, "align": {{ "enum": "center" }},
        "x": {{ "px": {x} }}, "y": {{ "px": {y} }}
      }},
      "motions": {{ {motions} }}, "keyframes": {{}}
    }}"#
    )
}

/// A `solid@1` layer under `parent`, `ms` long in `color`, with `motions`.
pub(crate) fn solid(
    id: &str,
    parent: &str,
    order: &str,
    ms: i64,
    color: &str,
    motions: &str,
) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "{parent}", "order": "{order}", "use": "solid@1",
      "text_role": "none", "timing": {{ "mode": "fixed", "duration": {{ "ms": {ms} }} }},
      "props": {{ "color": {{ "token": "{color}" }} }},
      "motions": {{ {motions} }}, "keyframes": {{}}
    }}"#
    )
}

/// A keyframe on `property` at `ms` after `anchor`; with `from`, reached along `curve`.
pub(crate) fn key(
    id: &str,
    property: &str,
    anchor: &str,
    ms: i64,
    value: &str,
    from: Option<(&str, &str)>,
) -> String {
    let from = from.map_or(String::new(), |(f, curve)| {
        format!(r#", "from": "{f}", "curve": "{curve}""#)
    });
    format!(
        r#""{id}": {{ "property": "{property}", "at": {{ "anchor": "{anchor}", "offset": {{ "ms": {ms} }} }},
        "value": {value}{from} }}"#
    )
}

/// Two keyframes moving `property` of `layer` from `a` to `b` px over `[t0, t1]` ms on `curve`.
pub(crate) fn travel(
    layer: &str,
    property: &str,
    (t0, a): (i64, i64),
    (t1, b): (i64, i64),
    curve: &str,
) -> String {
    let start = format!("{layer}.start");
    [
        key(
            &format!("{property}0"),
            property,
            &start,
            t0,
            &format!(r#"{{ "px": {a} }}"#),
            None,
        ),
        key(
            &format!("{property}1"),
            property,
            &start,
            t1,
            &format!(r#"{{ "px": {b} }}"#),
            Some((&format!("{property}0"), curve)),
        ),
    ]
    .join(",")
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

/// The document's telemetry, analysis and critiques.
pub(crate) fn measured(doc: &Document) -> (Telemetry, Analysis, Vec<Critique>) {
    let (assets, _, _) = assets();
    let solution = solve(doc).unwrap_or_else(|e| panic!("{e:?}"));
    let t = telemetry(doc, &solution, &assets).unwrap_or_else(|e| panic!("{e}"));
    let a = analyze(&t);
    let c = check(&t, &a);
    (t, a, c)
}

/// The rules the critiques name, with their elements.
pub(crate) fn rules(critiques: &[Critique]) -> Vec<(String, Vec<String>)> {
    critiques
        .iter()
        .map(|c| {
            (
                c.rule.clone(),
                c.elements.iter().map(|e| e.as_str().to_owned()).collect(),
            )
        })
        .collect()
}

/// The critiques of `rule`.
pub(crate) fn of<'a>(critiques: &'a [Critique], rule: &str) -> Vec<&'a Critique> {
    critiques.iter().filter(|c| c.rule == rule).collect()
}

/// Asserts that no critique names `rule`, showing those that do.
pub(crate) fn none(critiques: &[Critique], rule: &str) {
    let found = of(critiques, rule);
    assert_eq!(found.len(), 0, "{found:?}");
}

/// A measure's exact value as a real number.
#[expect(clippy::cast_precision_loss, reason = "measures far below 2^53")]
pub(crate) fn real(r: atelier_doc::Rational) -> f64 {
    r.num as f64 / r.den as f64
}
