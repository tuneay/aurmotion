//! Operations and log records (`spec/04` §1, §2).
//!
//! Payload values are kept as [`Value`]s: what `set` writes, and the node `insert_node` adds,
//! is typed when the whole resulting state is validated (`spec/04` §4, step 4), so a value is
//! judged in its place. The JSON Schema still describes `node` as a [`Node`].

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::de::{self, DeError, from_value};
use crate::error::{Code, Issue};
use crate::json::Value;
use crate::model::Node;
use crate::scalar::{Id, Order, Path, Source, Uuid};

/// One structural change (`spec/04` §2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(
    tag = "type",
    content = "payload",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Op {
    /// Adds a node; children are added separately.
    InsertNode(InsertNode),
    /// Removes only that node; not cascading.
    RemoveNode(RemoveNode),
    /// Moves a node to a new parent and order.
    MoveNode(MoveNode),
    /// Writes a value at a writable path.
    Set(Set),
    /// Removes an optional field or a map entry.
    Unset(Unset),
    /// At least two operations, all or none.
    Batch(Batch),
    /// Moves the document to the next schema version.
    MigrateSchema(MigrateSchema),
}

const OP_TYPES: &[&str] = &[
    "insert_node",
    "remove_node",
    "move_node",
    "set",
    "unset",
    "batch",
    "migrate_schema",
];

impl<'de> Deserialize<'de> for Op {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Op, D::Error> {
        de::tagged(d, "type", Some("payload"), OP_TYPES, read_op)
    }
}

fn read_op(kind: &str, payload: &Value) -> Result<Op, DeError> {
    match kind {
        "insert_node" => from_value(payload).map(Op::InsertNode),
        "remove_node" => from_value(payload).map(Op::RemoveNode),
        "move_node" => from_value(payload).map(Op::MoveNode),
        "set" => from_value(payload).map(Op::Set),
        "unset" => from_value(payload).map(Op::Unset),
        "batch" => from_value(payload).map(Op::Batch),
        _ => from_value(payload).map(Op::MigrateSchema),
    }
}

/// `insert_node` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertNode {
    /// The new node's id.
    pub id: Id,
    /// The complete node, `parent` and `order` included.
    #[schemars(with = "Node")]
    pub node: Value,
}

/// `remove_node` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveNode {
    /// The node to remove; absent is a no-op.
    pub id: Id,
}

/// `move_node` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveNode {
    /// The node to move.
    pub id: Id,
    /// The new parent.
    pub parent: Id,
    /// The new sibling order.
    pub order: Order,
}

/// `set` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Set {
    /// A writable path.
    pub path: Path,
    /// The value, written whole.
    pub value: Value,
}

/// `unset` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Unset {
    /// An optional field or a map entry.
    pub path: Path,
}

/// `batch` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    /// Two or more operations; no batch and no `migrate_schema` inside.
    pub ops: Vec<Op>,
}

/// `migrate_schema` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MigrateSchema {
    /// The current version.
    pub from: i64,
    /// `from + 1`.
    pub to: i64,
}

/// Who wrote a record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    /// User, agent or system.
    pub kind: ActorKind,
    /// A user id, or `role@directive_version` for an agent.
    pub id: Source,
}

/// The kinds of actor (`spec/04` §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActorKind {
    /// A person.
    User,
    /// An AI agent; locks apply.
    Agent,
    /// The engine itself; the only one that migrates.
    System,
}

/// A hybrid logical clock reading, two fields so each stays a safe integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hlc {
    /// Unix milliseconds, 0 ≤ ms < 2⁴⁸.
    pub ms: i64,
    /// 0–65 535.
    pub counter: i64,
}

/// A record as a client sends it: the envelope without `seq` (`spec/04` §1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Proposal {
    /// Client-made; makes a second delivery a no-op.
    pub op_id: Uuid,
    /// Which document.
    pub document_id: Uuid,
    /// Which branch.
    pub branch_id: Uuid,
    /// The last `seq` the client had seen.
    pub parent_seq: i64,
    /// Who.
    pub actor: Actor,
    /// When, for ordering offline records.
    pub hlc: Hlc,
    /// The schema version the record was written in.
    pub schema_ver: i64,
    /// `type` and `payload`.
    #[serde(flatten)]
    pub op: Op,
}

