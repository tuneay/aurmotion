//! The open film as the editor works with it (ADR 0073), everything but the window: its branch
//! and history, the current state, its solution and tracks, the selection, the frame hashes of
//! the states a proof compares and the proof of the last change, the markers (the linters'
//! findings and the director's suggestions) and the director moment (`tasarim-sistemi.md`
//! §3.3). The shell drives it with the clock and the engine's replies; nothing here touches
//! `AppKit` or the GPU. A document opened from a project package saves every record it accepts
//! there (ADR 0090), and its frame hashes go to the package's cache. On the canvas the hand
//! moves and resizes a layer and the text tool adds one (ADR 0093); the package's versions are
//! named, looked at beside the current state and gone back to (ADR 0094). The director's
//! suggestions are branches (ADR 0098): a critique beside the document or the brain's answer
//! (ADR 0099) is tried beside the current state with the curtain, each change's frames hashed,
//! and taken whole or in part, or turned down; all of it stays in the package.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use atelier_doc::{Change as Remedy, Document, Fps, Node, PropValue, Snapshot, StateHash, Value};
use atelier_perception::agent::Critique;
use atelier_perception::{Finding, Level};
use atelier_solver::Solution;
use atelier_tokens::motion;

use crate::brain::{Ask, BrainProposal, BrainRequest, Cost, Place};
use crate::bridge::DocumentView;
use crate::direct::{Corner, Grip, Hand, grip};
use crate::draw::{Band, Marker, MarkerKind, Think};
use crate::edit::{Change, ChangeKind, EditError, Editor};
use crate::engine::{Bounds, Opened};
use crate::package::{Loaded, Package, PackageError, Version};
use crate::proof::{Hashes, Proof, Solved, scope};
use crate::suggest::{Decision, Origin, SuggestionBranch};
use crate::time::{beat_frames, ease, float, motion_ms};
use crate::tracks::{KeyId, Track, tracks};

/// A state and its document, as the engine keeps it.
pub type StateDoc = (StateHash, Arc<Document>);

/// The last change and its proof.
#[derive(Clone, Debug, PartialEq)]
pub struct LastChange {
    /// What it was.
    pub label: String,
    /// An edit, an undo or a redo.
    pub kind: ChangeKind,
    /// The state before.
    pub before: StateHash,
    /// The state after.
    pub after: StateHash,
    /// The frames it may change.
    pub scope: Vec<Range<i64>>,
    /// The proof, once every frame of both states is hashed.
    pub proof: Option<Proof>,
}

/// Where a suggestion stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// On the ruler.
    Open,
    /// Applied: its marker is gone.
    Applied,
    /// Passed over: its marker is gone for this session.
    Dismissed,
}

/// Where a marker comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// The director: a critique beside the document (A4.1's schema) or the brain's answer
    /// (ADR 0099). Its suggestion is a branch (ADR 0098), unless it has nothing to take.
    Director {
        /// The suggestion branch, by index in [`Session::branches`].
        branch: Option<usize>,
        /// The rule a critique names, or `director` for the brain's.
        rule: String,
        /// `info`, `warning` or `error`.
        level: String,
    },
    /// A linter's finding on the document.
    Lint(Finding),
}

/// A marker's suggestion: what it says, where, and the writes that apply it if it has any.
#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    /// Its source.
    pub source: Source,
    /// What its card says.
    pub words: String,
    /// The frame its marker points at.
    pub frame: i64,
    /// A linter's fix: only one the pipeline accepts on the current state. The director's are
    /// its branch's changes.
    pub writes: Option<Vec<(String, Value)>>,
    /// Where it stands.
    pub status: Status,
}

impl Suggestion {
    /// What its card says.
    #[must_use]
    pub fn text(&self) -> String {
        match &self.source {
            Source::Director { .. } => self.words.clone(),
            Source::Lint(f) => format!("{}: {}", f.rule, f.detail),
        }
    }

    /// The suggestion branch it is, if any.
    #[must_use]
    pub fn branch(&self) -> Option<usize> {
        match self.source {
            Source::Director { branch, .. } => branch,
            Source::Lint(_) => None,
        }
    }

    /// The marker's kind.
    #[must_use]
    pub fn kind(&self, working: bool) -> MarkerKind {
        match self.source {
            Source::Director { .. } => MarkerKind::Director { working },
            Source::Lint(_) => MarkerKind::Warning,
        }
    }

    /// The marker's label: its tip and its accessibility name.
    #[must_use]
    pub fn label(&self) -> String {
        match &self.source {
            Source::Director { .. } => "Yönetmen önerisi".into(),
            Source::Lint(f) => match f.level {
                Level::Error => format!("Hata: {}", f.rule),
                Level::Warning => format!("Uyarı: {}", f.rule),
            },
        }
    }
}

/// The steps of the director moment (§3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// 1. The card closes on `motion.exit`.
    Closing,
    /// 2. The thinking line crosses on `motion.think`.
    Think,
    /// 3. The changed clips move to their new places on `motion.move`; the document changes.
    Move,
    /// Waiting for the proof: every frame of both states rendered and hashed.
    Proving,
    /// 4. The changed frames glow in the Kutup gradient for `motion.glow`.
    Glow,
    /// 5. The glow turns into the neutral band on `motion.fade`; the status bar has the proof.
    Fade,
    /// Done.
    Done,
}

/// The director moment in progress.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// Which suggestion.
    pub suggestion: usize,
    /// The step.
    pub phase: Phase,
    /// When the step started, seconds.
    pub since: f64,
    /// Under reduced motion there is no line and no move; the band only fades.
    pub reduced: bool,
    /// Each track's span before the change, to move from.
    pub from: BTreeMap<String, Range<i64>>,
    /// A suggestion branch's changes to take; `None` takes them all.
    pub pieces: Option<Vec<usize>>,
}

/// What the moment shows now.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MomentView {
    /// The card's openness, 1 open, 0 closed.
    pub card: Option<f64>,
    /// The thinking line.
    pub think: Option<Think>,
    /// How far the clips have moved, 0–1 (a spring overshoots).
    pub moved: Option<f64>,
    /// How much the band glows.
    pub glow: Option<f64>,
}

/// Where the hand put a layer's ink in a state, at a frame: the outline until the engine's
/// bounds of that state come.
#[derive(Clone, Debug, PartialEq)]
pub struct Predicted {
    /// The state the hand's last step reached.
    pub state: StateHash,
    /// The frame on the sheet.
    pub frame: i64,
    /// The layer.
    pub layer: String,
    /// Its ink, film pixels.
    pub ink: [f64; 4],
}

/// Two states on the sheet at once (ADR 0094): an earlier one left of the curtain, the current
/// one right of it; or, trying a suggestion (ADR 0098), the current state (the champion) left
/// and the suggestion's head over it right.
#[derive(Clone, Debug, PartialEq)]
pub struct Compare {
    /// The other state: an earlier one, or the suggestion's head.
    pub before: StateHash,
    /// Its name: a version's, the last change's before, or the suggestion's.
    pub label: String,
    /// A version's: it stays while the current state changes. The last change's before goes
    /// with the next change.
    pub version: bool,
    /// A suggestion being tried, by index in [`Session::branches`]: its head is right of the
    /// curtain and follows the current state.
    pub branch: Option<usize>,
    /// Where the curtain is, 0 (all current) to 1 (all the other state) of the sheet's width.
    pub split: f64,
}

/// What trying a suggestion measures over the current state (ADR 0098): the frames every
/// change and each change alone may touch, so a change that leaks outside them says so.
#[derive(Clone, Debug, PartialEq)]
pub struct Trying {
    /// The suggestion, by index in [`Session::branches`].
    pub branch: usize,
    /// The main state it was worked out over.
    pub main: StateHash,
    /// The scope of every change together.
    pub scope: Vec<Range<i64>>,
    /// Each change alone: its state and scope, or `None` when the pipeline refuses it here.
    pub alone: Vec<Option<(StateHash, Vec<Range<i64>>)>>,
}

/// A request on its way to the director: the state it was made on, where and what.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    /// The request.
    pub request: BrainRequest,
    /// The state it was made on, as a snapshot: the suggestion forks from it.
    pub base: Snapshot,
    /// The request in words, for the suggestion's origin.
    pub words: String,
}

/// What a change may touch, for its proof's scope.
#[derive(Clone, Debug, PartialEq)]
enum Reach {
    /// The paths its history entry writes.
    Entry,
    /// Every frame: a state gone back to.
    Film,
    /// The paths its records name.
    Paths(Vec<atelier_doc::Path>),
}

/// The open film.
pub struct Session {
    /// Which open.
    pub generation: u64,
    /// The document's path.
    pub path: PathBuf,
    /// The branch and its history.
    pub editor: Editor,
    /// The current state.
    pub doc: Arc<Document>,
    /// Its hash.
    pub state: StateHash,
    /// Its solution.
    pub solution: Solution,
    /// The film's rate.
    pub fps: Fps,
    /// The film's frames.
    pub frames: Range<i64>,
    /// The beat grid.
    pub beats: Vec<i64>,
    /// The projection's view of the current state.
    pub view: DocumentView,
    /// The asset hashes supplied or found.
    pub supplied: BTreeSet<String>,
    /// The tracks, topmost first.
    pub tracks: Vec<Track>,
    /// The selected layer.
    pub selected: Option<String>,
    /// The selected key: its layer and which key.
    pub key: Option<(String, KeyId)>,
    /// The frame hashes of each state kept for a proof.
    pub hashes: BTreeMap<StateHash, Hashes>,
    /// The documents of those states.
    pub docs: BTreeMap<StateHash, Arc<Document>>,
    /// The last change.
    pub last: Option<LastChange>,
    /// The markers' suggestions.
    pub suggestions: Vec<Suggestion>,
    /// The director moment.
    pub moment: Option<Moment>,
    /// The layer bounds of a frame of the current state.
    pub bounds: Option<Bounds>,
    /// The project package the log is saved in; `None` for a plain JSON document, whose
    /// records stay in memory until it is saved as a package.
    pub package: Option<Package>,
    /// Why the last save did not land, until one does; the next save writes what it missed.
    pub save_error: Option<PackageError>,
    /// How long the last save took, milliseconds.
    pub save_ms: Option<f64>,
    /// The key this build's and this renderer's frame hashes are kept under, once known.
    pub render_key: Option<String>,
    /// The package's named versions, by `seq`.
    pub versions: Vec<Version>,
    /// Where the hand put the dragged layer, until the engine's bounds come.
    pub predicted: Option<Predicted>,
    /// An earlier state beside the current one on the sheet.
    pub compare: Option<Compare>,
    /// The director's suggestions, in the order they came (ADR 0098).
    pub branches: Vec<SuggestionBranch>,
    /// The suggestion being tried and what it measures.
    pub trying: Option<Trying>,
    /// The request on its way to the director.
    pub asked: Option<Asked>,
    /// Requests made in this session: each request's id tells it apart.
    pub requests: u64,
    /// The state changed since the suggestions were last worked out over it: done by
    /// [`Session::settle`] when no drag is on, not on every step of one.
    pub unsettled: bool,
}

/// The director's critiques of a document (A4.1's `Critique`, a list): the file given, or
/// `<name>.critiques.json` beside the document; read as the document is, under the strict JSON
/// rules. No file is no critique. Until the director runs in the app (A7.4) this is how a
/// critique reaches the card.
///
/// # Errors
///
/// A file given or found does not read as critiques.
pub fn critiques(given: Option<&Path>, doc: &Path) -> Result<Vec<Critique>, String> {
    let path = if let Some(p) = given {
        p.to_owned()
    } else {
        let Some(stem) = doc.file_stem() else {
            return Ok(Vec::new());
        };
        doc.with_file_name(format!("{}.critiques.json", stem.to_string_lossy()))
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return if given.is_some() {
            Err(format!("{}: okunamadı", path.display()))
        } else {
            Ok(Vec::new())
        };
    };
    let value = atelier_doc::parse(&bytes).map_err(|e| format!("{}: {e:?}", path.display()))?;
    atelier_doc::from_value::<Vec<Critique>>(&value)
        .map_err(|e| format!("{}: {e:?}", path.display()))
}

/// The longest title a suggestion takes from its words.
const TITLE_CHARS: usize = 72;

/// The ruler's marker of a suggestion branch.
fn director_marker(b: &SuggestionBranch, i: usize) -> Suggestion {
    let (rule, words) = match &b.origin {
        Origin::Critique { rule } => (rule.clone(), b.title.clone()),
        Origin::Director { reading, .. } => ("director".to_owned(), reading.clone()),
    };
    Suggestion {
        source: Source::Director {
            branch: Some(i),
            rule,
            level: "info".into(),
        },
        words,
        frame: b.frame,
        writes: None,
        status: Status::Open,
    }
}

