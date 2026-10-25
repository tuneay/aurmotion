//! Visibility, paint order and the scene's ground.

use atelier_eval::{Align, Content, Transform, TypeSpec};

use crate::common::{FONT_HASH, SHAPE_HASH, at, film, mark, solid, text};

fn ids(scene: &atelier_eval::Scene) -> Vec<&str> {
    scene.layers.iter().map(|l| l.id.as_str()).collect()
}

#[test]
fn a_layer_is_visible_on_its_half_open_span() {
    // 1000 ms at 30 fps: frames [0, 30). The longer layer keeps the film open.
    let doc = film(
        &[solid("short", "a", 1000, ""), solid("long", "b", 2000, "")].join(","),
        "",
    );
    assert_eq!(ids(&at(&doc, 0).unwrap()), ["short", "long"]);
    assert_eq!(ids(&at(&doc, 29).unwrap()), ["short", "long"]);
    assert_eq!(ids(&at(&doc, 30).unwrap()), ["long"]);
    assert_eq!(ids(&at(&doc, 59).unwrap()), ["long"]);
}

#[test]
fn paint_order_is_depth_first_by_order_later_on_top() {
    // A group between two layers: its children paint where the group sits.
    let group = r#""g": { "kind": "group", "parent": "film", "order": "b",
        "timing": { "mode": "hug" }, "arrange": "parallel" }"#;
    let inner = solid("inner", "a", 1000, "").replace(r#""parent": "film""#, r#""parent": "g""#);
    let doc = film(
        &[
            solid("top", "c", 1000, ""),
            solid("bottom", "a", 1000, ""),
            group.to_owned(),
            inner,
        ]
        .join(","),
        "",
    );
    assert_eq!(ids(&at(&doc, 0).unwrap()), ["bottom", "inner", "top"]);
}

#[test]
fn the_scene_carries_canvas_ground_and_frame() {
    let doc = film(&solid("s", "a", 1000, ""), "");
    let scene = at(&doc, 7).unwrap();
    assert_eq!(
        (scene.width_px, scene.height_px, scene.frame),
        (640, 360, 7)
    );
    assert_eq!(scene.background.as_str(), "#f2efe8");
    let layer = &scene.layers[0];
    assert_eq!(layer.transform, Transform::IDENTITY);
    assert_eq!(layer.opacity.to_bits(), 1.0f64.to_bits());
    assert!(matches!(&layer.content, Content::Fill { color } if color.as_str() == "#141311"));
}

#[test]
fn a_mark_is_placed_by_its_props() {
    let doc = film(&mark("logo", "shape", 1000, "", ""), "");
    let layer = &at(&doc, 0).unwrap().layers[0];
    assert_eq!(layer.transform.translate, [320.0, 180.0]);
    assert_eq!(layer.transform.scale.to_bits(), 1.5f64.to_bits());
    let Content::Shape {
        asset,
        extent_px,
        color,
    } = &layer.content
    else {
        panic!("a mark draws a shape");
    };
    assert_eq!(
        (asset.as_str(), *extent_px, color.as_str()),
        (SHAPE_HASH, 120, "#141311")
    );
}

/// `text@1` (ADR 0036): the words, the film's language, the `type` token with its font's hash,
/// the ink and the anchor; shaping is the renderer's.
#[test]
fn a_text_layer_resolves_to_its_words_style_and_anchor() {
    let doc = film(&text("title", "type.title", "", ""), "");
    let scene = at(&doc, 0).unwrap();
    let layer = &scene.layers[0];
    assert_eq!(
        layer.content,
        Content::Text {
            text: "Dokunulmayan\npiksel değişmez".into(),
            language: atelier_doc::Language::new("tr").unwrap(),
            style: TypeSpec {
                font: atelier_doc::ContentHash::new(FONT_HASH).unwrap(),
                size_px: 72,
                weight: 600,
                tracking_milli_em: -15,
                line_height_milli: 1050,
            },
            align: Align::Center,
            color: atelier_doc::Srgb::new("#141311").unwrap(),
            // At rest every character draws in the ink.
            runs: vec![atelier_eval::Run {
                bytes: 0.."Dokunulmayan\npiksel değişmez".len(),
                paint: atelier_eval::Paint::solid(atelier_doc::Srgb::new("#141311").unwrap()),
                opacity: 1.0,
                offset: [0.0, 0.0],
            }],
            glide: None,
            parting: None,
        }
    );
    assert_eq!(
        layer.transform,
        Transform {
            translate: [320.0, 180.0],
            scale: 1.0,
            rotate: 0.0,
        }
    );
    assert_eq!(layer.opacity, 1.0);
}
