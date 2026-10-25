//! Every parse code (`spec/01` §8) and structural code (`spec/02` §11), each provoked by one
//! change to an example document.

use atelier_doc::{Code, Issues, Value, encode, parse, parse_document, validate};

use crate::common::example_bytes;

const ONE: &str = "01-tek-baslik";
const TWO: &str = "02-kart-basliktan-sonra";
const M2: &str = "03-m2-0001-54-67";
const PIN: &str = "05-elle-sabitleme";
const DATA: &str = "06-veri-tablosu";
const SPACE: &str = "07-uzamsal";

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
    (ONE, &[Put("schema", "4")], Some(Code::SchemaVersion)),
    (ONE, &[Put("schema", "2")], None),
    (ONE, &[Put("schema", "3")], None),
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

// ---- schema 2 (`spec/02` §0, §1.1, §8.1, §11; `spec/03` §10) ----

const KEYFRAME_ON_TITLE_X: &str =
    r#"{"property":"x","at":{"anchor":"title.start","offset":{"ms":0}},"value":{"px":10}}"#;
const LOOP: &str =
    r#"{"kind":"align","from":"subtitle.x","to":"title.x","delta_px":0,"cause":"Döngü"}"#;
const ROOTED: &str = r#"{"kind":"gap","from":"film.left","to":"title.x","min_px":0,"cause":"Kök"}"#;

