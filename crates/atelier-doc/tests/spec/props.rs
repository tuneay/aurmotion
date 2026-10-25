//! Property tests (`spec/01` §8, `spec/04` §8).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::OnceLock;

use atelier_doc::{
    ActorKind, Batch, Branch, Code, Id, InsertNode, MoveNode, Op, Order, Outcome, Path, RemoveNode,
    State, Unset, Value, accept, canonical_bytes, encode, parse, parse_document, replay,
};
use proptest::prelude::*;

use crate::common::{
    EXAMPLES, birth, birth_proposal, example, example_bytes, hooks, proposal, set,
};

fn born(name: &str) -> &'static State {
    static STATES: OnceLock<BTreeMap<&'static str, State>> = OnceLock::new();
    let states = STATES.get_or_init(|| {
        EXAMPLES
            .iter()
            .map(|&name| {
                let mut branch = Branch::new();
                branch.submit(birth_proposal(1, ActorKind::User, &example(name)), hooks());
                (name, branch.state().unwrap().clone())
            })
            .collect()
    });
    &states[name]
}

fn json(text: &str) -> Value {
    parse(text.as_bytes()).unwrap()
}

// ---- values: round trip, order and whitespace ----

/// Text the parser accepts: NFC by construction (precomposed letters only), no forbidden
/// characters, with the three escaped ones and a few that may be written escaped.
fn text() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9çğıöşüÇĞİÖŞÜ _./\"\\\\\n-]{0,12}"
}

fn value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(Value::Bool),
        (-atelier_doc::MAX_SAFE_INT..=atelier_doc::MAX_SAFE_INT).prop_map(Value::Int),
        text().prop_map(Value::String),
    ];
    leaf.prop_recursive(4, 48, 6, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..6).prop_map(Value::Array),
            prop::collection::btree_map("[a-z_.]{1,6}", inner, 0..6).prop_map(Value::Object),
        ]
    })
}

/// Writes `value` as JSON with shuffled members, random whitespace and random (but valid)
/// escapes, driven by `seed`.
fn scramble(value: &Value, seed: u64) -> Vec<u8> {
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn pick(&mut self, n: usize) -> usize {
            usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
        }
    }
    fn ws(out: &mut String, rng: &mut Rng) {
        for _ in 0..rng.pick(3) {
            out.push([' ', '\t', '\n', '\r'][rng.pick(4)]);
        }
    }
    fn string(out: &mut String, s: &str, rng: &mut Rng) {
        out.push('"');
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str(if rng.pick(2) == 0 { "\\n" } else { "\\u000a" }),
                '/' if rng.pick(2) == 0 => out.push_str("\\/"),
                c if rng.pick(8) == 0 => {
                    let mut units = [0u16; 2];
                    for unit in c.encode_utf16(&mut units) {
                        let _ = write!(out, "\\u{unit:04X}");
                    }
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }
    fn write(out: &mut String, value: &Value, rng: &mut Rng) {
        ws(out, rng);
        match value {
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Value::String(s) => string(out, s, rng),
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write(out, item, rng);
                }
                ws(out, rng);
                out.push(']');
            }
            Value::Object(map) => {
                let mut entries: Vec<_> = map.iter().collect();
                for i in (1..entries.len()).rev() {
                    entries.swap(i, rng.pick(i + 1));
                }
                out.push('{');
                for (i, (k, v)) in entries.into_iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    ws(out, rng);
                    string(out, k, rng);
                    ws(out, rng);
                    out.push(':');
                    write(out, v, rng);
                }
                ws(out, rng);
                out.push('}');
            }
        }
        ws(out, rng);
    }
    let mut out = String::new();
    write(&mut out, value, &mut Rng(seed | 1));
    out.into_bytes()
}

proptest! {
    #[test]
    fn values_round_trip(v in value(), seed in any::<u64>()) {
        let canonical = encode(&v);
        prop_assert_eq!(parse(&canonical).unwrap(), v.clone());
        prop_assert_eq!(parse(&scramble(&v, seed)).unwrap(), v);
    }

    #[test]
    fn documents_are_independent_of_member_order_and_whitespace(i in 0..EXAMPLES.len(), seed in any::<u64>()) {
        let name = EXAMPLES[i];
        let value = parse(&example_bytes(name)).unwrap();
        let doc = parse_document(&scramble(&value, seed)).unwrap();
        prop_assert_eq!(canonical_bytes(&doc).unwrap(), born(name).canonical().to_vec());
        // parse(encode(x)) = x on the typed document too.
        prop_assert_eq!(parse_document(&canonical_bytes(&doc).unwrap()).unwrap(), doc);
    }
}

