//! The expected solutions of `spec/ornekler/README.md`, every anchor time and frame index.

use atelier_doc::{PropValue, Text, Time, Timing};
use atelier_solver::solve;

use crate::common::{FPS30, FPS60, at, example, r, span};

#[test]
fn ornek_01_single_title() {
    let s = solve(&example("01-tek-baslik")).unwrap();
    let both = |f60, f30| [(FPS60, f60), (FPS30, f30)];
    at(&s, "title.start", r(0, 1), &both(0, 0));
    at(&s, "title.enter.start", r(0, 1), &both(0, 0));
    at(&s, "title.enter.end", r(500, 1), &both(30, 15));
    at(&s, "title.exit.start", r(2200, 1), &both(132, 66));
    for a in ["title.exit.end", "title.end", "s1.end", "film.end"] {
        at(&s, a, r(2500, 1), &both(150, 75));
    }
    // The explicit hold, above the hard (1400) and warning (1647.06) reading thresholds.
    assert_eq!(span(&s, "title.enter.end", "title.exit.start"), r(1700, 1));
}

#[test]
fn ornek_01_without_the_hold_sits_on_the_hard_threshold() {
    let mut doc = example("01-tek-baslik");
    doc.constraints.clear();
    let s = solve(&doc).unwrap();
    // 28 characters × 50 ms.
    assert_eq!(span(&s, "title.enter.end", "title.exit.start"), r(1400, 1));
}

#[test]
fn ornek_02_card_after_title() {
    let s = solve(&example("02-kart-basliktan-sonra")).unwrap();
    let both = |f60, f30| [(FPS60, f60), (FPS30, f30)];
    at(&s, "title.start", r(0, 1), &both(0, 0));
    at(&s, "card.start", r(380, 1), &both(23, 11));
    at(&s, "card.enter.start", r(380, 1), &both(23, 11));
    at(&s, "title.enter.end", r(500, 1), &both(30, 15));
    at(&s, "card.enter.end", r(880, 1), &both(53, 26));
    at(&s, "title.exit.start", r(3700, 1), &both(222, 111));
    at(&s, "card.exit.start", r(3700, 1), &both(222, 111));
    at(&s, "s1.end", r(4000, 1), &both(240, 120));
    at(&s, "s2.start", r(4000, 1), &both(240, 120));
    at(&s, "closing.enter.end", r(4600, 1), &both(276, 138));
    at(&s, "closing.exit.start", r(7700, 1), &both(462, 231));
    at(&s, "s2.end", r(8000, 1), &both(480, 240));
    at(&s, "film.end", r(8000, 1), &both(480, 240));

    // The content ends at 2730; the cut waits for the downbeat.
    let snap = &s.snaps()[0];
    assert_eq!(snap.constraint.as_str(), "cut_on_downbeat");
    let tpm = s.ticks_per_ms();
    assert_eq!((snap.natural, snap.placed), (2730 * tpm, 4000 * tpm));

    for (layer, window) in [("title", 3200), ("card", 2820), ("closing", 3100)] {
        let w = span(
            &s,
            &format!("{layer}.enter.end"),
            &format!("{layer}.exit.start"),
        );
        assert_eq!(w, r(window, 1), "{layer}");
    }
}

#[test]
fn ornek_02_resolves_at_100_bpm() {
    let mut doc = example("02-kart-basliktan-sonra");
    let Some(atelier_doc::Node::Film(film)) = doc.nodes.get_mut("film") else {
        unreachable!()
    };
    film.tempo.as_mut().unwrap().bpm_milli = 100_000;
    let s = solve(&doc).unwrap();
    at(&s, "s2.start", r(4800, 1), &[(FPS60, 288)]);
    at(&s, "film.end", r(9600, 1), &[(FPS60, 576)]);
    // Still eight beats.
    assert_eq!(span(&s, "s2.start", "s2.end"), r(4800, 1));
}

