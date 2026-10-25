//! Telemetry without rendering, and the analyzer's measures on motion whose numbers are known.

use atelier_perception::agent::CurveClass;
use atelier_perception::analyze::screen_speed;
use atelier_perception::telemetry::{Drawn, Property};

use crate::common::{film, mark, measured, motion, solid, text, travel};

/// A code-backed primitive (ADR 0046): rays open from a point, then fade.
fn burst() -> String {
    r#""burst": {
      "kind": "layer", "parent": "film", "order": "b", "use": "burst@1",
      "text_role": "none", "timing": { "mode": "fixed", "duration": { "ms": 1500 } },
      "props": {
        "x": { "px": 960 }, "y": { "px": 540 }, "count": { "int": 12 }, "radius": { "px": 80 },
        "length": { "px": 180 }, "width": { "px": 10 }, "jitter": { "milli": 300 },
        "color": { "token": "color.ink" }, "seed": { "int": 7 }
      },
      "motions": {
        "enter": { "role": "enter", "curve": "ease.glide", "duration": { "ms": 600 }, "cause": "Test", "props": {} },
        "exit": { "role": "exit", "curve": "ease.system_standard", "duration": { "ms": 400 }, "cause": "Test", "props": {} }
      },
      "keyframes": {}
    }"#
    .to_owned()
}

fn mixed() -> atelier_doc::Document {
    film(
        &[
            mark(
                "slide",
                "film",
                2000,
                (100, 300, 120),
                &travel("slide", "x", (0, 100), (1000, 700), "ease.even"),
            ),
            mark(
                "glide",
                "film",
                2000,
                (300, 700, 120),
                &travel("glide", "x", (0, 300), (600, 900), "ease.glide"),
            ),
            text(
                "title",
                2000,
                "Zaman kuraldan gelir",
                (960, 540),
                "color.ink",
                "",
            ),
            solid(
                "fade",
                "film",
                "a",
                2000,
                "color.mist",
                &motion("enter", "enter", "spring.smooth", None, ""),
            ),
            burst(),
        ]
        .join(","),
    )
}

#[test]
fn telemetry_is_render_free_and_bit_for_bit_the_same() {
    // The sampler depends on the evaluator, never on a renderer, a GPU or an encoder.
    let manifest = include_str!("../../Cargo.toml");
    for forbidden in ["atelier-render", "wgpu", "vello", "atelier-engine"] {
        assert!(
            !manifest.contains(&format!("{forbidden}.workspace"))
                && !manifest.contains(&format!("{forbidden} =")),
            "{forbidden}"
        );
    }
    let doc = mixed();
    let (a, _, _) = measured(&doc);
    let (b, _, _) = measured(&doc);
    // Debug prints every f64 in its shortest round-tripping form: equal text, equal bits.
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert_eq!(a.frames, (0, 60));
    assert_eq!(a.elements.len(), 5);
    for e in &a.elements {
        let samples = e
            .samples()
            .unwrap_or_else(|| panic!("{}: {:?}", e.id.as_str(), e.track));
        let span = usize::try_from(e.span.1 - e.span.0).unwrap();
        assert_eq!(samples.len(), span, "{}", e.id.as_str());
        assert!(e.bounds.is_ok(), "{}: {:?}", e.id.as_str(), e.bounds);
    }
}

#[test]
fn a_known_speed_is_measured() {
    // 100 → 700 px over 1000 ms at 30 fps, linear: 20 px a frame, 600 px a second.
    let (t, a, _) = measured(&mixed());
    let slide = t.element("slide").unwrap();
    let samples = slide.samples().unwrap();
    for (f, s) in samples.iter().enumerate().take(31) {
        let want = 100.0 + 20.0 * f64::from(u32::try_from(f).unwrap());
        assert_eq!(s.x.to_bits(), want.to_bits(), "frame {f}");
    }
    let speeds = screen_speed(samples);
    assert!(
        speeds[..30]
            .iter()
            .all(|s| (s.unwrap() - 20.0).abs() < 1e-9),
        "{speeds:?}"
    );
    assert_eq!(speeds[30], Some(0.0));
    let m = a.of("slide").find(|m| m.property == Property::X).unwrap();
    assert_eq!((m.frames, m.class), ((0, 30), CurveClass::Linear));
    assert!((m.peak_speed - 20.0).abs() < 1e-9);
    assert_eq!((m.from, m.to), (100.0, 700.0));
    // The mark's bounds: 120 px wide, 60 tall (2 : 1), centred on its place.
    assert_eq!(samples[0].bounds, Some([40.0, 270.0, 160.0, 330.0]));
}

