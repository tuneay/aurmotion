//! Fuzzing on the stable toolchain (`spec/01` §8, `spec/04` §8): the parser and the applier
//! never crash; every input is accepted or rejected with a code. Inputs are random bytes,
//! mutated examples, and random proposals shaped like real ones.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use atelier_doc::{
    ActorKind, Branch, Value, accept, canonical_bytes, encode, parse, parse_document,
    parse_proposal, parse_record, validate,
};
use proptest::prelude::*;

use crate::common::{EXAMPLES, birth, example, example_bytes, hooks, proposal};

fn m2() -> &'static atelier_doc::State {
    static STATE: OnceLock<atelier_doc::State> = OnceLock::new();
    STATE.get_or_init(|| {
        let mut branch = Branch::new();
        branch.submit(
            proposal(1, ActorKind::User, birth(&example("03-m2-0001-54-67"))),
            hooks(),
        );
        branch.state().unwrap().clone()
    })
}

/// A rejection always names a code: `Issues` is never empty, by construction.
fn check_document_bytes(bytes: &[u8]) {
    match parse_document(bytes) {
        Err(issues) => assert_eq!(issues.code(), issues.as_slice()[0].code),
        Ok(doc) => {
            let _ = validate(&doc);
            let canonical = canonical_bytes(&doc).unwrap();
            let again = parse_document(&canonical).unwrap();
            assert_eq!(canonical_bytes(&again).unwrap(), canonical);
        }
    }
}

#[derive(Clone, Debug)]
enum Mutation {
    Flip(usize, u8),
    Insert(usize, u8),
    Delete(usize, usize),
    Repeat(usize, usize),
}

fn mutate(mut bytes: Vec<u8>, mutations: &[Mutation]) -> Vec<u8> {
    for m in mutations {
        let len = bytes.len().max(1);
        match *m {
            Mutation::Flip(i, b) => {
                if let Some(x) = bytes.get_mut(i % len) {
                    *x ^= b;
                }
            }
            Mutation::Insert(i, b) => bytes.insert((i % len).min(bytes.len()), b),
            Mutation::Delete(i, n) => {
                let start = (i % len).min(bytes.len());
                let end = (start + n % 16).min(bytes.len());
                bytes.drain(start..end);
            }
            Mutation::Repeat(i, n) => {
                let start = (i % len).min(bytes.len());
                let end = (start + n % 64).min(bytes.len());
                let chunk = bytes[start..end].to_vec();
                bytes.splice(end..end, chunk);
            }
        }
    }
    bytes
}

fn mutation() -> impl Strategy<Value = Mutation> {
    // JSON's structural bytes and a few that break UTF-8, NFC and the grammars.
    let byte = prop_oneof![
        prop::sample::select(b"{}[],:\"\\-0.e9nultrfa \n/".to_vec()),
        any::<u8>(),
    ];
    prop_oneof![
        (any::<usize>(), any::<u8>()).prop_map(|(i, b)| Mutation::Flip(i, b)),
        (any::<usize>(), byte).prop_map(|(i, b)| Mutation::Insert(i, b)),
        (any::<usize>(), any::<usize>()).prop_map(|(i, n)| Mutation::Delete(i, n)),
        (any::<usize>(), any::<usize>()).prop_map(|(i, n)| Mutation::Repeat(i, n)),
    ]
}

const WORDS: [&str; 24] = [
    "type",
    "payload",
    "id",
    "node",
    "path",
    "value",
    "ops",
    "parent",
    "order",
    "from",
    "to",
    "kind",
    "nodes",
    "film",
    "s1",
    "s20_wordmark",
    "constraints",
    "locks",
    "tokens",
    "props",
    "text",
    "set",
    "batch",
    "insert_node",
];

/// A random JSON value over the operations' vocabulary.
fn fragment() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(Value::Bool),
        (-5000i64..5000).prop_map(Value::Int),
        prop::sample::select(WORDS.to_vec()).prop_map(|w| Value::String(w.into())),
        prop::sample::select(vec![
            "nodes/s20_wordmark/props/text",
            "nodes/s17/timing",
            "constraints/iris_on_beat/shift",
            "locks/wordmark_text",
            "tokens/color.ink/srgb",
            "nodes/film/tempo/bpm_milli",
            "assets/logo_mark/hash",
        ])
        .prop_map(|p| Value::String(p.into())),
    ];
    leaf.prop_recursive(5, 40, 5, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
            prop::collection::btree_map(
                prop::sample::select(WORDS.to_vec()).prop_map(str::to_owned),
                inner,
                0..4
            )
            .prop_map(Value::Object),
        ]
    })
}

