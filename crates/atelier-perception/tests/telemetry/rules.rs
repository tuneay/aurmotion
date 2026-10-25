//! The L1 rules and the analyzer's checks on telemetry: each with a film that passes and a film
//! that fails, the numbers known in advance.

use atelier_perception::agent::Level;
use atelier_perception::analyze::analyze;
use atelier_perception::rules::check;

use crate::common::{film, key, mark, measured, none, of, real, rules, solid, text, travel};

/// A scene that plays its children one after another.
fn sequence(id: &str, children: &str) -> String {
    format!(
        r#""{id}": {{
      "kind": "scene", "parent": "film", "order": "s{id}", "intent": "Sırayla",
      "product_truth": "Test", "timing": {{ "mode": "hug" }}, "arrange": "sequence"
    }},{children}"#
    )
}

/// A group under the film: its members move as one.
fn group(id: &str, children: &str) -> String {
    format!(
        r#""{id}": {{
      "kind": "group", "parent": "film", "order": "g{id}", "timing": {{ "mode": "hug" }},
      "arrange": "parallel"
    }},{children}"#
    )
}

#[test]
fn typ_01_a_read_text_is_held_long_enough() {
    // 24 characters: under 24 / 17 s = 1411.76 ms warns, under 24 / 20 s = 1200 ms is an error.
    let short = film(&text(
        "title",
        1300,
        "Zamanı kurallar belirler",
        (960, 540),
        "color.ink",
        "",
    ));
    let (_, _, c) = measured(&short);
    let found = of(&c, "TYP-01");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Level::Warning);
    assert_eq!(
        (found[0].measured.value.num, found[0].measured.value.den),
        (1300, 1)
    );
    assert_eq!(
        found[0]
            .expected
            .as_ref()
            .map(|e| (e.value.num, e.value.den)),
        Some((24_000, 17))
    );
    let long = film(&text(
        "title",
        2000,
        "Zamanı kurallar belirler",
        (960, 540),
        "color.ink",
        "",
    ));
    none(&measured(&long).2, "TYP-01");
    // The solver already holds a read text for characters / 20 s (R10); a fade that keeps it
    // under 90 % opacity for most of that window is the error.
    let (mut t, _, _) = measured(&short);
    let title = t
        .elements
        .iter_mut()
        .find(|e| e.id.as_str() == "title")
        .unwrap();
    for s in title.track.as_mut().unwrap().iter_mut().take(20) {
        s.opacity = 0.5;
    }
    let c = check(&t, &analyze(&t));
    let found = of(&c, "TYP-01");
    assert_eq!(found[0].level, Level::Error);
    // Held from frame 20 to the window's end at 39: 19 frames, 633.33 ms.
    assert_eq!(
        (found[0].measured.value.num, found[0].measured.value.den),
        (1900, 3)
    );
}

#[test]
fn typ_07_text_contrasts_with_what_lies_under_it() {
    // Mist on paper: 1.15 : 1.
    let faint = film(&text("title", 2000, "Zaman", (960, 540), "color.mist", ""));
    let found = of(&measured(&faint).2, "TYP-07")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Level::Error);
    assert_eq!(found[0].measured.value.num, 1146);
    // Ink on paper: 16.2 : 1, APCA Lc 95.7.
    let dark = film(&text("title", 2000, "Zaman", (960, 540), "color.ink", ""));
    none(&measured(&dark).2, "TYP-07");
    // Grey over a black fill: WCAG passes at 5.32 : 1, APCA's Lc 34.8 is under a heading's 45.
    let grey = film(
        &[
            solid("night", "film", "a", 2000, "color.night", ""),
            text("title", 2000, "Zaman", (960, 540), "color.grey", ""),
        ]
        .join(","),
    );
    let found = of(&measured(&grey).2, "TYP-07")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].level, found[0].measured.what.as_str()),
        (Level::Warning, "apca_lc")
    );
    assert_eq!(found[0].measured.value.num, 34_764);
    // Over a mark the backdrop is pixels: named, not guessed.
    let over_mark = film(
        &[
            mark("card", "film", 2000, (960, 540, 800), ""),
            text("title", 2000, "Zaman", (960, 540), "color.day", ""),
        ]
        .join(","),
    );
    let c = measured(&over_mark).2;
    none(&c, "TYP-07");
    let named = of(&c, "unmeasured");
    assert_eq!(named.len(), 1);
    assert_eq!(
        named[0]
            .elements
            .iter()
            .map(atelier_doc::Id::as_str)
            .collect::<Vec<_>>(),
        ["title", "card"]
    );
}

