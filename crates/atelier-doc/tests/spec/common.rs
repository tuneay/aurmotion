//! Shared test helpers: the example documents, hooks, and proposal builders.

use std::collections::BTreeMap;

use atelier_doc::{
    Actor, ActorKind, Batch, Document, Hlc, Hooks, InsertNode, Issue, Op, Path, PrimitiveContracts,
    Proposal, Set, Solvability, Source, Unsolvable, Uuid, Value, to_value,
};

/// The example documents of `spec/ornekler/`, by file stem: five of schema 1, two of schema 2,
/// one of schema 3.
pub(crate) const EXAMPLES: [&str; 8] = [
    "01-tek-baslik",
    "02-kart-basliktan-sonra",
    "03-m2-0001-54-67",
    "04-celiski",
    "05-elle-sabitleme",
    "06-veri-tablosu",
    "07-uzamsal",
    "08-kamera",
];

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

/// Accepts every primitive: the contracts are A1.4's.
pub(crate) struct NoContracts;

impl PrimitiveContracts for NoContracts {
    fn check(&self, _doc: &Document) -> Vec<Issue> {
        Vec::new()
    }
}

/// Accepts every state: the solver is A1.3's.
pub(crate) struct Unsolved;

impl Solvability for Unsolved {
    fn check(&self, _doc: &Document) -> Result<(), Unsolvable> {
        Ok(())
    }
}

pub(crate) fn hooks() -> Hooks<'static> {
    Hooks {
        primitives: &NoContracts,
        solver: &Unsolved,
    }
}

pub(crate) const DOC: &str = "0192e4c8-0000-7000-8000-00000000d0c0";
pub(crate) const MAIN: &str = "0192e4c8-0000-7000-8000-0000000b0001";

/// A deterministic op id from a counter.
pub(crate) fn op_id(n: u64) -> Uuid {
    Uuid::new(format!("0192e4c8-0000-7000-8000-{n:012x}")).unwrap()
}

pub(crate) fn proposal(n: u64, kind: ActorKind, op: Op) -> Proposal {
    let id = match kind {
        ActorKind::User => "user_1",
        ActorKind::Agent => "director@1",
        ActorKind::System => "system",
    };
    Proposal {
        op_id: op_id(n),
        document_id: Uuid::new(DOC).unwrap(),
        branch_id: Uuid::new(MAIN).unwrap(),
        parent_seq: 0,
        actor: Actor {
            kind,
            id: Source::new(id).unwrap(),
        },
        hlc: Hlc {
            ms: 1_761_264_000_000 + i64::try_from(n).unwrap(),
            counter: 0,
        },
        schema_ver: 1,
        op,
    }
}

/// The birth record of `doc`, written at the document's own schema version.
pub(crate) fn birth_proposal(n: u64, kind: ActorKind, doc: &Document) -> Proposal {
    Proposal {
        schema_ver: doc.schema,
        ..proposal(n, kind, birth(doc))
    }
}

pub(crate) fn set(path: &str, value: Value) -> Op {
    Op::Set(Set {
        path: Path::new(path).unwrap(),
        value,
    })
}

/// The one birth batch that builds `doc` from the empty state (`spec/04` §8).
pub(crate) fn birth(doc: &Document) -> Op {
    let value = to_value(doc).unwrap();
    let mut ops = Vec::new();
    let maps: &BTreeMap<String, Value> = value.as_object().unwrap();
    for (id, node) in maps["nodes"].as_object().unwrap() {
        ops.push(Op::InsertNode(InsertNode {
            id: atelier_doc::Id::new(id.clone()).unwrap(),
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
