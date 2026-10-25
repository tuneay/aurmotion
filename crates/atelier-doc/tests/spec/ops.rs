//! Operations, the accept pipeline and its rejection codes (`spec/04`).

use std::collections::BTreeMap;

use atelier_doc::{
    ActorKind, Batch, Branch, Code, Id, InsertNode, MigrateSchema, MoveNode, Op, Order, Outcome,
    Path, Proposal, RemoveNode, State, Unset, Value, accept, parse, replay,
};

use crate::common::{birth_proposal, example, hooks, proposal, set};

fn born(name: &str) -> Branch {
    let mut branch = Branch::new();
    assert_eq!(
        branch.submit(birth_proposal(1, ActorKind::User, &example(name)), hooks()),
        Outcome::Accepted(1)
    );
    branch
}

fn state(name: &str) -> State {
    born(name).state().unwrap().clone()
}

fn json(text: &str) -> Value {
    parse(text.as_bytes()).unwrap()
}

/// The rejection code of `op` by `kind` against `state`, or `None` if accepted.
fn code_of(state: &State, kind: ActorKind, op: Op) -> Option<Code> {
    let schema_ver = state.value().get("schema").and_then(Value::as_int).unwrap();
    let p = Proposal {
        schema_ver,
        ..proposal(99, kind, op)
    };
    accept(Some(state), &p, hooks()).err().map(|r| r.code)
}

fn user(state: &State, op: Op) -> Option<Code> {
    code_of(state, ActorKind::User, op)
}

fn unset(path: &str) -> Op {
    Op::Unset(Unset {
        path: Path::new(path).unwrap(),
    })
}

fn remove(id: &str) -> Op {
    Op::RemoveNode(RemoveNode {
        id: Id::new(id).unwrap(),
    })
}

fn batch(ops: Vec<Op>) -> Op {
    Op::Batch(Batch { ops })
}

