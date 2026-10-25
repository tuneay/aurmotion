//! The open film as the editor works with it (ADR 0073), everything but the window: its branch
//! and history, the current state, its solution and tracks, the selection, the frame hashes of
//! the states a proof compares and the proof of the last change, the markers (the linters'
//! findings and the director's suggestions) and the director moment (`tasarim-sistemi.md`
//! §3.3). The shell drives it with the clock and the engine's replies; nothing here touches
//! `AppKit` or the GPU. A document opened from a project package saves every record it accepts
//! there (ADR 0090), and its frame hashes go to the package's cache.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use atelier_doc::{Change as Remedy, Document, Fps, Node, PropValue, StateHash, Value};
use atelier_perception::agent::Critique;
use atelier_perception::{Finding, Level};
use atelier_solver::Solution;
use atelier_tokens::motion;

use crate::bridge::DocumentView;
use crate::draw::{Band, Marker, MarkerKind, Think};
use crate::edit::{Change, ChangeKind, EditError, Editor};
use crate::engine::{Bounds, Opened};
use crate::package::{Loaded, Package, PackageError, Version};
use crate::proof::{Hashes, Proof, Solved, scope};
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
    /// A director's critique (A4.1's schema), from the critiques beside the document.
    Director(Box<Critique>),
    /// A linter's finding on the document.
    Lint(Finding),
}

/// A marker's suggestion: what it says, where, and the writes that apply it if it has any.
#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    /// Its source.
    pub source: Source,
    /// The frame its marker points at.
    pub frame: i64,
    /// The writes that apply it: only a fix the pipeline accepts on the current state.
    pub writes: Option<Vec<(String, Value)>>,
    /// Where it stands.
    pub status: Status,
}

impl Suggestion {
    /// What its card says.
    #[must_use]
    pub fn text(&self) -> String {
        match &self.source {
            Source::Director(c) => c.suggestion.text.to_string(),
            Source::Lint(f) => format!("{}: {}", f.rule, f.detail),
        }
    }

    /// The marker's kind.
    #[must_use]
    pub fn kind(&self, working: bool) -> MarkerKind {
        match self.source {
            Source::Director(_) => MarkerKind::Director { working },
            Source::Lint(_) => MarkerKind::Warning,
        }
    }