/// A row of the log: a proposal the server accepted, with its `seq`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Record {
    /// The server's order, from 1, without gaps.
    pub seq: i64,
    /// Everything the client sent.
    #[serde(flatten)]
    pub proposal: Proposal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    op_id: Uuid,
    document_id: Uuid,
    branch_id: Uuid,
    parent_seq: i64,
    actor: Actor,
    hlc: Hlc,
    schema_ver: i64,
}

fn read_proposal(value: &Value) -> Result<Proposal, DeError> {
    let Value::Object(map) = value else {
        return Err(DeError::new(
            Code::WrongType,
            format!("expected an object, found {}", value.type_name()),
        ));
    };
    let (op, envelope): (BTreeMap<String, Value>, BTreeMap<String, Value>) = map
        .clone()
        .into_iter()
        .partition(|(k, _)| k == "type" || k == "payload");
    let envelope: Envelope = from_value(&Value::Object(envelope))?;
    let op = Op::deserialize(de::ValueDe(&Value::Object(op)))?;
    let Envelope {
        op_id,
        document_id,
        branch_id,
        parent_seq,
        actor,
        hlc,
        schema_ver,
    } = envelope;
    Ok(Proposal {
        op_id,
        document_id,
        branch_id,
        parent_seq,
        actor,
        hlc,
        schema_ver,
        op,
    })
}

impl<'de> Deserialize<'de> for Proposal {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Proposal, D::Error> {
        let value = Value::deserialize(d)?;
        read_proposal(&value).map_err(DeError::reraise)
    }
}

impl<'de> Deserialize<'de> for Record {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Record, D::Error> {
        let mut value = Value::deserialize(d)?;
        let mut read = || {
            let Some(map) = value.as_object_mut() else {
                return Err(DeError::new(Code::WrongType, "expected an object"));
            };
            let seq = map
                .remove("seq")
                .ok_or_else(|| DeError::new(Code::MissingField, "`seq` is required"))?;
            let seq: i64 = from_value(&seq).map_err(|e| e.at("seq"))?;
            Ok(Record {
                seq,
                proposal: read_proposal(&value)?,
            })
        };
        read().map_err(DeError::reraise)
    }
}

impl Proposal {
    /// Range checks on the envelope (`spec/04` §1).
    #[must_use]
    pub fn envelope_issues(&self) -> Vec<Issue> {
        let mut out = Vec::new();
        let mut check = |path: &str, value: i64, lo: i64, hi: i64| {
            if !(lo..=hi).contains(&value) {
                out.push(Issue::new(
                    Code::Range,
                    path,
                    format!("{value}; {lo}–{hi} allowed"),
                ));
            }
        };
        check("parent_seq", self.parent_seq, 0, crate::json::MAX_SAFE_INT);
        check("hlc/ms", self.hlc.ms, 0, (1 << 48) - 1);
        check("hlc/counter", self.hlc.counter, 0, 65_535);
        check("schema_ver", self.schema_ver, 1, crate::json::MAX_SAFE_INT);
        out
    }

    /// The paths an operation touches, for locks (`spec/04` §5).
    #[must_use]
    pub fn touched_paths(&self) -> Vec<String> {
        let mut out = Vec::new();
        touched(&self.op, &mut out);
        out
    }
}

fn touched(op: &Op, out: &mut Vec<String>) {
    match op {
        Op::InsertNode(InsertNode { id, .. })
        | Op::RemoveNode(RemoveNode { id })
        | Op::MoveNode(MoveNode { id, .. }) => {
            out.push(format!("nodes/{id}"));
        }
        Op::Set(Set { path, .. }) | Op::Unset(Unset { path }) => out.push(path.to_string()),
        Op::Batch(Batch { ops }) => ops.iter().for_each(|op| touched(op, out)),
        Op::MigrateSchema(_) => out.push("schema".into()),
    }
}