/// Whether two suggestions are the same critique's: its rule, its words and its changes.
fn same_critique(a: &SuggestionBranch, b: &SuggestionBranch) -> bool {
    matches!((&a.origin, &b.origin), (Origin::Critique { rule: x }, Origin::Critique { rule: y }) if x == y)
        && a.title == b.title
        && a.pieces.len() == b.pieces.len()
        && a.pieces
            .iter()
            .zip(&b.pieces)
            .all(|(p, q)| p.op() == q.op())
}

/// A frame for a time in milliseconds, the solver's quantization: the nearest frame, ties to
/// the later one.
fn frame_of_ms(num: i64, den: i64, fps: Fps) -> i64 {
    // frames = ms · fps / 1000 = num · fps.num / (den · fps.den · 1000)
    let n =
        i128::from(num) * i128::from(fps.num) * 2 + i128::from(den) * i128::from(fps.den) * 1000;
    let d = i128::from(den) * i128::from(fps.den) * 2000;
    i64::try_from(n.div_euclid(d)).unwrap_or(0)
}

impl Session {
    /// The session of an opened document, with the critiques beside it; on its package's
    /// branch and history when it came from one.
    ///
    /// # Errors
    ///
    /// The document's branch could not be made, or it does not solve.
    pub fn open(
        opened: &Opened,
        path: &Path,
        critiques: Vec<Critique>,
        loaded: Option<Box<Loaded>>,
    ) -> Result<Session, String> {
        let (editor, package, branches) = match loaded {
            Some(loaded) => {
                let Loaded {
                    package,
                    editor,
                    branches,
                    ..
                } = *loaded;
                (editor, Some(package), branches)
            }
            None => (Editor::open(&opened.doc)?, None, Vec::new()),
        };
        // A document of an older schema was migrated as its branch opened: the session works on
        // the migrated state, whose frames are the same.
        let migrated = editor.state_hash() != opened.state;
        let doc = if migrated {
            Arc::new(editor.document()?)
        } else {
            Arc::clone(&opened.doc)
        };
        let solution =
            atelier_solver::solve(&doc).map_err(|e| format!("çözülemedi: {:?}", e.issues))?;
        let view = if migrated {
            let mut view = DocumentView::of(&doc, &solution, path, &opened.supplied)?;
            view.name.clone_from(&opened.view.name);
            view
        } else {
            opened.view.clone()
        };
        let mut s = Session {
            generation: opened.generation,
            path: path.to_owned(),
            state: editor.state_hash(),
            editor,
            doc,
            solution,
            fps: opened.fps,
            frames: opened.frames.clone(),
            beats: opened.beats.clone(),
            view,
            supplied: opened.supplied.clone(),
            tracks: Vec::new(),
            selected: None,
            key: None,
            hashes: BTreeMap::new(),
            docs: BTreeMap::new(),
            last: None,
            suggestions: Vec::new(),
            moment: None,
            bounds: None,
            versions: package
                .as_ref()
                .and_then(|p| p.versions().ok())
                .unwrap_or_default(),
            package,
            save_error: None,
            save_ms: None,
            render_key: None,
            predicted: None,
            compare: None,
            branches,
            trying: None,
            asked: None,
            requests: 0,
            unsettled: true,
        };
        s.hashes.insert(s.state, Hashes::new(s.frames.clone()));
        s.docs.insert(s.state, Arc::clone(&s.doc));
        s.tracks = tracks(&s.doc, &s.solution, s.fps, None);
        // The package's open suggestions come back on the ruler; a decided one stays in the
        // package only.
        for (i, b) in s.branches.iter().enumerate() {
            if b.decision == Decision::Open {
                s.suggestions.push(director_marker(b, i));
            }
        }
        s.take_critiques(critiques);
        s.provide(&opened.provided)?;
        s.refresh_suggestions();
        s.settle();
        Ok(s)
    }

    /// Writes the requested assets a given file provides (`spec/02` §8): each slot's hash as the
    /// user's record, saved and kept like an edit, but not a history entry: opening with the
    /// file did it, and undo does not take the film's font away (the canvas found that out).
    fn provide(&mut self, provided: &[(String, String)]) -> Result<(), String> {
        for (id, hash) in provided {
            let change = self
                .editor
                .record_set(
                    &format!("varlık: {id}"),
                    &format!("assets/{id}/hash"),
                    Value::String(hash.clone()),
                )
                .map_err(|e| e.words())?;
            self.take(change)?;
        }
        Ok(())
    }

    /// The critiques beside the document: each one's fix that is one `set` becomes a suggestion
    /// branch, unless the package has that suggestion already; another kind is only words.
    fn take_critiques(&mut self, critiques: Vec<Critique>) {
        for (n, c) in critiques.into_iter().enumerate() {
            let frame = frame_of_ms(c.start_ms.num, c.start_ms.den, self.fps)
                .clamp(self.frames.start, self.frames.end - 1);
            let rule = c.rule.clone();
            let level = match c.level {
                atelier_perception::agent::Level::Info => "info",
                atelier_perception::agent::Level::Warning => "warning",
                atelier_perception::agent::Level::Error => "error",
            }
            .to_owned();
            let words = c.suggestion.text.to_string();
            // A critique's fix that is one `set` is a suggestion branch; another kind is only
            // words (A4.1's fix may be a range or a direction, which no record writes).
            let op = c.suggestion.fix.as_ref().and_then(|fix| match &fix.change {
                Remedy::Set(v) => Some(atelier_doc::Op::Set(atelier_doc::Set {
                    path: atelier_doc::Path::new(&fix.path).ok()?,
                    value: v.clone(),
                })),
                _ => None,
            });
            let title: String = words.chars().take(TITLE_CHARS).collect();
            let made = op.and_then(|op| {
                SuggestionBranch::new(
                    &self.editor,
                    Origin::Critique { rule: rule.clone() },
                    &title,
                    frame,
                    vec![(String::new(), op)],
                    n as u64,
                )
                .ok()
            });
            // A critique the package has already is that suggestion: open, its marker is on the
            // ruler; decided, it is not offered again.
            if let Some(m) = &made
                && self.branches.iter().any(|b| same_critique(b, m))
            {
                continue;
            }
            let branch = made.map(|m| {
                self.branches.push(m);
                self.branches.len() - 1
            });
            self.suggestions.push(Suggestion {
                source: Source::Director {
                    branch,
                    rule,
                    level,
                },
                words,
                frame,
                writes: None,
                status: Status::Open,
            });
        }
    }

    /// The frames a node is on in the current state.
    fn span(&self, id: &str) -> Option<Range<i64>> {
        let at = |end: &str| self.solution.frame(&format!("{id}.{end}"), self.fps);
        Some(at("start")?..at("end")?)
    }

    /// Re-reads the linters' findings on the current state and checks every open suggestion's
    /// writes against it: a fix the pipeline would refuse is not offered.
    fn refresh_suggestions(&mut self) {
        self.suggestions
            .retain(|s| matches!(s.source, Source::Director { .. }));
        self.unsettled = true;
        for finding in atelier_perception::lint(&self.doc) {
            let id = finding.path.trim_start_matches("tokens/").to_owned();
            let frame =
                self.tracks
                    .iter()
                    .filter(|t| {
                        self.doc.nodes.get(t.id.as_str()).is_some_and(|n| {
                            atelier_doc::to_value(n).is_ok_and(|v| mentions(&v, &id))
                        })
                    })
                    .map(|t| t.span.start)
                    .min()
                    .unwrap_or(self.frames.start);
            // A token that claims the library but differs from it has one fix: the library's
            // value. The other findings name a choice the user makes.
            let writes = library_fix(&finding, &self.doc);
            self.suggestions.push(Suggestion {
                source: Source::Lint(finding),
                words: String::new(),
                frame,
                writes,
                status: Status::Open,
            });
        }
        for s in &mut self.suggestions {
            if let Some(writes) = &s.writes
                && !self.editor.accepts(writes)
            {
                s.writes = None;
            }
        }
    }

    /// The markers on the ruler: the open suggestions, in frame order.
    #[must_use]
    pub fn markers(&self) -> Vec<(usize, Marker)> {
        let working = self
            .moment
            .as_ref()
            .filter(|m| matches!(m.phase, Phase::Closing | Phase::Think))
            .map(|m| m.suggestion);
        let mut out: Vec<(usize, Marker)> = self
            .suggestions
            .iter()
            .enumerate()
            .filter(|(i, s)| {
                (s.status == Status::Open
                    && s.branch().is_none_or(|b| {
                        self.branches
                            .get(b)
                            .is_some_and(|b| b.decision == Decision::Open)
                    }))
                    || working == Some(*i)
            })
            .map(|(i, s)| {
                (
                    i,
                    Marker {
                        frame: s.frame,
                        kind: s.kind(working == Some(i)),
                        label: s.label(),
                    },
                )
            })
            .collect();
        out.sort_by_key(|(i, m)| (m.frame, *i));
        out
    }

    /// Takes a change in: the state, its solution, view and tracks, the hashes to fill, the
    /// scope of the proof, the findings.
    ///
    /// # Errors
    ///
    /// The changed document does not solve or its view cannot be made (it passed the pipeline,
    /// so this does not happen).
    pub fn take(&mut self, change: Change) -> Result<(), String> {
        self.take_change(change, Reach::Entry)
    }

    /// [`Session::take`] with the change's reach: the entry's paths, the whole film (a version
    /// gone back to) or the paths a suggestion's records name (its difference writes the
    /// root's maps whole; its records name what they meant).
    fn take_change(&mut self, change: Change, reach: Reach) -> Result<(), String> {
        // The record is saved before anything else is worked out from it.
        self.save();
        // Another change ends a moment waiting for its proof: its glow would be another's.
        if self
            .moment
            .as_ref()
            .is_some_and(|m| matches!(m.phase, Phase::Proving | Phase::Glow | Phase::Fade))
        {
            self.moment = None;
        }
        let before = (Arc::clone(&self.doc), self.solution.clone());
        let doc = Arc::new(change.document);
        let solution =
            atelier_solver::solve(&doc).map_err(|e| format!("çözülemedi: {:?}", e.issues))?;
        let frames = atelier_engine::film_frames(&doc).map_err(|e| e.to_string())?;
        let whole = reach == Reach::Film;
        let paths: Vec<atelier_doc::Path> = match reach {
            Reach::Paths(paths) => paths,
            Reach::Entry | Reach::Film => change
                .entry
                .writes
                .iter()
                .map(|(p, _, _)| p.clone())
                .collect(),
        };
        let scope = if whole {
            std::iter::once(self.frames.start.min(frames.start)..self.frames.end.max(frames.end))
                .collect()
        } else {
            scope(
                &paths,
                &Solved {
                    doc: &before.0,
                    solution: &before.1,
                    fps: self.fps,
                },
                &Solved {
                    doc: &doc,
                    solution: &solution,
                    fps: self.fps,
                },
            )
        };
        let view = DocumentView::of(&doc, &solution, &self.path, &self.supplied)?;
        let Some(Node::Film(film)) = doc.nodes.get("film") else {
            return Err("belgede film düğümü yok".into());
        };
        self.fps = film.fps;
        self.beats = beat_frames(film.tempo, &solution, frames.start, frames.end, film.fps);
        // Thumbnails stay until the new ones come.
        let mut view = view;
        for (scene, old) in view.scenes.iter_mut().zip(&self.view.scenes) {
            if scene.id == old.id {
                scene.thumbnail.clone_from(&old.thumbnail);
            }
        }
        self.view = view;
        self.doc = Arc::clone(&doc);
        self.state = change.after;
        self.solution = solution;
        self.frames = frames.clone();
        self.tracks = tracks(&self.doc, &self.solution, self.fps, None);
        if let Some(id) = &self.selected
            && !self.tracks.iter().any(|t| &t.id == id)
        {
            self.selected = None;
            self.key = None;
        }
        self.bounds = None;
        // Keep the two states the proof compares and a version beside the current one; the
        // others' hashes and documents go. A suggestion being tried follows the new state.
        if self
            .compare
            .as_ref()
            .is_some_and(|c| !c.version && c.branch.is_none())
        {
            self.compare = None;
        }
        let mut keep = vec![change.before, change.after];
        keep.extend(
            self.compare
                .as_ref()
                .filter(|c| c.version)
                .map(|c| c.before),
        );
        self.hashes.retain(|k, _| keep.contains(k));
        self.docs.retain(|k, _| keep.contains(k));
        self.hashes
            .entry(change.after)
            .or_insert_with(|| Hashes::new(frames));
        self.preload(change.after);
        self.docs.insert(change.after, Arc::clone(&doc));
        self.last = Some(LastChange {
            label: change.entry.label,
            kind: change.kind,
            before: change.before,
            after: change.after,
            scope,
            proof: None,
        });
        self.refresh_suggestions();
        self.update_proof();
        Ok(())
    }