const SCHEMA_2_CASES: &[Case] = &[
    (DATA, &[], None),
    (SPACE, &[], None),
    // The shutter and the grain.
    (
        SPACE,
        &[Put("nodes/film/shutter", r#"{"angle_mdeg":0}"#)],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[Put("nodes/film/shutter", r#"{"angle_mdeg":360001}"#)],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[Put("nodes/film/shutter", r#"{"angle_mdeg":360000}"#)],
        None,
    ),
    (
        SPACE,
        &[Put(
            "nodes/film/shutter",
            r#"{"angle_mdeg":180000,"phase_mdeg":0}"#,
        )],
        Some(Code::UnknownField),
    ),
    (
        DATA,
        &[Put("nodes/film/grain/sigma_milli", "0")],
        Some(Code::Range),
    ),
    (
        DATA,
        &[Put("nodes/film/grain/sigma_milli", "3801")],
        Some(Code::Range),
    ),
    (
        DATA,
        &[Put("nodes/film/grain/seed", "-1")],
        Some(Code::Range),
    ),
    (
        DATA,
        &[Put("nodes/film/grain/seed", "4294967296")],
        Some(Code::Range),
    ),
    (DATA, &[Put("nodes/film/grain/seed", "4294967295")], None),
    (
        DATA,
        &[Drop("nodes/film/grain/seed")],
        Some(Code::MissingField),
    ),
    // The table asset.
    (
        DATA,
        &[Put("assets/dither_bands/kind", r#""spreadsheet""#)],
        Some(Code::WrongType),
    ),
    // Spatial anchors.
    (
        SPACE,
        &[Put("constraints/title_centered/from", r#""film.middle""#)],
        Some(Code::SyntaxId),
    ),
    (
        SPACE,
        &[Put(
            "constraints/title_centered/from",
            r#""title.enter.end""#,
        )],
        Some(Code::SyntaxId),
    ),
    (
        SPACE,
        &[Put("constraints/title_centered/from", r#""card.x""#)],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[Put("constraints/title_centered/from", r#""film.x""#)],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[Put("constraints/title_centered/from", r#""s1.x""#)],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[Put(
            "constraints/subtitle_under_title/from",
            r#""title.left""#,
        )],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[Put("nodes/title/props/x", r#"{"milli":5}"#)],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[Put("constraints/title_centered/from", r#""film.center_y""#)],
        Some(Code::SpaceAxis),
    ),
    (
        SPACE,
        &[Put("constraints/subtitle_below/to", r#""subtitle.x""#)],
        Some(Code::SpaceAxis),
    ),
    (
        SPACE,
        &[Put("nodes/title/keyframes/k", KEYFRAME_ON_TITLE_X)],
        Some(Code::SpaceKeyframed),
    ),
    // Placement: a canvas line is fixed; every position reaches a root.
    (
        SPACE,
        &[
            Put("constraints/title_centered/from", r#""title.x""#),
            Put("constraints/title_centered/to", r#""film.center_x""#),
        ],
        Some(Code::SpacePlacement),
    ),
    (
        SPACE,
        &[
            Drop("constraints/title_centered"),
            Put("constraints/loop", LOOP),
        ],
        Some(Code::SpacePlacement),
    ),
    (
        SPACE,
        &[
            Drop("constraints/title_centered"),
            Put("constraints/loop", LOOP),
            Put("constraints/rooted", ROOTED),
        ],
        None,
    ),
    // Ranges and shapes.
    (
        SPACE,
        &[Put("constraints/title_centered/delta_px", "65537")],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[Put("constraints/title_centered/delta_px", "-65536")],
        None,
    ),
    (
        SPACE,
        &[Put("constraints/subtitle_below/min_px", "-65537")],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[Put("constraints/title_centered/min_px", "0")],
        Some(Code::UnknownField),
    ),
    (
        SPACE,
        &[Drop("constraints/subtitle_below/min_px")],
        Some(Code::MissingField),
    ),
    (
        SPACE,
        &[Put("constraints/subtitle_below/kind", r#""stack""#)],
        Some(Code::WrongType),
    ),
    // A schema 1 document cannot hold a schema 2 construct (`spec/02` §0).
    (SPACE, &[Put("schema", "1")], Some(Code::SchemaVersion)),
    (DATA, &[Put("schema", "1")], Some(Code::SchemaVersion)),
    (
        ONE,
        &[Put("nodes/film/shutter", r#"{"angle_mdeg":180000}"#)],
        Some(Code::SchemaVersion),
    ),
    (
        ONE,
        &[Put("nodes/film/grain", r#"{"sigma_milli":770,"seed":1}"#)],
        Some(Code::SchemaVersion),
    ),
    (
        ONE,
        &[Put("assets/data", r#"{"kind":"table","note":"Veri"}"#)],
        Some(Code::SchemaVersion),
    ),
    (
        ONE,
        &[Put(
            "constraints/c",
            r#"{"kind":"gap","from":"film.left","to":"title.x","min_px":0,"cause":"Sınır"}"#,
        )],
        Some(Code::SchemaVersion),
    ),
    (
        ONE,
        &[
            Put("schema", "2"),
            Put("nodes/film/shutter", r#"{"angle_mdeg":180000}"#),
            Put(
                "constraints/c",
                r#"{"kind":"gap","from":"film.left","to":"title.x","min_px":0,"cause":"Sınır"}"#,
            ),
        ],
        None,
    ),
];

#[test]
fn schema_2_rules() {
    check(SCHEMA_2_CASES);
}

/// The schema 1 gate reports the first schema 2 construct in path order, at its path.
#[test]
fn the_schema_1_gate_names_the_construct() {
    let mut doc = parse(&example_bytes(SPACE)).unwrap();
    apply(&mut doc, "schema", Some(Value::Int(1)));
    let issues = parse_document(&encode(&doc)).unwrap_err();
    let first = &issues.as_slice()[0];
    assert_eq!(first.code, Code::SchemaVersion);
    assert_eq!(first.path, "constraints/label_safe_left/kind");
    let mut doc = parse(&example_bytes(DATA)).unwrap();
    apply(&mut doc, "schema", Some(Value::Int(1)));
    let issues = parse_document(&encode(&doc)).unwrap_err();
    assert_eq!(issues.as_slice()[0].path, "assets/dither_bands/kind");
}

// ---- schema 3 (`spec/02` §0, §1.1, §1.4, §11) ----

const GLIDE: &str = r#"{"kind":"bezier","x1_milli":0,"y1_milli":250,"x2_milli":0,"y2_milli":950,"min_ms":360,"max_ms":780,"source":"atelier.motion@2"}"#;
const SMOOTH: &str =
    r#"{"kind":"spring","duration_ms":500,"bounce_milli":0,"source":"atelier.motion@2"}"#;
const PUSH: &str = r#"{"keyframes":{"rest":{"property":"zoom","at":{"anchor":"title.start","offset":{"ms":0}},"value":{"milli":1000}},"in":{"property":"zoom","at":{"anchor":"title.start","offset":{"ms":600}},"value":{"milli":1250},"from":"rest","curve":"ease.glide"},"left":{"property":"x","at":{"anchor":"title.start","offset":{"ms":0}},"value":{"px":960}}}}"#;

const SCHEMA_3_CASES: &[Case] = &[
    (SPACE, &[Put("schema", "3")], None),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("nodes/film/camera", r#"{"keyframes":{}}"#),
        ],
        None,
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put("nodes/mark/depth_milli", "2000"),
        ],
        None,
    ),
    // The camera's record.
    (
        SPACE,
        &[Put("schema", "3"), Put("nodes/film/camera", "{}")],
        Some(Code::MissingField),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("nodes/film/camera", r#"{"keyframes":{},"lens":{}}"#),
        ],
        Some(Code::UnknownField),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put("nodes/film/camera/keyframes/left/property", r#""roll""#),
        ],
        Some(Code::WrongType),
    ),
    // Each property's unit and range.
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put("nodes/film/camera/keyframes/rest/value", r#"{"px":1000}"#),
        ],
        Some(Code::WrongType),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put("nodes/film/camera/keyframes/left/value", r#"{"milli":960}"#),
        ],
        Some(Code::WrongType),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put("nodes/film/camera/keyframes/rest/value", r#"{"milli":0}"#),
        ],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put(
                "nodes/film/camera/keyframes/in/value",
                r#"{"milli":1000001}"#,
            ),
        ],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put("nodes/film/camera/keyframes/left/value", r#"{"px":-65537}"#),
        ],
        Some(Code::Range),
    ),
    // References: the anchor, `from` on the same property, the curve.
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put(
                "nodes/film/camera/keyframes/left/at",
                r#"{"anchor":"nobody.start","offset":{"ms":0}}"#,
            ),
        ],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Put("nodes/film/camera/keyframes/in/from", r#""left""#),
        ],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[Put("schema", "3"), Put("nodes/film/camera", PUSH)],
        Some(Code::DanglingReference),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", GLIDE),
            Put("nodes/film/camera", PUSH),
            Drop("nodes/film/camera/keyframes/in/curve"),
        ],
        Some(Code::KeyframeCurve),
    ),
    (
        SPACE,
        &[
            Put("schema", "3"),
            Put("tokens/ease.glide", SMOOTH),
            Put("nodes/film/camera", PUSH),
        ],
        Some(Code::KeyframeCurve),
    ),
    // A layer's depth.
    (
        SPACE,
        &[Put("schema", "3"), Put("nodes/mark/depth_milli", "-1")],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[Put("schema", "3"), Put("nodes/mark/depth_milli", "1000001")],
        Some(Code::Range),
    ),
    (
        SPACE,
        &[Put("schema", "3"), Put("nodes/mark/depth_milli", "1000000")],
        None,
    ),
    // A schema 1 or 2 document cannot hold a schema 3 construct.
    (
        SPACE,
        &[Put("nodes/film/camera", r#"{"keyframes":{}}"#)],
        Some(Code::SchemaVersion),
    ),
    (
        SPACE,
        &[Put("nodes/mark/depth_milli", "0")],
        Some(Code::SchemaVersion),
    ),
    (
        ONE,
        &[Put("nodes/film/camera", r#"{"keyframes":{}}"#)],
        Some(Code::SchemaVersion),
    ),
];

#[test]
fn schema_3_rules() {
    check(SCHEMA_3_CASES);
}

/// The gate reports a schema 3 construct at its path, in a schema 2 and a schema 1 document,
/// and orders it among schema 2's by path.
#[test]
fn the_schema_2_gate_names_the_construct() {
    let mut doc = parse(&example_bytes(SPACE)).unwrap();
    apply(
        &mut doc,
        "nodes/film/camera",
        Some(parse(br#"{"keyframes":{}}"#).unwrap()),
    );
    apply(&mut doc, "nodes/title/depth_milli", Some(Value::Int(0)));
    let issues = parse_document(&encode(&doc)).unwrap_err();
    let first = &issues.as_slice()[0];
    assert_eq!(first.code, Code::SchemaVersion);
    assert_eq!(first.path, "nodes/film/camera");
    assert!(
        first.detail.contains("schema 3; this document is schema 2"),
        "{}",
        first.detail
    );
    let mut one = parse(&example_bytes(ONE)).unwrap();
    apply(&mut one, "nodes/title/depth_milli", Some(Value::Int(0)));
    let issues = parse_document(&encode(&one)).unwrap_err();
    assert_eq!(issues.as_slice()[0].path, "nodes/title/depth_milli");
    // Among schema 2's constructs, by path: the spatial constraint comes first.
    apply(&mut doc, "schema", Some(Value::Int(1)));
    let issues = parse_document(&encode(&doc)).unwrap_err();
    assert_eq!(
        issues.as_slice()[0].path,
        "constraints/label_safe_left/kind"
    );
}