#[test]
fn ornek_02_resolves_with_a_longer_card() {
    let mut doc = example("02-kart-basliktan-sonra");
    let Some(atelier_doc::Node::Layer(card)) = doc.nodes.get_mut("card") else {
        unreachable!()
    };
    let text = "Anahtar kareler artık çözücüden geliyor ve her şey yeniden akar";
    assert_eq!(text.chars().count(), 63);
    card.props.insert(
        atelier_doc::Id::new("text").unwrap(),
        PropValue::Text(Text::new(text).unwrap()),
    );
    let s = solve(&doc).unwrap();
    let tpm = s.ticks_per_ms();
    assert_eq!(s.snaps()[0].natural, 4330 * tpm);
    at(&s, "s2.start", r(6000, 1), &[(FPS60, 360)]);
    at(&s, "film.end", r(10_000, 1), &[(FPS60, 600)]);
}

#[test]
fn ornek_03_m2() {
    let s = solve(&example("03-m2-0001-54-67")).unwrap();
    let f = |n| [(FPS60, n)];
    at(&s, "s17_words.start", r(0, 1), &f(0));
    at(&s, "s17_words.swap_out.end", r(2000, 3), &f(40));
    at(&s, "s17_words.swap_in.start", r(2000, 3), &f(40));
    at(&s, "s17_iris.close.start", r(10_000, 3), &f(200));
    at(&s, "s18.start", r(10_810, 3), &f(216));
    at(&s, "s18_mark.push.start", r(11_890, 3), &f(238));
    at(&s, "s18_mark.cover.start", r(15_100, 3), &f(302));
    at(&s, "s19.start", r(16_000, 3), &f(320));
    at(&s, "s19_line.exit.start", r(24_650, 3), &f(493));
    at(&s, "s20.start", r(26_000, 3), &f(520));
    at(&s, "s20_blackout.start", r(10_000, 1), &f(600));
    at(&s, "film.end", r(13_000, 1), &f(780));

    // Words 3, 4, 5 at start + 2, 3, 4 beats: 80, 120, 160 frames.
    let tpm = s.ticks_per_ms();
    let start = s.ticks("s17_words.start").unwrap();
    for (k, frame) in [(2, 80), (3, 120), (4, 160)] {
        let t = start + k * atelier_solver::TICKS_PER_BEAT;
        assert_eq!(atelier_solver::frame(t, tpm, FPS60), Some(frame));
    }

    // The snaps in the order they were placed: before → after.
    let snaps: Vec<_> = s
        .snaps()
        .iter()
        .map(|p| {
            (
                p.constraint.as_str(),
                atelier_solver::ms(p.natural, tpm).unwrap(),
                atelier_solver::ms(p.placed, tpm).unwrap(),
            )
        })
        .collect();
    assert_eq!(
        snaps,
        [
            ("words_on_beat", r(0, 1), r(0, 1)),
            ("iris_on_beat", r(10_000, 3), r(10_000, 3)),
            ("prove_on_downbeat", r(15_490, 3), r(16_000, 3)),
            ("blackout_on_beat", r(29_600, 3), r(10_000, 1)),
        ]
    );

    // Reading windows.
    assert_eq!(span(&s, "s17_label.start", "s17_label.end"), r(10_810, 3));
    assert_eq!(
        span(&s, "s18_line.enter.end", "s18_line.exit.start"),
        r(1070, 1)
    );
    assert_eq!(
        span(&s, "s19_line.enter.end", "s19_line.exit.start"),
        r(6850, 3)
    );
    assert_eq!(
        span(&s, "s20_wordmark.enter.end", "s20_wordmark.end"),
        r(11_200, 3)
    );
}