    /// Works the open suggestions out over the current state and lets the one being tried
    /// follow it, once after the state changed: the shell calls this on a tick with no drag on
    /// (a drag's every step is a record, ADR 0093). Returns whether there was anything to do.
    pub fn settle(&mut self) -> bool {
        if !self.unsettled {
            return false;
        }
        self.unsettled = false;
        for b in &mut self.branches {
            if b.decision == Decision::Open {
                b.work_out(&self.editor);
            }
        }
        self.follow_trying();
        true
    }

    /// A frame's hash of a state, from any render of it; kept in the package's cache.
    pub fn hashed(&mut self, state: StateHash, n: i64, hash: atelier_render::FrameHash) {
        if let Some(h) = self.hashes.get_mut(&state) {
            h.hashes.insert(n, hash);
        }
        if let (Some(p), Some(key)) = (&mut self.package, &self.render_key) {
            p.note_frame(key, state, n, hash);
        }
        self.update_proof();
    }

    /// Saves what the package does not have yet: the new records, the history, a snapshot when
    /// due. A plain JSON document has nothing to save to. A failure is kept for the status bar;
    /// the next save writes what this one did not.
    pub fn save(&mut self) {
        let Some(package) = &mut self.package else {
            return;
        };
        let started = Instant::now();
        self.save_error = package.commit(&mut self.editor).err();
        self.save_ms = Some(started.elapsed().as_secs_f64() * 1e3);
    }

    /// Writes the frame hashes noted since the last flush to the package's cache.
    pub fn flush_frames(&mut self) {
        if let Some(p) = &mut self.package {
            p.flush_frames();
        }
    }

    /// The key frame hashes of this build and renderer are kept under: the cached hashes of
    /// the states held now come in, and the proof may be ready at once.
    pub fn set_render_key(&mut self, key: String) {
        if self.render_key.is_some() {
            return;
        }
        self.render_key = Some(key);
        let states: Vec<StateHash> = self.hashes.keys().copied().collect();
        for state in states {
            self.preload(state);
        }
        self.update_proof();
    }

    /// Fills a state's frame hashes from the package's cache: only hashes this build measured
    /// on this renderer (the render key); the rest is rendered.
    fn preload(&mut self, state: StateHash) {
        let (Some(package), Some(key)) = (&self.package, &self.render_key) else {
            return;
        };
        let stored = package.frame_hashes(key, state);
        if let Some(h) = self.hashes.get_mut(&state) {
            for (n, hash) in stored {
                if h.frames.contains(&n) {
                    h.hashes.entry(n).or_insert(hash);
                }
            }
        }
    }

    /// Saves the document as a new package at `dir`: a plain JSON document's first state,
    /// records and history with `assets` copied in by content, or a package's copy. The
    /// session goes on in the new package.
    ///
    /// # Errors
    ///
    /// The package could not be made; the session goes on as it was.
    pub fn save_as(&mut self, dir: &Path, assets: &[PathBuf]) -> Result<(), PackageError> {
        let package = match &mut self.package {
            Some(package) => {
                package.commit(&mut self.editor)?;
                package.flush_frames();
                package.save_as(dir)?
            }
            None => Package::create(dir, &mut self.editor, assets)?,
        };
        self.package = Some(package);
        dir.clone_into(&mut self.path);
        self.save_error = None;
        self.keep_branches();
        self.view.name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(())
    }

    /// Names the current state a version of the package: `name`, or `sürüm N`, the next
    /// number. A name given again moves to the current state.
    ///
    /// # Errors
    ///
    /// No package, an empty name, or it could not be written.
    pub fn name_version(&mut self, name: Option<&str>) -> Result<Version, PackageError> {
        self.save();
        let Some(package) = &mut self.package else {
            return Err(PackageError {
                text: "Sürüm adlandırmak için önce paket olarak kaydet (⌘S).".into(),
                detail: "plain JSON document".into(),
            });
        };
        let name = match name.map(str::trim) {
            Some("") => {
                return Err(PackageError {
                    text: "Sürümün bir adı olmalı.".into(),
                    detail: "empty name".into(),
                });
            }
            Some(n) => n.to_owned(),
            None => format!("sürüm {}", package.versions()?.len() + 1),
        };
        let version = package.name_version(&name, self.editor.seq())?;
        self.versions = package.versions()?;
        Ok(version)
    }

    /// A named version's state from the package's log (`state_at`), and how long that took in
    /// milliseconds.
    fn version_state(&self, name: &str) -> Result<(Version, Snapshot, f64), PackageError> {
        let Some(package) = &self.package else {
            return Err(PackageError {
                text: "Sürümler proje paketinde: önce paket olarak kaydet (⌘S).".into(),
                detail: "plain JSON document".into(),
            });
        };
        let version = self
            .versions
            .iter()
            .find(|v| v.name == name)
            .cloned()
            .ok_or_else(|| PackageError {
                text: format!("«{name}» adlı bir sürüm yok."),
                detail: name.to_owned(),
            })?;
        let started = Instant::now();
        let snapshot = package.state_at(version.seq)?;
        Ok((version, snapshot, started.elapsed().as_secs_f64() * 1e3))
    }

    /// Puts a named version beside the current state on the sheet (ADR 0094): its state from
    /// the log, its frames hashed as the proof's are. Returns how long the state took to come
    /// back from the log, milliseconds.
    ///
    /// # Errors
    ///
    /// No package or no such version, or its state did not replay.
    pub fn compare_version(&mut self, name: &str) -> Result<f64, PackageError> {
        let (version, snapshot, ms) = self.version_state(name)?;
        let bad = |e: String| PackageError {
            text: format!("«{name}» sürümünün durumu okunamadı."),
            detail: e,
        };
        let doc =
            atelier_doc::parse_document(&snapshot.canonical).map_err(|e| bad(format!("{e:?}")))?;
        let frames = atelier_engine::film_frames(&doc).map_err(|e| bad(e.to_string()))?;
        self.docs.insert(snapshot.hash, Arc::new(doc));
        self.hashes
            .entry(snapshot.hash)
            .or_insert_with(|| Hashes::new(frames));
        self.preload(snapshot.hash);
        self.close_trying();
        self.compare = Some(Compare {
            before: snapshot.hash,
            label: version.name,
            version: true,
            branch: None,
            split: 0.5,
        });
        Ok(ms)
    }

    /// Puts the last change's state before beside the current one; `false` without a change.
    pub fn compare_last(&mut self) -> bool {
        let Some(last) = &self.last else {
            return false;
        };
        if last.after != self.state {
            return false;
        }
        let before = last.before;
        let label = format!("önce: {}", last.label);
        self.close_trying();
        self.compare = Some(Compare {
            before,
            label,
            version: false,
            branch: None,
            split: 0.5,
        });
        true
    }

    /// Takes the earlier state off the sheet.
    pub fn close_compare(&mut self) {
        self.trying = None;
        if let Some(c) = self.compare.take() {
            let kept = self
                .last
                .as_ref()
                .is_some_and(|l| l.before == c.before || l.after == c.before);
            if !kept && c.before != self.state {
                self.hashes.remove(&c.before);
                self.docs.remove(&c.before);
            }
        }
    }

    /// The comparison's proof once both states are hashed: the frames that differ between the
    /// earlier state and the current one, and those with the same hash. Its scope is the film:
    /// nothing is outside it.
    #[must_use]
    pub fn compare_proof(&self) -> Option<Proof> {
        let c = self.compare.as_ref()?;
        let (a, b) = (self.hashes.get(&c.before)?, self.hashes.get(&self.state)?);
        let all = a.frames.start.min(b.frames.start)..a.frames.end.max(b.frames.end);
        crate::proof::proof(a, b, std::slice::from_ref(&all))
    }

    /// Goes back to a named version (ADR 0094): one record, the batch that turns the current
    /// state into the version's, and one history entry; its proof covers the whole film.
    ///
    /// # Errors
    ///
    /// No such version, the current state is the version's already, or the pipeline refused
    /// the batch.
    pub fn restore(&mut self, name: &str) -> Result<(), EditError> {
        let (version, snapshot, _) = self
            .version_state(name)
            .map_err(|e| EditError::Said(e.text))?;
        let target = atelier_doc::parse(&snapshot.canonical)
            .map_err(|e| EditError::Said(format!("sürümün durumu okunamadı: {e}")))?;
        let change = self
            .editor
            .replace(&format!("sürüme dön: {}", version.name), &target)?;
        self.take_change(change, Reach::Film)
            .map_err(EditError::Path)
    }

    /// Computes the last change's proof once both states are hashed.
    fn update_proof(&mut self) {
        let Some(last) = &mut self.last else {
            return;
        };
        if last.proof.is_some() {
            return;
        }
        if let (Some(a), Some(b)) = (self.hashes.get(&last.before), self.hashes.get(&last.after)) {
            last.proof = crate::proof::proof(a, b, &last.scope);
        }
    }

    /// The frames the proofs still need: every frame of both states of the last change not
    /// hashed yet, the current state's first; then those of the state on the sheet beside the
    /// current one.
    #[must_use]
    pub fn proof_frames(&self) -> Vec<(StateHash, i64)> {
        let mut states = Vec::new();
        if let Some(last) = self.last.as_ref().filter(|l| l.proof.is_none()) {
            states.extend([last.after, last.before]);
        }
        if let Some(c) = &self.compare {
            states.extend([self.state, c.before]);
        }
        if let Some(t) = &self.trying {
            states.extend(t.alone.iter().flatten().map(|(state, _)| *state));
        }
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for state in states {
            if !seen.insert(state) {
                continue;
            }
            if let Some(h) = self.hashes.get(&state) {
                out.extend(h.missing().into_iter().map(|n| (state, n)));
            }
        }
        out
    }

    /// How far the proof is: frames hashed of the frames needed.
    #[must_use]
    pub fn proof_progress(&self) -> (usize, usize) {
        let Some(last) = &self.last else {
            return (0, 0);
        };
        [last.before, last.after]
            .iter()
            .filter_map(|s| self.hashes.get(s))
            .fold((0, 0), |(d, n), h| {
                (d + h.done(), n + h.frames.clone().count())
            })
    }

    /// The states the engine keeps: the current one and the other the proof compares.
    #[must_use]
    pub fn states(&self) -> (StateDoc, Vec<StateDoc>) {
        let others = self
            .docs
            .iter()
            .filter(|(k, _)| **k != self.state)
            .map(|(k, d)| (*k, Arc::clone(d)))
            .collect();
        ((self.state, Arc::clone(&self.doc)), others)
    }

    /// Selects a layer (or none); a key only with its layer.
    pub fn select(&mut self, layer: Option<String>) {
        if self.selected != layer {
            self.key = None;
        }
        self.selected = layer.filter(|id| self.tracks.iter().any(|t| &t.id == id));
    }

    /// The topmost layer under a film pixel of the frame the bounds are of; `None` on the
    /// ground.
    #[must_use]
    pub fn layer_at(&self, x: f64, y: f64) -> Option<String> {
        let bounds = self.bounds.as_ref()?;
        bounds
            .layers
            .iter()
            .rev()
            .find(|l| x >= l.rect[0] && x < l.rect[2] && y >= l.rect[1] && y < l.rect[3])
            .map(|l| l.id.clone())
    }

    /// The selected layer's ink on `frame`.
    #[must_use]
    pub fn selection_ink(&self, frame: i64) -> Option<[f64; 4]> {
        self.ink(self.selected.as_deref()?, frame)
    }

    /// A layer's ink on `frame` of the current state: the engine's bounds of it, or where the
    /// hand put it in this state until they come.
    #[must_use]
    pub fn ink(&self, id: &str, frame: i64) -> Option<[f64; 4]> {
        if let Some(bounds) = self
            .bounds
            .as_ref()
            .filter(|b| b.frame == frame && b.state == self.state)
        {
            return bounds.layers.iter().find(|l| l.id == id).map(|l| l.rect);
        }
        self.predicted
            .as_ref()
            .filter(|p| p.state == self.state && p.frame == frame && p.layer == id)
            .map(|p| p.ink)
    }

    /// What the hand may do to layer `id`.
    #[must_use]
    pub fn grip(&self, id: &str) -> Option<Grip> {
        grip(&self.doc, id)
    }

