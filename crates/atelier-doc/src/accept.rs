//! The accept pipeline, the branch log, snapshots and replay (`spec/04` §4–§6, `spec/05` §1).
//!
//! `accept(state, proposal) → state | rejection` is pure: no clock, no randomness, no
//! environment. The same start and the same records give the same bytes and the same hash on
//! every host.

use std::collections::BTreeMap;

use crate::conflict::Conflict;
use crate::de::from_value;
use crate::error::{Code, Issue, Issues, Rejection};
use crate::hash::StateHash;
use crate::json::{self, Value};
use crate::model::{Document, SCHEMA};
use crate::op::{
    ActorKind, Batch, InsertNode, MigrateSchema, MoveNode, Op, Proposal, Record, RemoveNode, Set,
    Unset,
};
use crate::path;
use crate::validate::validate;

/// The primitive contracts' checks (`spec/02` §10–§11): `unknown_primitive`, `unknown_slot`,
/// `prop_schema`, `reading_window`. A1.4 supplies the implementation.
pub trait PrimitiveContracts {
    /// The findings for `doc`; empty if it obeys every contract.
    fn check(&self, doc: &Document) -> Vec<Issue>;
}

/// Step 5 of the pipeline: the state must be solvable (`spec/03` §6–§7). `atelier-solver`
/// supplies the implementation; its findings become the rejection's issues and conflict.
pub trait Solvability {
    /// `Ok` if `doc` solves.
    ///
    /// # Errors
    ///
    /// The findings (`infeasible`, `snap_blocked`, `keyframe_*`, `time_range`) and, for a
    /// cycle, the conflict report.
    fn check(&self, doc: &Document) -> Result<(), Unsolvable>;
}

/// Why a document does not solve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsolvable {
    /// The findings; never empty.
    pub issues: Vec<Issue>,
    /// The cycle report for `infeasible` and `snap_blocked` (`spec/03` §7.4).
    pub conflict: Option<Box<Conflict>>,
}

/// The checks this crate does not own, wired in by the engine.
#[derive(Clone, Copy)]
pub struct Hooks<'a> {
    /// Primitive contracts (A1.4).
    pub primitives: &'a dyn PrimitiveContracts,
    /// Solvability (A1.3).
    pub solver: &'a dyn Solvability,
}

/// An accepted document state, held canonically.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    value: Value,
    canonical: Vec<u8>,
    hash: StateHash,
}

impl State {
    fn new(value: Value) -> State {
        let canonical = json::encode(&value);
        let hash = StateHash::of(&canonical);
        State {
            value,
            canonical,
            hash,
        }
    }

    /// The state as a value tree.
    #[must_use]
    pub fn value(&self) -> &Value {
        &self.value
    }

    /// The canonical bytes (`spec/01` §7).
    #[must_use]
    pub fn canonical(&self) -> &[u8] {
        &self.canonical
    }

    /// The state hash (`spec/05` §1).
    #[must_use]
    pub fn hash(&self) -> StateHash {
        self.hash
    }

    /// The typed document.
    ///
    /// # Errors
    ///
    /// Never for a state this crate accepted; the `Result` is for a state built by hand.
    pub fn document(&self) -> Result<Document, Issues> {
        crate::decode_document(&self.value)
    }
}

/// The state before the first record: empty maps, the first record's schema; not validated
/// (`spec/04` §2).
fn empty(schema: i64) -> Value {
    let maps = ["nodes", "constraints", "tokens", "assets", "locks"];
    let mut map: BTreeMap<String, Value> = maps
        .into_iter()
        .map(|k| (k.to_owned(), Value::Object(BTreeMap::new())))
        .collect();
    map.insert("schema".into(), Value::Int(schema));
    Value::Object(map)
}

fn segments_touch(a: &str, b: &str) -> bool {
    a.split('/').zip(b.split('/')).all(|(x, y)| x == y)
}