#[test]
fn ornek_05_pin() {
    let s = solve(&example("05-elle-sabitleme")).unwrap();
    let f = |n| [(FPS60, n)];
    at(&s, "title.enter.end", r(500, 1), &f(30));
    at(&s, "title.exit.start", r(1700, 1), &f(102));
    at(&s, "title.exit.end", r(2000, 1), &f(120));
    at(&s, "hero.start", r(2000, 1), &f(120));
    for a in ["hero.end", "s1.end", "film.end"] {
        at(&s, a, r(3500, 1), &f(210));
    }
    let tpm = s.ticks_per_ms();
    assert_eq!(s.keyframe("hero", "scale_from"), Some(2000 * tpm));
    assert_eq!(s.keyframe("hero", "scale_to"), Some(2400 * tpm));
    assert_eq!(s.keyframe_frame("hero", "scale_to", FPS60), Some(144));
}

#[test]
fn ornek_05_without_the_pin_ends_the_line_at_1350() {
    let mut doc = example("05-elle-sabitleme");
    doc.constraints.retain(|id, _| id.as_str() != "hero_lands");
    let s = solve(&doc).unwrap();
    // 500 + 550 (11 characters) + 300.
    at(&s, "title.exit.end", r(1350, 1), &[]);
}

#[test]
fn a_fixed_scene_in_beats_keeps_its_beats() {
    let doc = example("03-m2-0001-54-67");
    let Some(Timing::Fixed(fixed)) = doc.nodes.get("s20").map(atelier_doc::Node::timing) else {
        unreachable!()
    };
    assert_eq!(fixed.duration, Time::beats(13, 2));
    let s = solve(&doc).unwrap();
    // 6.5 beats at 90 BPM.
    assert_eq!(span(&s, "s20.start", "s20.end"), r(13_000, 3));
}

#[test]
fn ornek_06_data_table() {
    let s = solve(&example("06-veri-tablosu")).unwrap();
    let f = |n| [(FPS60, n)];
    at(&s, "title.enter.start", r(0, 1), &f(0));
    at(&s, "title.enter.end", r(500, 1), &f(30));
    // Rows 240 ms after the title, then a 120 ms stagger; instants quantize, not durations.
    at(&s, "row1.enter.start", r(240, 1), &f(14));
    at(&s, "row2.enter.start", r(360, 1), &f(22));
    at(&s, "row3.enter.start", r(480, 1), &f(29));
    at(&s, "row3.enter.end", r(980, 1), &f(59));
    // The hold of the longest row decides the common exit: 860 + 2200.
    for layer in ["title", "row1", "row2", "row3"] {
        at(&s, &format!("{layer}.exit.start"), r(3060, 1), &f(184));
    }
    for a in ["title.end", "s1.end", "film.end"] {
        at(&s, a, r(3360, 1), &f(202));
    }
    for (layer, window) in [
        ("title", 2560),
        ("row1", 2320),
        ("row2", 2200),
        ("row3", 2080),
    ] {
        let w = span(
            &s,
            &format!("{layer}.enter.end"),
            &format!("{layer}.exit.start"),
        );
        assert_eq!(w, r(window, 1), "{layer}");
    }
    // No spatial constraint: no spatial values.
    assert_eq!(s.space_anchors().count(), 0);
}

#[test]
fn ornek_07_space() {
    let s = solve(&example("07-uzamsal")).unwrap();
    let px = |a: &str| s.px(a).unwrap_or_else(|| panic!("{a}"));
    // Placed: the title on the centre, the block 60 px above the middle; the mark on the
    // title-safe corner, its 160 px shape's centre 80 px inside.
    assert_eq!(px("title.x"), r(960, 1));
    assert_eq!(px("title.y"), r(480, 1));
    assert_eq!(px("subtitle.x"), r(960, 1));
    assert_eq!(px("mark.x"), r(1744, 1));
    assert_eq!(px("mark.y"), r(946, 1));
    // Pushed: the subtitle from 560 to 120 below the title; the label from 40 into the safe area.
    assert_eq!(px("subtitle.y"), r(600, 1));
    assert_eq!(px("label.x"), r(96, 1));
    // Written: the label's y is inside the safe area already.
    assert_eq!(px("label.y"), r(120, 1));
    assert_eq!(px("film.safe_right"), r(1824, 1));
    assert_eq!(px("film.safe_bottom"), r(1026, 1));
    // Time is untouched by space.
    for a in ["title.end", "s1.end", "film.end"] {
        at(&s, a, r(1000, 1), &[(FPS60, 60)]);
    }
}