#[test]
fn the_examples_of_spec_04_section_2() {
    let s = state("02-kart-basliktan-sonra");
    assert_eq!(
        user(
            &s,
            set(
                "nodes/card/props/text",
                json(r#"{"text":"Anahtar kareler çözücüden gelir"}"#)
            )
        ),
        None
    );
    let constraint = r#"{"kind":"offset","from":"title.enter.end","to":"card.enter.start","delta":{"ms":-120},"cause":"…"}"#;
    assert_eq!(
        user(&s, set("constraints/card_overlaps_title", json(constraint))),
        None
    );
    let mv = Op::MoveNode(MoveNode {
        id: Id::new("s2").unwrap(),
        parent: Id::new("film").unwrap(),
        order: Order::new("am").unwrap(),
    });
    assert_eq!(user(&s, mv), None);
    // Removing the card alone breaks the constraint's anchors; with the constraint, it is valid.
    assert_eq!(user(&s, remove("card")), Some(Code::DanglingReference));
    assert_eq!(
        user(
            &s,
            batch(vec![
                unset("constraints/card_overlaps_title"),
                remove("card")
            ])
        ),
        None
    );
}

#[test]
fn node_operation_codes() {
    let s = state("02-kart-basliktan-sonra");
    let card = s
        .value()
        .get("nodes")
        .and_then(|n| n.get("card"))
        .unwrap()
        .clone();
    let insert = |id: &str| {
        Op::InsertNode(InsertNode {
            id: Id::new(id).unwrap(),
            node: card.clone(),
        })
    };
    assert_eq!(user(&s, insert("card")), Some(Code::DuplicateId));
    // A copy of the card under a new id reuses the order `b` among s1's children.
    assert_eq!(user(&s, insert("card2")), Some(Code::DuplicateOrder));
    let mv = |id: &str| {
        Op::MoveNode(MoveNode {
            id: Id::new(id).unwrap(),
            parent: Id::new("s1").unwrap(),
            order: Order::new("z").unwrap(),
        })
    };
    assert_eq!(user(&s, mv("nobody")), Some(Code::NotFound));
    assert_eq!(user(&s, mv("film")), Some(Code::RootImmutable));
    // Not cascading: removing a scene orphans its layers.
    assert_eq!(
        user(
            &s,
            batch(vec![unset("constraints/cut_on_downbeat"), remove("s2")])
        ),
        Some(Code::DanglingReference)
    );
    // A scene cannot sit inside a scene.
    let into_child = Op::MoveNode(MoveNode {
        id: Id::new("s1").unwrap(),
        parent: Id::new("s2").unwrap(),
        order: Order::new("z").unwrap(),
    });
    assert_eq!(user(&s, into_child), Some(Code::KindParent));
}

#[test]
fn removing_an_absent_node_is_a_no_op() {
    let s = state("01-tek-baslik");
    let after = accept(
        Some(&s),
        &proposal(5, ActorKind::User, remove("nobody")),
        hooks(),
    )
    .unwrap();
    assert_eq!(after.hash(), s.hash());
}

#[test]
fn path_codes() {
    let s = state("02-kart-basliktan-sonra");
    let any = json(r#"{"ms":1}"#);
    for path in [
        "schema",
        "nodes",
        "nodes/card",
        "nodes/card/kind",
        "nodes/card/parent",
        "nodes/card/order",
        "nodes/s2/timing/mode",
        "nodes/card/props/text/text",
        "nodes/card/nosuchfield",
        "nodes/card/transition_in",
        "constraints/cut_on_downbeat/delta",
        "constraints/cut_on_downbeat/kind",
        "tokens/ease.glide/srgb",
        "assets/font_display/kind",
        "nodes/nobody/props/x",
        "constraints/nobody/delta",
    ] {
        assert_eq!(
            user(&s, set(path, any.clone())),
            Some(Code::UnwritablePath),
            "set {path}"
        );
    }
    // Kind-dependent records: `delta` belongs to an offset.
    assert_eq!(
        user(
            &s,
            set(
                "constraints/card_overlaps_title/delta",
                json(r#"{"ms":-100}"#)
            )
        ),
        None
    );
    assert_eq!(
        user(&s, unset("nodes/card/timing")),
        Some(Code::RequiredField)
    );
    assert_eq!(
        user(&s, unset("constraints/card_overlaps_title/delta")),
        Some(Code::RequiredField)
    );
    assert_eq!(user(&s, unset("nodes/card")), Some(Code::UnwritablePath));
    assert_eq!(
        user(&s, unset("nodes/card/kind")),
        Some(Code::UnwritablePath)
    );
    // Absent entries and absent parents: nothing to remove.
    assert_eq!(user(&s, unset("constraints/nobody")), None);
    assert_eq!(user(&s, unset("constraints/nobody/delta")), None);
    assert_eq!(
        user(&s, unset("nodes/film/tempo/origin_ms")),
        Some(Code::RequiredField)
    );
    // Optional fields go; a needed one leaves a dangling reference behind.
    assert_eq!(user(&s, unset("nodes/s2/transition_in")), None);
    assert_eq!(
        user(&s, unset("nodes/film/tempo")),
        Some(Code::TempoMissing)
    );
}

#[test]
fn batch_shape() {
    let s = state("01-tek-baslik");
    let ok = set("nodes/title/props/x", json(r#"{"px":900}"#));
    assert_eq!(user(&s, batch(vec![ok.clone()])), Some(Code::BatchShape));
    assert_eq!(
        user(
            &s,
            batch(vec![ok.clone(), batch(vec![ok.clone(), ok.clone()])])
        ),
        Some(Code::BatchShape)
    );
    let migrate = Op::MigrateSchema(MigrateSchema { from: 1, to: 2 });
    assert_eq!(
        code_of(&s, ActorKind::System, batch(vec![ok.clone(), migrate])),
        Some(Code::BatchShape)
    );
    assert_eq!(user(&s, batch(vec![ok.clone(), ok])), None);
}

#[test]
fn migration_and_versions() {
    let s = state("01-tek-baslik");
    let migrate = |from, to| Op::MigrateSchema(MigrateSchema { from, to });
    assert_eq!(user(&s, migrate(1, 2)), Some(Code::ActorNotAllowed));
    assert_eq!(
        code_of(&s, ActorKind::Agent, migrate(1, 2)),
        Some(Code::ActorNotAllowed)
    );
    assert_eq!(
        code_of(&s, ActorKind::System, migrate(1, 3)),
        Some(Code::SchemaVersion)
    );
    // `from` must be the document's version: 2 → 3 is published, but this one is at 1.
    assert_eq!(
        code_of(&s, ActorKind::System, migrate(2, 3)),
        Some(Code::SchemaVersion)
    );
    assert_eq!(code_of(&s, ActorKind::System, migrate(1, 2)), None);
    // At schema 2, 2 → 3 is published and 3 → 4 is not.
    let at_two = state("07-uzamsal");
    assert_eq!(code_of(&at_two, ActorKind::System, migrate(2, 3)), None);
    assert_eq!(
        code_of(&at_two, ActorKind::System, migrate(3, 4)),
        Some(Code::SchemaVersion)
    );
    let mut p = proposal(
        7,
        ActorKind::User,
        set("nodes/title/props/x", json(r#"{"px":1}"#)),
    );
    // A record for another version than the document's.
    p.schema_ver = 2;
    assert_eq!(
        accept(Some(&s), &p, hooks()).unwrap_err().code,
        Code::SchemaVersion
    );
    // A version this engine does not know.
    p.schema_ver = 4;
    assert_eq!(
        accept(Some(&s), &p, hooks()).unwrap_err().code,
        Code::SchemaVersion
    );
    assert_eq!(
        accept(None, &p, hooks()).unwrap_err().code,
        Code::SchemaVersion
    );
}

#[test]
fn locks_stop_agents_only() {
    let s = state("03-m2-0001-54-67");
    let text = || {
        set(
            "nodes/s20_wordmark/props/text",
            json(r#"{"text":"aurmotion studio"}"#),
        )
    };
    assert_eq!(code_of(&s, ActorKind::Agent, text()), Some(Code::Locked));
    assert_eq!(code_of(&s, ActorKind::User, text()), None);
    assert_eq!(code_of(&s, ActorKind::System, text()), None);
    // A sibling of the locked path is free; the node above it is not.
    assert_eq!(
        code_of(
            &s,
            ActorKind::Agent,
            set("nodes/s20_wordmark/props/x", json(r#"{"px":900}"#))
        ),
        None
    );
    assert_eq!(
        code_of(
            &s,
            ActorKind::Agent,
            set("nodes/s20_wordmark/props", json("{}"))
        ),
        Some(Code::Locked)
    );
    assert_eq!(
        code_of(&s, ActorKind::Agent, remove("s20_wordmark")),
        Some(Code::Locked)
    );
    // Agents cannot lift a lock, or add one.
    assert_eq!(
        code_of(&s, ActorKind::Agent, unset("locks/wordmark_text")),
        Some(Code::Locked)
    );
    let lock = json(r#"{"path":"nodes/s17","cause":"x"}"#);
    assert_eq!(
        code_of(&s, ActorKind::Agent, set("locks/new_lock", lock)),
        Some(Code::Locked)
    );
    // Inside a batch, one locked op is enough.
    let free = set("nodes/s20_wordmark/props/x", json(r#"{"px":900}"#));
    assert_eq!(
        code_of(&s, ActorKind::Agent, batch(vec![free, text()])),
        Some(Code::Locked)
    );
}

#[test]
fn a_rejected_record_changes_nothing() {
    let mut branch = born("02-kart-basliktan-sonra");
    let before = branch.state().unwrap().clone();
    let good = set("nodes/card/props/x", json(r#"{"px":100}"#));
    let bad = set("nodes/card/props/x", json(r#"{"px":"a"}"#));
    let op = batch(vec![good, bad, remove("card")]);
    assert!(matches!(
        branch.submit(proposal(2, ActorKind::User, op), hooks()),
        Outcome::Rejected(_)
    ));
    assert_eq!(branch.state().unwrap(), &before);
    assert_eq!(branch.seq(), 1);
}

#[test]
fn a_second_delivery_returns_the_first_outcome() {
    let mut branch = born("01-tek-baslik");
    let p = proposal(
        2,
        ActorKind::User,
        set("nodes/title/props/x", json(r#"{"px":100}"#)),
    );
    assert_eq!(branch.submit(p.clone(), hooks()), Outcome::Accepted(2));
    let hash = branch.state().unwrap().hash();
    // Same op_id, different content: still the first outcome, nothing applied.
    let mut again = p;
    again.op = set("nodes/title/props/x", json(r#"{"px":200}"#));
    assert_eq!(branch.submit(again, hooks()), Outcome::Accepted(2));
    assert_eq!(branch.state().unwrap().hash(), hash);
    assert_eq!(branch.records().len(), 2);
}

#[test]
fn last_writer_wins_by_seq() {
    let mut branch = born("01-tek-baslik");
    let mut a = proposal(
        2,
        ActorKind::User,
        set("nodes/title/props/x", json(r#"{"px":100}"#)),
    );
    let mut b = proposal(
        3,
        ActorKind::Agent,
        set("nodes/title/props/x", json(r#"{"px":200}"#)),
    );
    // Both were written against seq 1; the server orders them, b last.
    a.parent_seq = 1;
    b.parent_seq = 1;
    branch.submit(a, hooks());
    branch.submit(b, hooks());
    let x = branch
        .state()
        .unwrap()
        .value()
        .get("nodes")
        .and_then(|n| n.get("title"))
        .and_then(|t| t.get("props"))
        .and_then(|p| p.get("x"))
        .cloned();
    assert_eq!(x, Some(json(r#"{"px":200}"#)));
}

#[test]
fn snapshot_plus_rest_equals_full_replay() {
    let mut branch = born("02-kart-basliktan-sonra");
    for (i, px) in [100, 200, 300, 400].into_iter().enumerate() {
        let n = u64::try_from(i).unwrap() + 2;
        branch.submit(
            proposal(
                n,
                ActorKind::User,
                set("nodes/card/props/x", json(&format!(r#"{{"px":{px}}}"#))),
            ),
            hooks(),
        );
    }
    let records = branch.records().to_vec();
    let full = replay(None, &records, hooks()).unwrap();
    let head = replay(None, &records[..2], hooks()).unwrap();
    let snapshot = head.snapshot().unwrap();
    let resumed = replay(Some(&snapshot), &records[2..], hooks()).unwrap();
    assert_eq!(
        resumed.state().unwrap().canonical(),
        full.state().unwrap().canonical()
    );
    assert_eq!(
        resumed.state().unwrap().canonical(),
        branch.state().unwrap().canonical()
    );
    assert_eq!(resumed.seq(), 5);
    // A gap is refused.
    assert!(replay(Some(&snapshot), &records[3..], hooks()).is_err());
}

/// Every field of every example can be set to its own value, except the ones the spec makes
/// immutable; this keeps the path shapes in step with the types.
#[test]
fn every_writable_path_round_trips() {
    const ATOMIC: [&str; 10] = [
        "timing", "fps", "canvas", "at", "duration", "overlap", "min_gap", "delta", "shift",
        "value",
    ];
    const FIXED: [&str; 3] = ["kind", "parent", "order"];
    fn walk(
        s: &State,
        path: &str,
        value: &BTreeMap<String, Value>,
        in_props: bool,
        out: &mut Vec<String>,
    ) {
        for (key, item) in value {
            let p = if path.is_empty() {
                key.clone()
            } else {
                format!("{path}/{key}")
            };
            let writable = !(FIXED.contains(&key.as_str())
                || p == "schema"
                || p == "nodes"
                || (path == "nodes"));
            let got = user(s, set(&p, item.clone()));
            if writable {
                assert_eq!(got, None, "set {p}");
                out.push(p.clone());
            } else {
                assert_eq!(got, Some(Code::UnwritablePath), "set {p}");
            }
            let atomic = in_props || ATOMIC.contains(&key.as_str());
            if let (Value::Object(inner), false) = (item, atomic) {
                walk(s, &p, inner, key == "props", out);
            }
        }
    }
    for name in [
        "02-kart-basliktan-sonra",
        "03-m2-0001-54-67",
        "05-elle-sabitleme",
        "06-veri-tablosu",
        "07-uzamsal",
    ] {
        let s = state(name);
        let mut written = Vec::new();
        walk(&s, "", s.value().as_object().unwrap(), false, &mut written);
        assert!(written.len() > 50, "{name}: only {} paths", written.len());
    }
}

/// The rows of `spec/04` §3's path table that schema 2 and A4.2's report added: the
/// transition, the shutter, the grain and the spatial constraints' fields.
#[test]
fn the_path_table_of_spec_04_section_3() {
    let two = state("02-kart-basliktan-sonra");
    let tr = r#"{"bond":"persistent_element","via":"closing","overlap":{"ms":0},"cause":"Kapanış cümlesi kalır"}"#;
    assert_eq!(user(&two, set("nodes/s2/transition_in", json(tr))), None);
    assert_eq!(user(&two, unset("nodes/s2/transition_in")), None);
    assert_eq!(
        user(
            &two,
            set("nodes/s2/transition_in/overlap", json(r#"{"ms":60}"#))
        ),
        None
    );
    assert_eq!(
        user(
            &two,
            set("nodes/s2/transition_in/via", json(r#""closing""#))
        ),
        None
    );
    // From a bond to `none`, `via` goes in the same batch.
    assert_eq!(
        user(&two, set("nodes/s2/transition_in/bond", json(r#""none""#))),
        Some(Code::ViaScope)
    );
    assert_eq!(
        user(
            &two,
            batch(vec![
                set("nodes/s2/transition_in/bond", json(r#""none""#)),
                unset("nodes/s2/transition_in/via"),
            ])
        ),
        None
    );
    assert_eq!(
        user(&two, unset("nodes/s2/transition_in/overlap")),
        Some(Code::RequiredField)
    );
    // The first scene has no transition to write into.
    assert_eq!(
        user(
            &two,
            set("nodes/s1/transition_in/overlap", json(r#"{"ms":0}"#))
        ),
        Some(Code::UnwritablePath)
    );

    let space = state("07-uzamsal");
    assert_eq!(user(&space, unset("nodes/film/shutter")), None);
    assert_eq!(
        user(&space, set("nodes/film/shutter/angle_mdeg", json("90000"))),
        None
    );
    assert_eq!(
        user(
            &space,
            set("constraints/title_centered/delta_px", json("-40"))
        ),
        None
    );
    assert_eq!(
        user(
            &space,
            set("constraints/subtitle_below/min_px", json("160"))
        ),
        None
    );
    assert_eq!(
        user(&space, set("constraints/title_centered/min_px", json("0"))),
        Some(Code::UnwritablePath)
    );
    let data = state("06-veri-tablosu");
    assert_eq!(
        user(&data, set("nodes/film/grain/sigma_milli", json("1000"))),
        None
    );
    assert_eq!(
        user(&data, unset("nodes/film/grain/seed")),
        Some(Code::RequiredField)
    );
    assert_eq!(
        user(
            &data,
            set("nodes/film/shutter", json(r#"{"angle_mdeg":180000}"#))
        ),
        None
    );
    // A schema 1 document refuses the same write: the shutter is schema 2.
    let one = state("01-tek-baslik");
    assert_eq!(
        user(
            &one,
            set("nodes/film/shutter", json(r#"{"angle_mdeg":180000}"#))
        ),
        Some(Code::SchemaVersion)
    );
}

#[test]
fn proposals_parse_with_the_envelope_at_the_top() {
    let text = r#"{
      "op_id": "0192e4c8-0000-7000-8000-000000000001",
      "document_id": "0192e4c8-0000-7000-8000-00000000d0c0",
      "branch_id": "0192e4c8-0000-7000-8000-0000000b0001",
      "parent_seq": 0,
      "actor": { "kind": "agent", "id": "director@3" },
      "hlc": { "ms": 1761264000000, "counter": 0 },
      "schema_ver": 1,
      "type": "unset",
      "payload": { "path": "constraints/card_overlaps_title" }
    }"#;
    let p: Proposal = atelier_doc::parse_proposal(text.as_bytes()).unwrap();
    assert_eq!(p.op, unset("constraints/card_overlaps_title"));
    let value = atelier_doc::to_value(&p).unwrap();
    assert_eq!(value, json(text));
    let code = |t: &str| {
        atelier_doc::parse_proposal(t.as_bytes())
            .unwrap_err()
            .code()
    };
    assert_eq!(
        code(&text.replace(r#""schema_ver": 1,"#, r#""schema_ver": 1, "extra": 1,"#)),
        Code::UnknownField
    );
    assert_eq!(
        code(&text.replace(r#""type": "unset","#, r#""type": "drop","#)),
        Code::WrongType
    );
    assert_eq!(
        code(&text.replace(
            r#""payload": { "path": "constraints/card_overlaps_title" }"#,
            r#""payload": ["constraints/card_overlaps_title"]"#
        )),
        Code::WrongType
    );
    assert_eq!(
        code(&text.replace(
            "0192e4c8-0000-7000-8000-000000000001",
            "0192E4C8-0000-7000-8000-000000000001"
        )),
        Code::SyntaxId
    );
    assert_eq!(
        code(&text.replace(
            r#""path": "constraints/card_overlaps_title""#,
            r#""path": "constraints//x""#
        )),
        Code::SyntaxId
    );
    let record = text.replacen('{', r#"{ "seq": 4,"#, 1);
    assert_eq!(atelier_doc::parse_record(record.as_bytes()).unwrap().seq, 4);
}
