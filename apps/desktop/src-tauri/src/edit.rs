//! Editing (ADR 0073, ADR 0093): the open document is a branch of the operation log (`spec/04`
//! §6). Every edit the panels or the canvas make is a typed record that runs through the accept
//! pipeline the engine wires (`atelier_engine::apply::hooks`): validation, the primitive
//! contracts and the solver. A write at a writable path is a `set` or an `unset`; a write at
//! `nodes/<id>` is the whole node: `insert_node`, `remove_node`, or both for a new value. The
//! log only grows: undo writes the inverse as a new record, redo writes the edit again, so every
//! step is in the history. A run of edits to the same paths close together (a value scrubbed by
//! dragging its label) or held together (a layer dragged on the canvas, until the pointer lets
//! go) is one history entry; its undo goes back to the values the run started from, which is
//! the same state, byte for byte. Going back to another state (a named version) is one record
//! too: the batch that turns this state into that one (ADR 0094). A document of an older schema
//! is migrated when its branch opens: writing is only in the current schema (`spec/05` §3.5).
//! The project package (ADR 0090) saves the records, the state after each and the history, and
//! resumes an editor from them.

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use atelier_doc::{
    Actor, ActorKind, Branch, Document, Hlc, Id, InsertNode, MigrateSchema, Op, Outcome, Path,
    Proposal, Record, Rejection, RemoveNode, Set, Snapshot, Source, StateHash, Unset, Uuid, Value,
    replay,
};
use atelier_engine::apply::hooks;

/// Edits to the same paths closer together than this are one run: one history entry.
pub const RUN_GAP_S: f64 = 0.5;

/// Why an edit did not land.
#[derive(Clone, Debug, PartialEq)]
pub enum EditError {
    /// The path is not one of the document's writable paths.
    Path(String),
    /// The pipeline refused it; the state did not change.
    Rejected(Box<Rejection>),
    /// Nothing to undo or redo.
    Nothing,
    /// The value is the one the path already has: nothing written.
    Unchanged,
    /// Refused before the pipeline, said in a sentence: what is missing and what to do.
    Said(String),
}

impl EditError {
    /// The error in words, for the status bar.
    #[must_use]
    pub fn words(&self) -> String {
        match self {
            EditError::Path(p) => format!("yazılamayan yol: {p}"),
            EditError::Rejected(r) => {
                let first = r.issues.first();
                format!(
                    "düzenleme reddedildi ({}): {}",
                    r.code.as_str(),
                    first.map_or_else(String::new, |i| format!("{} {}", i.path, i.detail))
                )
            }
            EditError::Nothing => "geri alınacak ya da yinelenecek düzenleme yok".into(),
            EditError::Unchanged => "değer zaten bu".into(),
            EditError::Said(words) => words.clone(),
        }
    }
}

/// One write of a history entry: a path, its value before (`None`: absent) and after (`None`:
/// the entry removed it).
pub type Write = (Path, Option<Value>, Option<Value>);

/// What a history entry did: its paths and their values before and after.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// What the edit was, for the history and the proof: `mark: size`, `öneri: …`.
    pub label: String,
    /// Each path with the value it had before the entry and after it. A path `nodes/<id>` is
    /// the whole node.
    pub writes: Vec<Write>,
    /// The state before the entry.
    pub before: StateHash,
    /// The state after it.
    pub after: StateHash,
}

/// What changed: the state the document went from and to, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The state before the change.
    pub before: StateHash,
    /// The state after it.
    pub after: StateHash,
    /// The document after it.
    pub document: Document,
    /// The entry the change made, undid or redid.
    pub entry: Entry,
    /// What kind of change.
    pub kind: ChangeKind,
}

/// The kinds of change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// A new entry, or a run that went on.
    Edit,
    /// An entry undone.
    Undo,
    /// An entry redone.
    Redo,
}

/// How a write may join the entry before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Join {
    /// Never: a new entry.
    Never,
    /// While the same paths come within [`RUN_GAP_S`] of each other: a scrubbed value.
    Timed,
    /// While the same paths come, until [`Editor::end_run`]: a drag on the canvas.
    Held,
}

/// A run in progress: its paths, when its last edit came, and whether it is held.
#[derive(Clone, Debug, PartialEq)]
struct Run {
    paths: Vec<Path>,
    at: f64,
    held: bool,
}

/// The open document's branch, its history and the ids its records carry.
#[derive(Clone)]
pub struct Editor {
    branch: Branch,
    /// The snapshot the branch was opened or resumed from: `seq` 0 for a document.
    base: Snapshot,
    /// The state after each record of `branch.records()`, in the same order.
    states: Vec<StateHash>,
    document_id: Uuid,
    branch_id: Uuid,
    /// Proposals made since the last accepted record; with the branch's `seq` it makes the next
    /// op id.
    attempts: u64,
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    run: Option<Run>,
    /// The lowest position of the undo and of the redo stack changed since the history was last
    /// saved.
    dirty: (usize, usize),
}

/// What an editor resumes from: a branch replayed from a snapshot, the state after each record
/// it replayed and the ids its records carry.
pub struct Resume {
    /// The snapshot the branch was replayed from.
    pub base: Snapshot,
    /// The branch.
    pub branch: Branch,
    /// The state after each of the branch's records.
    pub states: Vec<StateHash>,
    /// The document's id.
    pub document_id: Uuid,
    /// The branch's id.
    pub branch_id: Uuid,
}

