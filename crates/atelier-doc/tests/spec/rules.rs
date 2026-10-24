//! Every parse code (`spec/01` §8) and structural code (`spec/02` §11), each provoked by one
//! change to an example document.

use atelier_doc::{Code, Issues, Value, encode, parse, parse_document, validate};

use crate::common::example_bytes;

const ONE: &str = "01-tek-baslik";
const TWO: &str = "02-kart-basliktan-sonra";
const M2: &str = "03-m2-0001-54-67";
const PIN: &str = "05-elle-sabitleme";

/// A change to a document: write JSON at a path, or remove the path.
#[derive(Clone, Copy, Debug)]
enum Change {
    Put(&'static str, &'static str),
    Drop(&'static str),
}

use Change::{Drop, Put};

type Case = (&'static str, &'static [Change], Option<Code>);

fn at<'a>(value: &'a mut Value, path: &str) -> &'a mut Value {
    path.split('/')
        .filter(|key| !key.is_empty())
        .fold(value, |v, key| {
            v.as_object_mut()
                .unwrap()
                .get_mut(key)
                .unwrap_or_else(|| panic!("no {key}"))
        })
}

fn apply(doc: &mut Value, path: &str, value: Option<Value>) {
    let (parent, key) = path.rsplit_once('/').unwrap_or(("", path));
    let map = at(doc, parent).as_object_mut().unwrap();
    match value {
        Some(value) => {
            map.insert(key.to_owned(), value);
        }
        None => {
            map.remove(key).unwrap_or_else(|| panic!("no {path}"));
        }
    }
}

fn code_of_bytes(bytes: &[u8]) -> Option<Code> {
    match parse_document(bytes) {
        Err(issues) => Some(issues.code()),
        Ok(doc) => Issues::collect(validate(&doc)).map(|i| i.code()),
    }
}

/// The first code after `changes`, or `None` if the document stays valid.
fn code(name: &str, changes: &[(&str, Option<String>)]) -> Option<Code> {
    let mut doc = parse(&example_bytes(name)).unwrap();
    for (path, value) in changes {
        apply(
            &mut doc,
            path,
            value.as_deref().map(|v| parse(v.as_bytes()).unwrap()),
        );
    }
    code_of_bytes(&encode(&doc))
}

fn check(cases: &[Case]) {
    for (name, changes, expected) in cases {
        let owned: Vec<(&str, Option<String>)> = changes
            .iter()
            .map(|c| match *c {
                Put(path, value) => (path, Some(value.to_owned())),
                Drop(path) => (path, None),
            })
            .collect();
        assert_eq!(code(name, &owned), *expected, "{name}: {changes:?}");
    }
}

