//! The A1.4 linters against `spec/ornekler/` and hand-made slop.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use atelier_doc::{Document, parse_document};
use atelier_perception::{Level, lint};

fn example(name: &str) -> String {
    let path = format!(
        "{}/../../spec/ornekler/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Example 01 with its `spring.smooth` token replaced by `token`, written as JSON.
fn with_spring(id: &str, token: &str) -> Document {
    let one = example("01-tek-baslik");
    let old = r#""spring.smooth": {"#;
    let at = one.find(old).unwrap();
    let end = at + one[at..].find('}').unwrap() + 1;
    let text = format!(
        "{}\"spring.smooth\": {{ \"kind\": \"spring\", \"duration_ms\": 500, \"bounce_milli\": 0, \"source\": \"atelier.motion@1\" }}, \"{id}\": {token}{}",
        &one[..at],
        &one[end..]
    );
    parse_document(text.as_bytes()).unwrap_or_else(|e| panic!("{e}"))
}

fn rules(doc: &Document) -> Vec<(&'static str, String)> {
    lint(doc).into_iter().map(|f| (f.rule, f.path)).collect()
}

#[test]
fn the_examples_are_clean() {
    for name in [
        "01-tek-baslik",
        "02-kart-basliktan-sonra",
        "03-m2-0001-54-67",
        "04-celiski",
        "05-elle-sabitleme",
    ] {
        let doc = parse_document(example(name).as_bytes()).unwrap();
        assert_eq!(lint(&doc), vec![], "{name}");
    }
}

/// HRK-10: the frameworks' default spring, under any name and any source.
#[test]
fn the_default_spring_is_rejected() {
    let doc = with_spring(
        "spring.default",
        r#"{ "kind": "spring", "duration_ms": 628, "bounce_milli": 500, "source": "document" }"#,
    );
    let findings = lint(&doc);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "HRK-10");
    assert_eq!(findings[0].level, Level::Error);
    assert_eq!(findings[0].path, "tokens/spring.default");
    // One millisecond off is no longer the framework's spring; HRK-08 (A3.2) judges its bounce.
    let near = with_spring(
        "spring.default",
        r#"{ "kind": "spring", "duration_ms": 629, "bounce_milli": 500, "source": "document" }"#,
    );
    assert_eq!(rules(&near), []);
}

/// A token that claims the library but is not the library's (`spec/02` §7): someone wrote a
/// bouncing spring and called it `spring.calm`.
#[test]
fn a_fake_library_token_is_rejected() {
    let fake = with_spring(
        "spring.calm",
        r#"{ "kind": "spring", "duration_ms": 550, "bounce_milli": 300, "source": "atelier.motion@1" }"#,
    );
    assert_eq!(
        rules(&fake),
        [("library_token", "tokens/spring.calm".into())]
    );
    let real = with_spring(
        "spring.calm",
        r#"{ "kind": "spring", "duration_ms": 550, "bounce_milli": 0, "source": "atelier.motion@1" }"#,
    );
    assert_eq!(rules(&real), []);
    // `@2` holds `@1`'s tokens with the same values (ADR 0096).
    let later = with_spring(
        "spring.calm",
        r#"{ "kind": "spring", "duration_ms": 550, "bounce_milli": 0, "source": "atelier.motion@2" }"#,
    );
    assert_eq!(rules(&later), []);
    // A name the library does not have, a version not published, a malformed claim.
    for (id, source) in [
        ("spring.lively", "atelier.motion@1"),
        ("spring.calm", "atelier.motion@3"),
        ("spring.calm", "atelier.motion"),
    ] {
        let doc = with_spring(
            id,
            &format!(
                r#"{{ "kind": "spring", "duration_ms": 550, "bounce_milli": 0, "source": "{source}" }}"#
            ),
        );
        assert_eq!(
            rules(&doc),
            [("library_token", format!("tokens/{id}/source"))],
            "{id} from {source}"
        );
    }
    // The default spring under a library name breaks both rules.
    let both = with_spring(
        "spring.calm",
        r#"{ "kind": "spring", "duration_ms": 628, "bounce_milli": 500, "source": "atelier.motion@1" }"#,
    );
    assert_eq!(
        rules(&both),
        [
            ("HRK-10", "tokens/spring.calm".into()),
            ("library_token", "tokens/spring.calm".into())
        ]
    );
}

/// Example 01 with `old` replaced by `new` once.
fn edited(old: &str, new: &str) -> Document {
    let one = example("01-tek-baslik");
    assert!(one.contains(old), "{old}");
    parse_document(one.replacen(old, new, 1).as_bytes()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// HRK-22: under 30 frames a second.
#[test]
fn the_frame_rate_is_at_least_thirty() {
    let doc = edited(
        r#""fps": { "num": 60, "den": 1 }"#,
        r#""fps": { "num": 24, "den": 1 }"#,
    );
    assert_eq!(rules(&doc), [("HRK-22", "nodes/film/fps".into())]);
    assert_eq!(lint(&doc)[0].level, Level::Error);
    let thirty = edited(
        r#""fps": { "num": 60, "den": 1 }"#,
        r#""fps": { "num": 30, "den": 1 }"#,
    );
    assert_eq!(rules(&thirty), []);
}

/// HRK-20: a cause with no word in it.
#[test]
fn a_cause_says_something() {
    let one = example("01-tek-baslik");
    let at = one.find(r#""cause": ""#).unwrap() + r#""cause": ""#.len();
    let end = at + one[at..].find('"').unwrap();
    let text = format!("{}…{}", &one[..at], &one[end..]);
    let doc = parse_document(text.as_bytes()).unwrap();
    let found = rules(&doc);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, "HRK-20");
    assert!(found[0].1.ends_with("/cause"), "{}", found[0].1);
}

/// TYP-06: read text under 4 % of the frame's height warns, under 2.5 % is an error.
#[test]
fn read_type_is_large_enough() {
    // 4 % of 1080 is 43.2 px: 44 passes, 43 warns.
    let size = |px: i64| edited(r#""size_px": 96"#, &format!(r#""size_px": {px}"#));
    assert_eq!(rules(&size(44)), []);
    let small = lint(&size(43));
    assert_eq!((small[0].rule, small[0].level), ("TYP-06", Level::Warning));
    let tiny = lint(&size(26));
    assert_eq!((tiny[0].rule, tiny[0].level), ("TYP-06", Level::Error));
    assert!(tiny[0].path.ends_with("/props/style"));
}

/// GRS-16: a text that states an impossible time or date.
#[test]
fn a_text_states_no_impossible_time() {
    let doc = edited("Dokunulmayan piksel değişmez", "Jun 11 2024, 23:10 AM");
    let found = lint(&doc);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].rule, found[0].level), ("GRS-16", Level::Error));
    assert!(found[0].path.ends_with("/props/text"));
    assert_eq!(
        rules(&edited(
            "Dokunulmayan piksel değişmez",
            "Jun 11 2024, 11:10 PM"
        )),
        []
    );
}

/// ADR 0041 §5: in 8-bit H.264 the paper moves ΔE2000 0.85 and the ink 0.76; a saturated blue
/// stays (0.07).
#[test]
fn h264_warns_of_brand_colours_that_move() {
    let doc = parse_document(example("01-tek-baslik").as_bytes()).unwrap();
    let found = lint::h264(&doc);
    let paths: Vec<&str> = found.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["tokens/color.ink/srgb", "tokens/color.paper/srgb"]);
    assert!(
        found
            .iter()
            .all(|f| f.level == Level::Warning && f.rule == "h264_brand_color")
    );
    assert!(found[1].detail.contains("#f2eee8"), "{}", found[1].detail);
    let blue = edited(r##""srgb": "#f2efe8""##, r##""srgb": "#2f4bd8""##);
    let found = lint::h264(&blue);
    assert_eq!(found.len(), 1, "{found:?}");
}

/// TYP-10: a provided font needs a licence record; Apple's families never pass.
#[test]
fn a_font_needs_a_licence_record() {
    use atelier_doc::ContentHash;
    use atelier_perception::lint::{FontRecord, licenses};
    let hash = "0".repeat(64);
    let doc = edited(
        r#""kind": "font","#,
        &format!(r#""kind": "font", "hash": "{hash}","#),
    );
    let record = |family: &str, license: Option<&str>| FontRecord {
        hash: ContentHash::new(hash.clone()).unwrap(),
        family: family.to_owned(),
        license: license.map(str::to_owned),
    };
    assert_eq!(licenses(&doc, &[record("Fraunces", Some("OFL-1.1"))]), []);
    for records in [
        vec![],
        vec![record("Fraunces", None)],
        vec![record("SF Pro Display", Some("Apple"))],
    ] {
        let found = licenses(&doc, &records);
        assert_eq!(found.len(), 1, "{records:?}");
        assert_eq!((found[0].rule, found[0].level), ("TYP-10", Level::Error));
    }
    // Asked for but not provided: nothing to license yet.
    let asked = parse_document(example("01-tek-baslik").as_bytes()).unwrap();
    assert_eq!(licenses(&asked, &[]), []);
}

/// SRK-01: a shot after the first comes in bonded; unbonded more than 30 % of the time is a
/// slide show (A4.2's finding 9: three films were born with no transition at all).
#[test]
fn shots_come_in_bonded() {
    let two = example("02-kart-basliktan-sonra");
    assert_eq!(rules(&parse_document(two.as_bytes()).unwrap()), []);
    // The match cut taken away: one transition of one, unbonded (`none` carries no `via`).
    let cut = two
        .replacen(r#""bond": "match_cut","#, r#""bond": "none","#, 1)
        .replacen(r#""via": "closing","#, "", 1);
    let doc = parse_document(cut.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    let found = lint(&doc);
    assert_eq!(
        found
            .iter()
            .map(|f| (f.rule, f.level, f.path.as_str()))
            .collect::<Vec<_>>(),
        [
            ("SRK-01", Level::Error, "nodes/film"),
            ("SRK-01", Level::Warning, "nodes/s2/transition_in"),
        ]
    );
    // No transition written at all, as the brain's three films were born: the same.
    let mut value = atelier_doc::parse(two.as_bytes()).unwrap();
    if let atelier_doc::Value::Object(root) = &mut value
        && let Some(atelier_doc::Value::Object(nodes)) = root.get_mut("nodes")
        && let Some(atelier_doc::Value::Object(s2)) = nodes.get_mut("s2")
    {
        s2.remove("transition_in");
    }
    let bare = parse_document(&atelier_doc::encode(&value)).unwrap();
    assert_eq!(lint(&bare).len(), 2);
    // Example 03 bonds every one of its three transitions.
    assert_eq!(
        rules(&parse_document(example("03-m2-0001-54-67").as_bytes()).unwrap()),
        []
    );
}