#[test]
fn a_known_curve_is_classified() {
    let (t, a, _) = measured(&mixed());
    let glide = a.of("glide").find(|m| m.property == Property::X).unwrap();
    assert_eq!(
        glide.class,
        CurveClass::Bezier {
            x1_milli: 0,
            y1_milli: 250,
            x2_milli: 0,
            y2_milli: 950
        }
    );
    assert_eq!(glide.frames, (0, 18));
    // An ease-out peaks where it starts.
    assert!(glide.peak <= 1, "{}", glide.peak);
    // A spring fade: T 500 ms, no bounce; its tail runs on past T and the window stays T.
    let fade = a
        .of("fade")
        .find(|m| m.property == Property::Opacity)
        .unwrap();
    assert_eq!(
        fade.class,
        CurveClass::Spring {
            duration_ms: 500,
            bounce_milli: 0
        }
    );
    assert_eq!((fade.ms.0.num, fade.ms.1.num, fade.ms.1.den), (0, 500, 1));
    assert!(fade.frames.1 > 15, "{:?}", fade.frames);
    assert!(fade.to > 0.999, "{}", fade.to);
    // The static text does not move; it is seen over its whole span.
    assert_eq!(a.of("title").count(), 0);
    assert!(
        a.seen
            .iter()
            .any(|(id, s, e)| id.as_str() == "title" && (*s, *e) == (0, 60))
    );
    let title = t.element("title").unwrap();
    assert_eq!(title.at(0).unwrap().drawn, Drawn::Text);
}

#[test]
fn a_code_backed_primitive_is_seen() {
    // burst@1's logic opens its rays over the entrance and fades over the exit.
    let (t, a, _) = measured(&mixed());
    let burst = t.element("burst").unwrap();
    let samples = burst.samples().unwrap();
    assert_eq!(samples[0].drawn, Drawn::Vector);
    let width = |f: usize| samples[f].bounds.map(|b| b[2] - b[0]);
    assert!(
        width(1) < width(10) && width(10) < width(18),
        "{:?}",
        (width(1), width(10), width(18))
    );
    assert!(samples[17].shape != samples[18].shape || samples[1].shape != samples[2].shape);
    // The exit fades it: a measured opacity motion in the exit's window.
    let exit = a
        .of("burst")
        .find(|m| m.property == Property::Opacity)
        .unwrap();
    assert_eq!(exit.frames.0, 33);
    assert!(exit.from > exit.to);
}

#[test]
fn what_the_engine_cannot_evaluate_is_named() {
    // reveal blurs and lifts the glyphs: no evaluation meaning before A3.3.
    let reveal = motion(
        "enter",
        "enter",
        "spring.smooth",
        None,
        r#""style": { "enum": "reveal" }"#,
    );
    let doc = film(&text(
        "title",
        2000,
        "Zaman kuraldan gelir",
        (960, 540),
        "color.ink",
        &reveal,
    ));
    let (t, a, critiques) = measured(&doc);
    let title = t.element("title").unwrap();
    let why = title.track.as_ref().unwrap_err();
    assert_eq!(
        (why.code.as_str(), why.path.as_str()),
        ("unsupported_channel", "nodes/title/motions/enter")
    );
    assert_eq!(a.of("title").count(), 0);
    let named = critiques.iter().find(|c| c.rule == "unmeasured").unwrap();
    assert!(
        named
            .suggestion
            .text
            .as_str()
            .contains("unsupported_channel")
    );
    assert_eq!(named.measured.value.num, 0);
}

#[test]
fn a_fonts_family_is_read_for_its_licence_record() {
    let path = format!(
        "{}/../../fonts/{}",
        env!("CARGO_MANIFEST_DIR"),
        crate::common::FONT
    );
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(
        atelier_perception::sample::family(&bytes).as_deref(),
        Some("Fraunces")
    );
    assert_eq!(atelier_perception::sample::family(b"not a font"), None);
}