/// Runs the pipeline of `spec/04` §4 for one proposal against `state` (`None`: the empty
/// state).
///
/// # Errors
///
/// The rejection: the proposal's `op_id`, the first issue's code, every issue.
pub fn accept(
    state: Option<&State>,
    proposal: &Proposal,
    hooks: Hooks<'_>,
) -> Result<State, Rejection> {
    let reject = |issues: Vec<Issue>| {
        let issues = Issues::collect(issues).unwrap_or_else(|| {
            Issues::one(Issue::new(Code::Syntax, "", "rejected without a finding"))
        });
        Rejection::new(proposal.op_id.clone(), issues)
    };
    let one = |code: Code, path: &str, detail: String| reject(vec![Issue::new(code, path, detail)]);

    let envelope = proposal.envelope_issues();
    if !envelope.is_empty() {
        return Err(reject(envelope));
    }

    // 1. Version.
    let base = match state {
        Some(s) => s.value.clone(),
        None if proposal.schema_ver == SCHEMA => empty(SCHEMA),
        None => {
            return Err(one(
                Code::SchemaVersion,
                "schema_ver",
                format!(
                    "schema {} is not one this engine knows",
                    proposal.schema_ver
                ),
            ));
        }
    };
    let current = base.get("schema").and_then(Value::as_int).unwrap_or(SCHEMA);
    if proposal.schema_ver != current {
        return Err(one(
            Code::SchemaVersion,
            "schema_ver",
            format!(
                "the document is at schema {current}, the record at {}",
                proposal.schema_ver
            ),
        ));
    }

    // 2. Locks and actors.
    if matches!(proposal.op, Op::MigrateSchema(_)) && proposal.actor.kind != ActorKind::System {
        return Err(one(
            Code::ActorNotAllowed,
            "",
            "only the system migrates the schema".into(),
        ));
    }
    if proposal.actor.kind == ActorKind::Agent {
        let locks = base.get("locks").and_then(Value::as_object);
        let mut issues = Vec::new();
        for touched in proposal.touched_paths() {
            if segments_touch(&touched, "locks") {
                issues.push(Issue::new(
                    Code::Locked,
                    touched.clone(),
                    "agents cannot write locks",
                ));
            }
            for (id, lock) in locks.into_iter().flatten() {
                if let Some(locked) = lock.get("path").and_then(Value::as_str)
                    && segments_touch(&touched, locked)
                {
                    issues.push(Issue::new(
                        Code::Locked,
                        touched.clone(),
                        format!("lock `{id}` covers `{locked}`"),
                    ));
                }
            }
        }
        if !issues.is_empty() {
            return Err(reject(issues));
        }
    }

    // 3. Apply.
    let mut work = base;
    apply(&mut work, &proposal.op, true).map_err(|issue| reject(vec![issue]))?;

    // 4. Validate: the parse rules on the bytes, the types, the structure, the primitives.
    let value = json::parse(&json::encode(&work)).map_err(|issue| reject(vec![issue]))?;
    let doc = crate::decode_document(&value).map_err(|issues| reject(issues.into_vec()))?;
    let mut issues = validate(&doc);
    issues.extend(hooks.primitives.check(&doc));
    if !issues.is_empty() {
        return Err(reject(issues));
    }

    // 5. Solve.
    hooks.solver.check(&doc).map_err(|unsolvable| Rejection {
        conflict: unsolvable.conflict,
        ..reject(unsolvable.issues)
    })?;

    // 6. Accept.
    Ok(State::new(value))
}

fn apply(state: &mut Value, op: &Op, top: bool) -> Result<(), Issue> {
    match op {
        Op::InsertNode(InsertNode { id, node }) => {
            let nodes = nodes(state)?;
            if nodes.contains_key(id.as_str()) {
                return Err(Issue::new(
                    Code::DuplicateId,
                    format!("nodes/{id}"),
                    "the id exists",
                ));
            }
            nodes.insert(id.to_string(), node.clone());
        }
        Op::RemoveNode(RemoveNode { id }) => {
            nodes(state)?.remove(id.as_str());
        }
        Op::MoveNode(MoveNode { id, parent, order }) => {
            if id.as_str() == "film" {
                return Err(Issue::new(
                    Code::RootImmutable,
                    "nodes/film",
                    "the root cannot move",
                ));
            }
            let Some(node) = nodes(state)?.get_mut(id.as_str()) else {
                return Err(Issue::new(
                    Code::NotFound,
                    format!("nodes/{id}"),
                    "no such node",
                ));
            };
            if let Some(fields) = node.as_object_mut() {
                fields.insert("parent".into(), Value::String(parent.to_string()));
                fields.insert("order".into(), Value::String(order.to_string()));
            }
        }
        Op::Set(Set { path, value }) => {
            path::set(state, path, value.clone())
                .map_err(|code| Issue::new(code, path.to_string(), "cannot write here"))?;
        }
        Op::Unset(Unset { path }) => {
            path::unset(state, path).map_err(|code| {
                let detail = if code == Code::RequiredField {
                    "a required field"
                } else {
                    "cannot write here"
                };
                Issue::new(code, path.to_string(), detail)
            })?;
        }
        Op::Batch(Batch { ops }) => {
            let nested = ops
                .iter()
                .any(|op| matches!(op, Op::Batch(_) | Op::MigrateSchema(_)));
            if !top || ops.len() < 2 || nested {
                return Err(Issue::new(
                    Code::BatchShape,
                    "payload",
                    "a batch holds two or more operations, none a batch or a migration",
                ));
            }
            for op in ops {
                apply(state, op, false)?;
            }
        }
        Op::MigrateSchema(MigrateSchema { from, to }) => {
            let current = state
                .get("schema")
                .and_then(Value::as_int)
                .unwrap_or(SCHEMA);
            let detail = if to.checked_sub(*from) != Some(1) {
                "`to` must be `from + 1`".to_owned()
            } else if *from != current {
                format!("the document is at schema {current}")
            } else {
                format!("no migration from schema {from} to {to} is published")
            };
            return Err(Issue::new(Code::SchemaVersion, "payload", detail));
        }
    }
    Ok(())
}