#[test]
fn ornek_07_resolves_on_a_vertical_canvas() {
    let mut doc = example("07-uzamsal");
    let Some(atelier_doc::Node::Film(film)) = doc.nodes.get_mut("film") else {
        unreachable!()
    };
    film.canvas = atelier_doc::Canvas {
        width_px: 1080,
        height_px: 1920,
    };
    let s = solve(&doc).unwrap();
    let px = |a: &str| s.px(a).unwrap();
    assert_eq!(px("title.x"), r(540, 1));
    assert_eq!(px("title.y"), r(900, 1));
    assert_eq!(px("subtitle.y"), r(1020, 1));
    assert_eq!(px("mark.x"), r(946, 1));
    assert_eq!(px("mark.y"), r(1744, 1));
    assert_eq!(px("label.x"), r(54, 1));
    assert_eq!(px("label.y"), r(120, 1));
}

#[test]
fn ornek_07_safe_area_is_exact_on_an_odd_canvas() {
    let mut doc = example("07-uzamsal");
    let Some(atelier_doc::Node::Film(film)) = doc.nodes.get_mut("film") else {
        unreachable!()
    };
    film.canvas.width_px = 1366;
    let s = solve(&doc).unwrap();
    // 1366 / 20 = 68.3 px, above the written 40.
    assert_eq!(s.px("label.x"), Some(r(683, 10)));
    assert_eq!(s.px("title.x"), Some(r(683, 1)));
    // 1366 − 68.3 − 80.
    assert_eq!(s.px("mark.x"), Some(r(12_177, 10)));
}

/// Example 08 (schema 3): the camera's keyframes on the film's span, the cut's arrival and the
/// cut at one instant, and its scene on its own fixed length.
#[test]
fn ornek_08_camera() {
    let s = solve(&example("08-kamera")).unwrap();
    let both = |f60, f30| [(FPS60, f60), (FPS30, f30)];
    at(&s, "s1.start", r(0, 1), &both(0, 0));
    at(&s, "film.end", r(3000, 1), &both(180, 90));
    let tpm = s.ticks_per_ms();
    for (k, ms, f60) in [
        ("x_hold", 1100, 66),
        ("x_into", 1500, 90),
        ("x_cut", 1500, 90),
        ("y_hold", 1100, 66),
        ("y_into", 1500, 90),
        ("y_cut", 1500, 90),
        ("zoom_hold", 2400, 144),
        ("zoom_out", 2683, 161),
    ] {
        assert_eq!(s.camera_keyframe(k), Some(i128::from(ms) * tpm), "{k}");
        assert_eq!(s.camera_keyframe_frame(k, FPS60), Some(f60), "{k}");
    }
    assert_eq!(s.camera_keyframe("nothing"), None);
}

/// Schema 1 and 2 documents open at schema 3 after the migration (`spec/05` §3.4) and solve
/// the same: the version byte is the only change, and nothing reads it.
#[test]
fn every_example_solves_the_same_at_schema_3() {
    for name in [
        "01-tek-baslik",
        "02-kart-basliktan-sonra",
        "03-m2-0001-54-67",
        "05-elle-sabitleme",
        "06-veri-tablosu",
        "07-uzamsal",
    ] {
        let doc = example(name);
        let mut migrated = doc.clone();
        migrated.schema = 3;
        assert_eq!(solve(&migrated).unwrap(), solve(&doc).unwrap(), "{name}");
    }
    // 04 does not solve, at either version, with the same report.
    let doc = example("04-celiski");
    let mut migrated = doc.clone();
    migrated.schema = 3;
    assert_eq!(solve(&migrated).unwrap_err(), solve(&doc).unwrap_err());
}
