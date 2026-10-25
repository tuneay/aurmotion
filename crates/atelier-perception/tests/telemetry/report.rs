//! The fourth return as one JSON call: what the brain's process answers.

use atelier_doc::{Value, parse, to_value};
use atelier_perception::report::answer;

use crate::common::{FONT, RECT, assets, film, mark, travel};

fn request(doc: &atelier_doc::Document, files: &[(&str, &str)], shots: &[&str]) -> Value {
    let doc = to_value(doc).unwrap();
    let files = files
        .iter()
        .map(|(h, p)| format!(r#""{h}": "{p}""#))
        .collect::<Vec<_>>()
        .join(",");
    let shots = shots
        .iter()
        .map(|s| format!(r#""{s}""#))
        .collect::<Vec<_>>()
        .join(",");
    let mut v =
        parse(format!(r#"{{"assets": {{ {files} }}, "shots": [{shots}]}}"#).as_bytes()).unwrap();
    if let Value::Object(map) = &mut v {
        map.insert("document".to_owned(), doc);
    }
    v
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    match path {
        "rect.svg" => Ok(RECT.to_vec()),
        "font.ttf" => std::fs::read(format!("{}/../../fonts/{FONT}", env!("CARGO_MANIFEST_DIR")))
            .map_err(|e| e.to_string()),
        other => Err(format!("{other}: no such file")),
    }
}

#[test]
fn a_request_is_answered_with_each_shots_measured_spec() {
    let (_, font, rect) = assets();
    let doc = film(&mark(
        "m",
        "film",
        1000,
        (400, 540, 120),
        &travel("m", "x", (0, 400), (600, 900), "ease.glide"),
    ));
    let out = answer(
        &request(&doc, &[(&font, "font.ttf"), (&rect, "rect.svg")], &["film"]),
        read,
    );
    let measured = out.get("measured").and_then(|v| match v {
        Value::Array(items) => Some(items),
        _ => None,
    });
    let measured = measured.unwrap_or_else(|| panic!("{out:?}"));
    assert_eq!(measured.len(), 1);
    let text = match measured[0].get("text") {
        Some(Value::String(s)) => s.clone(),
        other => panic!("{other:?}"),
    };
    assert!(text.contains("m x 400→900 px"), "{text}");
    assert!(
        measured[0]
            .get("spec")
            .and_then(|s| s.get("motion_spec"))
            .is_some()
    );
    assert_eq!(
        out.get("frames"),
        Some(&Value::Array(vec![Value::Int(0), Value::Int(30)]))
    );
}

#[test]
fn what_it_cannot_read_it_names() {
    let (_, font, rect) = assets();
    let doc = film(&mark("m", "film", 1000, (400, 540, 120), ""));
    // A file whose bytes are not its hash.
    let out = answer(&request(&doc, &[(&font, "rect.svg")], &["film"]), read);
    assert!(
        matches!(out.get("error"), Some(Value::String(s)) if s.contains("BLAKE3")),
        "{out:?}"
    );
    // A shot that is not a scene.
    let out = answer(&request(&doc, &[(&rect, "rect.svg")], &["s9"]), read);
    assert!(
        matches!(out.get("error"), Some(Value::String(s)) if s.contains("not a scene")),
        "{out:?}"
    );
    // A missing file, a request that is not an object, a missing field.
    let out = answer(&request(&doc, &[(&rect, "nowhere.svg")], &["film"]), read);
    assert!(out.get("error").is_some(), "{out:?}");
    assert!(answer(&Value::Int(1), read).get("invalid").is_some());
    assert!(
        answer(&parse(br#"{"assets": {}, "shots": []}"#).unwrap(), read)
            .get("invalid")
            .is_some()
    );
}