// ---- operations: purity, snapshots, last writer, atomicity, locks ----

const LAYERS: [&str; 3] = ["title", "card", "closing"];
const NODES: [&str; 7] = ["film", "s1", "s2", "title", "card", "closing", "extra"];
const PATHS: [&str; 8] = [
    "nodes/card/props/x",
    "nodes/title/props/text",
    "nodes/s2/transition_in",
    "constraints/cut_on_downbeat",
    "constraints/card_overlaps_title/delta",
    "tokens/color.ink",
    "nodes/film/tempo",
    "locks/l0",
];

fn id(s: &str) -> Id {
    Id::new(s).unwrap()
}

/// One operation against example 02, valid or not.
fn op() -> impl Strategy<Value = Op> {
    let simple = prop_oneof![
        (0..LAYERS.len(), text()).prop_map(|(l, t)| {
            let mut v = BTreeMap::new();
            v.insert("text".to_owned(), Value::String(t));
            set(&format!("nodes/{}/props/text", LAYERS[l]), Value::Object(v))
        }),
        (-2000i64..2000).prop_map(|ms| set(
            "constraints/card_overlaps_title/delta",
            json(&format!(r#"{{"ms":{ms}}}"#))
        )),
        (-50i64..5000).prop_map(|px| set("nodes/card/props/x", json(&format!(r#"{{"px":{px}}}"#)))),
        prop::sample::select(vec!["c", "d", "bb", "a1", "a"]).prop_map(|order| {
            let mut node = parse(&example_bytes("02-kart-basliktan-sonra"))
                .unwrap()
                .get("nodes")
                .unwrap()
                .get("card")
                .unwrap()
                .clone();
            node.as_object_mut()
                .unwrap()
                .insert("order".into(), Value::String(order.into()));
            Op::InsertNode(InsertNode {
                id: id("extra"),
                node,
            })
        }),
        (0..NODES.len()).prop_map(|n| Op::RemoveNode(RemoveNode { id: id(NODES[n]) })),
        (
            0..NODES.len(),
            0..NODES.len(),
            prop::sample::select(vec!["c", "z", "a"])
        )
            .prop_map(|(n, p, o)| {
                Op::MoveNode(MoveNode {
                    id: id(NODES[n]),
                    parent: id(NODES[p]),
                    order: Order::new(o).unwrap(),
                })
            }),
        (0..PATHS.len()).prop_map(|p| set(
            "locks/l0",
            json(&format!(r#"{{"path":"{}","cause":"Onaylı"}}"#, PATHS[p]))
        )),
        (0..PATHS.len()).prop_map(|p| Op::Unset(Unset {
            path: Path::new(PATHS[p]).unwrap()
        })),
        Just(set("nodes/card/props/x", json(r#"{"px":"geçersiz"}"#))),
    ];
    prop_oneof![
        4 => simple.clone(),
        1 => prop::collection::vec(simple, 0..4).prop_map(|ops| Op::Batch(Batch { ops })),
    ]
}

fn actor() -> impl Strategy<Value = ActorKind> {
    prop_oneof![
        Just(ActorKind::User),
        Just(ActorKind::Agent),
        Just(ActorKind::System)
    ]
}

/// Actions: an operation by an actor, sometimes re-sending an earlier `op_id`.
fn actions() -> impl Strategy<Value = Vec<(ActorKind, Op, Option<usize>)>> {
    prop::collection::vec(
        (actor(), op(), prop::option::weighted(0.1, 0..20usize)),
        1..16,
    )
}

fn run(actions: &[(ActorKind, Op, Option<usize>)]) -> (Branch, Vec<Outcome>) {
    let mut branch = Branch::new();
    branch.submit(
        proposal(
            1,
            ActorKind::User,
            birth(&example("02-kart-basliktan-sonra")),
        ),
        hooks(),
    );
    let outcomes = actions
        .iter()
        .enumerate()
        .map(|(i, (kind, op, again))| {
            let n = again.filter(|j| *j < i).unwrap_or(i);
            branch.submit(
                proposal(u64::try_from(n).unwrap() + 2, *kind, op.clone()),
                hooks(),
            )
        })
        .collect();
    (branch, outcomes)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn two_replays_reach_the_same_hash(actions in actions(), cut in any::<prop::sample::Index>()) {
        let (a, outcomes_a) = run(&actions);
        let (b, outcomes_b) = run(&actions);
        prop_assert_eq!(&outcomes_a, &outcomes_b);
        prop_assert_eq!(a.state().unwrap().canonical(), b.state().unwrap().canonical());
        prop_assert_eq!(a.state().unwrap().hash(), b.state().unwrap().hash());

        // The log alone rebuilds the state, from the start or from any snapshot.
        let records = a.records();
        let full = replay(None, records, hooks()).unwrap();
        prop_assert_eq!(full.state().unwrap().canonical(), a.state().unwrap().canonical());
        let k = cut.index(records.len());
        let head = replay(None, &records[..=k], hooks()).unwrap();
        let resumed = replay(head.snapshot().as_ref(), &records[k + 1..], hooks()).unwrap();
        prop_assert_eq!(resumed.state().unwrap().canonical(), a.state().unwrap().canonical());

        // A re-sent op_id never adds a record.
        let accepted = outcomes_a.iter().filter(|o| matches!(o, Outcome::Accepted(_))).count();
        let distinct: std::collections::BTreeSet<_> = outcomes_a.iter().filter_map(|o| match o {
            Outcome::Accepted(seq) => Some(*seq),
            Outcome::Rejected(_) => None,
        }).collect();
        prop_assert_eq!(records.len(), 1 + distinct.len());
        prop_assert!(accepted >= distinct.len());
    }

    #[test]
    fn the_last_write_by_seq_wins(writes in prop::collection::vec((actor(), 0i64..5000), 1..10)) {
        let mut branch = Branch::new();
        branch.submit(proposal(1, ActorKind::User, birth(&example("01-tek-baslik"))), hooks());
        for (i, (kind, px)) in writes.iter().enumerate() {
            let mut p = proposal(u64::try_from(i).unwrap() + 2, *kind, set("nodes/title/props/x", json(&format!(r#"{{"px":{px}}}"#))));
            // Every writer saw only the birth: concurrent writes, ordered by the server.
            p.parent_seq = 1;
            let outcome = branch.submit(p, hooks());
            prop_assert!(matches!(outcome, Outcome::Accepted(_)));
        }
        let x = branch.state().unwrap().value().get("nodes").and_then(|n| n.get("title")).and_then(|t| t.get("props")).and_then(|p| p.get("x")).cloned();
        let last = writes.last().unwrap().1;
        prop_assert_eq!(x, Some(json(&format!(r#"{{"px":{last}}}"#))));
    }

    #[test]
    fn a_batch_is_all_or_nothing(
        good in prop::collection::vec(-50i64..5000, 1..5),
        at in any::<prop::sample::Index>(),
        fails_on_apply in any::<bool>(),
    ) {
        let state = born("02-kart-basliktan-sonra");
        let mut ops: Vec<Op> = good.iter().map(|px| set("nodes/card/props/x", json(&format!(r#"{{"px":{px}}}"#)))).collect();
        // One op that no later op can repair: it fails when applied (step 3), or it leaves a
        // value of the wrong type that is only seen when the result is validated (step 4).
        let bad = if fails_on_apply {
            Op::Unset(Unset { path: Path::new("nodes/card/timing").unwrap() })
        } else {
            set("nodes/card/props/y", json(r#"{"px":"geçersiz"}"#))
        };
        ops.insert(at.index(ops.len() + 1), bad);
        let rejected = accept(Some(state), &proposal(2, ActorKind::User, Op::Batch(Batch { ops })), hooks());
        prop_assert!(rejected.is_err());
        // Without the bad op the same writes pass, and the last one is the value.
        let ops: Vec<Op> = good.iter().map(|px| set("nodes/card/props/x", json(&format!(r#"{{"px":{px}}}"#)))).collect();
        let ok = if ops.len() == 1 { ops.into_iter().next().unwrap() } else { Op::Batch(Batch { ops }) };
        prop_assert!(accept(Some(state), &proposal(3, ActorKind::User, ok), hooks()).is_ok());
    }

    #[test]
    fn locks_stop_agents_and_only_agents(p in prop::sample::select(vec![
        "nodes/s20_wordmark/props/text",
        "nodes/s20_wordmark/props",
        "nodes/s20_wordmark",
        "locks/wordmark_text",
        "locks/wordmark_text/cause",
        "locks/other",
    ]), kind in actor()) {
        let state = born("03-m2-0001-54-67");
        let op = if p == "nodes/s20_wordmark" {
            Op::RemoveNode(RemoveNode { id: id("s20_wordmark") })
        } else {
            Op::Unset(Unset { path: Path::new(p).unwrap() })
        };
        let code = accept(Some(state), &proposal(2, kind, op), hooks()).err().map(|r| r.code);
        if kind == ActorKind::Agent {
            prop_assert_eq!(code, Some(Code::Locked));
        } else {
            prop_assert_ne!(code, Some(Code::Locked));
        }
    }
}