fn nodes(state: &mut Value) -> Result<&mut BTreeMap<String, Value>, Issue> {
    state
        .as_object_mut()
        .and_then(|root| root.get_mut("nodes"))
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Issue::new(Code::Root, "nodes", "the state has no node map"))
}

/// What became of a proposal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Logged at this `seq`.
    Accepted(i64),
    /// Not logged; the state did not change.
    Rejected(Rejection),
}

/// One branch's log and state, as the server keeps it (`spec/04` §6).
#[derive(Clone, Debug, Default)]
pub struct Branch {
    state: Option<State>,
    seq: i64,
    records: Vec<Record>,
    outcomes: BTreeMap<String, Outcome>,
}

impl Branch {
    /// An empty branch.
    #[must_use]
    pub fn new() -> Branch {
        Branch::default()
    }

    /// Runs `proposal` through the pipeline; logs it at the next `seq` if it passes. A second
    /// delivery of the same `op_id` returns the first outcome and changes nothing.
    pub fn submit(&mut self, proposal: Proposal, hooks: Hooks<'_>) -> Outcome {
        if let Some(outcome) = self.outcomes.get(proposal.op_id.as_str()) {
            return outcome.clone();
        }
        let op_id = proposal.op_id.to_string();
        let outcome = match accept(self.state.as_ref(), &proposal, hooks) {
            Ok(state) => {
                self.seq += 1;
                self.state = Some(state);
                self.records.push(Record {
                    seq: self.seq,
                    proposal,
                });
                Outcome::Accepted(self.seq)
            }
            Err(rejection) => Outcome::Rejected(rejection),
        };
        self.outcomes.insert(op_id, outcome.clone());
        outcome
    }

    /// The current state; `None` before the first accepted record.
    #[must_use]
    pub fn state(&self) -> Option<&State> {
        self.state.as_ref()
    }

    /// The last `seq`; 0 before the first record.
    #[must_use]
    pub fn seq(&self) -> i64 {
        self.seq
    }

    /// The records accepted by this branch value (after its snapshot, if it has one).
    #[must_use]
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// The current state as a snapshot; `None` before the first record.
    #[must_use]
    pub fn snapshot(&self) -> Option<Snapshot> {
        self.state.as_ref().map(|s| Snapshot {
            seq: self.seq,
            canonical: s.canonical.clone(),
            hash: s.hash,
        })
    }
}

/// A snapshot: the canonical bytes and the hash at a `seq` (`veri-mimarisi.md` §3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// The last record the snapshot includes.
    pub seq: i64,
    /// The canonical bytes.
    pub canonical: Vec<u8>,
    /// Their state hash.
    pub hash: StateHash,
}

/// Why a replay stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// The records do not continue the sequence.
    Gap {
        /// The `seq` that should come next.
        expected: i64,
        /// The `seq` that came.
        found: i64,
    },
    /// A logged record no longer passes the pipeline.
    Rejected {
        /// The record.
        seq: i64,
        /// Why.
        rejection: Rejection,
    },
    /// The snapshot's bytes are not a canonical document with that hash.
    Snapshot(String),
}

/// Rebuilds a branch from a snapshot (or the empty state) and the records after it.
///
/// # Errors
///
/// A gap in `seq`, a record the pipeline rejects, or a damaged snapshot.
pub fn replay(
    snapshot: Option<&Snapshot>,
    records: &[Record],
    hooks: Hooks<'_>,
) -> Result<Branch, ReplayError> {
    let mut branch = Branch::new();
    if let Some(snapshot) = snapshot {
        let value =
            json::parse(&snapshot.canonical).map_err(|e| ReplayError::Snapshot(e.to_string()))?;
        if json::encode(&value) != snapshot.canonical {
            return Err(ReplayError::Snapshot("the bytes are not canonical".into()));
        }
        let state = State::new(value);
        if state.hash != snapshot.hash {
            return Err(ReplayError::Snapshot(
                "the hash does not match the bytes".into(),
            ));
        }
        state
            .document()
            .map_err(|e| ReplayError::Snapshot(e.to_string()))?;
        branch.state = Some(state);
        branch.seq = snapshot.seq;
    }
    for record in records {
        if record.seq != branch.seq + 1 {
            return Err(ReplayError::Gap {
                expected: branch.seq + 1,
                found: record.seq,
            });
        }
        if let Outcome::Rejected(rejection) = branch.submit(record.proposal.clone(), hooks) {
            return Err(ReplayError::Rejected {
                seq: record.seq,
                rejection,
            });
        }
    }
    Ok(branch)
}

/// Types a parsed state value; `from_value` with the schema version check.
pub(crate) fn decode(value: &Value) -> Result<Document, Issues> {
    let doc: Document = from_value(value).map_err(|e| Issues::one(e.into_issue()))?;
    if doc.schema != SCHEMA {
        return Err(Issues::one(Issue::new(
            Code::SchemaVersion,
            "schema",
            format!("schema {} is not one this engine knows", doc.schema),
        )));
    }
    Ok(doc)
}
