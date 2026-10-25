//! Suggestion branches (ADR 0098; `spec/04` §7, `urun-akisi.md` §5): the director never writes
//! to the document. A suggestion is a branch that forks from the main branch's current `seq`
//! and keeps its own records, each one change the user can take or leave; a batch is one change
//! and is never split. Its records are the writer's own: the brain's agent (ADR 0099) or, for a
//! critique beside the document (A4.1's schema, ADR 0073), the user who gave the file. Taking
//! some or all of them replays them, in the branch's order, on the main branch's current state
//! through the same accept pipeline, all or none, as one history entry whose undo is one
//! record. Over the current main state each change alone and all of them together are worked
//! out again whenever that state moves: their frames are what the proof hashes, so how many
//! frames each change would change is measured, not guessed.

use std::sync::Arc;

use atelier_doc::{Actor, ActorKind, Document, Op, Path, Record, Snapshot, StateHash, Uuid};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

use crate::brain::Cost;
use crate::edit::{Change, EditError, Editor};

/// A state and its document.
pub type StateDoc = (StateHash, Arc<Document>);

/// Where a suggestion comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Origin {
    /// A critique beside the document (A4.1's schema): a file the user gave, so its fix is
    /// written in the user's name.
    Critique {
        /// The critique's rule.
        rule: String,
    },
    /// The director in the brain (ADR 0099): what was asked, how it read it, the agent that
    /// wrote the records (`role@version`) and what the answer cost.
    Director {
        /// The request: the user's words, or the feel sliders' request in words.
        ask: String,
        /// How the director read it, in the film's language.
        reading: String,
        /// The agent, `role@version`.
        actor: String,
        /// The other reading of an ambiguous request, beside the most likely one.
        alternative: bool,
        /// What the answer cost: the whole request's, on each of its readings.
        cost: Cost,
    },
}

impl Origin {
    /// Who writes the records: the agent for the brain's, the user for a critique file's.
    #[must_use]
    pub fn actor(&self) -> Actor {
        match self {
            Origin::Critique { .. } => Editor::actor(ActorKind::User, "local"),
            Origin::Director { actor, .. } => Editor::actor(ActorKind::Agent, actor),
        }
    }
}

/// What became of a suggestion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Not decided yet.
    Open,
    /// Some or all of its changes were taken: which, and the main records they became.
    Taken {
        /// The changes taken, by index, in the branch's order.
        pieces: Vec<usize>,
        /// The main branch's records they became, by `seq`.
        main: Vec<i64>,
    },
    /// Turned down: the branch stays in the package, its marker goes.
    Rejected,
}

impl Decision {
    /// The package's word for it: `open`, `accepted` (every change), `partial` or `rejected`.
    #[must_use]
    pub fn status(&self, pieces: usize) -> &'static str {
        match self {
            Decision::Open => "open",
            Decision::Taken { pieces: taken, .. } if taken.len() == pieces => "accepted",
            Decision::Taken { .. } => "partial",
            Decision::Rejected => "rejected",
        }
    }
}

/// One change of a suggestion: one record of its branch.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// What it does, in words.
    pub label: String,
    /// The record, as the branch logged it.
    pub record: Record,
    /// The branch's state after it.
    pub state: StateHash,
}

impl Piece {
    /// The record's operation.
    #[must_use]
    pub fn op(&self) -> &Op {
        &self.record.proposal.op
    }
}

/// What a suggestion makes of a main state: each change alone and all of them, in order. A
/// change the pipeline refuses there says why.
#[derive(Clone, Debug, PartialEq)]
pub struct Over {
    /// The main state.
    pub main: StateHash,
    /// Every change in order.
    pub head: Result<StateDoc, String>,
    /// Each change alone.
    pub alone: Vec<Result<StateDoc, String>>,
}

impl Over {
    /// The states it holds, the head first.
    #[must_use]
    pub fn states(&self) -> Vec<StateDoc> {
        std::iter::once(&self.head)
            .chain(&self.alone)
            .filter_map(|r| r.as_ref().ok().cloned())
            .collect()
    }
}