/// A UUID-shaped id derived from `parts`: lowercase 8-4-4-4-12 hex of their BLAKE3. Ids only
/// make a record unique; nothing hashes or orders by them.
fn derived_uuid(parts: &[&[u8]]) -> Uuid {
    let mut hasher = blake3::Hasher::new();
    for part in parts {
        hasher.update(&(part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    let hex = hasher.finalize().to_hex();
    let h = hex.as_str();
    let text = format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    );
    Uuid::new(text).unwrap_or_else(|_| unreachable!("32 lowercase hex digits are a UUID"))
}

/// The value at `path` in `state`, if any.
fn value_at<'a>(state: &'a Value, path: &Path) -> Option<&'a Value> {
    path.segments().try_fold(state, |v, segment| v.get(segment))
}

/// The node a path `nodes/<id>` names: the whole node, written by node operations.
fn node_id(path: &Path) -> Option<&str> {
    let mut segments = path.segments();
    match (segments.next(), segments.next(), segments.next()) {
        (Some("nodes"), Some(id), None) => Some(id),
        _ => None,
    }
}

fn path(text: &str) -> Path {
    Path::new(text).unwrap_or_else(|_| unreachable!("a path made from a document's own ids"))
}

/// The writes that turn `from` into `to`, each with the value it had and the one it gets: the
/// root's maps (constraints, tokens, assets, locks) whole where they differ; a node only in one
/// of them inserted or removed; a node in both with the same kind, parent and order field by
/// field, otherwise replaced whole. `schema` is not written: it is the migration's (ADR 0094).
#[must_use]
pub fn difference(from: &Value, to: &Value) -> Vec<Write> {
    let mut out = Vec::new();
    for key in ["constraints", "tokens", "assets", "locks"] {
        let (was, will) = (from.get(key), to.get(key));
        if was != will {
            out.push((path(key), was.cloned(), will.cloned()));
        }
    }
    let empty = std::collections::BTreeMap::new();
    let nodes = |v: &Value| match v.get("nodes") {
        Some(Value::Object(map)) => map.clone(),
        _ => empty.clone(),
    };
    let (before, after) = (nodes(from), nodes(to));
    let ids: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    for id in ids {
        let (old, new) = (before.get(id), after.get(id));
        if old == new {
            continue;
        }
        match (old, new) {
            (Some(Value::Object(was)), Some(Value::Object(will)))
                if ["kind", "parent", "order"]
                    .iter()
                    .all(|key| was.get(*key) == will.get(*key)) =>
            {
                let fields: BTreeSet<&String> = was.keys().chain(will.keys()).collect();
                for field in fields {
                    let (old_field, new_field) = (was.get(field), will.get(field));
                    if old_field != new_field {
                        out.push((
                            path(&format!("nodes/{id}/{field}")),
                            old_field.cloned(),
                            new_field.cloned(),
                        ));
                    }
                }
            }
            _ => out.push((path(&format!("nodes/{id}")), old.cloned(), new.cloned())),
        }
    }
    out
}

impl Editor {
    /// The branch of `doc`: its canonical bytes as the snapshot at `seq` 0. A document of an
    /// older schema is migrated at once: the branch's first record is the migration.
    ///
    /// # Errors
    ///
    /// The document's canonical bytes do not read back as a document, or its migration was
    /// refused.
    pub fn open(doc: &Document) -> Result<Editor, String> {
        let mut editor = Editor::unmigrated(doc)?;
        editor.migrate().map_err(|e| e.words())?;
        Ok(editor)
    }

    /// The branch of `doc` at the schema it is in: what [`Editor::open`] migrates; a test
    /// writes an older package with it.
    ///
    /// # Errors
    ///
    /// The document's canonical bytes do not read back as a document.
    pub fn unmigrated(doc: &Document) -> Result<Editor, String> {
        let canonical = atelier_doc::canonical_bytes(doc).map_err(|e| format!("{e:?}"))?;
        let hash = StateHash::of(&canonical);
        let snapshot = Snapshot {
            seq: 0,
            canonical,
            hash,
        };
        let branch = replay(Some(&snapshot), &[], hooks()).map_err(|e| format!("{e:?}"))?;
        let document_id = derived_uuid(&[b"document", &hash.0]);
        let branch_id = derived_uuid(&[b"branch", document_id.as_str().as_bytes()]);
        Ok(Editor::resume(
            Resume {
                base: snapshot,
                branch,
                states: Vec::new(),
                document_id,
                branch_id,
            },
            Vec::new(),
            Vec::new(),
        ))
    }

    /// An editor on a branch replayed from a package: the snapshot it was replayed from, the
    /// branch, the state after each of its records, its ids and its history. The next edit is
    /// a new entry.
    #[must_use]
    pub fn resume(from: Resume, undo: Vec<Entry>, redo: Vec<Entry>) -> Editor {
        let dirty = (undo.len(), redo.len());
        Editor {
            branch: from.branch,
            base: from.base,
            states: from.states,
            document_id: from.document_id,
            branch_id: from.branch_id,
            attempts: 0,
            undo,
            redo,
            run: None,
            dirty,
        }
    }