/// Every path and value of the M2 document: material for operations that are often valid.
fn subtrees() -> &'static [(String, Value)] {
    static ALL: OnceLock<Vec<(String, Value)>> = OnceLock::new();
    ALL.get_or_init(|| {
        fn walk(path: &str, value: &Value, out: &mut Vec<(String, Value)>) {
            if let Value::Object(map) = value {
                for (k, v) in map {
                    let p = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path}/{k}")
                    };
                    out.push((p.clone(), v.clone()));
                    walk(&p, v, out);
                }
            }
        }
        let mut out = Vec::new();
        walk("", m2().value(), &mut out);
        out
    })
}

fn node_ids() -> Vec<String> {
    m2().value()
        .get("nodes")
        .and_then(Value::as_object)
        .unwrap()
        .keys()
        .cloned()
        .chain(["fresh".to_owned()])
        .collect()
}

fn s(text: &str) -> Value {
    Value::String(text.to_owned())
}

fn obj(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    )
}

/// One operation as JSON: well-shaped with real paths and values, or a random fragment.
fn op_json() -> impl Strategy<Value = Value> {
    let n = subtrees().len();
    let ids = node_ids();
    let id = prop::sample::select(ids.clone());
    let order = prop::sample::select(vec!["a", "b", "z", "c1"]);
    let simple = prop_oneof![
        (0..n, 0..n).prop_map(|(p, v)| obj(vec![
            ("type", s("set")),
            (
                "payload",
                obj(vec![
                    ("path", s(&subtrees()[p].0)),
                    ("value", subtrees()[v].1.clone())
                ])
            ),
        ])),
        (0..n).prop_map(|p| obj(vec![
            ("type", s("unset")),
            ("payload", obj(vec![("path", s(&subtrees()[p].0))]))
        ])),
        id.clone().prop_map(|i| obj(vec![
            ("type", s("remove_node")),
            ("payload", obj(vec![("id", s(&i))]))
        ])),
        (id.clone(), id.clone(), order).prop_map(|(i, p, o)| obj(vec![
            ("type", s("move_node")),
            (
                "payload",
                obj(vec![("id", s(&i)), ("parent", s(&p)), ("order", s(o))])
            ),
        ])),
        (id, 0..ids.len() - 1).prop_map(move |(i, from)| {
            let node = m2()
                .value()
                .get("nodes")
                .and_then(|n| n.get(&node_ids()[from]))
                .unwrap()
                .clone();
            obj(vec![
                ("type", s("insert_node")),
                ("payload", obj(vec![("id", s(&i)), ("node", node)])),
            ])
        }),
        (0i64..3, 0i64..3).prop_map(|(f, t)| obj(vec![
            ("type", s("migrate_schema")),
            (
                "payload",
                obj(vec![("from", Value::Int(f)), ("to", Value::Int(t))])
            ),
        ])),
        fragment().prop_map(|payload| obj(vec![("type", s("set")), ("payload", payload)])),
    ];
    prop_oneof![
        4 => simple.clone(),
        1 => prop::collection::vec(simple, 0..4)
            .prop_map(|ops| obj(vec![("type", s("batch")), ("payload", obj(vec![("ops", Value::Array(ops))]))])),
    ]
}

/// A proposal with a valid envelope around a random operation.
fn random_proposal() -> impl Strategy<Value = Value> {
    (
        op_json(),
        prop::sample::select(vec!["user", "agent", "system"]),
    )
        .prop_map(|(op, actor)| {
            let mut p = parse(
                br#"{
            "op_id": "0192e4c8-0000-7000-8000-000000000042",
            "document_id": "0192e4c8-0000-7000-8000-00000000d0c0",
            "branch_id": "0192e4c8-0000-7000-8000-0000000b0001",
            "parent_seq": 1, "hlc": {"ms": 1, "counter": 0}, "schema_ver": 1,
            "actor": {"kind": "user", "id": "user_1"}
        }"#,
            )
            .unwrap();
            let map: &mut BTreeMap<String, Value> = p.as_object_mut().unwrap();
            map.extend(op.as_object().unwrap().clone());
            map.get_mut("actor")
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert("kind".into(), s(actor));
            p
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn random_bytes_never_crash(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        check_document_bytes(&bytes);
        let _ = parse_proposal(&bytes);
        let _ = parse_record(&bytes);
    }

    #[test]
    fn mutated_examples_never_crash(i in 0..EXAMPLES.len(), mutations in prop::collection::vec(mutation(), 1..6)) {
        check_document_bytes(&mutate(example_bytes(EXAMPLES[i]), &mutations));
    }

    #[test]
    fn random_proposals_never_crash(p in random_proposal(), mutations in prop::collection::vec(mutation(), 0..3)) {
        let bytes = mutate(encode(&p), &mutations);
        if let Ok(proposal) = parse_proposal(&bytes) {
            // Accepted or rejected with a code, never a panic.
            match accept(Some(m2()), &proposal, hooks()) {
                Ok(state) => prop_assert!(parse_document(state.canonical()).is_ok()),
                Err(rejection) => prop_assert!(!rejection.issues.is_empty()),
            }
            let _ = accept(None, &proposal, hooks());
        }
    }
}
