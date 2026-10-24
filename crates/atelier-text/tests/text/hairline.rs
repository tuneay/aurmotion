//! The hairline measurement on real fonts (ADR 0037).

use atelier_text::Setting;

use crate::{BODONI, FRAUNCES, JETBRAINS, sets, setting};

/// Bodoni Moda at its display size draws hairlines of about 0.002 em: at 100 px that is
/// 0.2 px, far under the 1.2 px threshold the linter will hold (`render-mimarisi.md` §5).
#[test]
fn a_didone_at_display_size_has_hairlines_under_a_pixel() {
    let s = Setting {
        optical_px: 96.0,
        ..setting("HOMBURG")
    };
    let h = sets(BODONI, &s).hairline().unwrap();
    assert!(h.em > 0.001 && h.em < 0.0025, "{h:?}");
    assert!(h.px < 1.2, "{h:?}");
}

/// The optical size axis exists for this: small sizes get sturdier hairlines.
#[test]
fn a_smaller_optical_size_thickens_the_hairline() {
    let at = |optical_px| {
        sets(
            BODONI,
            &Setting {
                optical_px,
                ..setting("HOMBURG")
            },
        )
        .hairline()
        .unwrap()
        .em
    };
    let (small, display) = (at(6.0), at(96.0));
    assert!(
        small > 2.0 * display,
        "opsz 6: {small} em, opsz 96: {display} em"
    );
}

/// The measure is in ems; pixels follow the size.
#[test]
fn pixels_follow_the_size() {
    let at = |size_px| {
        sets(
            FRAUNCES,
            &Setting {
                size_px,
                ..setting("Ağaç")
            },
        )
        .hairline()
        .unwrap()
    };
    let (half, full) = (at(50.0), at(100.0));
    assert_eq!(half.em, full.em);
    assert!((full.px - 2.0 * half.px).abs() < 1e-12);
}

/// A monoline sans has no hairline far under its stem.
#[test]
fn a_monoline_face_is_sturdy() {
    let h = sets(JETBRAINS, &setting("Ağaç")).hairline().unwrap();
    assert!(h.em > 0.05, "{h:?}");
}
