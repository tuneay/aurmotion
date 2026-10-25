//! Shared helpers: the example documents and exact times.

use std::collections::BTreeMap;

use atelier_doc::{
    Actor, ActorKind, Batch, Change, Document, Fix, Fps, Hlc, Hooks, Id, InsertNode, Op, Path,
    Proposal, Rational, Set, Solvability, Source, Unset, Unsolvable, Uuid, Value, to_value,
};
use atelier_motion::Contracts;
use atelier_solver::{Solution, Solver};

pub(crate) fn hooks() -> Hooks<'static> {
    Hooks {
        primitives: &Contracts,
        solver: &Solver,
    }
}

pub(crate) fn proposal(n: u64, op: Op) -> Proposal {
    proposal_at(1, n, op)
}

/// A record written at `schema_ver`.
pub(crate) fn proposal_at(schema_ver: i64, n: u64, op: Op) -> Proposal {
    Proposal {
        op_id: Uuid::new(format!("0192e4c8-0000-7000-8000-{n:012x}")).unwrap(),
        document_id: Uuid::new("0192e4c8-0000-7000-8000-00000000d0c0").unwrap(),
        branch_id: Uuid::new("0192e4c8-0000-7000-8000-0000000b0001").unwrap(),
        parent_seq: 0,
        actor: Actor {
            kind: ActorKind::User,
            id: Source::new("user_1").unwrap(),
        },
        hlc: Hlc {
            ms: 1_761_264_000_000 + i64::try_from(n).unwrap(),
            counter: 0,
        },
        schema_ver,
        op,
    }
}

pub(crate) fn set(path: &str, value: Value) -> Op {
    Op::Set(Set {
        path: Path::new(path).unwrap(),
        value,
    })
}

/// The one batch that builds `doc` from the empty state (`spec/04` §8).
pub(crate) fn birth(doc: &Document) -> Op {
    let value = to_value(doc).unwrap();
    let maps: &BTreeMap<String, Value> = value.as_object().unwrap();
    let mut ops = Vec::new();
    for (id, node) in maps["nodes"].as_object().unwrap() {
        ops.push(Op::InsertNode(InsertNode {
            id: Id::new(id.clone()).unwrap(),
            node: node.clone(),
        }));
    }
    for map in ["constraints", "tokens", "assets", "locks"] {
        for (id, entry) in maps[map].as_object().unwrap() {
            ops.push(set(&format!("{map}/{id}"), entry.clone()));
        }
    }
    Op::Batch(Batch { ops })
}

/// Accepts every state: for building a conflicting document to look at.
struct Unsolved;

impl Solvability for Unsolved {
    fn check(&self, _doc: &Document) -> Result<(), Unsolvable> {
        Ok(())
    }
}

/// Hooks that accept every primitive and every state.
pub(crate) fn unsolved() -> Hooks<'static> {
    Hooks {
        primitives: &Contracts,
        solver: &Unsolved,
    }
}

pub(crate) const FPS60: Fps = Fps { num: 60, den: 1 };
pub(crate) const FPS30: Fps = Fps { num: 30, den: 1 };

pub(crate) fn example_bytes(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../spec/ornekler/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub(crate) fn example(name: &str) -> Document {
    atelier_doc::parse_document(&example_bytes(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// `num/den` ms.
pub(crate) const fn r(num: i64, den: i64) -> Rational {
    Rational { num, den }
}

/// Asserts an anchor's exact time and its frames at each rate given.
pub(crate) fn at(solution: &Solution, anchor: &str, ms: Rational, frames: &[(Fps, i64)]) {
    assert_eq!(solution.ms(anchor), Some(ms), "{anchor}");
    for &(fps, f) in frames {
        assert_eq!(solution.frame(anchor, fps), Some(f), "{anchor} at {fps:?}");
    }
}

/// `to − from` in exact ms.
pub(crate) fn span(solution: &Solution, from: &str, to: &str) -> Rational {
    let d = solution.ticks(to).unwrap() - solution.ticks(from).unwrap();
    atelier_solver::ms(d, solution.ticks_per_ms()).unwrap()
}

fn get<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('/').try_fold(value, |v, part| v.get(part))
}

fn object(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    )
}

/// The record a remedy option stands for, at its boundary value.
pub(crate) fn remedy_op(doc: &Document, fix: &Fix) -> Op {
    let path = fix.path.as_str();
    let state = to_value(doc).unwrap();
    match &fix.change {
        Change::Remove => Op::Unset(Unset {
            path: Path::new(path).unwrap(),
        }),
        Change::Set(value) => set(path, value.clone()),
        // A time change at a prop path is the prop's `time` value (ADR 0028).
        Change::AtMost(t) | Change::AtLeast(t) if path.contains("/props/") => {
            set(path, object(vec![("time", to_value(t).unwrap())]))
        }
        Change::AtMost(t) | Change::AtLeast(t) => set(path, to_value(t).unwrap()),
        Change::FixedAtMost(t) | Change::FixedAtLeast(t) => set(
            path,
            object(vec![
                ("mode", Value::String("fixed".into())),
                ("duration", to_value(t).unwrap()),
            ]),
        ),
        // A pixel change at a prop path is the prop's `px` value (`spec/03` §10.6).
        Change::AtMostPx(n) | Change::AtLeastPx(n) if path.contains("/props/") => {
            set(path, object(vec![("px", Value::Int(*n))]))
        }
        Change::AtMostMs(n) | Change::AtLeastMs(n) | Change::AtMostPx(n) | Change::AtLeastPx(n) => {
            set(path, Value::Int(*n))
        }
        Change::SpringAtMost(t) | Change::SpringAtLeast(t) => {
            let token = get(&state, path).and_then(Value::as_str).unwrap();
            let bounce = get(&state, &format!("tokens/{token}/bounce_milli")).unwrap();
            let spring = object(vec![
                ("kind", Value::String("spring".into())),
                ("duration_ms", Value::Int(*t)),
                ("bounce_milli", bounce.clone()),
                ("source", Value::String("document".into())),
            ]);
            Op::Batch(Batch {
                ops: vec![
                    set("tokens/spring.remedy", spring),
                    set(path, Value::String("spring.remedy".into())),
                ],
            })
        }
        Change::ShortenText(s) => {
            let text = get(&state, &format!("{path}/text"))
                .and_then(Value::as_str)
                .unwrap();
            let kept: String = text
                .chars()
                .take(usize::try_from(s.to_at_most).unwrap())
                .collect();
            set(path, object(vec![("text", Value::String(kept))]))
        }
    }
}
