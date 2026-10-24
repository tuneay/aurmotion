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
    // A name the library does not have, a version not published, a malformed claim.
    for (id, source) in [
        ("spring.lively", "atelier.motion@1"),
        ("spring.calm", "atelier.motion@2"),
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