/// A suggestion branch.
#[derive(Clone, Debug, PartialEq)]
pub struct SuggestionBranch {
    /// The branch's id: its records carry it; the package's `branch` row is keyed by it.
    pub id: Uuid,
    /// What it is, for the list and the card.
    pub title: String,
    /// Where it came from.
    pub origin: Origin,
    /// The frame its marker points at.
    pub frame: i64,
    /// The main branch's `seq` it forked from.
    pub fork: i64,
    /// The main state there.
    pub base: Snapshot,
    /// Its changes, in order.
    pub pieces: Vec<Piece>,
    /// What became of it.
    pub decision: Decision,
    /// What it makes of the current main state, once worked out.
    pub over: Option<Over>,
}

/// A UUID-shaped id from `parts` (as `edit.rs` makes them).
fn derived_uuid(parts: &[&[u8]]) -> Uuid {
    let mut hasher = blake3::Hasher::new();
    for part in parts {
        hasher.update(&(part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    let hex = hasher.finalize().to_hex();
    let h = hex.as_str();
    Uuid::new(format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    ))
    .unwrap_or_else(|_| unreachable!("32 lowercase hex digits are a UUID"))
}

/// A path in words: `nodes/fade/timing` → `fade · timing`.
fn path_words(path: &Path) -> String {
    let parts: Vec<&str> = path.segments().collect();
    match parts.as_slice() {
        ["nodes", id, rest @ ..] if !rest.is_empty() => format!("{id} · {}", rest.join("/")),
        ["nodes", id] => (*id).to_owned(),
        ["tokens", id, ..] => format!("token {id}"),
        ["constraints", id, ..] => format!("kısıt {id}"),
        ["assets", id, ..] => format!("varlık {id}"),
        ["locks", id, ..] => format!("kilit {id}"),
        _ => path.to_string(),
    }
}

/// A change in words, when its writer gave none.
#[must_use]
pub fn describe(op: &Op) -> String {
    match op {
        Op::Set(s) => path_words(&s.path),
        Op::Unset(u) => format!("kaldır: {}", path_words(&u.path)),
        Op::InsertNode(i) => format!("yeni: {}", i.id),
        Op::RemoveNode(r) => format!("kaldır: {}", r.id),
        Op::MoveNode(m) => format!("taşı: {}", m.id),
        Op::Batch(b) => {
            let mut words: Vec<String> = Vec::new();
            for w in b.ops.iter().map(describe) {
                if !words.contains(&w) {
                    words.push(w);
                }
            }
            words.join(", ")
        }
        Op::MigrateSchema(m) => format!("şema {} → {}", m.from, m.to),
    }
}

/// The paths an operation writes, deepest first as it names them: the proof's scope.
#[must_use]
pub fn paths(op: &Op) -> Vec<Path> {
    let node = |id: &str| Path::new(format!("nodes/{id}")).ok();
    match op {
        Op::Set(s) => vec![s.path.clone()],
        Op::Unset(u) => vec![u.path.clone()],
        Op::InsertNode(i) => node(i.id.as_str()).into_iter().collect(),
        Op::RemoveNode(r) => node(r.id.as_str()).into_iter().collect(),
        Op::MoveNode(m) => node(m.id.as_str()).into_iter().collect(),
        Op::Batch(b) => b.ops.iter().flat_map(paths).collect(),
        Op::MigrateSchema(_) => Vec::new(),
    }
}

impl SuggestionBranch {
    /// A suggestion on `main`'s current state: each change logged on its own branch by the
    /// origin's writer. `ordinal` tells apart two suggestions made at the same `seq` with the
    /// same changes. The whole suggestion is refused if the pipeline refuses a change in its
    /// order: the writer's work did not hold, and nothing of it is offered.
    ///
    /// # Errors
    ///
    /// No change, or the change the pipeline refused, by its words.
    pub fn new(
        main: &Editor,
        origin: Origin,
        title: &str,
        frame: i64,
        changes: Vec<(String, Op)>,
        ordinal: u64,
    ) -> Result<SuggestionBranch, String> {
        let at = main
            .snapshot()
            .ok_or_else(|| "the branch has no state".to_owned())?;
        SuggestionBranch::new_at(main, at, origin, title, frame, changes, ordinal)
    }

    /// [`SuggestionBranch::new`] forked from `at`, a state `main` had at `at.seq`: the state
    /// the director was asked on, which the main branch may have moved on from since.
    ///
    /// # Errors
    ///
    /// No change, or the change the pipeline refused, by its words.
    pub fn new_at(
        main: &Editor,
        at: Snapshot,
        origin: Origin,
        title: &str,
        frame: i64,
        changes: Vec<(String, Op)>,
        ordinal: u64,
    ) -> Result<SuggestionBranch, String> {
        if changes.is_empty() {
            return Err("öneride değişiklik yok".into());
        }
        let ops = serde_json::to_vec(&changes.iter().map(|(_, op)| op).collect::<Vec<_>>())
            .map_err(|e| e.to_string())?;
        let id = derived_uuid(&[
            b"suggestion",
            main.ids().1.as_str().as_bytes(),
            &at.seq.to_le_bytes(),
            &at.hash.0,
            &ops,
            title.as_bytes(),
            &ordinal.to_le_bytes(),
        ]);
        let fork = at.seq;
        let mut branch = main.fork_at(at, id.clone())?;
        let actor = origin.actor();
        let mut labels = Vec::new();
        for (label, op) in changes {
            let words = if label.trim().is_empty() {
                describe(&op)
            } else {
                label
            };
            branch
                .record(op, actor.clone())
                .map_err(|e| format!("«{words}» kabul hattından geçmedi: {}", e.words()))?;
            labels.push(words);
        }
        let pieces = branch
            .records()
            .iter()
            .zip(branch.states())
            .zip(labels)
            .map(|((record, state), label)| Piece {
                label,
                record: record.clone(),
                state: *state,
            })
            .collect();
        Ok(SuggestionBranch {
            id,
            title: title.to_owned(),
            origin,
            frame,
            fork,
            base: branch.base().clone(),
            pieces,
            decision: Decision::Open,
            over: None,
        })
    }

    /// A suggestion read back from a package: its base, its records replayed on it and
    /// checked against the states they recorded, its words and its decision.
    ///
    /// # Errors
    ///
    /// The records do not replay to the states they recorded.
    pub fn restore(stored: Stored) -> Result<SuggestionBranch, String> {
        let mut state = stored.base.clone();
        let mut pieces = Vec::new();
        for (i, (record, recorded)) in stored.records.iter().zip(&stored.states).enumerate() {
            let one = atelier_doc::replay(
                Some(&state),
                std::slice::from_ref(record),
                atelier_engine::apply::hooks(),
            )
            .map_err(|e| format!("{e:?}"))?;
            let snapshot = one
                .snapshot()
                .ok_or_else(|| "a record left no state".to_owned())?;
            if snapshot.hash != *recorded {
                return Err(format!("kayıt {}: durum hash'i tutmuyor", record.seq));
            }
            pieces.push(Piece {
                label: stored
                    .labels
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| describe(&record.proposal.op)),
                record: record.clone(),
                state: snapshot.hash,
            });
            state = snapshot;
        }
        Ok(SuggestionBranch {
            id: stored.id,
            title: stored.title,
            origin: stored.origin,
            frame: stored.frame,
            fork: stored.base.seq,
            base: stored.base,
            pieces,
            decision: stored.decision,
            over: None,
        })
    }

    /// The operations of `pieces`, in the branch's order.
    fn ops(&self, pieces: &[usize]) -> Vec<Op> {
        self.pieces
            .iter()
            .enumerate()
            .filter(|(i, _)| pieces.contains(i))
            .map(|(_, p)| p.op().clone())
            .collect()
    }

    /// Works out what the suggestion makes of `main`'s current state, if it has not for that
    /// state already: each change alone and all of them. Only the pipeline runs here.
    pub fn work_out(&mut self, main: &Editor) {
        let at = main.state_hash();
        if self.over.as_ref().is_some_and(|o| o.main == at) {
            return;
        }
        let actor = self.origin.actor();
        let reach = |ops: Vec<Op>| -> Result<StateDoc, String> {
            let mut probe = main.fork(self.id.clone())?;
            match probe.take("", &ops, &actor) {
                Ok(change) => Ok((change.after, Arc::new(change.document))),
                Err((_, EditError::Unchanged)) => {
                    Err("şimdiki durumda bir şey değiştirmiyor".into())
                }
                Err((i, e)) => Err(match ops.len() {
                    1 => e.words(),
                    _ => format!("{}. değişiklik: {}", i + 1, e.words()),
                }),
            }
        };
        let all: Vec<usize> = (0..self.pieces.len()).collect();
        let head = reach(self.ops(&all));
        let alone = (0..self.pieces.len())
            .map(|i| reach(self.ops(&[i])))
            .collect();
        self.over = Some(Over {
            main: at,
            head,
            alone,
        });
    }

    /// Takes `pieces` on `main`, in the branch's order: one record each by the writer, one
    /// history entry. The decision says which were taken and the records they became.
    ///
    /// # Errors
    ///
    /// No piece chosen, it is decided already, or the pipeline refused one: nothing changed,
    /// and the words name the change.
    pub fn take(&mut self, main: &mut Editor, pieces: &[usize]) -> Result<Change, EditError> {
        if self.decision != Decision::Open {
            return Err(EditError::Said("bu öneri için karar verildi".into()));
        }
        let mut chosen: Vec<usize> = pieces
            .iter()
            .copied()
            .filter(|&i| i < self.pieces.len())
            .collect();
        chosen.sort_unstable();
        chosen.dedup();
        if chosen.is_empty() {
            return Err(EditError::Said("alınacak değişiklik seçilmedi".into()));
        }
        let label = if chosen.len() == self.pieces.len() {
            format!("öneri: {}", self.title)
        } else {
            format!(
                "öneri ({} / {}): {}",
                chosen.len(),
                self.pieces.len(),
                self.title
            )
        };
        let ops = self.ops(&chosen);
        let first = main.seq() + 1;
        let change = main
            .take(&label, &ops, &self.origin.actor())
            .map_err(|(i, e)| match e {
                EditError::Unchanged => e,
                e => {
                    let piece = &self.pieces[chosen[i.min(chosen.len() - 1)]];
                    EditError::Said(format!(
                        "«{}» şimdiki durumda kabul edilmiyor: {}",
                        piece.label,
                        e.words()
                    ))
                }
            })?;
        self.decision = Decision::Taken {
            pieces: chosen,
            main: (first..=main.seq()).collect(),
        };
        Ok(change)
    }

    /// The paths `pieces` write: the proof's scope of taking them.
    #[must_use]
    pub fn paths(&self, pieces: &[usize]) -> Vec<Path> {
        self.ops(pieces).iter().flat_map(paths).collect()
    }

    /// The package's words for it besides its records: its title, where its marker points, its
    /// origin, its changes' labels and its decision.
    #[must_use]
    pub fn meta(&self) -> Json {
        let decision = match &self.decision {
            Decision::Taken { pieces, main } => json!({ "pieces": pieces, "main": main }),
            Decision::Open | Decision::Rejected => Json::Null,
        };
        json!({
            "title": self.title,
            "frame": self.frame,
            "origin": self.origin,
            "labels": self.pieces.iter().map(|p| p.label.clone()).collect::<Vec<_>>(),
            "decision": decision,
        })
    }
}

/// A suggestion branch as the package keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    /// The branch's id.
    pub id: Uuid,
    /// The main state it forked from (`seq` the fork).
    pub base: Snapshot,
    /// Its records and the state after each.
    pub records: Vec<Record>,
    /// The state after each record, as recorded.
    pub states: Vec<StateHash>,
    /// Its title.
    pub title: String,
    /// Where its marker points.
    pub frame: i64,
    /// Where it came from.
    pub origin: Origin,
    /// Its changes' labels.
    pub labels: Vec<String>,
    /// What became of it.
    pub decision: Decision,
}

