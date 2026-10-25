//! The contract check: every example passes; every rejection code fires at its path.

use atelier_doc::{Code, PrimitiveContracts, parse_document, validate};
use atelier_motion::{Contracts, contract, contracts};

use crate::repo_file;

const EXAMPLES: [&str; 5] = [
    "01-tek-baslik",
    "02-kart-basliktan-sonra",
    "03-m2-0001-54-67",
    "04-celiski",
    "05-elle-sabitleme",
];

fn example(name: &str) -> String {
    repo_file(&format!("spec/ornekler/{name}.json"))
}

/// The issues of `text` with the first `old` replaced by `new`, as `(code, path)`.
fn issues_after(text: &str, edits: &[(&str, &str)]) -> Vec<(Code, String)> {
    let mut text = text.to_owned();
    for (old, new) in edits {
        assert!(text.contains(old), "`{old}` is not in the example");
        text = text.replacen(old, new, 1);
    }
    let doc = parse_document(text.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    Contracts
        .check(&doc)
        .into_iter()
        .map(|i| (i.code, i.path.clone()))
        .collect()
}

#[test]
fn every_example_obeys_the_contracts() {
    for name in EXAMPLES {
        let doc = parse_document(example(name).as_bytes()).unwrap();
        assert_eq!(validate(&doc), vec![], "{name}");
        assert_eq!(Contracts.check(&doc), vec![], "{name}");
    }
}

/// The six draft contracts of `spec/ornekler/README.md` are published, and the M2 example uses
/// every one of them. Beside them: `burst@1`, the first code-backed primitive (P5, ADR 0046),
/// `grain_gradient@2`, the first drawn by its shader (A3.1, ADR 0071), and A3.3's `text@2`,
/// `cursor@1` and `focus@1` (ADR 0086).
#[test]
fn the_six_drafts_are_contracts() {
    let names: Vec<&str> = contracts().map(|(id, _)| id).collect();
    assert_eq!(
        names,
        [
            "burst@1",
            "cursor@1",
            "focus@1",
            "grain_gradient@1",
            "grain_gradient@2",
            "iris@1",
            "mark@1",
            "solid@1",
            "text@1",
            "text@2",
            "word_swap@1"
        ]
    );
    let m2 = example("03-m2-0001-54-67");
    for name in [
        "grain_gradient@1",
        "iris@1",
        "mark@1",
        "solid@1",
        "text@1",
        "word_swap@1",
    ] {
        assert!(m2.contains(&format!("\"use\": \"{name}\"")), "{name}");
    }
    // A3.3 settled every draft (ADR 0086): all are defined, and @1 of the grain field points
    // to its successor.
    for (id, c) in contracts() {
        assert_eq!(c.stage, atelier_motion::Stage::Defined, "{id}");
    }
    assert_eq!(
        contract("grain_gradient@1")
            .unwrap()
            .superseded_by
            .as_ref()
            .map(atelier_doc::PrimitiveRef::as_str),
        Some("grain_gradient@2")
    );
}

#[test]
fn unknown_primitive() {
    let issues = issues_after(
        &example("01-tek-baslik"),
        &[(r#""use": "text@1""#, r#""use": "text@9""#)],
    );
    assert_eq!(issues, [(Code::UnknownPrimitive, "nodes/title/use".into())]);
}

#[test]
fn unknown_slot() {
    let one = example("01-tek-baslik");
    let issues = issues_after(&one, &[(r#""enter": {"#, r#""intro": {"#)]);
    assert_eq!(
        issues,
        [(Code::UnknownSlot, "nodes/title/motions/intro".into())]
    );
    // The slot exists but not for this role.
    let issues = issues_after(&one, &[(r#""role": "enter""#, r#""role": "standard""#)]);
    assert_eq!(
        issues,
        [(Code::UnknownSlot, "nodes/title/motions/enter/role".into())]
    );
}

/// What a case breaks, the edits that break it, and the one `prop_schema` path it gives.
type Case = (&'static str, Vec<(&'static str, &'static str)>, String);

fn check(text: &str, cases: Vec<Case>) {
    for (what, edits, path) in cases {
        let expected = [(Code::PropSchema, path)];
        assert_eq!(issues_after(text, &edits), expected, "{what}");
    }
}

#[test]
fn prop_schema_parameters() {
    let m2 = example("03-m2-0001-54-67");
    let label = "nodes/s17_label";
    let cases: Vec<Case> = vec![
        (
            "a required parameter is missing",
            vec![(r#""align": { "enum": "end" },"#, "")],
            format!("{label}/props/align"),
        ),
        (
            "a parameter the primitive does not have",
            vec![(
                r#""align": { "enum": "end" },"#,
                r#""align": { "enum": "end" }, "blur": { "px": 2 },"#,
            )],
            format!("{label}/props/blur"),
        ),
        (
            "the wrong value type",
            vec![(r#""x": { "px": 930 }"#, r#""x": { "milli": 930 }"#)],
            format!("{label}/props/x"),
        ),
        (
            "a symbol the enum does not have",
            vec![(
                r#""align": { "enum": "end" }"#,
                r#""align": { "enum": "justify" }"#,
            )],
            format!("{label}/props/align"),
        ),
        (
            "a token of the wrong kind",
            vec![(
                r#""style": { "token": "type.display" }"#,
                r#""style": { "token": "color.ink" }"#,
            )],
            format!("{label}/props/style"),
        ),
    ];
    check(&m2, cases);
}

#[test]
fn prop_schema_references_and_roles() {
    let m2 = example("03-m2-0001-54-67");
    let label = "nodes/s17_label";
    let words = "nodes/s17_words";
    let cases: Vec<Case> = vec![
        (
            "a layer of the wrong primitive",
            vec![(
                r#""bg_sync": { "node": "s17_bg" }"#,
                r#""bg_sync": { "node": "s17_label" }"#,
            )],
            format!("{words}/props/bg_sync"),
        ),
        (
            "a node that is not a layer",
            vec![(
                r#""bg_sync": { "node": "s17_bg" }"#,
                r#""bg_sync": { "node": "s17" }"#,
            )],
            format!("{words}/props/bg_sync"),
        ),
        (
            "lists that must be as long as each other",
            vec![(
                r#"{ "text": "Lottie" }"#,
                r#"{ "text": "Lottie" }, { "text": "SVG" }"#,
            )],
            format!("{words}/props/palettes"),
        ),
        (
            "a list item of the wrong type",
            vec![(r#"{ "text": "GIF" }"#, r#"{ "px": 3 }"#)],
            format!("{words}/props/words/list/3"),
        ),
        (
            "a value below its range",
            vec![(
                r#""split_after_word": { "int": 1 }"#,
                r#""split_after_word": { "int": 0 }"#,
            )],
            "nodes/s18_mark/motions/push/props/split_after_word".into(),
        ),
        (
            "a symbol without the parameter it requires",
            vec![(",\n            \"source\": { \"node\": \"s20_mark\" }", "")],
            "nodes/s20_wordmark/motions/enter/props/source".into(),
        ),
        (
            "a parameter of a symbol that is not chosen",
            vec![(
                r#""style": { "enum": "bridge_from" }"#,
                r#""style": { "enum": "reveal" }"#,
            )],
            "nodes/s20_wordmark/motions/enter/props/source".into(),
        ),
        (
            "a text role the primitive does not allow",
            vec![(r#""text_role": "read""#, r#""text_role": "none""#)],
            format!("{label}/text_role"),
        ),
        (
            "text to read on a primitive without text",
            vec![(r#""text_role": "none""#, r#""text_role": "read""#)],
            "nodes/s17_bg/text_role".into(),
        ),
    ];
    check(&m2, cases);
}

#[test]
fn keyframes_only_on_animatable_parameters() {
    let pinned = example("05-elle-sabitleme");
    let issues = issues_after(
        &pinned,
        &[(r#""property": "scale""#, r#""property": "size""#)],
    );
    // `scale_to` still names `scale_from` as its `from`; only the property is wrong.
    assert_eq!(
        issues,
        [(
            Code::PropSchema,
            "nodes/hero/keyframes/scale_from/property".into()
        )]
    );
    let issues = issues_after(
        &pinned,
        &[(r#""value": { "milli": 900 }"#, r#""value": { "px": 900 }"#)],
    );
    assert_eq!(
        issues,
        [(
            Code::PropSchema,
            "nodes/hero/keyframes/scale_from/value".into()
        )]
    );
    let issues = issues_after(
        &pinned,
        &[(r#""value": { "milli": 900 }"#, r#""value": { "milli": 0 }"#)],
    );
    assert_eq!(
        issues,
        [(
            Code::PropSchema,
            "nodes/hero/keyframes/scale_from/value".into()
        )]
    );
}

/// `word_swap@1` reads each word in a window of `every`: the window may not be shorter than the
/// longest word's hard reading time, 6 × 50 ms for "ProRes" (`spec/03` §4).
#[test]
fn reading_window() {
    let m2 = example("03-m2-0001-54-67");
    let every = r#""every": { "time": { "beats": 1, "div": 1 } }"#;
    let path = "nodes/s17_words/props/every".to_owned();
    // A quarter beat at 90 BPM is 166.67 ms.
    let quarter = r#""every": { "time": { "beats": 1, "div": 4 } }"#;
    assert_eq!(
        issues_after(&m2, &[(every, quarter)]),
        [(Code::ReadingWindow, path.clone())]
    );
    assert_eq!(
        issues_after(&m2, &[(every, r#""every": { "time": { "ms": 299 } }"#)]),
        [(Code::ReadingWindow, path)]
    );
    assert_eq!(
        issues_after(&m2, &[(every, r#""every": { "time": { "ms": 300 } }"#)]),
        []
    );
    // Texture text is not read; its window is not checked.
    assert_eq!(
        issues_after(
            &m2,
            &[
                (every, quarter),
                (
                    r#""use": "word_swap@1",
      "text_role": "read""#,
                    r#""use": "word_swap@1",
      "text_role": "texture""#
                )
            ]
        ),
        []
    );
}