    /// The hand for a press on layer `id` at `at` (film pixels) on `frame`: with `corner` a
    /// resize by that handle, otherwise a move (ADR 0093).
    ///
    /// # Errors
    ///
    /// The layer's ink on the frame is not known yet, or its parameters do not place or size
    /// it: said in words.
    pub fn hand(
        &self,
        id: &str,
        at: [f64; 2],
        corner: Option<Corner>,
        frame: i64,
    ) -> Result<Hand, String> {
        let ink = self
            .ink(id, frame)
            .ok_or_else(|| format!("{id} katmanının bu karedeki sınırları henüz gelmedi."))?;
        let grip = grip(&self.doc, id).ok_or_else(|| format!("{id} bir katman değil."))?;
        match corner {
            Some(corner) if grip.size.is_some() => Ok(Hand::Resize {
                layer: id.to_owned(),
                corner,
                ink,
                grip,
            }),
            Some(_) => Err(format!(
                "{id} katmanının boyutu bir parametre değil; tutamakla boyutlanmaz."
            )),
            None if grip.moves() => Ok(Hand::Move {
                layer: id.to_owned(),
                from: at,
                ink,
                grip,
            }),
            None => Err(match grip.held {
                Some(why) => format!("{id} taşınamıyor: {why}."),
                None => format!("{id} katmanının konumu bir parametre değil; taşınamıyor."),
            }),
        }
    }

    /// One step of a drag with the pointer at `at` (film pixels) on `frame`: a record of the
    /// held run, so the whole drag is one history entry (ADR 0093). The outline goes where the
    /// hand put the ink until the engine's bounds of the new state come.
    ///
    /// # Errors
    ///
    /// The step writes what is there already (`Unchanged`), or the pipeline refused it.
    pub fn drag_layer(
        &mut self,
        hand: &Hand,
        at: [f64; 2],
        frame: i64,
        now: f64,
    ) -> Result<(), EditError> {
        let step = hand.step(at);
        let change = self.editor.drag(&hand.label(), step.writes, now)?;
        self.take(change).map_err(EditError::Path)?;
        self.predicted = Some(Predicted {
            state: self.state,
            frame,
            layer: hand.layer().to_owned(),
            ink: step.ink,
        });
        Ok(())
    }