    /// The marker's label: its tip and its accessibility name.
    #[must_use]
    pub fn label(&self) -> String {
        match &self.source {
            Source::Director(_) => "Yönetmen önerisi".into(),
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
    /// How many named versions the package has.
    pub versions: usize,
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
        let (editor, package) = match loaded {
            Some(loaded) => {
                let Loaded {
                    package, editor, ..
                } = *loaded;
                (editor, Some(package))
            }
            None => (Editor::open(&opened.doc)?, None),
        };
        let solution = atelier_solver::solve(&opened.doc)
            .map_err(|e| format!("çözülemedi: {:?}", e.issues))?;
        let mut s = Session {
            generation: opened.generation,
            path: path.to_owned(),
            editor,
            doc: Arc::clone(&opened.doc),
            state: opened.state,
            solution,
            fps: opened.fps,
            frames: opened.frames.clone(),
            beats: opened.beats.clone(),
            view: opened.view.clone(),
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
                .map_or(0, |v| v.len()),
            package,
            save_error: None,
            save_ms: None,
            render_key: None,
        };
        s.hashes.insert(s.state, Hashes::new(s.frames.clone()));
        s.docs.insert(s.state, Arc::clone(&s.doc));
        s.tracks = tracks(&s.doc, &s.solution, s.fps, None);
        s.suggestions = critiques
            .into_iter()
            .map(|c| {
                let frame = frame_of_ms(c.start_ms.num, c.start_ms.den, s.fps)
                    .clamp(s.frames.start, s.frames.end - 1);
                let writes = c.suggestion.fix.as_ref().and_then(|fix| match &fix.change {
                    Remedy::Set(v) => Some(vec![(fix.path.clone(), v.clone())]),
                    _ => None,
                });
                Suggestion {
                    source: Source::Director(Box::new(c)),
                    frame,
                    writes,
                    status: Status::Open,
                }
            })
            .collect();
        s.refresh_suggestions();
        Ok(s)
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
            .retain(|s| matches!(s.source, Source::Director(_)));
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
            .filter(|(i, s)| s.status == Status::Open || working == Some(*i))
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
        // The record is saved before anything else is worked out from it.
        self.save();
        let before = (Arc::clone(&self.doc), self.solution.clone());
        let doc = Arc::new(change.document);
        let solution =
            atelier_solver::solve(&doc).map_err(|e| format!("çözülemedi: {:?}", e.issues))?;
        let frames = atelier_engine::film_frames(&doc).map_err(|e| e.to_string())?;
        let paths: Vec<atelier_doc::Path> = change
            .entry
            .writes
            .iter()
            .map(|(p, _, _)| p.clone())
            .collect();
        let scope = scope(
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
        );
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
        // Keep the two states the proof compares; the others' hashes and documents go.
        let keep = [change.before, change.after];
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
        self.view.name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(())
    }

    /// Names the current state a version of the package: `sürüm N`, the next number.
    ///
    /// # Errors
    ///
    /// No package, or it could not be written.
    pub fn name_version(&mut self) -> Result<Version, PackageError> {
        self.save();
        let Some(package) = &mut self.package else {
            return Err(PackageError {
                text: "Sürüm adlandırmak için önce paket olarak kaydet (⌘S).".into(),
                detail: "plain JSON document".into(),
            });
        };
        let n = package.versions()?.len() + 1;
        let version = package.name_version(&format!("sürüm {n}"), self.editor.seq())?;
        self.versions = n;
        Ok(version)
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

    /// The frames the proof still needs: every frame of both states not hashed yet, the current
    /// state's first.
    #[must_use]
    pub fn proof_frames(&self) -> Vec<(StateHash, i64)> {
        let Some(last) = &self.last else {
            return Vec::new();
        };
        if last.proof.is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for state in [last.after, last.before] {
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

    /// The selected layer's ink on the frame the bounds are of.
    #[must_use]
    pub fn selection_ink(&self, frame: i64) -> Option<[f64; 4]> {
        let id = self.selected.as_deref()?;
        let bounds = self
            .bounds
            .as_ref()
            .filter(|b| b.frame == frame && b.state == self.state)?;
        bounds.layers.iter().find(|l| l.id == id).map(|l| l.rect)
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

    /// Passes over a suggestion: its marker goes.
    pub fn dismiss(&mut self, i: usize) {
        if let Some(s) = self.suggestions.get_mut(i) {
            s.status = Status::Dismissed;
        }
    }

    /// Starts the director moment for suggestion `i`, at `now` seconds: its card closes first.
    /// `false` when it has nothing to apply.
    pub fn apply(&mut self, i: usize, reduced: bool, now: f64) -> bool {
        let Some(s) = self.suggestions.get(i) else {
            return false;
        };
        if s.writes.is_none() || s.status != Status::Open || self.moment.is_some() {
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
                let writes = self.suggestions[m.suggestion]
                    .writes
                    .clone()
                    .unwrap_or_default();
                let label = format!("öneri: {}", self.suggestions[m.suggestion].text());
                match self.editor.set_all(&label, writes, now) {
                    Ok(change) => self.take(change).map_err(EditError::Path)?,
                    Err(e) => {
                        self.moment = None;
                        return Err(e);
                    }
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
        assert!(
            s.suggestions[0].writes.is_some(),
            "the fix passes the pipeline"
        );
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
        assert!(s.suggestions[0].writes.is_none());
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
        assert_eq!(s.package.as_ref().unwrap().written(), 1);
        s.set_render_key("k".into());
        s.set_prop("mark", "size", &PropValue::Px(320), 2.0)
            .unwrap();
        assert_eq!(
            s.package.as_ref().unwrap().written(),
            2,
            "saved as it was accepted"
        );
        let (before, after) = (s.last.as_ref().unwrap().before, s.state);
        hash_all(&mut s, |state, n| u8::from(state == after && n < 5));
        assert!(s.last.as_ref().unwrap().proof.is_some());
        s.flush_frames();
        assert_eq!(s.name_version().unwrap().name, "sürüm 1");
        drop(s);

        let loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.editor.state_hash(), after);
        let canonical = atelier_doc::canonical_bytes(&loaded.document).unwrap();
        let o = opened(&canonical);
        let mut s = Session::open(&o, &dir, Vec::new(), Some(Box::new(loaded))).unwrap();
        assert_eq!(s.versions, 1);
        s.set_render_key("k".into());
        // Undo after the reopen: both states' hashes are in the cache, so the proof needs no
        // render; under another key nothing would have come in.
        s.undo().unwrap();
        assert_eq!(s.state, before);
        assert_eq!(s.proof_frames(), Vec::new());
        let proof = s.last.as_ref().unwrap().proof.clone().unwrap();
        assert_eq!((proof.changed, proof.unchanged), (5, 55));
        assert_eq!(s.package.as_ref().unwrap().written(), 3);
    }
}