#[test]
fn json_rules() {
    let raw = String::from_utf8(example_bytes(ONE)).unwrap();
    let px = r#""x": { "px": 960 }"#;
    let cases = [
        (px, r#""x": { "px": 960.0 }"#, Code::NotInteger),
        (px, r#""x": { "px": null }"#, Code::Null),
        (px, r#""x": { "px": 9007199254740992 }"#, Code::IntRange),
        (
            px,
            r#""x": { "px": 960 }, "x": { "px": 1 }"#,
            Code::DuplicateKey,
        ),
        ("Dokunulmayan", "Dokunulmayan\u{301}", Code::NotNfc),
        ("Dokunulmayan", "Dokunulmayan\\t", Code::ForbiddenChar),
        (r#""schema": 1"#, r#""schema": 1,"#, Code::Syntax),
    ];
    for (from, to, expected) in cases {
        assert_eq!(
            code_of_bytes(raw.replacen(from, to, 1).as_bytes()),
            Some(expected),
            "{to}"
        );
    }
}

const TYPE_CASES: &[Case] = &[
    (ONE, &[Put("schema", r#""1""#)], Some(Code::WrongType)),
    (ONE, &[Put("schema", "2")], Some(Code::SchemaVersion)),
    (
        ONE,
        &[Put("nodes/title/kind", r#""sprite""#)],
        Some(Code::WrongType),
    ),
    (ONE, &[Put("nodes/title", "[]")], Some(Code::WrongType)),
    (ONE, &[Drop("nodes/title/use")], Some(Code::MissingField)),
    (ONE, &[Drop("nodes/title/kind")], Some(Code::MissingField)),
    (
        ONE,
        &[Drop("nodes/film/language")],
        Some(Code::MissingField),
    ),
    (
        ONE,
        &[Put("nodes/title/color", r#"{"token":"color.ink"}"#)],
        Some(Code::UnknownField),
    ),
    (
        ONE,
        &[Put("nodes/film/parent", r#""s1""#)],
        Some(Code::UnknownField),
    ),
    (
        ONE,
        &[Put("nodes/film/arrange", r#""grid""#)],
        Some(Code::WrongType),
    ),
    (
        ONE,
        &[Put("nodes/film/fps", r#"{"num":60000,"den":1000}"#)],
        Some(Code::NotReduced),
    ),
    (
        ONE,
        &[Put(
            "nodes/s1/timing",
            r#"{"mode":"hug","duration":{"ms":1}}"#,
        )],
        Some(Code::UnknownField),
    ),
    (
        ONE,
        &[Put("nodes/s1/timing", r#"{"mode":"stretch"}"#)],
        Some(Code::WrongType),
    ),
    (
        ONE,
        &[Put("nodes/s1/timing", r#"{"mode":"fixed"}"#)],
        Some(Code::MissingField),
    ),
    (
        ONE,
        &[Put(
            "nodes/s1/timing",
            r#"{"mode":"fixed","duration":{"ms":1,"div":2}}"#,
        )],
        Some(Code::UnknownField),
    ),
    (
        ONE,
        &[Put(
            "nodes/s1/timing",
            r#"{"mode":"fixed","duration":{"beats":1}}"#,
        )],
        Some(Code::MissingField),
    ),
    (
        TWO,
        &[Put(
            "nodes/s2/timing",
            r#"{"mode":"fixed","duration":{"beats":2,"div":2}}"#,
        )],
        Some(Code::NotReduced),
    ),
    (
        TWO,
        &[Put(
            "nodes/s2/timing",
            r#"{"mode":"fixed","duration":{"beats":0,"div":4}}"#,
        )],
        Some(Code::NotReduced),
    ),
    (
        ONE,
        &[Put("nodes/title/props/x", r#"{"px":1,"milli":2}"#)],
        Some(Code::WrongType),
    ),
    (
        ONE,
        &[Put("nodes/title/props/x", "{}")],
        Some(Code::WrongType),
    ),
    (
        ONE,
        &[Put("nodes/title/props/x", r##"{"color":"#ffffff"}"##)],
        Some(Code::WrongType),
    ),
    (
        ONE,
        &[Put("nodes/title/props/x", r#""px""#)],
        Some(Code::WrongType),
    ),
    (
        PIN,
        &[Put(
            "nodes/hero/keyframes/scale_to/value",
            r#"{"text":"büyük"}"#,
        )],
        Some(Code::WrongType),
    ),
    (
        ONE,
        &[Put("constraints/title_hold/cause", r#""iki\nsatır""#)],
        Some(Code::ForbiddenChar),
    ),
    (
        ONE,
        &[Put("nodes/title/props/text", r#"{"text":"iki\nsatır"}"#)],
        None,
    ),
    (
        ONE,
        &[Put("nodes/title/props/text", r#"{"text":""}"#)],
        Some(Code::Range),
    ),
    (
        ONE,
        &[Put("nodes/s1/order", r#""a0""#)],
        Some(Code::SyntaxId),
    ),
    (
        ONE,
        &[Put("nodes/title/use", r#""text@01""#)],
        Some(Code::SyntaxId),
    ),
    (
        ONE,
        &[Put("tokens/color.ink/srgb", r##""#FFFFFF""##)],
        Some(Code::SyntaxId),
    ),
    (
        ONE,
        &[Put("nodes/film/language", r#""tr-tr""#)],
        Some(Code::SyntaxId),
    ),
    (
        ONE,
        &[Put("constraints/title_hold/to", r#""title.end.start""#)],
        Some(Code::SyntaxId),
    ),
    (
        M2,
        &[Put("locks/wordmark_text/path", r#""nodes//x""#)],
        Some(Code::SyntaxId),
    ),
    (ONE, &[Put("nodes/Title", "{}")], Some(Code::SyntaxId)),
];

#[test]
fn type_rules() {
    check(TYPE_CASES);
    let long = format!(r#"{{"text":"{}"}}"#, "ş".repeat(501));
    assert_eq!(
        code(ONE, &[("nodes/title/props/text", Some(long))]),
        Some(Code::Range)
    );
}

const TRANSITION: &str = r#"{"bond":"none","overlap":{"ms":0},"cause":"Sert kesme"}"#;
const SECOND_FILM: &str = r#"{"kind":"film","genre":"brand","narrative_contract":"x","language":"tr","canvas":{"width_px":1920,"height_px":1080},"fps":{"num":60,"den":1},"background":"color.paper","timing":{"mode":"hug"},"arrange":"sequence"}"#;

const TREE_CASES: &[Case] = &[
    // "nodes" sorts before "nodes/s1/parent", so the missing root is the code.
    (ONE, &[Drop("nodes/film")], Some(Code::Root)),
    (ONE, &[Put("nodes/film2", SECOND_FILM)], Some(Code::Root)),
    (
        ONE,
        &[Put("nodes/title/parent", r#""nobody""#)],
        Some(Code::DanglingReference),
    ),
    (
        ONE,
        &[Put("nodes/s1/parent", r#""title""#)],
        Some(Code::TreeCycle),
    ),
    (
        TWO,
        &[
            Put("nodes/s2/parent", r#""s1""#),
            Put("nodes/s2/order", r#""z""#),
        ],
        Some(Code::KindParent),
    ),
    (
        TWO,
        &[Put("nodes/card/parent", r#""title""#)],
        Some(Code::KindParent),
    ),
    (
        TWO,
        &[Put("nodes/card/order", r#""a""#)],
        Some(Code::DuplicateOrder),
    ),
    (
        ONE,
        &[Put("nodes/film/timing", r#"{"mode":"fill"}"#)],
        Some(Code::FillNotAllowed),
    ),
    (
        ONE,
        &[Put("nodes/s1/timing", r#"{"mode":"fill"}"#)],
        Some(Code::FillNotAllowed),
    ),
    (
        TWO,
        &[Put("nodes/s1/transition_in", TRANSITION)],
        Some(Code::TransitionPosition),
    ),
    (TWO, &[Put("nodes/s2/transition_in", TRANSITION)], None),
    (
        TWO,
        &[Put("nodes/s2/transition_in/bond", r#""none""#)],
        Some(Code::ViaScope),
    ),
    (
        TWO,
        &[Drop("nodes/s2/transition_in/via")],
        Some(Code::ViaScope),
    ),
    (
        TWO,
        &[Put("nodes/s2/transition_in/via", r#""title""#)],
        Some(Code::ViaScope),
    ),
    (
        TWO,
        &[Put("nodes/s2/transition_in/via", r#""nobody""#)],
        Some(Code::DanglingReference),
    ),
];

#[test]
fn tree_rules() {
    check(TREE_CASES);
}

const REFERENCE_CASES: &[Case] = &[
    (
        ONE,
        &[Put("nodes/film/background", r#""spring.smooth""#)],
        Some(Code::DanglingReference),
    ),
    (
        ONE,
        &[Put("nodes/title/motions/enter/curve", r#""spring.nope""#)],
        Some(Code::DanglingReference),
    ),
    (
        ONE,
        &[Put("nodes/title/motions/enter/curve", r#""color.ink""#)],
        Some(Code::DanglingReference),
    ),
    (
        ONE,
        &[Put("nodes/title/props/color", r#"{"token":"color.none"}"#)],
        Some(Code::DanglingReference),
    ),
    (
        PIN,
        &[Put("nodes/hero/props/shape", r#"{"asset":"logo_none"}"#)],
        Some(Code::DanglingReference),
    ),
    (
        M2,
        &[Put("nodes/s17_words/props/bg_sync", r#"{"node":"s99"}"#)],
        Some(Code::DanglingReference),
    ),
    (
        ONE,
        &[Put("constraints/title_hold/to", r#""title.hold.start""#)],
        Some(Code::DanglingReference),
    ),
    (
        ONE,
        &[Put("constraints/title_hold/to", r#""s1.enter.start""#)],
        Some(Code::DanglingReference),
    ),
    (
        ONE,
        &[Put("tokens/type.display/font", r#""nobody""#)],
        Some(Code::DanglingReference),
    ),
    (
        PIN,
        &[Put("tokens/type.display/font", r#""logo_mark""#)],
        Some(Code::DanglingReference),
    ),
    // Pointing `from` at itself is structurally fine; order is the solver's (`keyframe_order`).
    (
        PIN,
        &[Put("nodes/hero/keyframes/scale_to/from", r#""scale_to""#)],
        None,
    ),
    (
        PIN,
        &[Put("nodes/hero/keyframes/scale_from/property", r#""size""#)],
        Some(Code::DanglingReference),
    ),
    (
        PIN,
        &[Put(
            "nodes/hero/keyframes/scale_from/value",
            r#"{"token":"spring.smooth"}"#,
        )],
        Some(Code::DanglingReference),
    ),
];

#[test]
fn reference_rules() {
    check(REFERENCE_CASES);
}

const SECOND_ENTER: &str =
    r#"{"role":"enter","curve":"spring.smooth","cause":"İkinci giriş","props":{}}"#;
const START_MOTION: &str = r#"{"role":"standard","curve":"spring.smooth","cause":"x","props":{}}"#;

const MOTION_CASES: &[Case] = &[
    (
        ONE,
        &[Put("nodes/title/motions/again", SECOND_ENTER)],
        Some(Code::RoleDuplicate),
    ),
    (
        ONE,
        &[Put("nodes/title/motions/start", START_MOTION)],
        Some(Code::SyntaxId),
    ),
    (
        ONE,
        &[Put("nodes/title/motions/enter/duration", r#"{"ms":500}"#)],
        Some(Code::DurationRule),
    ),
    (
        ONE,
        &[Drop("nodes/title/motions/exit/duration")],
        Some(Code::DurationRule),
    ),
    (
        ONE,
        &[Put("nodes/title/motions/exit/duration", r#"{"ms":269}"#)],
        Some(Code::DurationRange),
    ),
    (
        ONE,
        &[Put("nodes/title/motions/exit/duration", r#"{"ms":700}"#)],
        None,
    ),
    // 120 BPM: a beat is 500 ms, inside ease.exit's 270–700; two beats are not.
    (
        TWO,
        &[Put(
            "nodes/title/motions/exit/duration",
            r#"{"beats":1,"div":1}"#,
        )],
        None,
    ),
    (
        TWO,
        &[Put(
            "nodes/title/motions/exit/duration",
            r#"{"beats":2,"div":1}"#,
        )],
        Some(Code::DurationRange),
    ),
    (
        PIN,
        &[Drop("nodes/hero/keyframes/scale_to/curve")],
        Some(Code::KeyframeCurve),
    ),
    (
        PIN,
        &[Put(
            "nodes/hero/keyframes/scale_to/curve",
            r#""spring.smooth""#,
        )],
        Some(Code::KeyframeCurve),
    ),
    (
        PIN,
        &[Put(
            "nodes/hero/keyframes/scale_from/curve",
            r#""ease.glide""#,
        )],
        Some(Code::KeyframeCurve),
    ),
    (
        ONE,
        &[Put(
            "nodes/title/motions/exit/duration",
            r#"{"beats":1,"div":1}"#,
        )],
        Some(Code::TempoMissing),
    ),
    (TWO, &[Drop("nodes/film/tempo")], Some(Code::TempoMissing)),
];

#[test]
fn motion_rules() {
    check(MOTION_CASES);
}

const RANGE_CASES: &[Case] = &[
    (
        TWO,
        &[Put("nodes/s2/transition_in/overlap", r#"{"ms":-1}"#)],
        Some(Code::Range),
    ),
    (
        ONE,
        &[Put(
            "nodes/film/canvas",
            r#"{"width_px":10,"height_px":1080}"#,
        )],
        Some(Code::Range),
    ),
    (
        ONE,
        &[Put("nodes/film/fps", r#"{"num":241,"den":1}"#)],
        Some(Code::Range),
    ),
    (
        ONE,
        &[Put("nodes/film/fps", r#"{"num":30000,"den":1001}"#)],
        None,
    ),
    (
        ONE,
        &[Put("nodes/film/fps", r#"{"num":30,"den":7}"#)],
        Some(Code::Range),
    ),
    (
        TWO,
        &[Put("nodes/film/tempo/bpm_milli", "19999")],
        Some(Code::Range),
    ),
    (
        TWO,
        &[Put(
            "nodes/s2/timing",
            r#"{"mode":"fixed","duration":{"beats":1,"div":5}}"#,
        )],
        Some(Code::Range),
    ),
    (
        ONE,
        &[Put("constraints/title_hold/min_gap", r#"{"ms":3600001}"#)],
        Some(Code::Range),
    ),
    (
        ONE,
        &[Put("tokens/spring.smooth/bounce_milli", "1000")],
        Some(Code::Range),
    ),
    (
        ONE,
        &[Put("tokens/ease.exit/min_ms", "0")],
        Some(Code::Range),
    ),
    (
        PIN,
        &[Put("constraints/hero_lands/at_ms", "-1")],
        Some(Code::Range),
    ),
];

#[test]
fn range_rules() {
    check(RANGE_CASES);
    let colors = vec![r##""#000000""##; 17].join(",");
    let seventeen = format!(r#"{{"kind":"palette","srgb":[{colors}],"source":"document"}}"#);
    assert_eq!(
        code(M2, &[("tokens/palette.w1", Some(seventeen))]),
        Some(Code::Range)
    );
    let long_list = format!(r#"{{"list":[{}]}}"#, vec![r#"{"int":1}"#; 257].join(","));
    assert_eq!(
        code(ONE, &[("nodes/title/props/x", Some(long_list))]),
        Some(Code::Range)
    );
}