    /// Adds a text layer saying `words` at `at` (film pixels) on `frame` (ADR 0093): `text@1`,
    /// read, filling the scene on that frame (the film without one), on top of its siblings, in
    /// the type, color and alignment the document's text layers use most. One record
    /// (`insert_node`); the new layer is selected. Returns its id.
    ///
    /// # Errors
    ///
    /// No words, the document has no type or color token, or the pipeline refused the layer
    /// (a scene too short to read it in).
    pub fn insert_text(
        &mut self,
        words: &str,
        at: [f64; 2],
        frame: i64,
    ) -> Result<String, EditError> {
        let words = words.trim();
        if words.is_empty() {
            return Err(EditError::Said("Metin boş; bir şey yaz.".into()));
        }
        let parent = self.scene_at(frame);
        let style = most_used(&self.doc, "style", "type").ok_or_else(|| {
            EditError::Said("Belgede yazı token'ı yok; metin katmanı eklenemiyor.".into())
        })?;
        let color = most_used(&self.doc, "color", "color").ok_or_else(|| {
            EditError::Said("Belgede renk token'ı yok; metin katmanı eklenemiyor.".into())
        })?;
        let align = most_used_align(&self.doc);
        let order = self
            .editor
            .value()
            .and_then(|state| next_order(state, &parent))
            .ok_or_else(|| EditError::Said("Kardeşlerin sırası dolu.".into()))?;
        // One of n + 1 ids is free among n nodes.
        let id = (1..=self.doc.nodes.len() + 1)
            .map(|n| {
                if n == 1 {
                    "text".to_owned()
                } else {
                    format!("text_{n}")
                }
            })
            .find(|id| !self.doc.nodes.contains_key(id.as_str()))
            .unwrap_or_else(|| unreachable!("a free id"));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a film pixel on the sheet, far below i64's range"
        )]
        let (x, y) = (at[0].round() as i64, at[1].round() as i64);
        let object = |pairs: Vec<(&str, Value)>| {
            Value::Object(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
        };
        let tagged = |tag: &str, v: Value| object(vec![(tag, v)]);
        let node = object(vec![
            ("kind", Value::String("layer".into())),
            ("parent", Value::String(parent.clone())),
            ("order", Value::String(order)),
            ("use", Value::String("text@1".into())),
            ("text_role", Value::String("read".into())),
            (
                "timing",
                object(vec![("mode", Value::String("fill".into()))]),
            ),
            (
                "props",
                object(vec![
                    ("text", tagged("text", Value::String(words.to_owned()))),
                    ("style", tagged("token", Value::String(style))),
                    ("color", tagged("token", Value::String(color))),
                    ("align", tagged("enum", Value::String(align))),
                    ("x", tagged("px", Value::Int(x))),
                    ("y", tagged("px", Value::Int(y))),
                ]),
            ),
            ("motions", object(Vec::new())),
            ("keyframes", object(Vec::new())),
        ]);
        let change = self.editor.insert(&format!("{id}: metin"), &id, node)?;
        self.take(change).map_err(EditError::Path)?;
        self.select(Some(id.clone()));
        Ok(id)
    }

    /// The scene a request at `frame` is about: [`Session::scene_at`].
    #[must_use]
    pub fn place_scene(&self, frame: i64) -> String {
        self.scene_at(frame)
    }

    /// The scene on `frame`: the shortest one whose span holds it; the film when none does.
    fn scene_at(&self, frame: i64) -> String {
        self.doc
            .nodes
            .iter()
            .filter(|(_, n)| matches!(n, Node::Scene(_)))
            .filter_map(|(id, _)| Some((id.to_string(), self.span(id.as_str())?)))
            .filter(|(_, span)| span.contains(&frame))
            .min_by_key(|(id, span)| (span.end - span.start, id.clone()))
            .map_or_else(|| "film".to_owned(), |(id, _)| id)
    }

    /// Writes a parameter of a layer.
    ///
    /// # Errors
    ///
    /// The pipeline refused it; nothing changed.
    pub fn set_prop(
        &mut self,
        layer: &str,
        prop: &str,
        value: &PropValue,
        now: f64,
    ) -> Result<(), EditError> {
        let value = atelier_doc::to_value(value).map_err(|e| EditError::Path(format!("{e:?}")))?;
        let change = self.editor.set(
            &format!("{layer}: {prop}"),
            &format!("nodes/{layer}/props/{prop}"),
            value,
            now,
        )?;
        self.take(change).map_err(EditError::Path)
    }

    /// Makes a node's timing fixed at `ms`.
    ///
    /// # Errors
    ///
    /// The pipeline refused it; nothing changed.
    pub fn set_duration(&mut self, node: &str, ms: i64, now: f64) -> Result<(), EditError> {
        let value = atelier_doc::parse(
            format!(r#"{{"mode":"fixed","duration":{{"ms":{ms}}}}}"#).as_bytes(),
        )
        .map_err(|e| EditError::Path(format!("{e:?}")))?;
        let change = self.editor.set(
            &format!("{node}: süre"),
            &format!("nodes/{node}/timing"),
            value,
            now,
        )?;
        self.take(change).map_err(EditError::Path)
    }

    /// Changes a motion's curve token.
    ///
    /// # Errors
    ///
    /// The pipeline refused it; nothing changed.
    pub fn set_curve(
        &mut self,
        layer: &str,
        slot: &str,
        curve: &str,
        now: f64,
    ) -> Result<(), EditError> {
        let change = self.editor.set(
            &format!("{layer}: {slot} eğrisi"),
            &format!("nodes/{layer}/motions/{slot}/curve"),
            Value::String(curve.to_owned()),
            now,
        )?;
        self.take(change).map_err(EditError::Path)
    }

    /// Undoes the last entry.
    ///
    /// # Errors
    ///
    /// Nothing to undo, or the pipeline refused the inverse.
    pub fn undo(&mut self) -> Result<(), EditError> {
        let change = self.editor.undo()?;
        self.take(change).map_err(EditError::Path)
    }

    /// Redoes the last undone entry.
    ///
    /// # Errors
    ///
    /// Nothing to redo, or the pipeline refused it.
    pub fn redo(&mut self) -> Result<(), EditError> {
        let change = self.editor.redo()?;
        self.take(change).map_err(EditError::Path)
    }

    /// Whether suggestion `i`'s card offers to apply it: a linter's fix the pipeline accepts, or
    /// an open suggestion branch whose changes all hold on the current state.
    #[must_use]
    pub fn applicable(&self, i: usize) -> bool {
        let Some(s) = self.suggestions.get(i) else {
            return false;
        };
        match s.branch() {
            Some(b) => self.branches.get(b).is_some_and(|b| {
                b.decision == Decision::Open
                    && b.over
                        .as_ref()
                        .is_some_and(|o| o.main == self.state && o.head.is_ok())
            }),
            None => s.writes.is_some(),
        }
    }

    /// The marker of suggestion branch `b`, if it has one.
    #[must_use]
    pub fn suggestion_of(&self, b: usize) -> Option<usize> {
        self.suggestions.iter().position(|s| s.branch() == Some(b))
    }

    /// Tries suggestion branch `b` beside the current state (ADR 0098): the current state, the
    /// champion, left of the curtain; every change of the branch over it right; each change
    /// alone hashed too, so how many frames each would change is measured.
    ///
    /// # Errors
    ///
    /// No such open suggestion, or its changes do not hold on the current state (why).
    pub fn try_branch(&mut self, b: usize) -> Result<(), String> {
        let branch = self
            .branches
            .get_mut(b)
            .filter(|s| s.decision == Decision::Open)
            .ok_or_else(|| "Bu öneri için karar verildi.".to_owned())?;
        branch.work_out(&self.editor);
        let title = branch.title.clone();
        if let Some(Err(why)) = branch.over.as_ref().map(|o| &o.head) {
            return Err(format!("Öneri şimdiki durumda uygulanamıyor: {why}"));
        }
        self.compare = Some(Compare {
            before: self.state,
            label: format!("öneri: {title}"),
            version: false,
            branch: Some(b),
            split: 0.5,
        });
        self.trying = None;
        self.follow_trying();
        self.keep_branch(b);
        Ok(())
    }

    /// The suggestion being tried follows the current state: its head and each change alone
    /// over it, their documents for the engine, their scopes for the proof.
    fn follow_trying(&mut self) {
        let Some(b) = self.compare.as_ref().and_then(|c| c.branch) else {
            self.trying = None;
            return;
        };
        if self
            .trying
            .as_ref()
            .is_some_and(|t| t.branch == b && t.main == self.state)
        {
            return;
        }
        let Some(branch) = self.branches.get_mut(b) else {
            self.close_compare();
            return;
        };
        if branch.decision != Decision::Open {
            self.close_compare();
            return;
        }
        branch.work_out(&self.editor);
        let Some(over) = branch.over.clone() else {
            return;
        };
        let Ok(head) = over.head else {
            // The changes no longer hold together here: the curtain closes, the list says why.
            self.close_compare();
            return;
        };
        let solved = |doc: &Document| atelier_solver::solve(doc).ok();
        let here = Solved {
            doc: &self.doc,
            solution: &self.solution,
            fps: self.fps,
        };
        let all: Vec<usize> = (0..branch.pieces.len()).collect();
        let reach = |pieces: &[usize], doc: &Document| -> Vec<Range<i64>> {
            let paths = branch.paths(pieces);
            solved(doc).map_or_else(
                || vec![self.frames.clone()],
                |solution| {
                    scope(
                        &paths,
                        &here,
                        &Solved {
                            doc,
                            solution: &solution,
                            fps: self.fps,
                        },
                    )
                },
            )
        };
        let head_scope = reach(&all, &head.1);
        let alone: Vec<Option<(StateHash, Vec<Range<i64>>)>> = over
            .alone
            .iter()
            .enumerate()
            .map(|(i, r)| {
                r.as_ref()
                    .ok()
                    .map(|(state, doc)| (*state, reach(&[i], doc)))
            })
            .collect();
        let mut states = vec![(head.0, Arc::clone(&head.1))];
        states.extend(over.alone.iter().filter_map(|r| r.as_ref().ok().cloned()));
        for (state, doc) in states {
            if let Ok(frames) = atelier_engine::film_frames(&doc) {
                self.hashes
                    .entry(state)
                    .or_insert_with(|| Hashes::new(frames));
            }
            self.docs.insert(state, doc);
            self.preload(state);
        }
        if let Some(c) = &mut self.compare {
            c.before = head.0;
        }
        self.trying = Some(Trying {
            branch: b,
            main: self.state,
            scope: head_scope,
            alone,
        });
    }

    /// Stops trying a suggestion; the curtain stays only if it is a version's or the last
    /// change's.
    fn close_trying(&mut self) {
        if self.compare.as_ref().is_some_and(|c| c.branch.is_some()) {
            self.close_compare();
        }
        self.trying = None;
    }

    /// The proof of a suggestion being tried, once its frames and the current state's are
    /// hashed: every change together, and each alone (`None` while computing or refused).
    #[must_use]
    pub fn trying_proofs(&self) -> Option<(Option<Proof>, Vec<Option<Proof>>)> {
        let t = self.trying.as_ref()?;
        let c = self.compare.as_ref()?;
        let here = self.hashes.get(&self.state)?;
        let head = self
            .hashes
            .get(&c.before)
            .and_then(|h| crate::proof::proof(here, h, &t.scope));
        let alone = t
            .alone
            .iter()
            .map(|a| {
                let (state, scope) = a.as_ref()?;
                crate::proof::proof(here, self.hashes.get(state)?, scope)
            })
            .collect();
        Some((head, alone))
    }

    /// Takes `pieces` of suggestion branch `b` (ADR 0098): its records, in its order, on the
    /// current state, one history entry; the proof's scope is what the records name. The
    /// decision is kept in the package.
    ///
    /// # Errors
    ///
    /// No such open suggestion, no piece chosen, or the pipeline refused one: nothing changed.
    pub fn take_branch(&mut self, b: usize, pieces: &[usize]) -> Result<(), EditError> {
        let branch = self
            .branches
            .get_mut(b)
            .ok_or_else(|| EditError::Said("Böyle bir öneri yok.".into()))?;
        let change = branch.take(&mut self.editor, pieces)?;
        let paths = match &branch.decision {
            Decision::Taken { pieces, .. } => branch.paths(pieces),
            _ => Vec::new(),
        };
        if let Some(i) = self.suggestion_of(b) {
            self.suggestions[i].status = Status::Applied;
        }
        // The change first: the head's frames, hashed while it was tried, are the new state's
        // (the proof comes from them); then the curtain closes without dropping them.
        self.take_change(change, Reach::Paths(paths))
            .map_err(EditError::Path)?;
        self.close_trying();
        self.keep_branch(b);
        Ok(())
    }

    /// Turns suggestion branch `b` down: its marker goes, the branch stays in the package.
    pub fn reject_branch(&mut self, b: usize) {
        let Some(branch) = self.branches.get_mut(b) else {
            return;
        };
        if branch.decision != Decision::Open {
            return;
        }
        branch.decision = Decision::Rejected;
        if let Some(i) = self.suggestion_of(b) {
            self.suggestions[i].status = Status::Dismissed;
        }
        if self.compare.as_ref().is_some_and(|c| c.branch == Some(b)) {
            self.close_compare();
        }
        self.keep_branch(b);
    }

    /// Writes suggestion branch `b` to the package (ADR 0098): the brain's on arrival, a
    /// critique's once the user has tried or decided it. A plain JSON document keeps them in
    /// memory until it is saved as a package.
    fn keep_branch(&mut self, b: usize) {
        let (Some(package), Some(branch)) = (&mut self.package, self.branches.get(b)) else {
            return;
        };
        if let Err(e) = package.put_branch(branch) {
            self.save_error = Some(e);
        }
    }

    /// Writes every suggestion worth keeping to a package just made: the brain's and the
    /// decided ones.
    fn keep_branches(&mut self) {
        for b in 0..self.branches.len() {
            let keep = matches!(self.branches[b].origin, Origin::Director { .. })
                || self.branches[b].decision != Decision::Open;
            if keep {
                self.keep_branch(b);
            }
        }
    }

    /// A request to the director on the current state (ADR 0099): what is asked, where the
    /// playhead is and which layer is selected.
    ///
    /// # Errors
    ///
    /// A request is on its way already, or the state could not be sent.
    pub fn ask(&mut self, ask: Ask, words: &str, frame: i64) -> Result<BrainRequest, String> {
        if self.asked.is_some() {
            return Err("Yönetmen önceki isteği yanıtlıyor.".into());
        }
        let base = self
            .editor
            .snapshot()
            .ok_or_else(|| "Belgenin durumu yok.".to_owned())?;
        let document: serde_json::Value =
            serde_json::from_slice(&base.canonical).map_err(|e| e.to_string())?;
        let ms = i64::try_from(
            i128::from(frame) * 1000 * i128::from(self.fps.den) / i128::from(self.fps.num.max(1)),
        )
        .unwrap_or(0);
        self.requests += 1;
        let request = BrainRequest {
            // The state, the session's count and the clock: two sessions on the same state ask
            // with different ids, so the brain's run records (`runs/suggest/<id>`) stay apart.
            // The clock names the request only; no state or frame reads it.
            id: format!(
                "{}-{}-{}",
                &self.state.to_hex()[..12],
                self.requests,
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis())
            ),
            document,
            state: self.state.to_hex(),
            ask,
            place: Place {
                frame,
                ms,
                layer: self.selected.clone(),
                scene: self.scene_at(frame),
            },
        };
        self.asked = Some(Asked {
            request: request.clone(),
            base,
            words: words.to_owned(),
        });
        Ok(request)
    }

    /// The director's answer to the request on its way: one suggestion branch per reading,
    /// forked from the state the request was made on, the most likely first. Returns the new
    /// branches' indices.
    ///
    /// # Errors
    ///
    /// The answer is to another request, or none of its readings holds: the pipeline's words.
    pub fn answer(
        &mut self,
        id: &str,
        proposals: Vec<BrainProposal>,
        cost: &Cost,
    ) -> Result<Vec<usize>, String> {
        let asked = self
            .asked
            .take_if(|a| a.request.id == id)
            .ok_or_else(|| "Bu cevap bekleyen bir isteğin değil.".to_owned())?;
        let mut made = Vec::new();
        let mut refused = Vec::new();
        for (k, p) in proposals.into_iter().enumerate() {
            let changes: Result<Vec<(String, atelier_doc::Op)>, String> = p
                .changes
                .into_iter()
                .map(|c| {
                    let bytes = serde_json::to_vec(&c.op).map_err(|e| e.to_string())?;
                    let value = atelier_doc::parse(&bytes).map_err(|e| e.to_string())?;
                    let op: atelier_doc::Op =
                        atelier_doc::from_value(&value).map_err(|e| e.to_string())?;
                    Ok((c.label, op))
                })
                .collect();
            let origin = Origin::Director {
                ask: asked.words.clone(),
                reading: p.reading.clone(),
                actor: p.actor.clone(),
                alternative: k > 0,
                cost: if k == 0 {
                    cost.clone()
                } else {
                    Cost::default()
                },
            };
            let title: String = p.reading.chars().take(TITLE_CHARS).collect();
            let branch = changes.and_then(|changes| {
                SuggestionBranch::new_at(
                    &self.editor,
                    asked.base.clone(),
                    origin,
                    &title,
                    asked.request.place.frame,
                    changes,
                    self.branches.len() as u64,
                )
            });
            match branch {
                Ok(mut b) => {
                    b.work_out(&self.editor);
                    let i = self.branches.len();
                    self.suggestions.push(director_marker(&b, i));
                    self.branches.push(b);
                    self.keep_branch(i);
                    made.push(i);
                }
                Err(why) => refused.push(why),
            }
        }
        if made.is_empty() {
            return Err(refused.join("; "));
        }
        Ok(made)
    }

    /// Forgets the request on its way: its answer, when it comes, is not taken.
    pub fn forget_request(&mut self) {
        self.asked = None;
    }

    /// Passes over a suggestion: its marker goes.
    pub fn dismiss(&mut self, i: usize) {
        if let Some(s) = self.suggestions.get_mut(i) {
            s.status = Status::Dismissed;
        }
    }

    /// Starts the director moment for suggestion `i`, at `now` seconds: its card closes first.
    /// `false` when it has nothing to apply.
    pub fn apply(&mut self, i: usize, reduced: bool, now: f64) -> bool {
        self.apply_some(i, None, reduced, now)
    }

    /// [`Session::apply`] taking only `pieces` of a suggestion branch (ADR 0098): the moment is
    /// the same, the history entry says how many were taken.
    pub fn apply_some(
        &mut self,
        i: usize,
        pieces: Option<Vec<usize>>,
        reduced: bool,
        now: f64,
    ) -> bool {
        self.settle();
        let Some(s) = self.suggestions.get(i) else {
            return false;
        };
        // A moment past its move only waits for its proof (a long film's takes tens of seconds):
        // it does not hold the next one back; its band comes with the proof.
        let busy = self
            .moment
            .as_ref()
            .is_some_and(|m| matches!(m.phase, Phase::Closing | Phase::Think | Phase::Move));
        if !self.applicable(i) || s.status != Status::Open || busy {
            return false;
        }
        let from = self
            .tracks
            .iter()
            .map(|t| (t.id.clone(), t.span.clone()))
            .collect();
        self.moment = Some(Moment {
            suggestion: i,
            phase: Phase::Closing,
            since: now,
            reduced,
            from,
            pieces,
        });
        true
    }

    /// Advances the moment at `now` and says what it shows. The document changes when the
    /// clips start to move; the glow waits for the proof.
    ///
    /// # Errors
    ///
    /// The suggestion's writes were refused when applied; the moment ends without a change.
    #[expect(clippy::too_many_lines, reason = "one arm a step of the moment")]
    pub fn tick_moment(&mut self, now: f64) -> Result<MomentView, EditError> {
        let Some(m) = self.moment.clone() else {
            return Ok(MomentView::default());
        };
        let t = (now - m.since) * 1000.0;
        let step = |phase: Phase| {
            if m.reduced {
                match phase {
                    Phase::Closing | Phase::Think | Phase::Move => 0.0,
                    _ => motion_ms(duration_of(phase)),
                }
            } else {
                motion_ms(duration_of(phase))
            }
        };
        // A timed step ends on schedule, not when a tick sees it: the next starts then.
        let due = m.since + step(m.phase) / 1000.0;
        let next = |s: &mut Session, phase: Phase, at: f64| {
            if let Some(moment) = &mut s.moment {
                moment.phase = phase;
                moment.since = at;
            }
        };
        match m.phase {
            Phase::Closing if t >= step(Phase::Closing) => {
                next(self, Phase::Think, due);
                return self.tick_moment(now);
            }
            Phase::Closing => {
                return Ok(MomentView {
                    card: Some(1.0 - ease(motion::EXIT, t)),
                    ..MomentView::default()
                });
            }
            Phase::Think if t >= step(Phase::Think) => {
                let taken = if let Some(b) = self.suggestions[m.suggestion].branch() {
                    let pieces = m
                        .pieces
                        .clone()
                        .unwrap_or_else(|| (0..self.branches[b].pieces.len()).collect());
                    self.take_branch(b, &pieces)
                } else {
                    let writes = self.suggestions[m.suggestion]
                        .writes
                        .clone()
                        .unwrap_or_default();
                    let label = format!("öneri: {}", self.suggestions[m.suggestion].text());
                    self.editor
                        .set_all(&label, writes, now)
                        .and_then(|change| self.take(change).map_err(EditError::Path))
                };
                if let Err(e) = taken {
                    self.moment = None;
                    return Err(e);
                }
                self.suggestions[m.suggestion].status = Status::Applied;
                next(self, Phase::Move, due);
                return self.tick_moment(now);
            }
            Phase::Think => {
                return Ok(MomentView {
                    think: (!m.reduced).then(|| Think {
                        progress: ease(motion::THINK, t),
                        opacity: 1.0,
                    }),
                    ..MomentView::default()
                });
            }
            Phase::Move if t >= step(Phase::Move) => {
                next(self, Phase::Proving, due);
                return self.tick_moment(now);
            }
            Phase::Move => {
                return Ok(MomentView {
                    think: Some(Think {
                        progress: 1.0,
                        opacity: (1.0 - ease(motion::EXIT, t)).max(0.0),
                    }),
                    moved: Some(ease(motion::MOVE, t)),
                    ..MomentView::default()
                });
            }
            Phase::Proving => {
                if self.last.as_ref().is_some_and(|l| l.proof.is_some()) {
                    // The glow starts when the proof is in.
                    next(self, Phase::Glow, now);
                    return self.tick_moment(now);
                }
                return Ok(MomentView::default());
            }
            Phase::Glow if t >= step(Phase::Glow) => {
                next(self, Phase::Fade, due);
                return self.tick_moment(now);
            }
            Phase::Glow => {
                return Ok(MomentView {
                    glow: Some(1.0),
                    ..MomentView::default()
                });
            }
            Phase::Fade if t >= step(Phase::Fade) => {
                next(self, Phase::Done, due);
            }
            Phase::Fade => {
                return Ok(MomentView {
                    glow: Some(1.0 - ease(motion::FADE, t)),
                    ..MomentView::default()
                });
            }
            Phase::Done => {}
        }
        self.moment = None;
        Ok(MomentView::default())
    }

    /// The tracks' drawn spans while they move to their new places.
    #[must_use]
    pub fn drawn(&self, moved: Option<f64>) -> Vec<Option<[f64; 2]>> {
        let (Some(m), Some(k)) = (&self.moment, moved) else {
            return Vec::new();
        };
        self.tracks
            .iter()
            .map(|t| {
                let from = m.from.get(&t.id)?;
                (from != &t.span).then(|| {
                    let lerp = |a: i64, b: i64| float(a) + (float(b) - float(a)) * k;
                    [lerp(from.start, t.span.start), lerp(from.end, t.span.end)]
                })
            })
            .collect()
    }

    /// The change band of the last change: glowing while the moment glows, neutral after.
    #[must_use]
    pub fn band(&self, glow: Option<f64>) -> Option<Band> {
        let proof = self.last.as_ref()?.proof.as_ref()?;
        if proof.ranges.is_empty() {
            return None;
        }
        if self.moment.as_ref().is_some_and(|m| {
            matches!(
                m.phase,
                Phase::Closing | Phase::Think | Phase::Move | Phase::Proving
            )
        }) {
            return None;
        }
        Some(Band {
            ranges: proof.ranges.clone(),
            glow: glow.unwrap_or(0.0),
        })
    }

    /// The track index and key index of the selected key.
    #[must_use]
    pub fn key_index(&self) -> Option<(usize, usize)> {
        let (layer, key) = self.key.as_ref()?;
        let i = self.tracks.iter().position(|t| &t.id == layer)?;
        let k = self.tracks[i].keys.iter().position(|k| &k.id == key)?;
        Some((i, k))
    }

    /// The layer a track index is.
    #[must_use]
    pub fn track_id(&self, i: usize) -> Option<String> {
        self.tracks.get(i).map(|t| t.id.clone())
    }

    /// The span of a node in the current state, for the panels.
    #[must_use]
    pub fn node_span(&self, id: &str) -> Option<Range<i64>> {
        self.span(id)
    }
}