    /// The snapshot the branch was opened or resumed from.
    #[must_use]
    pub fn base(&self) -> &Snapshot {
        &self.base
    }

    /// The branch's records since its base, oldest first.
    #[must_use]
    pub fn records(&self) -> &[Record] {
        self.branch.records()
    }

    /// The state after each of [`Editor::records`].
    #[must_use]
    pub fn states(&self) -> &[StateHash] {
        &self.states
    }

    /// The current state as a snapshot.
    #[must_use]
    pub fn snapshot(&self) -> Option<Snapshot> {
        self.branch.snapshot()
    }

    /// The current state's value.
    #[must_use]
    pub fn value(&self) -> Option<&Value> {
        self.branch.state().map(atelier_doc::State::value)
    }

    /// The document's id and the branch's id, as the records carry them.
    #[must_use]
    pub fn ids(&self) -> (&Uuid, &Uuid) {
        (&self.document_id, &self.branch_id)
    }

    /// The entries that can be redone, the next one last.
    #[must_use]
    pub fn redo_entries(&self) -> &[Entry] {
        &self.redo
    }

    /// The lowest position of the undo and of the redo stack changed since [`Editor::saved`]:
    /// a store rewrites each stack from there.
    #[must_use]
    pub fn dirty(&self) -> (usize, usize) {
        self.dirty
    }

    /// The whole history is to be written again: the store's rows did not read back.
    pub fn mark_history_unsaved(&mut self) {
        self.dirty = (0, 0);
    }

    /// The current state's document.
    ///
    /// # Errors
    ///
    /// The branch has no state, or its value does not type as a document.
    pub fn document(&self) -> Result<Document, String> {
        self.branch
            .state()
            .ok_or_else(|| "the branch has no state".to_owned())?
            .document()
            .map_err(|e| e.to_string())
    }

    /// The history as it is now is saved.
    pub fn saved(&mut self) {
        self.dirty = (self.undo.len(), self.redo.len());
    }

    fn touch_undo(&mut self, from: usize) {
        self.dirty.0 = self.dirty.0.min(from);
    }

    fn touch_redo(&mut self, from: usize) {
        self.dirty.1 = self.dirty.1.min(from);
    }

    /// The current state's hash.
    #[must_use]
    pub fn state_hash(&self) -> StateHash {
        self.branch
            .state()
            .map_or(StateHash([0; 32]), atelier_doc::State::hash)
    }

    /// The log's last `seq`: how many records the branch has.
    #[must_use]
    pub fn seq(&self) -> i64 {
        self.branch.seq()
    }

    /// How many of the records since the base the user wrote: the edits, not the system's
    /// migration.
    #[must_use]
    pub fn edits(&self) -> usize {
        self.records()
            .iter()
            .filter(|r| r.proposal.actor.kind == ActorKind::User)
            .count()
    }

    /// The schema the current state is in.
    #[must_use]
    pub fn schema(&self) -> i64 {
        self.value()
            .and_then(|v| v.get("schema"))
            .and_then(Value::as_int)
            .unwrap_or(atelier_doc::SCHEMA)
    }

    /// Whether there is an entry to undo.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is an entry to redo.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// The entries that can be undone, oldest first.
    #[must_use]
    pub fn history(&self) -> &[Entry] {
        &self.undo
    }

    /// Whether the pipeline would accept `writes` on the current state, and they would change
    /// it: a suggestion's fix is offered only then. Nothing changes here.
    #[must_use]
    pub fn accepts(&self, writes: &[(String, Value)]) -> bool {
        let mut probe = self.clone();
        probe.set_all("probe", writes.to_vec(), 0.0).is_ok()
    }

    /// Ends the current run: the next edit starts a new entry even on the same paths.
    pub fn end_run(&mut self) {
        self.run = None;
    }

