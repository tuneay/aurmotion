//! The rules the token values must meet (`docs/tasarim-sistemi.md` §5 and §3). The values are
//! generated from `packages/tokens/tokens.json`; a value that breaks a rule fails here, before
//! it reaches a pixel.

use atelier_tokens::{
    DARK, LIGHT, Motion, Oklch, Palette, SCALE_FROM, Spring, Srgb8, canvas, contrast_ratio, motion,
    relative_luminance, typography,
};

const THEMES: [(&str, Palette); 2] = [("dark", DARK), ("light", LIGHT)];

/// WCAG 2 AA for text (1.4.3).
const TEXT_AA: f64 = 4.5;
/// WCAG 2 AA for graphics needed to understand the UI (1.4.11).
const NON_TEXT_AA: f64 = 3.0;

fn on(color: Oklch, background: Oklch) -> f64 {
    contrast_ratio(color.over(background), background.to_srgb())
}

#[test]
fn text_meets_aa_on_frame_and_raised() {
    for (theme, p) in THEMES {
        for (surface, background) in [("frame", p.frame), ("raised", p.raised)] {
            for (name, text) in [
                ("text", p.text),
                ("text_secondary", p.text_secondary),
                ("text_tertiary", p.text_tertiary),
            ] {
                let ratio = on(text, background);
                assert!(
                    ratio >= TEXT_AA,
                    "{theme}: {name} on {surface} is {ratio:.2}:1"
                );
            }
        }
        let primary = contrast_ratio(p.on_primary.to_srgb(), p.primary.to_srgb());
        assert!(
            primary >= TEXT_AA,
            "{theme}: on_primary on primary is {primary:.2}:1"
        );
    }
}

#[test]
fn markers_and_rings_meet_non_text_aa() {
    for (theme, p) in THEMES {
        let marks = [
            ("ring", p.ring),
            ("keyframe", p.keyframe),
            ("ai_start", p.ai_start),
            ("ai_end", p.ai_end),
            ("ok", p.ok),
            ("warn", p.warn),
            ("error", p.error),
            ("person_1", p.person_1),
            ("person_2", p.person_2),
            ("person_3", p.person_3),
            ("person_4", p.person_4),
            ("person_5", p.person_5),
            ("person_6", p.person_6),
        ];
        for (name, mark) in marks {
            let ratio = on(mark, p.frame);
            assert!(
                ratio >= NON_TEXT_AA,
                "{theme}: {name} on frame is {ratio:.2}:1"
            );
        }
    }
}

#[test]
fn chrome_is_neutral() {
    // The frame and everything the user reads stay achromatic, so the film's colors are judged
    // against a neutral surround (docs/teknoloji-yigini.md §4.1).
    for (theme, p) in THEMES {
        for (name, color) in [
            ("frame", p.frame),
            ("raised", p.raised),
            ("text", p.text),
            ("text_secondary", p.text_secondary),
            ("text_tertiary", p.text_tertiary),
            ("line", p.line),
            ("selected", p.selected),
            ("primary", p.primary),
        ] {
            assert!(
                color.c.abs() < f32::EPSILON,
                "{theme}: {name} has chroma {}",
                color.c
            );
        }
    }
}

#[test]
fn role_tints_stay_quiet() {
    // Role colors help scanning the timeline without competing with the film.
    for (theme, p) in THEMES {
        for (name, tint) in [
            ("role_text", p.role_text),
            ("role_shape", p.role_shape),
            ("role_media", p.role_media),
            ("role_audio", p.role_audio),
        ] {
            assert!(
                tint.c <= 0.05,
                "{theme}: {name} chroma {} exceeds 0.05",
                tint.c
            );
        }
    }
}

#[test]
fn gray_18_is_middle_gray() {
    let linear = relative_luminance(canvas::GRAY_18.to_srgb());
    assert!(
        (linear - 0.18).abs() < 0.005,
        "gray-18 is {linear:.4} linear"
    );
    assert_eq!(canvas::BLACK, Srgb8::new(0, 0, 0));
    assert_eq!(canvas::WHITE, Srgb8::new(255, 255, 255));
}

fn spring(m: Motion) -> Spring {
    match m {
        Motion::Spring(s) => s,
        other => panic!("expected a spring, got {other:?}"),
    }
}

#[test]
fn ui_springs_stay_in_band() {
    // UI motion lives in 100–500 ms; bounce above 0.15 is a warning for motion without
    // momentum (docs/mimari.md §3.2, HRK-07).
    for (name, m) in [
        ("quick", motion::QUICK),
        ("exit", motion::EXIT),
        ("move", motion::MOVE),
        ("drag", motion::DRAG),
    ] {
        let s = spring(m);
        assert!(
            (0.1..=0.5).contains(&s.response),
            "{name}: response {} s",
            s.response
        );
        assert!(
            (0.0..=0.15).contains(&s.bounce),
            "{name}: bounce {}",
            s.bounce
        );
    }
}

#[test]
fn exit_is_never_slower_than_entry() {
    assert!(spring(motion::EXIT).response <= spring(motion::QUICK).response);
}

#[test]
fn reduced_motion_fade_is_short_and_eased() {
    let Motion::Bezier { curve, ms } = motion::FADE else {
        panic!("fade must be a Bézier");
    };
    assert!(ms <= 150, "fade is {ms} ms");
    assert_ne!(
        curve,
        [0.0, 0.0, 1.0, 1.0],
        "linear only by deliberate choice"
    );
    assert!((0.9..=1.0).contains(&SCALE_FROM));
}

#[test]
fn spring_follows_apples_model() {
    // T = 0.5 s, b = 0: stiffness (2π/0.5)² ≈ 157.91, damping 4π/0.5 ≈ 25.13.
    let s = Spring {
        response: 0.5,
        bounce: 0.0,
    };
    assert!((s.stiffness() - 157.913_670_417_4).abs() < 1e-6);
    assert!((s.damping() - 25.132_741_228_7).abs() < 1e-6);
}

#[test]
fn type_scale_is_legible() {
    for (name, style) in [
        ("caption", typography::CAPTION),
        ("small", typography::SMALL),
        ("body", typography::BODY),
        ("body_strong", typography::BODY_STRONG),
        ("title", typography::TITLE),
        ("display", typography::DISPLAY),
        ("value", typography::VALUE),
        ("timecode", typography::TIMECODE),
    ] {
        assert!(style.size >= 11.0, "{name} is {} px", style.size);
        assert!(
            style.line_height >= style.size,
            "{name} line height below size"
        );
    }
}