/// The token a step of the moment runs on.
fn duration_of(phase: Phase) -> atelier_tokens::Motion {
    match phase {
        Phase::Closing => motion::EXIT,
        Phase::Think => motion::THINK,
        Phase::Move => motion::MOVE,
        Phase::Glow => motion::GLOW,
        Phase::Fade => motion::FADE,
        Phase::Proving | Phase::Done => motion::INSTANT,
    }
}

/// Whether the frame's layer bounds are wanted: when `needed` (the selection's outline, a click
/// that waits for them); and while the playhead rests, before any click, so the click's answer
/// is drawn in its own present (ADR 0093 §6). Never while a layer is dragged (the outline is the
/// hand's, the engine draws only its newest state) nor, without a selection, while the playhead
/// moves: a scrub would ask the bounds of every frame it passes, ahead of the frame itself
/// (measured: the synthetic scrub 40 → 47 ms).
#[must_use]
pub fn bounds_wanted(needed: bool, playhead_rests: bool, dragging: bool) -> bool {
    !dragging && (needed || playhead_rests)
}

/// The token of `kind` the document's text layers set `prop` to most, ties to the first id;
/// without one, the document's first token of that kind. The new text layer reads like the
/// others: nothing here is a default of the app's.
fn most_used(doc: &Document, prop: &str, kind: &str) -> Option<String> {
    let of_kind = |id: &str| {
        doc.tokens
            .iter()
            .find(|(k, _)| k.as_str() == id)
            .and_then(|(_, t)| atelier_doc::to_value(t).ok())
            .is_some_and(|v| v.get("kind").and_then(Value::as_str) == Some(kind))
    };
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for node in doc.nodes.values() {
        if let Node::Layer(l) = node
            && l.primitive.as_str() == "text@1"
            && let Some(PropValue::Token(t)) = l.props.get(prop)
            && of_kind(t.as_str())
        {
            *counts.entry(t.to_string()).or_default() += 1;
        }
    }
    let used = counts
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(id, _)| id.clone());
    used.or_else(|| {
        doc.tokens
            .keys()
            .find(|k| of_kind(k.as_str()))
            .map(ToString::to_string)
    })
}

/// The alignment the document's text layers use most, ties to the first in byte order;
/// `start` without one (`text@1`'s first).
fn most_used_align(doc: &Document) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for node in doc.nodes.values() {
        if let Node::Layer(l) = node
            && l.primitive.as_str() == "text@1"
            && let Some(PropValue::Enum(a)) = l.props.get("align")
        {
            *counts.entry(a.to_string()).or_default() += 1;
        }
    }
    counts
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
        .map_or_else(|| "start".to_owned(), |(a, _)| a.clone())
}

/// The order key after every child of `parent` in `state` (`spec/01` §3.2: `[0-9a-z]`, byte
/// order, never ending in `0`): the greatest sibling's last character stepped up, or a `1`
/// after a `z`; `a` for the first child. `None` past 64 characters.
fn next_order(state: &Value, parent: &str) -> Option<String> {
    let greatest = match state.get("nodes") {
        Some(Value::Object(nodes)) => nodes
            .values()
            .filter(|n| n.get("parent").and_then(Value::as_str) == Some(parent))
            .filter_map(|n| n.get("order").and_then(Value::as_str))
            .max()
            .map(str::to_owned),
        _ => None,
    };
    let Some(order) = greatest else {
        return Some("a".into());
    };
    let mut bytes = order.into_bytes();
    let last = bytes.last_mut()?;
    match *last {
        b'0'..=b'8' | b'a'..=b'y' => *last += 1,
        b'9' => *last = b'a',
        _ => bytes.push(b'1'),
    }
    (bytes.len() <= 64).then(|| String::from_utf8(bytes).ok())?
}

/// Whether `value` holds the string `needle` anywhere.
fn mentions(value: &Value, needle: &str) -> bool {
    match value {
        Value::String(s) => s == needle,
        Value::Array(items) => items.iter().any(|v| mentions(v, needle)),
        Value::Object(map) => map.values().any(|v| mentions(v, needle)),
        _ => false,
    }
}

