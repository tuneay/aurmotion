//! Shaping: the film's language, explicit axes, coded refusals.

use atelier_text::{Setting, TextCode, set};

use crate::{BODONI, FRAUNCES, NEWSREADER, font, sets, setting};

fn ids(file: (&str, &str), s: &Setting<'_>) -> Vec<u32> {
    sets(file, s).glyphs.iter().map(|g| g.id).collect()
}

/// `locl` TRK keeps the dot of i: in Turkish the f+i ligature is off (`tipografi-stratejisi.md`
/// §5.9). Fraunces has the feature.
#[test]
fn turkish_turns_off_the_fi_ligature_where_the_font_says_so() {
    let en = Setting {
        language: "en",
        ..setting("fi")
    };
    assert_eq!(ids(FRAUNCES, &en).len(), 1, "a ligature in English");
    assert_eq!(ids(FRAUNCES, &setting("fi")).len(), 2, "f and i in Turkish");
}

/// Newsreader has no `locl` TRK (`fonts/INDEX.md`, f+i risk): its ligature stays in Turkish.
/// The test sheet shows it; a new font version that adds the feature breaks this test.
#[test]
fn a_font_without_turkish_locl_keeps_its_ligature() {
    assert_eq!(ids(NEWSREADER, &setting("fi")).len(), 1);
}

#[test]
fn a_missing_glyph_is_refused_by_name() {
    // Bodoni Moda has no Turkish lira sign (`fonts/INDEX.md`).
    let err = set(&font(BODONI.0, BODONI.1), &setting("12 ₺")).unwrap_err();
    assert_eq!(err.code, TextCode::MissingGlyph);
    assert!(err.message.contains("U+20BA"), "{}", err.message);
}

#[test]
fn a_weight_outside_the_axis_is_refused_not_faked() {
    // Bodoni Moda's wght runs 400–900.
    let s = Setting {
        weight: 300,
        ..setting("Ağaç")
    };
    let err = set(&font(BODONI.0, BODONI.1), &s).unwrap_err();
    assert_eq!(err.code, TextCode::Weight);
}

#[test]
fn right_to_left_text_is_refused() {
    let err = set(&font(BODONI.0, BODONI.1), &setting("שלום")).unwrap_err();
    assert_eq!(err.code, TextCode::Direction);
}

#[test]
fn a_font_that_does_not_parse_is_refused() {
    let err = set(b"not a font", &setting("a")).unwrap_err();
    assert_eq!(err.code, TextCode::Font);
}

/// Every axis is set: `wght` from the style, `opsz` from the output size clamped to the
/// font's range, the font's own axes at its default (Fraunces: SOFT 0, WONK 1).
#[test]
fn every_axis_is_set_explicitly() {
    let s = Setting {
        weight: 600,
        optical_px: 300.0,
        ..setting("Ağaç")
    };
    let axes = sets(FRAUNCES, &s).axes;
    let want: Vec<(String, f32)> = [
        ("opsz", 144.0),
        ("SOFT", 0.0),
        ("wght", 600.0),
        ("WONK", 1.0),
    ]
    .iter()
    .map(|&(t, v)| (t.to_owned(), v))
    .collect();
    assert_eq!(axes, want);
    let small = Setting {
        optical_px: 4.0,
        ..s
    };
    assert_eq!(sets(FRAUNCES, &small).axes[0], ("opsz".to_owned(), 9.0));
}

#[test]
fn the_same_setting_gives_the_same_block() {
    let s = setting("Pijamalı hasta yağız şoföre çabucak güvendi.\nİSTANBUL");
    assert_eq!(sets(FRAUNCES, &s), sets(FRAUNCES, &s));
}