    fn proposal(&mut self, op: Op, schema: i64, actor: Actor) -> Proposal {
        // The id is the branch's, the `seq` the record would follow and how many proposals came
        // since the last accepted one. Every logged record followed an earlier `seq`, so no new
        // id is one the branch already holds, in this session or a resumed one; a branch
        // answers an id it holds with its first outcome and would drop the edit (`spec/04` §6).
        let op_id = derived_uuid(&[
            b"op",
            self.branch_id.as_str().as_bytes(),
            &self.branch.seq().to_le_bytes(),
            &self.attempts.to_le_bytes(),
        ]);
        self.attempts += 1;
        // The clock only orders offline records (`spec/04` §1); no state or frame reads it.
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0));
        Proposal {
            op_id,
            document_id: self.document_id.clone(),
            branch_id: self.branch_id.clone(),
            parent_seq: self.branch.seq(),
            actor,
            hlc: Hlc {
                ms: ms.clamp(0, (1 << 48) - 1),
                counter: i64::try_from(self.attempts % 65_536).unwrap_or(0),
            },
            schema_ver: schema,
            op,
        }
    }

    /// An actor of `kind` named `id`: a user id, `role@version` for an agent (`spec/04` §1).
    /// An id outside the source grammar is the local user's: nothing is attributed to a name
    /// the log cannot hold.
    #[must_use]
    pub fn actor(kind: ActorKind, id: &str) -> Actor {
        match Source::new(id) {
            Ok(id) => Actor { kind, id },
            Err(_) => Actor {
                kind: ActorKind::User,
                id: Source::new("local").unwrap_or_else(|_| unreachable!("a valid source")),
            },
        }
    }

    /// The branch of a suggestion (ADR 0098): a new editor on this one's current state, as
    /// `seq` this one's last, its records carrying `branch_id`. Its history is empty.
    ///
    /// # Errors
    ///
    /// This branch has no state.
    pub fn fork(&self, branch_id: Uuid) -> Result<Editor, String> {
        let base = self
            .snapshot()
            .ok_or_else(|| "the branch has no state".to_owned())?;
        self.fork_at(base, branch_id)
    }

    /// The branch of a suggestion forked from `base`, a state this branch had at `base.seq`
    /// (the state a request to the director was made on).
    ///
    /// # Errors
    ///
    /// `base` does not read back as a state.
    pub fn fork_at(&self, base: Snapshot, branch_id: Uuid) -> Result<Editor, String> {
        let branch = replay(Some(&base), &[], hooks()).map_err(|e| format!("{e:?}"))?;
        Ok(Editor::resume(
            Resume {
                base,
                branch,
                states: Vec::new(),
                document_id: self.document_id.clone(),
                branch_id,
            },
            Vec::new(),
            Vec::new(),
        ))
    }

    /// Logs `op` by `actor` as one record, without a history entry: a suggestion branch's
    /// record (ADR 0098). Returns the states before and after it.
    ///
    /// # Errors
    ///
    /// The pipeline refused it; nothing changed.
    pub fn record(&mut self, op: Op, actor: Actor) -> Result<(StateHash, StateHash), EditError> {
        self.end_run();
        self.accept(op, actor)
    }

    /// Writes `value` at `path` as one record by the user without a history entry: what
    /// opening a document does for the user (a requested asset the file they gave provides,
    /// `spec/02` §8), as the migration is the system's. Undo does not take it back; the log
    /// keeps it, and it is an edit to save.
    ///
    /// # Errors
    ///
    /// The path does not parse, or the pipeline refused the write; nothing changed.
    pub fn record_set(
        &mut self,
        label: &str,
        path: &str,
        value: Value,
    ) -> Result<Change, EditError> {
        let path = Path::new(path).map_err(|_| EditError::Path(path.to_owned()))?;
        let old = self
            .value()
            .and_then(|state| value_at(state, &path))
            .cloned();
        if old.as_ref() == Some(&value) {
            return Err(EditError::Unchanged);
        }
        self.end_run();
        let (before, after) = self.accept(
            Op::Set(Set {
                path: path.clone(),
                value: value.clone(),
            }),
            Editor::actor(ActorKind::User, "local"),
        )?;
        let document = self
            .document()
            .map_err(|e| EditError::Path(format!("{e:?}")))?;
        Ok(Change {
            before,
            after,
            document,
            entry: Entry {
                label: label.to_owned(),
                writes: vec![(path, old, Some(value))],
                before,
                after,
            },
            kind: ChangeKind::Edit,
        })
    }

    /// Takes `ops` in as records by `actor`, in order, all or none: a suggestion branch's
    /// records accepted on this branch (`spec/04` §7). They are one history entry, whose writes
    /// are the difference between the states before and after; its undo is one record.
    ///
    /// # Errors
    ///
    /// The index of the first operation the pipeline refused and why; nothing changed. No
    /// operation, or none that changes the state, is [`EditError::Unchanged`].
    pub fn take(
        &mut self,
        label: &str,
        ops: &[Op],
        actor: &Actor,
    ) -> Result<Change, (usize, EditError)> {
        let before_value = self
            .value()
            .cloned()
            .ok_or((0, EditError::Path("the branch has no state".into())))?;
        let before = self.state_hash();
        let mut probe = self.clone();
        probe.end_run();
        for (i, op) in ops.iter().enumerate() {
            probe
                .accept(op.clone(), actor.clone())
                .map_err(|e| (i, e))?;
        }
        let after_value = probe
            .value()
            .cloned()
            .ok_or((0, EditError::Path("the branch has no state".into())))?;
        let writes = difference(&before_value, &after_value);
        if writes.is_empty() {
            return Err((0, EditError::Unchanged));
        }
        let after = probe.state_hash();
        let document = probe
            .document()
            .map_err(|e| (0, EditError::Path(format!("{e:?}"))))?;
        *self = probe;
        self.redo.clear();
        self.touch_redo(0);
        self.touch_undo(self.undo.len());
        let entry = Entry {
            label: label.to_owned(),
            writes,
            before,
            after,
        };
        self.undo.push(entry.clone());
        Ok(Change {
            before,
            after,
            document,
            entry,
            kind: ChangeKind::Edit,
        })
    }

    /// Submits `proposal`; the state after it is logged with it.
    fn accept(&mut self, op: Op, actor: Actor) -> Result<(StateHash, StateHash), EditError> {
        let before = self.state_hash();
        let proposal = self.proposal(op, self.schema(), actor);
        match self.branch.submit(proposal, hooks()) {
            Outcome::Accepted(_) => self.attempts = 0,
            Outcome::Rejected(rejection) => return Err(EditError::Rejected(Box::new(rejection))),
        }
        let after = self.state_hash();
        self.states.push(after);
        Ok((before, after))
    }

    /// Migrates the branch to the current schema (`spec/05` §3.4): a `migrate_schema` record by
    /// the system per version, no history entry. `false` when it is current already.
    ///
    /// # Errors
    ///
    /// The pipeline refused the migration; nothing changed.
    pub fn migrate(&mut self) -> Result<bool, EditError> {
        let mut migrated = false;
        while self.schema() < atelier_doc::SCHEMA {
            let from = self.schema();
            self.accept(
                Op::MigrateSchema(MigrateSchema { from, to: from + 1 }),
                Editor::actor(ActorKind::System, "migration"),
            )?;
            migrated = true;
        }
        Ok(migrated)
    }

    /// The operations of `writes` on the current state: a node path inserts, removes or
    /// replaces the node; any other path is a `set` or an `unset`.
    fn ops(&self, writes: &[(Path, Option<Value>)]) -> Result<Vec<Op>, EditError> {
        let state = self
            .value()
            .ok_or_else(|| EditError::Path("the branch has no state".into()))?;
        let mut ops = Vec::new();
        for (path, value) in writes {
            if let Some(id) = node_id(path) {
                let id = Id::new(id).map_err(|_| EditError::Path(path.to_string()))?;
                if value_at(state, path).is_some() {
                    ops.push(Op::RemoveNode(RemoveNode { id: id.clone() }));
                }
                if let Some(node) = value {
                    ops.push(Op::InsertNode(InsertNode {
                        id,
                        node: node.clone(),
                    }));
                }
            } else {
                ops.push(match value {
                    Some(v) => Op::Set(Set {
                        path: path.clone(),
                        value: v.clone(),
                    }),
                    None => Op::Unset(Unset { path: path.clone() }),
                });
            }
        }
        Ok(ops)
    }

    /// Submits `writes` as one record by the user: one operation, or a batch of them.
    fn submit(
        &mut self,
        writes: &[(Path, Option<Value>)],
    ) -> Result<(StateHash, StateHash, Document), EditError> {
        let mut ops = self.ops(writes)?;
        let op = match ops.len() {
            0 => return Err(EditError::Unchanged),
            1 => ops.remove(0),
            _ => Op::Batch(atelier_doc::Batch { ops }),
        };
        let (before, after) = self.accept(op, Editor::actor(ActorKind::User, "local"))?;
        let document = self
            .document()
            .map_err(|e| EditError::Path(format!("{e:?}")))?;
        Ok((before, after, document))
    }

    /// Writes `value` at `path` (`spec/04` §3) as the user, `now` seconds on any monotonic
    /// clock: a new history entry, or the current run's if the last edit was to the same path
    /// less than [`RUN_GAP_S`] ago.
    ///
    /// # Errors
    ///
    /// The path does not parse, or the pipeline refused the write; nothing changed.
    pub fn set(
        &mut self,
        label: &str,
        path: &str,
        value: Value,
        now: f64,
    ) -> Result<Change, EditError> {
        let path = Path::new(path).map_err(|_| EditError::Path(path.to_owned()))?;
        self.write(label, vec![(path, Some(value))], now, Join::Timed)
    }

    /// Several writes as one record and one entry, never part of a run: a suggestion's fix.
    ///
    /// # Errors
    ///
    /// A path does not parse, or the pipeline refused the batch; nothing changed.
    pub fn set_all(
        &mut self,
        label: &str,
        writes: Vec<(String, Value)>,
        now: f64,
    ) -> Result<Change, EditError> {
        let writes = parse_writes(writes)?;
        self.end_run();
        let change = self.write(label, writes, now, Join::Never);
        self.end_run();
        change
    }

    /// Several writes as one record of a held run (ADR 0093): a layer dragged on the canvas.
    /// Each step is a record; every step of the run with the same paths is one entry until
    /// [`Editor::end_run`], however long the pointer rests between them.
    ///
    /// # Errors
    ///
    /// A path does not parse, or the pipeline refused the step; nothing changed.
    pub fn drag(
        &mut self,
        label: &str,
        writes: Vec<(String, Value)>,
        now: f64,
    ) -> Result<Change, EditError> {
        let writes = parse_writes(writes)?;
        self.write(label, writes, now, Join::Held)
    }

    /// Inserts `node` as `id` (`insert_node`, `spec/04` §2): one record, one entry; its undo
    /// removes it.
    ///
    /// # Errors
    ///
    /// The id is taken or not an id, or the pipeline refused the node; nothing changed.
    pub fn insert(&mut self, label: &str, id: &str, node: Value) -> Result<Change, EditError> {
        let path = Path::new(format!("nodes/{id}")).map_err(|_| EditError::Path(id.into()))?;
        if self.value().and_then(|s| value_at(s, &path)).is_some() {
            return Err(EditError::Path(format!("nodes/{id} exists")));
        }
        self.end_run();
        let change = self.write(label, vec![(path, Some(node))], 0.0, Join::Never);
        self.end_run();
        change
    }

    /// Turns the current state into `target` (a named version's state) as one record and one
    /// entry: the batch of [`difference`]. The schema stays the current one; the state reached
    /// is `target` at that schema, byte for byte (ADR 0094).
    ///
    /// # Errors
    ///
    /// `target` is the current state already, or the pipeline refused the batch.
    pub fn replace(&mut self, label: &str, target: &Value) -> Result<Change, EditError> {
        let state = self
            .value()
            .ok_or_else(|| EditError::Path("the branch has no state".into()))?;
        let writes: Vec<(Path, Option<Value>)> = difference(state, target)
            .into_iter()
            .map(|(p, _, new)| (p, new))
            .collect();
        if writes.is_empty() {
            return Err(EditError::Unchanged);
        }
        self.end_run();
        let change = self.write(label, writes, 0.0, Join::Never);
        self.end_run();
        change
    }

    fn write(
        &mut self,
        label: &str,
        writes: Vec<(Path, Option<Value>)>,
        now: f64,
        join: Join,
    ) -> Result<Change, EditError> {
        let state = self
            .value()
            .ok_or_else(|| EditError::Path("the branch has no state".into()))?;
        let unchanged = writes
            .iter()
            .all(|(path, value)| value_at(state, path) == value.as_ref());
        if unchanged {
            // A value scrubbed back onto itself writes nothing.
            return Err(EditError::Unchanged);
        }
        let olds: Vec<Option<Value>> = writes
            .iter()
            .map(|(path, _)| value_at(state, path).cloned())
            .collect();
        let paths: Vec<Path> = writes.iter().map(|(p, _)| p.clone()).collect();
        let continues = join != Join::Never
            && self.run.as_ref().is_some_and(|r| {
                r.paths == paths
                    && (r.held || now - r.at < RUN_GAP_S)
                    && r.held == (join == Join::Held)
            })
            && !self.undo.is_empty();
        let (before, after, document) = self.submit(&writes)?;
        self.redo.clear();
        self.touch_redo(0);
        let entry = if continues {
            self.touch_undo(self.undo.len() - 1);
            let last = self
                .undo
                .last_mut()
                .unwrap_or_else(|| unreachable!("a run has an entry"));
            for (w, (_, value)) in last.writes.iter_mut().zip(&writes) {
                w.2.clone_from(value);
            }
            last.after = after;
            last.clone()
        } else {
            self.touch_undo(self.undo.len());
            let entry = Entry {
                label: label.to_owned(),
                writes: writes
                    .into_iter()
                    .zip(olds)
                    .map(|((path, value), old)| (path, old, value))
                    .collect(),
                before,
                after,
            };
            self.undo.push(entry.clone());
            entry
        };
        self.run = (join != Join::Never).then(|| Run {
            paths,
            at: now,
            held: join == Join::Held,
        });
        Ok(Change {
            before: if continues { entry.before } else { before },
            after,
            document,
            entry,
            kind: ChangeKind::Edit,
        })
    }

    /// Undoes the last entry: its inverse as a new record.
    ///
    /// # Errors
    ///
    /// Nothing to undo, or the pipeline refused the inverse (a later state the old value no
    /// longer fits); nothing changed.
    pub fn undo(&mut self) -> Result<Change, EditError> {
        self.end_run();
        let entry = self.undo.last().cloned().ok_or(EditError::Nothing)?;
        let inverse: Vec<(Path, Option<Value>)> = entry
            .writes
            .iter()
            .rev()
            .map(|(path, old, _)| (path.clone(), old.clone()))
            .collect();
        let (before, after, document) = self.submit(&inverse)?;
        self.undo.pop();
        self.touch_undo(self.undo.len());
        self.touch_redo(self.redo.len());
        self.redo.push(entry.clone());
        Ok(Change {
            before,
            after,
            document,
            entry,
            kind: ChangeKind::Undo,
        })
    }

    /// Redoes the last undone entry: the entry's writes again, as a new record.
    ///
    /// # Errors
    ///
    /// Nothing to redo, or the pipeline refused it; nothing changed.
    pub fn redo(&mut self) -> Result<Change, EditError> {
        self.end_run();
        let entry = self.redo.last().cloned().ok_or(EditError::Nothing)?;
        let writes: Vec<(Path, Option<Value>)> = entry
            .writes
            .iter()
            .map(|(path, _, value)| (path.clone(), value.clone()))
            .collect();
        let (before, after, document) = self.submit(&writes)?;
        self.redo.pop();
        self.touch_redo(self.redo.len());
        self.touch_undo(self.undo.len());
        self.undo.push(entry.clone());
        Ok(Change {
            before,
            after,
            document,
            entry,
            kind: ChangeKind::Redo,
        })
    }
}

