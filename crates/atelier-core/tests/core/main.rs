//! The core's JSON entry point, as the brain's WebAssembly build calls it (ADR 0074): the same
//! bytes in and out natively, so these tests are the wasm module's contract. The five committed
//! example batches (`packages/sdk/examples/out/`) are the inputs: four build their golden
//! documents, 04 is refused 200 ms short; a log replays a birth and an edit; the timeline
//! holds the relations the scripts wrote; agent outputs meet their types and gates.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use atelier_core::{FUNCTIONS, call};
use atelier_doc::{StateHash, Value, encode, parse};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn read(path: &str) -> Vec<u8> {
    std::fs::read(format!("{ROOT}/{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The envelope the examples travel in (ADR 0059 §5), with `op_id`'s last digits from `n` and
/// the actor given as its JSON object.
fn envelope(n: u32, parent_seq: i64, actor: &str) -> String {
    format!(
        r#""op_id":"0192e4c8-0000-7000-8000-{n:012}","document_id":"0192e4c8-0000-7000-8000-00000000d0c0","branch_id":"0192e4c8-0000-7000-8000-0000000b0001","parent_seq":{parent_seq},"actor":{actor},"hlc":{{"ms":1761264000000,"counter":0}},"schema_ver":1"#
    )
}

const USER: &str = r#"{"kind":"user","id":"user_1"}"#;
const AGENT: &str = r#"{"kind":"agent","id":"motion-designer@1"}"#;

/// A proposal from the user: the envelope and an operation's JSON object (`{"type", "payload"}`).
fn proposal(n: u32, parent_seq: i64, op: &[u8]) -> String {
    proposal_by(USER, n, parent_seq, op)
}

fn proposal_by(actor: &str, n: u32, parent_seq: i64, op: &[u8]) -> String {
    let op = String::from_utf8(op.to_vec()).unwrap();
    let body = op.trim().trim_start_matches('{');
    format!("{{{},{body}", envelope(n, parent_seq, actor))
}

fn batch(name: &str) -> Vec<u8> {
    read(&format!("packages/sdk/examples/out/{name}.batch.json"))
}

fn run(name: &str, input: &str) -> Value {
    parse(&call(name, input.as_bytes())).unwrap()
}

fn get<'a>(value: &'a Value, path: &[&str]) -> &'a Value {
    path.iter().fold(value, |v, key| {
        v.get(key)
            .unwrap_or_else(|| panic!("no `{key}` in {}", encode(v).escape_ascii()))
    })
}

/// The items of an array value.
fn items(value: &Value) -> Option<&Vec<Value>> {
    match value {
        Value::Array(items) => Some(items),
        _ => None,
    }
}

fn ms(value: &Value) -> (i64, i64) {
    (
        get(value, &["num"]).as_int().unwrap(),
        get(value, &["den"]).as_int().unwrap(),
    )
}

#[test]
fn every_function_answers_an_unknown_input_with_a_value() {
    for name in FUNCTIONS {
        for input in [&b""[..], b"{", b"[]", b"{}", b"null", b"\xff"] {
            let out = parse(&call(name, input)).unwrap();
            assert!(
                out.get("invalid").is_some() || out.get("error").is_some(),
                "{name} on {:?}: {}",
                input.escape_ascii().to_string(),
                encode(&out).escape_ascii()
            );
        }
    }
    assert_eq!(
        run("render", "{}"),
        parse(br#"{"unknown":"render"}"#).unwrap()
    );
}

#[test]
fn the_committed_batches_are_born_as_the_golden_documents() {
    for name in [
        "01-tek-baslik",
        "02-kart-basliktan-sonra",
        "03-m2-0001-54-67",
        "05-elle-sabitleme",
    ] {
        let out = run("birth", &proposal(1, 0, &batch(name)));
        let golden = read(&format!(
            "crates/atelier-doc/tests/golden/{name}.canonical.json"
        ));
        let canonical = get(&out, &["accepted", "canonical"]).as_str().unwrap();
        assert_eq!(canonical.as_bytes(), golden.as_slice(), "{name}");
        assert_eq!(
            get(&out, &["accepted", "hash"]).as_str().unwrap(),
            StateHash::of(&golden).to_hex(),
            "{name}"
        );
    }
    let out = run("birth", &proposal(1, 0, &batch("04-celiski")));
    assert_eq!(
        get(&out, &["rejected", "code"]).as_str(),
        Some("infeasible")
    );
    assert_eq!(
        ms(get(&out, &["rejected", "conflict", "excess_ms"])),
        (200, 1)
    );
    // An agent's birth may not carry locks (`spec/04` §4): 03 locks the product's name.
    let out = run(
        "birth",
        &proposal_by(AGENT, 1, 0, &batch("03-m2-0001-54-67")),
    );
    assert_eq!(get(&out, &["rejected", "code"]).as_str(), Some("locked"));
    let out = run(
        "birth",
        &proposal_by(AGENT, 1, 0, &batch("02-kart-basliktan-sonra")),
    );
    assert!(out.get("accepted").is_some());
}

#[test]
fn a_log_replays_the_birth_and_runs_the_edit_after_it() {
    let birth = proposal(1, 0, &batch("02-kart-basliktan-sonra"));
    let edit = proposal(
        2,
        1,
        br#"{"type":"set","payload":{"path":"nodes/closing/props/text","value":{"text":"Film yeniden kurulur"}}}"#,
    );
    let out = run("log", &format!("[{birth},{edit}]"));
    assert_eq!(get(&out, &["accepted", "seq"]).as_int(), Some(2));
    let canonical = get(&out, &["accepted", "canonical"]).as_str().unwrap();
    assert!(canonical.contains("Film yeniden kurulur"));

    // An edit the pipeline refuses names its place in the log; the state stays the birth's.
    let bad = proposal(
        3,
        1,
        br#"{"type":"set","payload":{"path":"nodes/nowhere/props/text","value":{"text":"x"}}}"#,
    );
    let out = run("log", &format!("[{birth},{bad}]"));
    assert_eq!(get(&out, &["index"]).as_int(), Some(1));
    assert!(get(&out, &["rejected", "code"]).as_str().is_some());

    // A malformed proposal is reported at its index.
    let out = run("log", &format!("[{birth},{{\"op_id\":1}}]"));
    let path = items(get(&out, &["invalid"])).unwrap()[0]
        .get("path")
        .and_then(Value::as_str)
        .unwrap();
    assert!(path.starts_with('1'), "{path}");
    assert!(items(get(&run("log", "[]"), &["invalid"])).is_some());
}

#[test]
fn the_timeline_holds_the_relations_the_script_wrote() {
    let born = run("birth", &proposal(1, 0, &batch("02-kart-basliktan-sonra")));
    let canonical = get(&born, &["accepted", "canonical"]).as_str().unwrap();
    let out = run("timeline", canonical);
    let anchors = get(&out, &["timeline", "anchors"]);
    let at = |name: &str| ms(get(anchors, &[name]));
    // `card_overlaps_title`: the card starts 120 ms before the title has settled.
    let (title, den) = at("title.enter.end");
    let (card, card_den) = at("card.enter.start");
    assert_eq!((den, card_den), (1, 1));
    assert_eq!(card - title, -120);
    // `cut_on_downbeat`: the second shot opens on a bar of the 120 BPM grid (2000 ms).
    let (s2, den) = at("s2.start");
    assert_eq!(den, 1);
    assert_eq!(s2 % 2000, 0, "s2 opens at {s2} ms");
    let snaps = items(get(&out, &["timeline", "snaps"])).unwrap();
    assert_eq!(snaps.len(), 1);

    // An infeasible document is reported, not solved.
    let born = run("birth", &proposal(1, 0, &batch("04-celiski")));
    assert!(born.get("rejected").is_some());
}

#[test]
fn the_linter_names_a_framework_spring_by_its_path() {
    let born = run("birth", &proposal(1, 0, &batch("01-tek-baslik")));
    let canonical = get(&born, &["accepted", "canonical"]).as_str().unwrap();
    let out = run("lint", canonical);
    assert_eq!(items(get(&out, &["findings"])).map(Vec::len), Some(0));

    // The frameworks' default spring (T 628 ms, b 500‰) declared as a document token.
    let doc = canonical.replacen(
        r#""tokens":{"#,
        r#""tokens":{"spring.default":{"bounce_milli":500,"duration_ms":628,"kind":"spring","source":"document"},"#,
        1,
    );
    let out = run("lint", &doc);
    let findings = items(get(&out, &["findings"])).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(get(&findings[0], &["rule"]).as_str(), Some("HRK-10"));
    assert_eq!(get(&findings[0], &["level"]).as_str(), Some("error"));
    assert_eq!(
        get(&findings[0], &["path"]).as_str(),
        Some("tokens/spring.default")
    );
}

#[test]
fn agent_outputs_meet_their_types_and_gates() {
    let fixture = |name: &str| {
        String::from_utf8(read(&format!(
            "crates/atelier-perception/tests/agent/{name}"
        )))
        .unwrap()
    };
    for name in [
        "plan.json",
        "shot-list.json",
        "look.json",
        "submission.json",
        "swap-answer.json",
    ] {
        let out = run("agent", &fixture(name));
        assert!(
            out.get("ok").is_some(),
            "{name}: {}",
            encode(&out).escape_ascii()
        );
    }
    // A route set without a `low` route parses and is refused by its gate.
    let route = |id: &str, t: &str| {
        format!(
            r#"{{"id":"{id}","premise":"p","metaphor":"m","narrative_contract":"c","typicality":"{t}","why":"w"}}"#
        )
    };
    let routes = format!(
        r#"{{"routes":{{"brief":"{}","routes":[{},{},{}]}}}}"#,
        "0".repeat(64),
        route("a", "high"),
        route("b", "mid"),
        route("c", "high")
    );
    let out = run("agent", &routes);
    assert!(
        get(&out, &["gate"]).as_str().unwrap().contains("low"),
        "{}",
        encode(&out).escape_ascii()
    );
    // A shot list whose second shot lost its bond is refused by its gate.
    let unbonded = fixture("shot-list.json").replacen("\"bond_in\"", "\"bond_out\"", 1);
    assert!(items(get(&run("agent", &unbonded), &["invalid"])).is_some());
    let list = fixture("shot-list.json");
    let start = list.find("\"bond_in\"").unwrap();
    let end = start + list[start..].find(",\n").unwrap() + 2;
    let unbonded = format!("{}{}", &list[..start], &list[end..]);
    assert!(
        get(&run("agent", &unbonded), &["gate"])
            .as_str()
            .unwrap()
            .contains("SRK-01")
    );
}

#[test]
fn the_spec_diff_and_claims_run_on_specs() {
    let plan = String::from_utf8(read("crates/atelier-perception/tests/agent/plan.json")).unwrap();
    let measured = String::from_utf8(read(
        "crates/atelier-perception/tests/agent/measurement.json",
    ))
    .unwrap();
    let inner = |s: &str| {
        let v = parse(s.as_bytes()).unwrap();
        String::from_utf8(encode(get(&v, &["motion_spec"]))).unwrap()
    };
    let out = run(
        "diff",
        &format!(
            r#"{{"plan":{},"measured":{}}}"#,
            inner(&plan),
            inner(&measured)
        ),
    );
    let expected = parse(&read("crates/atelier-perception/tests/agent/diff.json")).unwrap();
    assert_eq!(get(&out, &["critiques"]), &expected);

    let claim = r#"{"id":"card_after_title","shot":"s1","origin":"script","because":"b","relation":{"a":{"element":"card","edge":"start"},"b":{"element":"nobody","edge":"end"},"bound":"at_least","offset_ms":{"num":0,"den":1}}}"#;
    let out = run(
        "claim",
        &format!(r#"{{"claim":{claim},"measured":{}}}"#, inner(&measured)),
    );
    assert_eq!(get(&out, &["result"]).as_str(), Some("unmeasured"));
}

#[test]
fn a_value_hashes_by_its_canonical_bytes() {
    // Key order and spacing do not change a value's canonical bytes, so not its hash.
    let a = run("hash", r#"{"b": 1, "a": "ş"}"#);
    assert_eq!(a, run("hash", r#"{"a":"ş","b":1}"#));
    let canonical = encode(&parse(r#"{"a":"ş","b":1}"#.as_bytes()).unwrap());
    assert_eq!(
        get(&a, &["hash"]).as_str(),
        Some(blake3::hash(&canonical).to_hex().as_str())
    );
}