#[test]
fn grs_12_text_stays_inside_title_safe() {
    // Centred at x = 100, the text's ink reaches far past the 96 px title-safe inset.
    let edge = film(&text(
        "title",
        2000,
        "Zaman kuraldan",
        (100, 540),
        "color.ink",
        "",
    ));
    let found = of(&measured(&edge).2, "GRS-12")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Level::Error);
    let outside = real(found[0].measured.value);
    assert!(outside > 96.0, "{outside}");
    let centred = film(&text(
        "title",
        2000,
        "Zaman kuraldan",
        (960, 540),
        "color.ink",
        "",
    ));
    none(&measured(&centred).2, "GRS-12");
    // A mark at rest 40 px from the edge: 27 px past action safe (67.2 px), a warning.
    let logo = film(&mark("logo", "film", 2000, (100, 540, 120), ""));
    let found = of(&measured(&logo).2, "GRS-12")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Level::Warning);
    assert_eq!(
        (found[0].measured.value.num, found[0].measured.value.den),
        (136, 5)
    );
    let inside = film(&mark("logo", "film", 2000, (960, 540, 120), ""));
    none(&measured(&inside).2, "GRS-12");
}

#[test]
fn grs_14_no_more_than_three_flashes_a_second() {
    // Black and white fills every 100 ms for two seconds: ten transitions, five flashes, in
    // any second.
    let fills = |ms: i64| {
        (0..20)
            .map(|i| {
                let color = if i % 2 == 0 {
                    "color.night"
                } else {
                    "color.day"
                };
                let order = char::from(b'a' + u8::try_from(i).unwrap()).to_string();
                solid(&format!("f{i}"), "strobe", &order, ms, color, "")
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let fast = film(&sequence("strobe", &fills(100)));
    let found = of(&measured(&fast).2, "GRS-14")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].level, found[0].measured.value.num),
        (Level::Error, 5)
    );
    let slow = film(&sequence("strobe", &fills(500)));
    none(&measured(&slow).2, "GRS-14");
}

#[test]
fn hrk_01_no_more_than_three_independent_starts_on_a_frame() {
    // 200 px is 9 % of the diagonal: each start counts.
    let marks = |n: usize| {
        (0..n)
            .map(|i| {
                let id = format!("m{i}");
                let y = 200 + 150 * i64::try_from(i).unwrap();
                mark(
                    &id,
                    "film",
                    2000,
                    (400, y, 60),
                    &travel(&id, "x", (0, 400), (600, 600), "ease.glide"),
                )
            })
            .collect::<Vec<_>>()
    };
    let four = film(&marks(4).join(","));
    let found = of(&measured(&four).2, "HRK-01")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].level, found[0].measured.value.num),
        (Level::Error, 4)
    );
    assert_eq!(found[0].elements.len(), 4);
    let three = film(&marks(3).join(","));
    none(&measured(&three).2, "HRK-01");
    // One group's members count once: the group and two more make three.
    let grouped: Vec<String> = marks(4)
        .into_iter()
        .enumerate()
        .map(|(i, m)| {
            if i < 2 {
                m.replace(r#""parent": "film""#, r#""parent": "pair""#)
            } else {
                m
            }
        })
        .collect();
    let one_group = film(&group("pair", &grouped.join(",")));
    none(&measured(&one_group).2, "HRK-01");
}