/// The fix of a `library_token` finding on a token that claims the library but differs from
/// it: the library's own value. No other finding has one write that fixes it.
fn library_fix(finding: &Finding, doc: &Document) -> Option<Vec<(String, Value)>> {
    if finding.rule != "library_token" {
        return None;
    }
    let id = finding.path.strip_prefix("tokens/")?;
    if id.contains('/') {
        return None;
    }
    let token = doc.tokens.iter().find(|(k, _)| k.as_str() == id)?.1;
    let version = atelier_motion::claimed_version(token.source().as_str())??;
    let published = atelier_motion::library(version)?.token(id)?;
    let value = atelier_doc::to_value(published).ok()?;
    Some(vec![(finding.path.clone(), value)])
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
    const TEXT: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/text-frame.json");

    fn opened(bytes: &[u8]) -> Opened {
        let doc = atelier_doc::parse_document(bytes).unwrap();
        let solution = atelier_solver::solve(&doc).unwrap();
        let view =
            DocumentView::of(&doc, &solution, Path::new("/x/doc.json"), &BTreeSet::new()).unwrap();
        let canonical = atelier_doc::canonical_bytes(&doc).unwrap();
        Opened {
            generation: 1,
            state: StateHash::of(&canonical),
            frames: view.film.first_frame..view.film.end_frame,
            fps: Fps { num: 30, den: 1 },
            width: 1280,
            height: 720,
            beats: Vec::new(),
            found: Vec::new(),
            open_ms: 0.0,
            notes: None,
            provided: Vec::new(),
            supplied: BTreeSet::new(),
            doc: Arc::new(doc),
            view,
        }
    }

    fn critique(json: &str) -> Critique {
        atelier_doc::from_value(&atelier_doc::parse(json.as_bytes()).unwrap()).unwrap()
    }

    /// The fade comes 400 ms earlier: a director's critique with a fix.
    const EARLIER: &str = r#"{
        "rule": "HRK-01", "level": "warning", "evidence": "recommendation",
        "start_ms": {"num": 1400, "den": 1}, "end_ms": {"num": 2000, "den": 1},
        "elements": ["fade"],
        "measured": {"what": "hold", "value": {"num": 0, "den": 1}, "unit": "ms"},
        "suggestion": {"text": "Renk 400 ms erken gelsin.",
            "fix": {"path": "constraints/fade_late/min_gap", "change": {"set": {"ms": 1000}}}}
    }"#;

    fn hash_all(s: &mut Session, f: impl Fn(StateHash, i64) -> u8) {
        for (state, n) in s.proof_frames() {
            s.hashed(state, n, atelier_render::FrameHash([f(state, n); 32]));
        }
    }

    #[test]
    fn an_edit_takes_a_new_state_and_its_proof_comes_from_the_hashes() {
        let o = opened(FIRST);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        let start = s.state;
        s.set_prop("mark", "size", &PropValue::Px(300), 0.0)
            .unwrap();
        assert_ne!(s.state, start);
        let last = s.last.clone().unwrap();
        assert_eq!(last.scope, vec![0..60]);
        assert_eq!(last.label, "mark: size");
        assert_eq!(s.proof_frames().len(), 120, "both states, every frame");
        assert_eq!(s.proof_progress(), (0, 120));
        let after = s.state;
        hash_all(&mut s, |state, n| u8::from(state == after && n < 10));
        let proof = s.last.as_ref().unwrap().proof.clone().unwrap();
        assert_eq!(
            (proof.changed, proof.unchanged, proof.mismatched),
            (10, 50, 0)
        );
        assert_eq!(s.proof_frames(), Vec::new());
        // Undo goes back to the first state: its hashes were kept.
        s.undo().unwrap();
        assert_eq!(s.state, start);
        assert!(
            s.last.as_ref().unwrap().proof.is_some(),
            "both states already hashed"
        );
        let (current, others) = s.states();
        assert_eq!(current.0, start);
        assert_eq!(others.len(), 1);
    }

    #[test]
    fn the_director_moment_runs_its_five_steps_and_the_proof_gates_the_glow() {
        let o = opened(FIRST);
        let mut s =
            Session::open(&o, Path::new("/x/doc.json"), vec![critique(EARLIER)], None).unwrap();
        let markers = s.markers();
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].1.frame, 42, "1400 ms at 30 fps");
        assert!(s.applicable(0), "the fix passes the pipeline");
        assert_eq!(s.suggestions[0].branch(), Some(0), "a suggestion branch");
        assert!(s.apply(0, false, 10.0));
        let v = s.tick_moment(10.1).unwrap();
        assert!(
            v.card.is_some_and(|c| c < 1.0 && c > 0.0),
            "the card closes: {v:?}"
        );
        assert_eq!(
            s.markers()[0].1.kind,
            MarkerKind::Director { working: true }
        );
        let v = s.tick_moment(10.25).unwrap();
        assert!(v.think.is_some(), "the line crosses: {v:?}");
        let before = s.state;
        let v = s.tick_moment(11.0).unwrap();
        assert_ne!(s.state, before, "the document changed as the clips move");
        assert!(v.moved.is_some());
        let drawn = s.drawn(v.moved);
        assert!(drawn[0].is_some(), "the fade moves: {drawn:?}");
        assert!(s.markers().is_empty(), "applied");
        // No proof yet: the moment waits and shows no band.
        let v = s.tick_moment(12.0).unwrap();
        assert_eq!(v, MomentView::default());
        assert_eq!(s.moment.as_ref().unwrap().phase, Phase::Proving);
        assert!(s.band(None).is_none());
        let after = s.state;
        hash_all(&mut s, |state, n| {
            u8::from(state == after && (30..60).contains(&n))
        });
        let v = s.tick_moment(12.1).unwrap();
        assert_eq!(v.glow, Some(1.0));
        assert_eq!(s.band(v.glow).unwrap().ranges, vec![30..60]);
        let v = s.tick_moment(13.35).unwrap();
        assert!(v.glow.is_some_and(|g| g < 1.0), "the glow fades: {v:?}");
        let v = s.tick_moment(14.0).unwrap();
        assert_eq!(v, MomentView::default());
        assert!(s.moment.is_none());
        let band = s.band(None).unwrap();
        assert_eq!(band.glow, 0.0, "the neutral proof band");
        let proof = s.last.as_ref().unwrap().proof.clone().unwrap();
        assert_eq!((proof.changed, proof.mismatched), (30, 0));
        // The undo of a suggestion is one entry.
        s.undo().unwrap();
        assert_eq!(s.state, before);
    }

    #[test]
    fn a_moment_waiting_for_its_proof_does_not_hold_the_next_back() {
        let o = opened(FIRST);
        let mut s =
            Session::open(&o, Path::new("/x/doc.json"), vec![critique(EARLIER)], None).unwrap();
        let request = s
            .ask(
                Ask::Say {
                    words: "sağa".into(),
                },
                "sağa",
                0,
            )
            .unwrap();
        let b = s
            .answer(&request.id, vec![proposal("sağa")], &cost())
            .unwrap()[0];
        assert!(s.apply(0, false, 10.0));
        let next = s.suggestion_of(b).unwrap();
        assert!(!s.apply(next, false, 10.1), "the card is still closing");
        for t in [10.2, 11.0, 12.0] {
            s.tick_moment(t).unwrap();
        }
        assert_eq!(s.moment.as_ref().unwrap().phase, Phase::Proving);
        assert!(
            s.apply(next, false, 12.1),
            "a moment only waiting for its proof gives way"
        );
        // An undo while a moment waits for its proof ends it: its glow would be the undo's.
        for t in [12.2, 13.0, 14.0] {
            s.tick_moment(t).unwrap();
        }
        assert_eq!(s.moment.as_ref().unwrap().phase, Phase::Proving);
        s.undo().unwrap();
        assert!(s.moment.is_none());
    }

    #[test]
    fn reduced_motion_has_no_line_and_no_move() {
        let o = opened(FIRST);
        let mut s =
            Session::open(&o, Path::new("/x/doc.json"), vec![critique(EARLIER)], None).unwrap();
        assert!(s.apply(0, true, 0.0));
        let v = s.tick_moment(0.0).unwrap();
        assert!(v.think.is_none() && v.moved.is_none(), "{v:?}");
        assert_eq!(s.moment.as_ref().unwrap().phase, Phase::Proving);
    }

    #[test]
    fn a_fix_the_pipeline_refuses_is_not_offered_and_a_dismissal_hides_the_marker() {
        let bad = EARLIER.replace(r#"{"ms": 1000}"#, r#"{"ms": "x"}"#);
        let o = opened(FIRST);
        let mut s =
            Session::open(&o, Path::new("/x/doc.json"), vec![critique(&bad)], None).unwrap();
        assert!(!s.applicable(0));
        assert!(!s.apply(0, false, 0.0));
        s.dismiss(0);
        assert_eq!(s.markers(), Vec::new());
        assert_eq!(frame_of_ms(1400, 1, Fps { num: 30, den: 1 }), 42);
        assert_eq!(frame_of_ms(1, 60, Fps { num: 30, den: 1 }), 0);
    }

    #[test]
    fn a_token_that_differs_from_the_library_is_a_warning_with_the_librarys_value() {
        let doc = String::from_utf8(FIRST.to_vec())
            .unwrap()
            .replace(r#""y2_milli": 950"#, r#""y2_milli": 940"#);
        let o = opened(doc.as_bytes());
        let s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        let lint: Vec<&Suggestion> = s
            .suggestions
            .iter()
            .filter(|x| matches!(x.source, Source::Lint(_)))
            .collect();
        assert_eq!(lint.len(), 1);
        assert_eq!(lint[0].frame, 42, "where the token is used: the fade");
        assert!(lint[0].writes.is_some());
        assert_eq!(s.markers()[0].1.kind, MarkerKind::Warning);
        assert!(lint[0].label().starts_with("Hata: library_token"));
    }

    #[test]
    fn a_package_session_saves_each_record_and_reuses_its_frame_hashes() {
        let root =
            std::env::temp_dir().join(format!("atelier-session-package-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let dir = root.join("film.aurmotion");
        let o = opened(FIRST);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        s.set_prop("mark", "size", &PropValue::Px(300), 0.0)
            .unwrap();
        assert!(
            s.package.is_none(),
            "a JSON document keeps its records in memory"
        );
        // Save as a package: the record made before it goes in too.
        s.save_as(&dir, &[]).unwrap();
        // The migration and the edit.
        assert_eq!(s.package.as_ref().unwrap().written(), 2);
        s.set_render_key("k".into());
        s.set_prop("mark", "size", &PropValue::Px(320), 2.0)
            .unwrap();
        assert_eq!(
            s.package.as_ref().unwrap().written(),
            3,
            "saved as it was accepted"
        );
        let (before, after) = (s.last.as_ref().unwrap().before, s.state);
        hash_all(&mut s, |state, n| u8::from(state == after && n < 5));
        assert!(s.last.as_ref().unwrap().proof.is_some());
        s.flush_frames();
        assert_eq!(s.name_version(None).unwrap().name, "sürüm 1");
        drop(s);

        let loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.editor.state_hash(), after);
        let canonical = atelier_doc::canonical_bytes(&loaded.document).unwrap();
        let o = opened(&canonical);
        let mut s = Session::open(&o, &dir, Vec::new(), Some(Box::new(loaded))).unwrap();
        assert_eq!(s.versions.len(), 1);
        s.set_render_key("k".into());
        // Undo after the reopen: both states' hashes are in the cache, so the proof needs no
        // render; under another key nothing would have come in.
        s.undo().unwrap();
        assert_eq!(s.state, before);
        assert_eq!(s.proof_frames(), Vec::new());
        let proof = s.last.as_ref().unwrap().proof.clone().unwrap();
        assert_eq!((proof.changed, proof.unchanged), (5, 55));
        assert_eq!(s.package.as_ref().unwrap().written(), 4);
    }

    fn op(path: &str, value: &PropValue) -> serde_json::Value {
        let v = atelier_doc::to_value(value).unwrap();
        serde_json::json!({
            "type": "set",
            "payload": {
                "path": path,
                "value": serde_json::from_slice::<serde_json::Value>(&atelier_doc::encode(&v)).unwrap()
            }
        })
    }

    /// The director's reading: the mark 20 px right, then 10 px larger; two records.
    fn proposal(reading: &str) -> BrainProposal {
        BrainProposal {
            reading: reading.into(),
            actor: "editor@1".into(),
            changes: vec![
                crate::brain::BrainChange {
                    label: "işaret 20 px sağa".into(),
                    op: op("nodes/mark/props/x", &PropValue::Px(660)),
                },
                crate::brain::BrainChange {
                    label: "işaret 10 px büyük".into(),
                    op: op("nodes/mark/props/size", &PropValue::Px(250)),
                },
            ],
        }
    }

    fn cost() -> Cost {
        Cost {
            calls: 4,
            usd: 0.61,
            ms: 41_000.0,
            ..Cost::default()
        }
    }

    #[test]
    fn a_critique_is_a_branch_tried_beside_the_state_with_each_changes_frames() {
        let o = opened(FIRST);
        let mut s =
            Session::open(&o, Path::new("/x/doc.json"), vec![critique(EARLIER)], None).unwrap();
        assert_eq!(s.branches.len(), 1);
        let champion = s.state;
        s.try_branch(0).unwrap();
        let c = s.compare.clone().unwrap();
        assert_eq!(c.branch, Some(0));
        assert_ne!(c.before, champion, "the branch's head is the other side");
        assert_eq!(s.state, champion, "trying changes nothing");
        let t = s.trying.clone().unwrap();
        assert_eq!(t.alone.len(), 1);
        // The engine keeps the head and each change's state; the proof's frames are theirs.
        let (_, others) = s.states();
        assert!(others.iter().any(|(k, _)| *k == c.before));
        let wanted: BTreeSet<StateHash> = s.proof_frames().iter().map(|(k, _)| *k).collect();
        assert!(wanted.contains(&champion) && wanted.contains(&c.before));
        let head = c.before;
        hash_all(&mut s, |state, n| {
            u8::from(state == head && (30..60).contains(&n))
        });
        let (all, alone) = s.trying_proofs().unwrap();
        let all = all.unwrap();
        assert_eq!(all.changed, 30, "the head changes the fade's frames");
        assert_eq!(all.mismatched, 0, "and nothing outside them");
        assert_eq!(alone[0].as_ref().unwrap().changed, 30);
        // Taking it closes the curtain and is one entry; the decision is its own.
        s.take_branch(0, &[0]).unwrap();
        assert!(s.compare.is_none() && s.trying.is_none());
        assert_eq!(s.state, head, "the head, byte for byte");
        assert_eq!(s.branches[0].decision.status(1), "accepted");
        assert_eq!(s.markers().len(), 0);
        assert!(
            s.try_branch(0).is_err(),
            "a decided suggestion is not tried again"
        );
    }

    #[test]
    fn the_brains_answer_is_two_readings_taken_in_part_and_undone_in_one() {
        let o = opened(FIRST);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        s.select(Some("mark".into()));
        let request = s
            .ask(
                Ask::Say {
                    words: "işaret biraz sağa".into(),
                },
                "işaret biraz sağa",
                12,
            )
            .unwrap();
        assert_eq!(request.place.layer.as_deref(), Some("mark"));
        assert_eq!(request.place.ms, 400, "frame 12 at 30 fps");
        assert_eq!(request.state, s.state.to_hex());
        assert!(
            s.ask(Ask::Say { words: "x".into() }, "x", 0).is_err(),
            "one request at a time"
        );
        let made = s
            .answer(
                &request.id,
                vec![
                    proposal("işaret sağa ve büyük"),
                    proposal("işaret yalnızca sağa"),
                ],
                &cost(),
            )
            .unwrap();
        assert_eq!(made, vec![0, 1]);
        assert!(s.asked.is_none());
        assert_eq!(s.markers().len(), 2, "both readings on the ruler");
        assert!(matches!(
            &s.branches[1].origin,
            Origin::Director { alternative: true, cost, .. } if cost.usd == 0.0
        ));
        assert!(matches!(
            &s.branches[0].origin,
            Origin::Director { alternative: false, cost, .. } if (cost.usd - 0.61).abs() < 1e-9
        ));
        let before = s.state;
        let seq = s.editor.seq();
        s.take_branch(0, &[1]).unwrap();
        assert_eq!(s.editor.seq(), seq + 1, "one change, one record");
        assert_eq!(
            s.last.as_ref().unwrap().label,
            "öneri (1 / 2): işaret sağa ve büyük"
        );
        assert_eq!(
            s.editor.records().last().unwrap().proposal.actor.kind,
            atelier_doc::ActorKind::Agent
        );
        assert_eq!(s.branches[0].decision.status(2), "partial");
        assert_eq!(s.markers().len(), 1, "the other reading stays");
        s.undo().unwrap();
        assert_eq!(s.state, before, "one undo goes back");
        s.reject_branch(1);
        assert_eq!(s.markers().len(), 0);
        assert_eq!(s.branches[1].decision, Decision::Rejected);
    }

    #[test]
    fn an_answer_forks_from_the_state_asked_on_and_works_out_over_the_current_one() {
        let o = opened(FIRST);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        let asked_seq = s.editor.seq();
        let request = s
            .ask(
                Ask::Say {
                    words: "sağa".into(),
                },
                "sağa",
                0,
            )
            .unwrap();
        // The user goes on editing while the director works.
        s.set_prop("mark", "y", &PropValue::Px(300), 0.0).unwrap();
        let b = s
            .answer(&request.id, vec![proposal("sağa")], &cost())
            .unwrap()[0];
        assert_eq!(s.branches[b].fork, asked_seq, "forked where it was asked");
        let over = s.branches[b].over.clone().unwrap();
        assert_eq!(over.main, s.state, "worked out over the current state");
        assert!(over.head.is_ok());
        s.take_branch(b, &[0, 1]).unwrap();
        let y = s
            .editor
            .value()
            .and_then(|v| v.get("nodes"))
            .and_then(|n| n.get("mark"))
            .and_then(|m| m.get("props"))
            .and_then(|p| p.get("y"))
            .cloned();
        assert_eq!(y, Some(atelier_doc::to_value(&PropValue::Px(300)).unwrap()));
        // An answer nobody waits for is not taken.
        assert!(s.answer("nobody", vec![proposal("x")], &cost()).is_err());
    }

    #[test]
    fn suggestions_follow_the_state_once_it_settles_not_on_every_step() {
        let o = opened(FIRST);
        let mut s =
            Session::open(&o, Path::new("/x/doc.json"), vec![critique(EARLIER)], None).unwrap();
        assert_eq!(s.branches[0].over.as_ref().unwrap().main, s.state);
        // A drag's steps: each a record, none works the suggestions out again.
        for (i, x) in [650, 660, 670].into_iter().enumerate() {
            let change = s
                .editor
                .drag(
                    "mark: konum",
                    vec![(
                        "nodes/mark/props/x".into(),
                        atelier_doc::to_value(&PropValue::Px(x)).unwrap(),
                    )],
                    f64::from(u32::try_from(i).unwrap()),
                )
                .unwrap();
            s.take(change).unwrap();
            assert_ne!(s.branches[0].over.as_ref().unwrap().main, s.state);
            assert!(!s.applicable(0), "unknown until worked out over this state");
        }
        s.editor.end_run();
        assert!(s.settle());
        assert_eq!(s.branches[0].over.as_ref().unwrap().main, s.state);
        assert!(s.applicable(0));
        assert!(!s.settle(), "once");
    }

    #[test]
    fn the_example_replies_are_two_readings_on_the_first_frame() {
        let line = include_str!("../../examples/first-frame.replies.jsonl");
        let reply: crate::brain::BrainReply = serde_json::from_str(line.trim()).unwrap();
        let crate::brain::Answer::Proposed { proposals } = reply.answer else {
            panic!("a proposal");
        };
        let o = opened(FIRST);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        let request = s
            .ask(
                Ask::Say {
                    words: "sağa".into(),
                },
                "sağa",
                0,
            )
            .unwrap();
        let made = s.answer(&request.id, proposals, &reply.cost).unwrap();
        assert_eq!(made.len(), 2);
        assert!(
            s.branches[0].title.starts_with("Örnek cevap"),
            "a stand-in says so"
        );
        assert_eq!(s.branches[0].pieces.len(), 2);
        assert!(
            s.branches
                .iter()
                .all(|b| b.over.as_ref().unwrap().head.is_ok())
        );
    }

    #[test]
    fn a_requested_asset_a_file_provides_is_the_users_record() {
        // The brain's film names its font without a hash (requested, `spec/02` §8).
        let doc = String::from_utf8(TEXT.to_vec()).unwrap();
        let value: serde_json::Value = serde_json::from_str(&doc).unwrap();
        let (id, hash) = value["assets"]
            .as_object()
            .unwrap()
            .iter()
            .find_map(|(k, a)| Some((k.clone(), a["hash"].as_str()?.to_owned())))
            .unwrap();
        let requested = doc.replace(&format!(r#""hash": "{hash}","#), "");
        let requested = requested.replace(&format!(r#""hash":"{hash}","#), "");
        assert_ne!(requested, doc, "the fixture's hash came out");
        let parsed = atelier_doc::parse_document(requested.as_bytes()).unwrap();
        assert!(parsed.assets.values().all(|a| a.hash.is_none()));
        assert_eq!(
            crate::engine::requested_slot(&parsed, atelier_doc::AssetKind::Font, &[]),
            Some(id.clone())
        );
        assert_eq!(
            crate::engine::requested_slot(
                &parsed,
                atelier_doc::AssetKind::Font,
                &[(id.clone(), hash.clone())]
            ),
            None,
            "a slot is provided once"
        );
        let mut o = opened(requested.as_bytes());
        o.provided = vec![(id.clone(), hash.clone())];
        let s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        assert_eq!(s.last.as_ref().unwrap().label, format!("varlık: {id}"));
        let written = s
            .editor
            .value()
            .and_then(|v| v.get("assets"))
            .and_then(|a| a.get(&id))
            .and_then(|a| a.get("hash"))
            .cloned();
        assert_eq!(written, Some(Value::String(hash)));
        assert_eq!(s.editor.edits(), 1, "the user's: a save is asked for");
        assert!(
            !s.editor.can_undo(),
            "not a history entry: undo keeps the font"
        );
        assert_eq!(
            crate::engine::kind_of(Path::new("/f/Fraunces.TTF")),
            Some(atelier_doc::AssetKind::Font)
        );
        assert_eq!(crate::engine::kind_of(Path::new("/f/clip.mov")), None);
    }

    #[test]
    fn a_package_keeps_the_brains_suggestions_and_opens_them_on_the_ruler() {
        let root =
            std::env::temp_dir().join(format!("atelier-session-branch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let dir = root.join("film.aurmotion");
        let o = opened(FIRST);
        let mut s =
            Session::open(&o, Path::new("/x/doc.json"), vec![critique(EARLIER)], None).unwrap();
        let request = s
            .ask(
                Ask::Say {
                    words: "sağa".into(),
                },
                "sağa",
                0,
            )
            .unwrap();
        s.answer(&request.id, vec![proposal("sağa")], &cost())
            .unwrap();
        s.reject_branch(0);
        // A JSON document keeps them in memory until it is a package: then the brain's and
        // the decided ones go in.
        s.save_as(&dir, &[]).unwrap();
        drop(s);
        let loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.branches.len(), 2);
        let canonical = atelier_doc::canonical_bytes(&loaded.document).unwrap();
        let o = opened(&canonical);
        let s = Session::open(&o, &dir, vec![critique(EARLIER)], Some(Box::new(loaded))).unwrap();
        assert_eq!(
            s.branches.len(),
            2,
            "the rejected critique is that suggestion: not offered again"
        );
        assert_eq!(s.markers().len(), 1, "the brain's open suggestion");
        assert_eq!(
            s.suggestions[s.markers()[0].0].branch(),
            Some(1),
            "on the ruler again"
        );
    }

    fn bounds(s: &Session, frame: i64, layers: &[(&str, [f64; 4])]) -> Bounds {
        Bounds {
            generation: s.generation,
            state: s.state,
            frame,
            layers: layers
                .iter()
                .map(|(id, rect)| crate::engine::LayerBounds {
                    id: (*id).to_owned(),
                    rect: *rect,
                })
                .collect(),
        }
    }

    fn mark_xy(s: &Session) -> (PropValue, PropValue) {
        match &s.doc.nodes["mark"] {
            Node::Layer(l) => (l.props["x"].clone(), l.props["y"].clone()),
            _ => unreachable!(),
        }
    }

    #[test]
    fn a_drag_on_the_canvas_is_one_entry_and_the_outline_follows_the_hand() {
        let o = opened(FIRST);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        let start = s.state;
        let (x0, y0) = mark_xy(&s);
        let (PropValue::Px(x0), PropValue::Px(y0)) = (x0, y0) else {
            unreachable!()
        };
        // Without the frame's bounds the hand cannot take the layer.
        assert!(s.hand("mark", [0.0, 0.0], None, 20).is_err());
        s.bounds = Some(bounds(&s, 20, &[("mark", [500.0, 200.0, 740.0, 440.0])]));
        s.select(Some("mark".into()));
        let hand = s.hand("mark", [600.0, 300.0], None, 20).unwrap();
        let seq = s.editor.seq();
        for (i, at) in [[610.0, 300.0], [630.0, 320.0], [640.0, 330.0]]
            .into_iter()
            .enumerate()
        {
            s.drag_layer(&hand, at, 20, 0.1 * f64::from(u8::try_from(i).unwrap()))
                .unwrap();
        }
        assert_eq!(s.editor.seq(), seq + 3, "every step a record");
        assert_eq!(s.editor.history().len(), 1, "one entry");
        assert_eq!(
            mark_xy(&s),
            (PropValue::Px(x0 + 40), PropValue::Px(y0 + 30))
        );
        // The engine's bounds were of the first state: the outline is the hand's until the
        // new state's come.
        assert_eq!(s.selection_ink(20), Some([540.0, 230.0, 780.0, 470.0]));
        assert_eq!(s.selection_ink(21), None, "another frame: no guess");
        let last = s.last.clone().unwrap();
        assert_eq!(
            last.before, start,
            "the proof compares with the drag's start"
        );
        assert_eq!(last.label, "mark: konum");
        s.editor.end_run();
        // The handles resize it: mark@1 has a size.
        s.bounds = Some(bounds(&s, 20, &[("mark", [540.0, 230.0, 780.0, 470.0])]));
        let resize = s
            .hand("mark", [780.0, 470.0], Some(Corner::BottomRight), 20)
            .unwrap();
        s.drag_layer(&resize, [900.0, 590.0], 20, 1.0).unwrap();
        assert_eq!(s.editor.history().len(), 2);
        assert_eq!(s.last.as_ref().unwrap().label, "mark: boyut");
        s.undo().unwrap();
        s.undo().unwrap();
        assert_eq!(s.state, start);
    }

    #[test]
    fn the_text_tool_adds_a_read_layer_in_the_documents_own_type() {
        let o = opened(TEXT);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        let start = s.state;
        assert!(matches!(
            s.insert_text("   ", [10.0, 10.0], 0),
            Err(EditError::Said(_))
        ));
        let id = s.insert_text("Bir not", [120.4, 610.6], 30).unwrap();
        assert_eq!(id, "text");
        assert_eq!(s.selected.as_deref(), Some("text"));
        let Node::Layer(l) = &s.doc.nodes["text"] else {
            unreachable!()
        };
        assert_eq!(l.parent.as_str(), "film", "the film has no scenes");
        assert_eq!(l.order.as_str(), "c", "on top of `a` and `b`");
        assert_eq!(l.props["x"], PropValue::Px(120));
        assert_eq!(l.props["y"], PropValue::Px(611));
        // Both text layers are ink on paper, centered; `type.caps` and `type.line` tie, the
        // first id wins.
        assert_eq!(
            l.props["color"],
            PropValue::Token(atelier_doc::TokenId::new("color.ink").unwrap())
        );
        assert_eq!(
            l.props["style"],
            PropValue::Token(atelier_doc::TokenId::new("type.caps").unwrap())
        );
        assert_eq!(
            l.props["align"],
            PropValue::Enum(atelier_doc::Id::new("center").unwrap())
        );
        assert!(matches!(
            s.editor.records().last().unwrap().proposal.op,
            atelier_doc::Op::InsertNode(_)
        ));
        assert_eq!(s.insert_text("İki", [0.0, 0.0], 0).unwrap(), "text_2");
        s.undo().unwrap();
        s.undo().unwrap();
        assert_eq!(s.state, start);
        assert!(s.selected.is_none(), "the layer is gone");
    }

    #[test]
    fn a_version_is_named_looked_at_beside_the_current_state_and_gone_back_to() {
        let root =
            std::env::temp_dir().join(format!("atelier-session-versions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let dir = root.join("film.aurmotion");
        let o = opened(FIRST);
        let mut s = Session::open(&o, Path::new("/x/doc.json"), Vec::new(), None).unwrap();
        assert!(s.name_version(Some("ilk")).is_err(), "no package yet");
        s.save_as(&dir, &[]).unwrap();
        let first = s.state;
        assert_eq!(s.name_version(Some("  ilk  ")).unwrap().name, "ilk");
        assert!(s.name_version(Some(" ")).is_err());
        s.set_prop("mark", "size", &PropValue::Px(300), 0.0)
            .unwrap();
        s.set_prop("mark", "size", &PropValue::Px(320), 5.0)
            .unwrap();
        let head = s.state;
        assert_eq!(s.versions.len(), 1);
        // Look at it beside the current state: its frames are hashed like a proof's.
        let ms = s.compare_version("ilk").unwrap();
        assert!(ms >= 0.0);
        assert_eq!(s.compare.as_ref().unwrap().before, first);
        assert!(s.proof_frames().iter().any(|(st, _)| *st == first));
        hash_all(&mut s, |state, n| u8::from(state == head && n >= 50));
        let proof = s.compare_proof().unwrap();
        assert_eq!(
            (proof.changed, proof.unchanged, proof.mismatched),
            (10, 50, 0)
        );
        assert!(s.compare_version("yok").is_err());
        // Go back to it: one record, one entry, the version's state byte for byte.
        let seq = s.editor.seq();
        s.restore("ilk").unwrap();
        assert_eq!(s.state, first);
        assert_eq!(s.editor.seq(), seq + 1);
        assert_eq!(s.last.as_ref().unwrap().label, "sürüme dön: ilk");
        assert_eq!(
            s.last.as_ref().unwrap().scope,
            vec![0..60],
            "the whole film"
        );
        assert!(s.compare.is_some(), "a version stays beside");
        assert!(matches!(s.restore("ilk"), Err(EditError::Unchanged)));
        s.undo().unwrap();
        assert_eq!(s.state, head);
        s.close_compare();
        assert!(s.compare.is_none());
        // The last change's before beside it.
        assert!(s.compare_last());
        s.set_prop("mark", "size", &PropValue::Px(330), 20.0)
            .unwrap();
        assert!(s.compare.is_none(), "it goes with the next change");
    }

    #[test]
    fn the_bounds_come_before_a_click_but_not_during_a_scrub_or_a_drag() {
        // At rest, nothing selected: wanted, so a click's selection is in its own present.
        assert!(bounds_wanted(false, true, false));
        // A scrub or playback moves the playhead: not for every frame it passes.
        assert!(!bounds_wanted(false, false, false));
        // A selection's outline or a waiting click needs them anyway.
        assert!(bounds_wanted(true, false, false));
        // A layer dragged: the outline is the hand's.
        assert!(!bounds_wanted(true, true, true));
    }

    #[test]
    fn a_new_order_key_comes_after_every_sibling() {
        let state = |orders: &[&str]| {
            let nodes = orders
                .iter()
                .enumerate()
                .map(|(i, o)| {
                    (
                        format!("n{i}"),
                        atelier_doc::parse(
                            format!(r#"{{"parent":"film","order":"{o}"}}"#).as_bytes(),
                        )
                        .unwrap(),
                    )
                })
                .collect();
            Value::Object(BTreeMap::from([("nodes".to_owned(), Value::Object(nodes))]))
        };
        assert_eq!(next_order(&state(&[]), "film").as_deref(), Some("a"));
        assert_eq!(
            next_order(&state(&["a", "b"]), "film").as_deref(),
            Some("c")
        );
        assert_eq!(next_order(&state(&["9"]), "film").as_deref(), Some("a"));
        assert_eq!(next_order(&state(&["az"]), "film").as_deref(), Some("az1"));
        assert_eq!(next_order(&state(&["a8"]), "film").as_deref(), Some("a9"));
        assert_eq!(next_order(&state(&["a"]), "other").as_deref(), Some("a"));
        assert_eq!(next_order(&state(&[&"z".repeat(64)]), "film"), None);
    }
}