impl Stored {
    /// The words the package keeps beside the records, read back: `meta` and `status`.
    ///
    /// # Errors
    ///
    /// They do not read as a suggestion's.
    pub fn words(
        meta: &Json,
        status: &str,
    ) -> Result<(String, i64, Origin, Vec<String>, Decision), String> {
        let title = meta
            .get("title")
            .and_then(Json::as_str)
            .ok_or("no title")?
            .to_owned();
        let frame = meta.get("frame").and_then(Json::as_i64).unwrap_or(0);
        let origin: Origin =
            serde_json::from_value(meta.get("origin").cloned().unwrap_or_default())
                .map_err(|e| e.to_string())?;
        let labels = meta
            .get("labels")
            .and_then(Json::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|l| l.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let list = |key: &str| -> Vec<i64> {
            meta.get("decision")
                .and_then(|d| d.get(key))
                .and_then(Json::as_array)
                .map(|a| a.iter().filter_map(Json::as_i64).collect())
                .unwrap_or_default()
        };
        let decision = match status {
            "open" => Decision::Open,
            "rejected" => Decision::Rejected,
            "accepted" | "partial" => Decision::Taken {
                pieces: list("pieces")
                    .into_iter()
                    .filter_map(|i| usize::try_from(i).ok())
                    .collect(),
                main: list("main"),
            },
            other => return Err(format!("status `{other}`")),
        };
        Ok((title, frame, origin, labels, decision))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atelier_doc::{PropValue, Set, Value};

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");

    fn editor() -> Editor {
        Editor::open(&atelier_doc::parse_document(FIRST).unwrap()).unwrap()
    }

    fn set(path: &str, value: Value) -> Op {
        Op::Set(Set {
            path: Path::new(path).unwrap(),
            value,
        })
    }

    fn px(v: i64) -> Value {
        atelier_doc::to_value(&PropValue::Px(v)).unwrap()
    }

    fn director() -> Origin {
        Origin::Director {
            ask: "işaret biraz sağa".into(),
            reading: "işaret 20 px sağa, boyutu 10 px büyür".into(),
            actor: "editor@1".into(),
            alternative: false,
            cost: Cost::default(),
        }
    }

    /// Two independent changes: the mark's place and its size.
    fn two(main: &Editor) -> SuggestionBranch {
        SuggestionBranch::new(
            main,
            director(),
            "işaret sağa",
            12,
            vec![
                ("işaret · x".into(), set("nodes/mark/props/x", px(20))),
                (String::new(), set("nodes/mark/props/size", px(210))),
            ],
            0,
        )
        .unwrap()
    }

    #[test]
    fn a_suggestion_is_a_branch_of_the_writers_records_from_the_main_seq() {
        let main = editor();
        let s = two(&main);
        assert_eq!(s.fork, main.seq());
        assert_eq!(
            s.base.hash,
            main.state_hash(),
            "it forks from the main state"
        );
        assert_eq!(s.pieces.len(), 2);
        assert_eq!(
            s.pieces[0].record.seq,
            main.seq() + 1,
            "its own seq after the fork"
        );
        assert_eq!(s.pieces[1].record.seq, main.seq() + 2);
        assert_eq!(s.pieces[0].record.proposal.branch_id, s.id);
        assert_eq!(s.pieces[0].record.proposal.actor.kind, ActorKind::Agent);
        assert_eq!(s.pieces[0].record.proposal.actor.id.as_str(), "editor@1");
        assert_eq!(
            s.pieces[1].label, "mark · props/size",
            "a label from the path"
        );
        assert_eq!(main.seq(), s.fork, "the main branch did not move");
        // The same changes at the same seq with another ordinal are another branch.
        let other = SuggestionBranch::new(
            &main,
            director(),
            "işaret sağa",
            12,
            vec![(String::new(), set("nodes/mark/props/x", px(20)))],
            1,
        )
        .unwrap();
        assert_ne!(other.id, s.id);
    }

    #[test]
    fn a_change_the_pipeline_refuses_refuses_the_whole_suggestion() {
        let main = editor();
        let err = SuggestionBranch::new(
            &main,
            director(),
            "bozuk",
            0,
            vec![
                (String::new(), set("nodes/mark/props/x", px(20))),
                ("yok".into(), set("nodes/nowhere/props/x", px(1))),
            ],
            0,
        )
        .unwrap_err();
        assert!(err.contains("«yok»"), "{err}");
    }

    #[test]
    fn each_change_alone_and_all_of_them_are_worked_out_over_the_main_state() {
        let main = editor();
        let mut s = two(&main);
        s.work_out(&main);
        let over = s.over.clone().unwrap();
        assert_eq!(over.main, main.state_hash());
        assert_eq!(
            over.head.as_ref().unwrap().0,
            s.pieces[1].state,
            "on the fork's state, all changes reach the branch's head"
        );
        assert_eq!(over.alone[0].as_ref().unwrap().0, s.pieces[0].state);
        assert_ne!(
            over.alone[1].as_ref().unwrap().0,
            s.pieces[1].state,
            "the size alone is another state than both"
        );
        assert_eq!(over.states().len(), 3);
        // Worked out once per main state.
        s.work_out(&main);
        assert_eq!(s.over.as_ref().unwrap(), &over);
    }

    #[test]
    fn taking_part_of_a_suggestion_is_its_records_on_the_main_head_and_one_undo() {
        let mut main = editor();
        let before = main.state_hash();
        let mut s = two(&main);
        // The user edits the main branch after the suggestion came.
        main.set("y", "nodes/mark/props/y", px(-10), 0.0).unwrap();
        let head = main.state_hash();
        let change = s.take(&mut main, &[1]).unwrap();
        assert_eq!(
            change.before, head,
            "replayed on the current head, not the fork"
        );
        assert_eq!(change.entry.label, "öneri (1 / 2): işaret sağa");
        let last = main.records().last().unwrap();
        assert_eq!(
            last.proposal.actor.id.as_str(),
            "editor@1",
            "the writer stays"
        );
        assert_eq!(last.proposal.op, *s.pieces[1].op());
        assert_eq!(
            s.decision,
            Decision::Taken {
                pieces: vec![1],
                main: vec![main.seq()]
            }
        );
        assert_eq!(s.decision.status(2), "partial");
        let y = main
            .value()
            .and_then(|v| v.get("nodes"))
            .and_then(|n| n.get("mark"))
            .and_then(|m| m.get("props"))
            .and_then(|p| p.get("y"))
            .cloned();
        assert_eq!(y, Some(px(-10)), "the user's edit stays");
        assert!(
            s.take(&mut main, &[0]).is_err(),
            "a decided suggestion is not taken again"
        );
        // One undo: back to the head before the suggestion, as one record.
        let seq = main.seq();
        main.undo().unwrap();
        assert_eq!(main.state_hash(), head);
        assert_eq!(main.seq(), seq + 1);
        main.undo().unwrap();
        assert_eq!(main.state_hash(), before);
    }

    #[test]
    fn taking_every_change_on_the_fork_reaches_the_branch_head_byte_for_byte() {
        let mut main = editor();
        let mut s = two(&main);
        let seq = main.seq();
        let change = s.take(&mut main, &[0, 1]).unwrap();
        assert_eq!(change.after, s.pieces[1].state);
        assert_eq!(s.decision.status(2), "accepted");
        assert_eq!(
            main.seq(),
            seq + 2,
            "each change is its own main record: the batch boundaries stay"
        );
    }

    #[test]
    fn a_change_the_current_state_refuses_says_which_and_changes_nothing() {
        let mut main = editor();
        let mut s = SuggestionBranch::new(
            &main,
            director(),
            "işaret",
            0,
            vec![("işaret · x".into(), set("nodes/mark/props/x", px(20)))],
            0,
        )
        .unwrap();
        // The user removes the mark on the main branch: its x has nowhere to go.
        main.take(
            "kaldır",
            &[Op::RemoveNode(atelier_doc::RemoveNode {
                id: atelier_doc::Id::new("mark").unwrap(),
            })],
            &Editor::actor(ActorKind::User, "local"),
        )
        .unwrap();
        let (seq, state) = (main.seq(), main.state_hash());
        s.work_out(&main);
        assert!(s.over.as_ref().unwrap().head.is_err());
        let err = s.take(&mut main, &[0]).unwrap_err();
        assert!(err.words().contains("«işaret · x»"), "{}", err.words());
        assert_eq!(
            (main.seq(), main.state_hash()),
            (seq, state),
            "nothing logged"
        );
        assert_eq!(s.decision, Decision::Open);
    }

    #[test]
    fn the_package_words_read_back() {
        let main = editor();
        let mut s = two(&main);
        s.decision = Decision::Taken {
            pieces: vec![0],
            main: vec![4],
        };
        let meta = s.meta();
        let (title, frame, origin, labels, decision) =
            Stored::words(&meta, s.decision.status(2)).unwrap();
        assert_eq!(title, s.title);
        assert_eq!(frame, 12);
        assert_eq!(origin, s.origin);
        assert_eq!(labels, vec!["işaret · x", "mark · props/size"]);
        assert_eq!(decision, s.decision);
        let restored = SuggestionBranch::restore(Stored {
            id: s.id.clone(),
            base: s.base.clone(),
            records: s.pieces.iter().map(|p| p.record.clone()).collect(),
            states: s.pieces.iter().map(|p| p.state).collect(),
            title,
            frame,
            origin,
            labels,
            decision,
        })
        .unwrap();
        assert_eq!(restored, s);
    }

    #[test]
    fn a_critique_files_fix_is_written_by_the_user_and_paths_are_the_scope() {
        let main = editor();
        let s = SuggestionBranch::new(
            &main,
            Origin::Critique {
                rule: "end_hold".into(),
            },
            "son renk tutulsun",
            42,
            vec![(String::new(), set("nodes/mark/props/x", px(3)))],
            0,
        )
        .unwrap();
        assert_eq!(s.pieces[0].record.proposal.actor.kind, ActorKind::User);
        assert_eq!(
            s.paths(&[0])
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec!["nodes/mark/props/x"]
        );
    }
}