#[test]
fn hrk_04_an_even_stagger_reads_mechanical() {
    let items = |ms: [i64; 4]| {
        ms.iter()
            .enumerate()
            .map(|(i, &d)| {
                let order = char::from(b'a' + u8::try_from(i).unwrap());
                let own = char::from(b'a' + u8::try_from(i).unwrap());
                mark(&format!("m{i}"), "list", d, (960, 540, 120), "").replace(
                    &format!(r#""order": "m{own}""#),
                    &format!(r#""order": "{order}""#),
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let even = film(&sequence("list", &items([200, 200, 200, 200])));
    let found = of(&measured(&even).2, "HRK-04")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].level, found[0].measured.value.num),
        (Level::Warning, 0)
    );
    let uneven = film(&sequence("list", &items([150, 250, 400, 200])));
    none(&measured(&uneven).2, "HRK-04");
}

#[test]
fn hrk_06_spatial_motion_eases() {
    let linear = film(&mark(
        "m",
        "film",
        2000,
        (400, 540, 60),
        &travel("m", "x", (0, 400), (1000, 600), "ease.even"),
    ));
    let found = of(&measured(&linear).2, "HRK-06")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Level::Warning);
    let eased = film(&mark(
        "m",
        "film",
        2000,
        (400, 540, 60),
        &travel("m", "x", (0, 400), (600, 600), "ease.glide"),
    ));
    none(&measured(&eased).2, "HRK-06");
}

#[test]
fn hrk_14_speed_hands_over_without_a_jump() {
    // Linear into a hold: 6.67 px a frame, then nothing; a stop without slowing.
    let stop = film(&mark(
        "m",
        "film",
        2000,
        (400, 540, 60),
        &travel("m", "x", (0, 400), (1000, 600), "ease.even"),
    ));
    let found = of(&measured(&stop).2, "HRK-14")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert!(
        found[0]
            .suggestion
            .text
            .as_str()
            .contains("stops without slowing")
    );
    assert_eq!(found[0].measured.value.num, 1000);
    // An ease-out settles into the hold.
    let settle = film(&mark(
        "m",
        "film",
        2000,
        (400, 540, 60),
        &travel("m", "x", (0, 400), (600, 600), "ease.glide"),
    ));
    none(&measured(&settle).2, "HRK-14");
    // Two linear segments, 6 then 18 px a frame: a jump of two thirds of the peak.
    let start = "m.start";
    let keys = [
        key("x0", "x", start, 0, r#"{ "px": 400 }"#, None),
        key(
            "x1",
            "x",
            start,
            500,
            r#"{ "px": 490 }"#,
            Some(("x0", "ease.even")),
        ),
        key(
            "x2",
            "x",
            start,
            1000,
            r#"{ "px": 760 }"#,
            Some(("x1", "ease.even")),
        ),
    ]
    .join(",");
    let jump = film(&mark("m", "film", 2000, (400, 540, 60), &keys));
    let found = of(&measured(&jump).2, "HRK-14")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].suggestion.text.as_str().contains("jumps"));
    assert_eq!(found[0].measured.value.num, 667);
}

#[test]
fn hrk_16_a_sharp_edge_strobes_past_ten_pixels_a_frame() {
    // 20 px a frame at 1080p.
    let fast = film(&mark(
        "m",
        "film",
        2000,
        (100, 540, 60),
        &travel("m", "x", (0, 100), (1000, 700), "ease.even"),
    ));
    let found = of(&measured(&fast).2, "HRK-16")
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].measured.value.num, found[0].measured.value.den),
        (20, 1)
    );
    // 5 px a frame.
    let slow = film(&mark(
        "m",
        "film",
        2000,
        (100, 540, 60),
        &travel("m", "x", (0, 100), (1000, 250), "ease.even"),
    ));
    none(&measured(&slow).2, "HRK-16");
}

#[test]
fn read_texts_do_not_collide() {
    let together = film(
        &[
            text("a", 2000, "Zaman", (960, 540), "color.ink", ""),
            text("b", 2000, "Kural", (980, 560), "color.ink", ""),
        ]
        .join(","),
    );
    let c = measured(&together).2;
    assert_eq!(
        rules(&c)
            .into_iter()
            .filter(|(r, _)| r == "collision")
            .collect::<Vec<_>>(),
        [("collision".to_owned(), vec!["a".to_owned(), "b".to_owned()])]
    );
    let apart = film(
        &[
            text("a", 2000, "Zaman", (960, 300), "color.ink", ""),
            text("b", 2000, "Kural", (960, 700), "color.ink", ""),
        ]
        .join(","),
    );
    none(&measured(&apart).2, "collision");
}

#[test]
fn typ_08_a_glyph_the_font_lacks_is_an_error() {
    // Fraunces has no Han characters; no font falls in for them.
    let doc = film(&text(
        "title",
        2000,
        "Zaman 漢",
        (960, 540),
        "color.ink",
        "",
    ));
    let c = measured(&doc).2;
    let found = of(&c, "TYP-08");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Level::Error);
    assert!(found[0].suggestion.text.as_str().contains("missing_glyph"));
    let fine = film(&text("title", 2000, "Zaman", (960, 540), "color.ink", ""));
    none(&measured(&fine).2, "TYP-08");
}