fn parse_writes(writes: Vec<(String, Value)>) -> Result<Vec<(Path, Option<Value>)>, EditError> {
    writes
        .into_iter()
        .map(|(p, v)| {
            Path::new(&p)
                .map(|p| (p, Some(v)))
                .map_err(|_| EditError::Path(p))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use atelier_doc::{Node, PropValue};

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
    const TEXT: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/text-frame.json");

    fn size(doc: &Document) -> PropValue {
        match &doc.nodes["mark"] {
            Node::Layer(l) => l.props["size"].clone(),
            _ => unreachable!(),
        }
    }

    fn px(v: i64) -> Value {
        atelier_doc::to_value(&PropValue::Px(v)).unwrap()
    }

    #[test]
    fn an_older_schema_is_migrated_as_the_branch_opens() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let old = atelier_doc::canonical_bytes(&doc).unwrap();
        let editor = Editor::open(&doc).unwrap();
        // One record by the system; the state is the document with its version byte changed.
        assert_eq!(editor.seq(), 1);
        assert_eq!(editor.edits(), 0);
        assert!(!editor.can_undo());
        assert_eq!(editor.schema(), atelier_doc::SCHEMA);
        let record = &editor.records()[0];
        assert_eq!(record.proposal.actor.kind, ActorKind::System);
        assert!(matches!(record.proposal.op, Op::MigrateSchema(_)));
        let new = editor.snapshot().unwrap().canonical;
        let text = String::from_utf8(old)
            .unwrap()
            .replace(r#""schema":1"#, r#""schema":2"#);
        assert_eq!(String::from_utf8(new).unwrap(), text);
        // A current document opens as it is.
        let current = editor.document().unwrap();
        assert_eq!(Editor::open(&current).unwrap().seq(), 0);
    }

    #[test]
    fn an_edit_is_a_record_and_its_undo_returns_to_the_same_state() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let mut editor = Editor::open(&doc).unwrap();
        let start = editor.state_hash();
        assert_eq!(editor.seq(), 1);
        let change = editor
            .set("mark: size", "nodes/mark/props/size", px(300), 0.0)
            .unwrap();
        assert_eq!(change.before, start);
        assert_ne!(change.after, start);
        assert_eq!(size(&change.document), PropValue::Px(300));
        assert_eq!(editor.seq(), 2);
        assert_eq!(editor.edits(), 1);
        let undone = editor.undo().unwrap();
        assert_eq!(undone.kind, ChangeKind::Undo);
        // The log grew; the state is the first one again, byte for byte.
        assert_eq!(editor.seq(), 3);
        assert_eq!(undone.after, start);
        assert_eq!(size(&undone.document), PropValue::Px(240));
        let redone = editor.redo().unwrap();
        assert_eq!(redone.after, change.after);
        assert_eq!(editor.seq(), 4);
        assert!(!editor.can_redo());
        assert_eq!(editor.redo(), Err(EditError::Nothing));
    }

    #[test]
    fn a_scrub_is_one_entry_and_a_pause_starts_another() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let mut editor = Editor::open(&doc).unwrap();
        let start = editor.state_hash();
        for (i, v) in [242, 244, 246, 248].into_iter().enumerate() {
            let at = 0.1 * f64::from(u8::try_from(i).unwrap());
            let change = editor
                .set("mark: size", "nodes/mark/props/size", px(v), at)
                .unwrap();
            assert_eq!(
                change.before, start,
                "the run's proof compares with its start"
            );
        }
        assert_eq!(editor.history().len(), 1);
        assert_eq!(editor.seq(), 5, "every step is a record");
        // Half a second later the same path is a new entry.
        editor
            .set("mark: size", "nodes/mark/props/size", px(250), 1.0)
            .unwrap();
        assert_eq!(editor.history().len(), 2);
        editor.undo().unwrap();
        let back = editor.undo().unwrap();
        assert_eq!(back.after, start);
        assert_eq!(size(&back.document), PropValue::Px(240));
    }

    #[test]
    fn a_drag_is_one_entry_however_long_it_rests_until_the_pointer_lets_go() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let mut editor = Editor::open(&doc).unwrap();
        let start = editor.state_hash();
        let step = |e: &mut Editor, x: i64, y: i64, at: f64| {
            e.drag(
                "mark: konum",
                vec![
                    ("nodes/mark/props/x".into(), px(x)),
                    ("nodes/mark/props/y".into(), px(y)),
                ],
                at,
            )
        };
        step(&mut editor, 650, 360, 0.0).unwrap();
        // Two seconds of rest in the middle of the drag: still the same entry.
        let change = step(&mut editor, 700, 380, 2.0).unwrap();
        assert_eq!(change.before, start);
        assert_eq!(editor.history().len(), 1);
        assert_eq!(editor.seq(), 3);
        let entry = &editor.history()[0];
        assert_eq!(entry.writes.len(), 2);
        assert_eq!(entry.writes[0].2, Some(px(700)));
        assert_eq!(entry.writes[1].2, Some(px(380)));
        // A scrub of one of its paths does not join the drag.
        editor
            .set("mark: x", "nodes/mark/props/x", px(710), 2.1)
            .unwrap();
        assert_eq!(editor.history().len(), 2);
        editor.end_run();
        step(&mut editor, 720, 390, 2.2).unwrap();
        assert_eq!(editor.history().len(), 3, "a new drag is a new entry");
        editor.undo().unwrap();
        editor.undo().unwrap();
        assert_eq!(editor.undo().unwrap().after, start);
    }

    #[test]
    fn a_refused_edit_changes_nothing_and_says_why() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let mut editor = Editor::open(&doc).unwrap();
        let start = editor.state_hash();
        // `size` is at least 1 px (mark@1's contract).
        let err = editor
            .set("mark: size", "nodes/mark/props/size", px(0), 0.0)
            .unwrap_err();
        assert!(matches!(err, EditError::Rejected(_)), "{err:?}");
        assert!(err.words().contains("prop_schema"), "{}", err.words());
        assert_eq!(editor.state_hash(), start);
        assert_eq!(editor.seq(), 1);
        assert!(!editor.can_undo());
        assert!(matches!(
            editor.set("x", "nodes/Mark", px(1), 0.0),
            Err(EditError::Path(_))
        ));
        // Writing the value a path already has writes nothing.
        assert_eq!(
            editor.set("mark: size", "nodes/mark/props/size", px(240), 0.0),
            Err(EditError::Unchanged)
        );
    }

    #[test]
    fn a_batch_is_one_entry_and_undoes_in_reverse() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let mut editor = Editor::open(&doc).unwrap();
        let start = editor.state_hash();
        let change = editor
            .set_all(
                "öneri",
                vec![
                    ("nodes/mark/props/x".into(), px(600)),
                    ("nodes/mark/props/y".into(), px(300)),
                ],
                0.0,
            )
            .unwrap();
        assert_eq!(change.entry.writes.len(), 2);
        assert_eq!(editor.seq(), 2);
        assert_eq!(editor.undo().unwrap().after, start);
    }

    /// A text layer as the canvas's text tool makes it.
    fn text_node(words: &str) -> Value {
        atelier_doc::parse(
            format!(
                r#"{{"kind":"layer","parent":"film","order":"c","use":"text@1","text_role":"read",
                "timing":{{"mode":"fill"}},
                "props":{{"text":{{"text":"{words}"}},"style":{{"token":"type.line"}},
                "color":{{"token":"color.ink"}},"align":{{"enum":"start"}},
                "x":{{"px":100}},"y":{{"px":600}}}},"motions":{{}},"keyframes":{{}}}}"#
            )
            .as_bytes(),
        )
        .unwrap()
    }

    #[test]
    fn an_inserted_node_is_one_record_and_its_undo_removes_it() {
        let doc = atelier_doc::parse_document(TEXT).unwrap();
        let mut editor = Editor::open(&doc).unwrap();
        let start = editor.state_hash();
        let seq = editor.seq();
        let change = editor
            .insert("metin", "note", text_node("Bir not"))
            .unwrap();
        assert!(change.document.nodes.contains_key("note"));
        assert_eq!(editor.seq(), seq + 1, "one record: insert_node");
        assert!(matches!(
            editor.records().last().unwrap().proposal.op,
            Op::InsertNode(_)
        ));
        assert_eq!(change.entry.writes[0].1, None);
        // The id is taken now.
        assert!(matches!(
            editor.insert("metin", "note", text_node("İki")),
            Err(EditError::Path(_))
        ));
        let undone = editor.undo().unwrap();
        assert_eq!(undone.after, start);
        assert!(!undone.document.nodes.contains_key("note"));
        assert!(matches!(
            editor.records().last().unwrap().proposal.op,
            Op::RemoveNode(_)
        ));
        assert_eq!(editor.redo().unwrap().after, change.after);
    }

    #[test]
    fn going_back_to_a_state_is_one_batch_and_reaches_it_byte_for_byte() {
        let doc = atelier_doc::parse_document(TEXT).unwrap();
        let mut editor = Editor::open(&doc).unwrap();
        let version = editor.value().unwrap().clone();
        let version_hash = editor.state_hash();
        // Edits of every kind after the version: a prop, a token, a new node.
        editor
            .set("line: x", "nodes/line/props/y", px(300), 0.0)
            .unwrap();
        editor
            .set(
                "renk",
                "tokens/color.ink/srgb",
                Value::String("#202020".into()),
                5.0,
            )
            .unwrap();
        editor.insert("metin", "note", text_node("Not")).unwrap();
        let head = editor.state_hash();
        let seq = editor.seq();
        let change = editor.replace("sürüme dön: sürüm 1", &version).unwrap();
        assert_eq!(editor.seq(), seq + 1, "one record");
        assert_eq!(
            change.after, version_hash,
            "the version's state, byte for byte"
        );
        assert_eq!(editor.history().len(), 4, "one entry");
        assert!(
            change
                .entry
                .writes
                .iter()
                .any(|(p, old, new)| p.as_str() == "nodes/note" && old.is_some() && new.is_none()),
            "the node made after the version is removed: {:?}",
            change.entry.writes
        );
        // Its undo comes back to where it left.
        assert_eq!(editor.undo().unwrap().after, head);
        assert_eq!(
            editor.replace("x", &editor.value().unwrap().clone()),
            Err(EditError::Unchanged)
        );
    }

    #[test]
    fn the_difference_writes_fields_of_a_node_in_place_and_replaces_a_moved_one() {
        let doc = atelier_doc::parse_document(TEXT).unwrap();
        let a = Editor::open(&doc).unwrap().value().unwrap().clone();
        let mut b = a.clone();
        if let Value::Object(root) = &mut b
            && let Some(Value::Object(nodes)) = root.get_mut("nodes")
        {
            if let Some(Value::Object(line)) = nodes.get_mut("line") {
                line.insert("text_role".into(), Value::String("texture".into()));
            }
            if let Some(Value::Object(caps)) = nodes.get_mut("caps") {
                caps.insert("order".into(), Value::String("z".into()));
            }
        }
        let writes = difference(&a, &b);
        let paths: Vec<&str> = writes.iter().map(|(p, _, _)| p.as_str()).collect();
        assert_eq!(paths, vec!["nodes/caps", "nodes/line/text_role"]);
        assert_eq!(difference(&a, &a), Vec::new());
    }
}
