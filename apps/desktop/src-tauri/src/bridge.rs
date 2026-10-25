//! The bridge between the shell and the panels (ADR 0067): Rust owns the document; the panels
//! subscribe to the [`Projection`] the shell emits as the `projection` event whenever it
//! changes, learn the window's visible size from the [`Layout`] event (ADR 0019, rule 2), and
//! act only through [`Command`]. These types are the single source of the TypeScript in
//! `packages/types/src/desktop.ts` (ADR 0016): `atelier-desktop-schema` writes their JSON
//! Schema, `scripts/check.sh types` generates and checks the TypeScript.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use atelier_doc::{Document, Fps, Node, PropValue, StateHash};
use atelier_render::RenderRecord;
use atelier_solver::Solution;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::time::{span, timecode};

/// The event that carries a [`Projection`].
pub const PROJECTION_EVENT: &str = "projection";
/// The event that carries a [`Layout`].
pub const LAYOUT_EVENT: &str = "layout";
/// The command the panels invoke with a [`Command`].
pub const COMMAND: &str = "command";
/// The event that carries a [`Focus`].
pub const FOCUS_EVENT: &str = "focus";

/// Everything the panels see. Emitted whole; the panels keep no copy of the document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    /// The open document, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<DocumentView>,
    /// The playhead and whether the film plays.
    pub playback: PlaybackView,
    /// The frame on the canvas, with its proof.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<ShownFrame>,
    /// Scenes whose frames are being rendered: how many are cached of how many.
    pub cached: CacheView,
    /// What last went wrong, for the status bar; cleared by the next command that succeeds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ProblemView>,
    /// The selection, the history and the proof of the last change.
    pub edit: EditView,
    /// The canvas's view state: ground, tool, zoom, role tints.
    pub canvas: CanvasState,
    /// The linters' findings and the director's open suggestions, for the status bar.
    pub findings: Vec<FindingView>,
    /// Who is signed in, if anyone (ADR 0079). The app works without it; the cloud does not.
    pub account: AccountView,
    /// An earlier state beside the current one on the sheet, if any (ADR 0094).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare: Option<CompareView>,
    /// The hash report being written or last written (ADR 0094).
    pub report: ReportView,
    /// Where the text tool was pressed: the inspector asks for the words (ADR 0093).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextPoint>,
    /// The director: asking it, and its suggestion branches (ADR 0098–0099).
    pub director: DirectorView,
}

// The director's panel (A7.4, ADR 0098–0099).

/// The director as the panels see it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DirectorView {
    /// Why the director cannot be asked in this build, if it cannot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off: Option<String>,
    /// The request on its way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asking: Option<AskingView>,
    /// Where a request points now: the selected layer, the playhead's frame and scene.
    pub place: PlaceView,
    /// The suggestions, newest first.
    pub suggestions: Vec<SuggestionView>,
    /// What the last answer said when it brought no suggestion.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<String>,
    /// Counts the times the palette asked for the director's box: the panel shows its tab and
    /// gives the box the keyboard when it changes.
    pub focus: u64,
}

/// A request on its way to the director.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AskingView {
    /// What was asked, in words.
    pub words: String,
    /// How long it has been, whole seconds.
    pub seconds: u64,
}

/// Where a request points.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaceView {
    /// The selected layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    /// The playhead's frame.
    pub frame: i64,
    /// The scene the playhead is in, or `film`.
    pub scene: String,
}

/// A suggestion branch (ADR 0098).
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SuggestionView {
    /// Its index: the commands name it by this.
    pub index: usize,
    /// What it is.
    pub title: String,
    /// `critique` (a file beside the document) or `director` (the brain).
    pub source: String,
    /// The request it answers, for the brain's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    /// The other reading of an ambiguous request.
    pub alternative: bool,
    /// `open`, `accepted`, `partial` or `rejected`.
    pub status: String,
    /// Beside the current state on the sheet now.
    pub trying: bool,
    /// Why its changes do not hold together on the current state, if they do not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    /// Every change together against the current state, while it is tried.
    pub frames: FramesView,
    /// Its changes, in order.
    pub changes: Vec<ChangeView>,
    /// What its request cost, for the brain's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<CostView>,
}

/// One change of a suggestion: one record of its branch.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeView {
    /// What it does.
    pub label: String,
    /// Taken, once the suggestion is decided.
    pub taken: bool,
    /// The change alone against the current state, while the suggestion is tried.
    pub frames: FramesView,
}

/// What a change does to the current state's frames, measured from their hashes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum FramesView {
    /// Not measured: the suggestion is not being tried.
    #[default]
    Unmeasured,
    /// The frames are being rendered and hashed.
    Computing {
        /// Frames hashed.
        done: usize,
        /// Frames needed.
        total: usize,
    },
    /// Measured.
    Ready {
        /// Frames whose hash would change.
        changed: usize,
        /// Frames that would stay the same, bit for bit.
        unchanged: usize,
        /// Changed frames outside what the change names: a leak, said in words.
        outside: usize,
    },
    /// The pipeline refuses it on the current state: why.
    Refused {
        /// Why.
        text: String,
    },
}

/// What a request cost: list prices, a measurement (no credit ledger yet, A8).
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CostView {
    /// US dollars.
    pub usd: f64,
    /// The brain's time, seconds.
    pub seconds: f64,
    /// Model calls.
    pub calls: u32,
    /// Tokens in and out, the cache's included.
    pub tokens: u64,
}

// Direct editing, the version tree, before and after, the hash report (A7.3, ADR 0093–0094).

/// A named version of the package (ADR 0090): a point of the log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VersionView {
    /// The name the user gave it.
    pub name: String,
    /// The last record it includes.
    pub seq: i64,
    /// The state hash there, hex.
    pub state: String,
    /// Whether it is the current state.
    pub current: bool,
}

/// Two states on the sheet: an earlier one left of the curtain, the current one right of it.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompareView {
    /// The earlier state's name: a version's, or the last change's before.
    pub label: String,
    /// The earlier state's hash, hex.
    pub state: String,
    /// A named version's: going back to it is offered.
    pub version: bool,
    /// A suggestion tried beside the current state (ADR 0098): its index; its head is right of
    /// the curtain, the current state left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<usize>,
    /// Where the curtain is, 0 (all current) to 1 (all earlier).
    pub split: f64,
    /// The frames hashed of both states, and how many there are.
    pub done: usize,
    /// Frames needed: every frame of both.
    pub total: usize,
    /// Once both are hashed: frames whose hash differs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<usize>,
    /// Once both are hashed: frames with the same hash in both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unchanged: Option<usize>,
    /// The frame on the sheet: whether its hash is the same in both, once both are known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_equal: Option<bool>,
}

/// Where a hash report stands.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReportView {
    /// None asked for.
    #[default]
    None,
    /// Every frame of the state is being rendered again for it.
    Writing {
        /// Frames rendered.
        done: usize,
        /// Frames in all.
        total: usize,
    },
    /// Written.
    Written {
        /// The file.
        path: String,
        /// Frames it holds.
        frames: usize,
        /// Frames whose hash the proofs had measured before, all equal.
        checked: usize,
    },
}

/// A point on the sheet the text tool was pressed at, film pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TextPoint {
    /// From the left edge.
    pub x: f64,
    /// From the top edge.
    pub y: f64,
}

/// Who is signed in (ADR 0079): the title bar's account control and the status bar read it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum AccountView {
    /// Signing in is not set up in this build (no WorkOS client id): the cloud is off.
    #[default]
    Unconfigured,
    /// Nobody is signed in; the app works, the cloud does not.
    SignedOut {
        /// Why the last sign in or sign out did not finish, if it did not.
        #[serde(skip_serializing_if = "Option::is_none")]
        problem: Option<ProblemView>,
    },
    /// The browser is open on the sign in (or sign up) page; the app waits for its answer.
    SigningIn {
        /// `sign_in` or `sign_up`.
        screen: String,
    },
    /// Signed in, but the cloud does not answer: the session is kept and tried again.
    Offline,
    /// Signed in.
    SignedIn {
        /// The person's name, or their email if they gave none.
        name: String,
        /// Their email.
        email: String,
        /// The organization the session acts for.
        #[serde(skip_serializing_if = "Option::is_none")]
        organization: Option<OrganizationView>,
    },
}

/// An organization the person is a member of, and their role in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OrganizationView {
    /// Its name.
    pub name: String,
    /// `owner`, `editor` or `commenter` (urun-akisi.md §7).
    pub role: String,
}

/// The selection, the history and the proof (ADR 0073).
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditView {
    /// The selected layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<String>,
    /// Whether an entry can be undone.
    pub can_undo: bool,
    /// Whether an entry can be redone.
    pub can_redo: bool,
    /// History entries that can be undone.
    pub entries: usize,
    /// Records in the branch's log.
    pub seq: i64,
    /// The proof of the last change.
    pub proof: ProofView,
    /// Where the log is kept: in memory or in a project package (ADR 0090).
    pub save: SaveView,
    /// The package's named versions, newest first (ADR 0094); none for a plain JSON document.
    pub versions: Vec<VersionView>,
}

// The project package (A7.2, ADR 0090).

/// Where the open document's log is kept.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum SaveView {
    /// No document.
    #[default]
    None,
    /// A plain JSON document: its records are in memory until it is saved as a package; the
    /// JSON file itself never changes.
    Memory {
        /// Edits not in any package: the user's records, not a migration.
        records: i64,
    },
    /// A project package: every accepted record is in it.
    Package {
        /// The package's folder name.
        name: String,
        /// The last record it holds.
        written: i64,
        /// Its named versions.
        versions: usize,
    },
}

/// The proof of the last change (FELSEFE, ilke 7): computed from the engine's frame hashes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProofView {
    /// No change yet.
    #[default]
    None,
    /// The frames of both states are being rendered and hashed.
    Computing {
        /// What the change was.
        label: String,
        /// Frames hashed.
        done: usize,
        /// Frames needed: every frame of both states.
        total: usize,
    },
    /// The proof.
    Ready {
        /// What the change was.
        label: String,
        /// `edit`, `undo` or `redo`.
        kind: String,
        /// Frames whose hash changed.
        changed: usize,
        /// Frames in both states with the same hash.
        unchanged: usize,
        /// Changed frames outside the change's scope: the proof failed if any.
        mismatched: usize,
    },
}

/// The canvas's view state.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CanvasState {
    /// `checker`, `black`, `white` or `gray`.
    pub ground: String,
    /// `select`, `hand` or `text`.
    pub tool: String,
    /// The scale the sheet is shown at: `"%100"`.
    pub zoom: String,
    /// Whether the scale is the one that fits.
    pub fit: bool,
    /// Role tints on.
    pub role_tints: bool,
}

/// A finding or an open suggestion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FindingView {
    /// `director` or `lint`.
    pub source: String,
    /// The rule code.
    pub rule: String,
    /// `info`, `warning` or `error`.
    pub level: String,
    /// What it says.
    pub text: String,
    /// The frame it points at.
    pub frame: i64,
}

/// The frame cache, for the status bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CacheView {
    /// Frames rendered and kept.
    pub frames: usize,
    /// Bytes they take.
    pub bytes: usize,
}

/// The open document as the panels show it.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentView {
    /// The file's path.
    pub path: String,
    /// The file's name, for the title bar.
    pub name: String,
    /// The document's state hash (`spec/05` §1).
    pub state_hash: String,
    /// The film node.
    pub film: FilmView,
    /// The scenes in time order; a film without scenes is one row of its own.
    pub scenes: Vec<SceneView>,
    /// Every layer, in document order.
    pub layers: Vec<LayerView>,
    /// The asset slots and whether their files were supplied.
    pub assets: Vec<AssetView>,
    /// The document's tokens: what a token parameter or a motion's curve can be.
    pub tokens: Vec<TokenView>,
}

/// A token of the document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenView {
    /// Its id.
    pub id: String,
    /// `spring`, `bezier`, `exp_in`, `linear`, `color`, `palette` or `type`.
    pub kind: String,
}

/// The film node (`spec/02` §1.1) and its solved range.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmView {
    /// Canvas width in design pixels.
    pub width_px: i64,
    /// Canvas height in design pixels.
    pub height_px: i64,
    /// The master frame rate.
    pub fps: Fps,
    /// The first frame.
    pub first_frame: i64,
    /// One past the last frame.
    pub end_frame: i64,
    /// The whole length as a timecode.
    pub duration: String,
    /// `feature` or `brand`.
    pub genre: String,
    /// The narrative contract.
    pub narrative_contract: String,
    /// The film's language tag.
    pub language: String,
    /// The beat grid, if the film has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tempo: Option<TempoView>,
}

/// The beat grid (`spec/02` §1.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TempoView {
    /// Thousandths of a BPM.
    pub bpm_milli: i64,
    /// The film time of a downbeat.
    pub origin_ms: i64,
    /// Beats in a bar.
    pub beats_per_bar: i64,
}

/// A scene row of the sidebar.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneView {
    /// The node id; `film` for a film without scenes.
    pub id: String,
    /// The first frame.
    pub first_frame: i64,
    /// One past the last frame.
    pub end_frame: i64,
    /// `"0:00 – 0:02"`.
    pub span: String,
    /// Why the shot exists.
    pub intent: String,
    /// The scene's first frame as the engine rendered it, a PNG data URL; absent until
    /// rendered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
}

/// A layer and its document values, read only.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LayerView {
    /// The node id.
    pub id: String,
    /// The primitive at its version.
    pub primitive: String,
    /// `text`, `shape`, `media` or `audio`: the panels' icon and the role tint.
    pub role: String,
    /// The parent node.
    pub parent: String,
    /// `read`, `texture` or `none`.
    pub text_role: String,
    /// The first frame the layer is on.
    pub first_frame: i64,
    /// One past its last frame.
    pub end_frame: i64,
    /// The primitive's parameters, as the document writes them.
    pub props: BTreeMap<String, PropValue>,
    /// Each parameter's schema from the primitive's contract: what the inspector may write.
    pub params: BTreeMap<String, ParamView>,
    /// The time size.
    pub timing: TimingView,
    /// The motion intents.
    pub motions: Vec<MotionView>,
}

/// A parameter's schema (`spec/02` §10.1), as the inspector reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamView {
    /// `text`, `int`, `bool`, `enum`, `px`, `milli`, `mdeg`, `time`, `token`, `asset`, `node` or
    /// `list`.
    pub kind: String,
    /// The least value, if bounded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    /// The greatest value, if bounded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// An enum's symbols; a token's choices: the document's tokens of the kinds it takes.
    pub options: Vec<String>,
}

/// A node's time size (`spec/02` §2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimingView {
    /// `hug`, `fill` or `fixed`.
    pub mode: String,
    /// A fixed duration in milliseconds; absent for a beat duration or another mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
}

/// A motion intent of a layer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MotionView {
    /// The primitive's motion slot.
    pub slot: String,
    /// `enter`, `exit` or another role.
    pub role: String,
    /// The curve token.
    pub curve: String,
    /// Why.
    pub cause: String,
    /// The motion's first frame.
    pub start_frame: i64,
    /// Its end frame.
    pub end_frame: i64,
    /// Its duration in milliseconds as written; a spring's is its T.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
}

/// An asset slot and whether its file came with the document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetView {
    /// The slot id.
    pub id: String,
    /// `vector`, `font`, …
    pub kind: String,
    /// The content hash the document names, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// Whether a file with that hash was supplied.
    pub supplied: bool,
    /// The slot's note.
    pub note: String,
}

/// The playhead.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaybackView {
    /// Whether the film plays.
    pub playing: bool,
    /// The frame the playhead is on (its target while it springs).
    pub frame: i64,
    /// `"00:03:18"`.
    pub timecode: String,
    /// `"0:03,8"`.
    pub clock: String,
}

/// The frame on the canvas and the proof it is the engine's (FELSEFE, ilke 7).
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShownFrame {
    /// The frame number.
    pub frame: i64,
    /// `Frame::hash`, hex.
    pub hash: String,
    /// The render record of the frame.
    pub record: RecordView,
    /// How long the engine took to render it, in milliseconds.
    pub render_ms: f64,
}

/// The render record as the panels show it (`atelier_render::RenderRecord`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordView {
    /// This engine.
    pub engine: String,
    /// The GPU API layer.
    pub wgpu: String,
    /// The vector rasterizer.
    pub vector: String,
    /// The shaper.
    pub text: String,
    /// The JavaScript engine of code-backed primitives.
    pub code: String,
    /// The GPU backend.
    pub backend: String,
    /// The adapter.
    pub adapter: String,
    /// The driver's version, or empty on Metal.
    pub driver_info: String,
    /// The OS release and build: Metal's driver.
    pub os_build: String,
    /// The compositor's working space.
    pub working_space: String,
    /// The still format.
    pub output: String,
    /// The fonts the frame sets text in.
    pub fonts: Vec<FontView>,
}

/// A font the frame uses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FontView {
    /// The file's content hash.
    pub hash: String,
    /// The axis values.
    pub axes: String,
}

impl RecordView {
    /// The view of a record.
    #[must_use]
    pub fn of(record: &RenderRecord) -> RecordView {
        RecordView {
            engine: record.engine.clone(),
            wgpu: record.wgpu.clone(),
            vector: record.vector.clone(),
            text: record.text.clone(),
            code: record.code.clone(),
            backend: record.backend.clone(),
            adapter: record.adapter.clone(),
            driver_info: record.driver_info.clone(),
            os_build: record.os_build.clone(),
            working_space: record.working_space.clone(),
            output: record.output.clone(),
            fonts: record
                .fonts
                .iter()
                .map(|f| FontView {
                    hash: f.hash.clone(),
                    axes: f.axes.clone(),
                })
                .collect(),
        }
    }
}

/// A problem as the status bar says it (findings G2): a sentence of what happened and what to
/// do, without the engine's types; the full text behind it for the tooltip, the copy and the
/// log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProblemView {
    /// What happened and what to do, in Turkish.
    pub text: String,
    /// The full text: paths, codes, the engine's own words.
    pub detail: String,
}

impl ProblemView {
    /// A problem said in `text`, with `detail` behind it.
    #[must_use]
    pub fn new(text: impl Into<String>, detail: impl Into<String>) -> ProblemView {
        ProblemView {
            text: text.into(),
            detail: detail.into(),
        }
    }

    /// A problem whose sentence is all there is to it.
    #[must_use]
    pub fn said(text: impl Into<String>) -> ProblemView {
        let text = text.into();
        ProblemView {
            detail: text.clone(),
            text,
        }
    }
}

/// What the panels ask of the shell, through the `command` invoke.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// The panel has mounted and listens: the shell sends the layout and the projection again.
    Ready,
    /// Open the native file dialog for a document and its asset files.
    OpenDialog,
    /// Open the document at `path` with the asset files at `assets`.
    Open {
        /// The document's path.
        path: String,
        /// The asset files; each is matched to the document's assets by its BLAKE3.
        assets: Vec<String>,
    },
    /// Open the native file dialog for asset files of the open document.
    AddAssetsDialog,
    /// Play from the playhead.
    Play,
    /// Pause at the playhead.
    Pause,
    /// Play or pause.
    TogglePlay,
    /// Go to `frame`, at once.
    GoTo {
        /// The frame.
        frame: i64,
    },
    /// Step by `frames` (negative steps back).
    Step {
        /// Frames to step.
        frames: i64,
    },
    /// Go to the first frame.
    Home,
    /// Go to the last frame.
    End,
    /// Select a layer, or none.
    Select {
        /// The layer.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layer: Option<String>,
    },
    /// Write a parameter of a layer (`nodes/<layer>/props/<prop>`).
    SetProp {
        /// The layer.
        layer: String,
        /// The parameter.
        prop: String,
        /// The value, as the document writes it.
        value: PropValue,
    },
    /// Make a node's timing fixed at `ms` (`nodes/<node>/timing`).
    SetDuration {
        /// The node.
        node: String,
        /// Milliseconds.
        ms: i64,
    },
    /// Change a motion's curve token (`nodes/<layer>/motions/<slot>/curve`).
    SetCurve {
        /// The layer.
        layer: String,
        /// The motion slot.
        slot: String,
        /// The token.
        curve: String,
    },
    /// Give the keyboard to the surface: Tab reached its place in the panels' order, or esc.
    FocusSurface,
    /// A double click on the title bar: the window does what the system setting says.
    TitleDoubleClick,
    /// Undo the last history entry: its inverse as a new record.
    Undo,
    /// Redo the last undone entry.
    Redo,
    /// Open the command palette over the window (a native child window, ADR 0043).
    OpenPalette,
    /// The canvas ground: `checker`, `black`, `white` or `gray`.
    SetGround {
        /// The ground.
        ground: String,
    },
    /// The canvas tool: `select`, `hand` or `text`.
    SetTool {
        /// The tool.
        tool: String,
    },
    /// Role tints on or off.
    SetRoleTints {
        /// On.
        on: bool,
    },
    /// Zoom the sheet by whole-number steps (positive larger), or back to the scale that fits.
    Zoom {
        /// Steps; 0 fits.
        by: i64,
    },
    /// The panel's latency probe: an input's timestamp and when the panel painted its answer,
    /// both on the page's clock (`performance.now()`), for the report (§14.4).
    Latency {
        /// What the input was.
        what: String,
        /// Input to the paint after the answer, milliseconds.
        ms: f64,
    },
    /// Open the browser on the sign in page (PKCE, ADR 0079).
    SignIn,
    /// Open the browser on the sign up page.
    SignUp,
    /// Stop waiting for the browser's answer.
    CancelSignIn,
    /// End the session: the cloud forgets it, the keychain forgets the token.
    SignOut,
    /// Save the document as a new project package (ADR 0090): the native save panel.
    SaveAs,
    /// Name the current state as a version of the package (ADR 0090): `name`, or the next
    /// `sürüm N`. A name given again moves.
    NameVersion {
        /// The name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// Put a named version beside the current state on the sheet (ADR 0094).
    CompareVersion {
        /// The version's name.
        name: String,
    },
    /// Put the last change's state before beside the current one.
    CompareLast,
    /// Take the earlier state off the sheet.
    CloseCompare,
    /// Go back to a named version: one record, one history entry (ADR 0094).
    RestoreVersion {
        /// The version's name.
        name: String,
    },
    /// Write the current state's hash report to a file: the native save panel (ADR 0050).
    HashReport,
    /// Show or hide a panel (ADR 0091 §3): `sidebar` or `inspector`.
    TogglePanel {
        /// Which.
        panel: String,
    },
    /// Add a text layer saying `text` where the text tool was pressed (ADR 0093).
    InsertText {
        /// The words.
        text: String,
    },
    /// Forget where the text tool was pressed.
    CancelText,
    /// Click and say (ADR 0099): ask the director, on the current state, at the playhead and
    /// the selected layer.
    AskDirector {
        /// The user's words.
        words: String,
    },
    /// The feel sliders (ADR 0099): ask the director for these feels on the film or a scene.
    AskFeel {
        /// Each feel moved and how far.
        feels: Vec<crate::brain::FeelStep>,
        /// The scene's id, or `film`.
        scope: String,
    },
    /// Stop the request on its way.
    StopAsking,
    /// Put a suggestion beside the current state on the sheet (ADR 0098).
    TrySuggestion {
        /// The suggestion's index.
        index: usize,
    },
    /// Take some or all of a suggestion's changes: one history entry.
    TakeSuggestion {
        /// The suggestion's index.
        index: usize,
        /// The changes, by index.
        changes: Vec<usize>,
    },
    /// Turn a suggestion down: it stays in the package, its marker goes.
    RejectSuggestion {
        /// The suggestion's index.
        index: usize,
    },
    /// The panel's own measurement for the report: its first animation frame at a size.
    Report {
        /// What was measured.
        what: String,
        /// The panel's width in CSS pixels.
        width: f64,
        /// The panel's height in CSS pixels.
        height: f64,
    },
}

/// What the shell tells the panel about the window (ADR 0019, rule 2): the web view is as
/// tall as the screen and the window clips it, so the panel lays its status bar out at the
/// visible height itself.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// The window's width in points.
    pub width: f64,
    /// The window's height in points: where the status bar's bottom edge is.
    pub visible_height: f64,
    /// The display's scale.
    pub scale: f64,
    /// The right edge of the window's standard buttons (close, minimize, zoom) in points, as the
    /// window reports it; the title bar's leading content starts after it.
    pub lights_width: f64,
    /// The scene sidebar is shown (ADR 0091 §3); hidden, its column is the canvas's.
    pub sidebar: bool,
    /// The inspector is shown; hidden, its column is the canvas's.
    pub inspector: bool,
}

/// The bridge's root, for the schema only: every type the panels and the shell share.
#[derive(JsonSchema)]
#[expect(dead_code, reason = "a schema only; the shell sends the parts")]
struct DesktopBridge {
    projection: Projection,
    command: Command,
    layout: Layout,
    focus: Focus,
    brain_request: crate::brain::BrainRequest,
    brain_reply: crate::brain::BrainReply,
}

/// The keyboard leaves the surface for the panels (Tab or ⇧Tab on the surface): the panel
/// focuses the control after the surface's place in its order, or the one before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Focus {
    /// Backwards (⇧Tab): the control before.
    pub back: bool,
}

/// The schema bundle: `DesktopBridge` at the root, every type under `$defs`.
///
/// # Errors
///
/// Never for these types; the `Result` comes from turning the schema into JSON.
pub fn json_schema() -> Result<Value, serde_json::Error> {
    let generator = SchemaSettings::draft2020_12().into_generator();
    let schema = generator.into_root_schema_for::<DesktopBridge>();
    let mut value = serde_json::to_value(&schema)?;
    tidy(&mut value);
    Ok(value)
}

/// Two rewrites, as `atelier-doc` and `atelier-code` make for their schemas; neither changes
/// what is accepted:
/// - The projection has no null: an `Option` field is absent or present, so the `null` branch
///   schemars adds to it is dropped.
/// - A `$ref` with sibling keywords becomes `allOf: [$ref]`, because json-schema-to-typescript
///   inlines such a `$ref` and the TypeScript loses the type's name.
fn tidy(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(types)) = map.get_mut("type") {
                types.retain(|t| t != "null");
                if types.len() == 1 {
                    let only = types.remove(0);
                    map.insert("type".into(), only);
                }
            }
            if let Some(Value::Array(any_of)) = map.get_mut("anyOf") {
                any_of.retain(|s| s.get("type").and_then(Value::as_str) != Some("null"));
                if any_of.len() == 1
                    && let Some(Value::Object(only)) = any_of.pop()
                {
                    map.remove("anyOf");
                    map.extend(only);
                }
            }
            if map.len() > 1
                && let Some(reference) = map.remove("$ref")
            {
                let only = serde_json::json!({ "$ref": reference });
                map.insert("allOf".into(), Value::Array(vec![only]));
            }
            map.values_mut().for_each(tidy);
        }
        Value::Array(items) => items.iter_mut().for_each(tidy),
        _ => {}
    }
}

/// A serde-renamed enum value as its string, `""` if it is not one.
fn name<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

impl DocumentView {
    /// The view of `doc` at `path`, solved as `solution`, with the asset hashes `supplied`.
    ///
    /// # Errors
    ///
    /// The document has no film, or its film anchors did not solve.
    pub fn of(
        doc: &Document,
        solution: &Solution,
        path: &Path,
        supplied: &BTreeSet<String>,
    ) -> Result<DocumentView, String> {
        let Some(Node::Film(film)) = doc.nodes.get("film") else {
            return Err("belgede film düğümü yok".into());
        };
        let fps = film.fps;
        let frame = |anchor: &str| {
            solution
                .frame(anchor, fps)
                .ok_or_else(|| format!("çözümde {anchor} çapası yok"))
        };
        let range = |id: &str| {
            Ok::<_, String>((frame(&format!("{id}.start"))?, frame(&format!("{id}.end"))?))
        };
        let (first, end) = (frame("film.start")?, frame("film.end")?);
        let canonical = atelier_doc::canonical_bytes(doc).map_err(|e| format!("{e:?}"))?;
        let mut scenes = Vec::new();
        let mut layers = Vec::new();
        for (id, node) in &doc.nodes {
            match node {
                Node::Scene(scene) => {
                    let (a, b) = range(id.as_str())?;
                    scenes.push(SceneView {
                        id: id.to_string(),
                        first_frame: a,
                        end_frame: b,
                        span: span(a, b, fps),
                        intent: scene.intent.to_string(),
                        thumbnail: None,
                    });
                }
                Node::Layer(layer) => {
                    let (a, b) = range(id.as_str())?;
                    layers.push(layer_view(doc, solution, fps, id.as_str(), layer, a, b));
                }
                Node::Film(_) | Node::Group(_) => {}
            }
        }
        scenes.sort_by_key(|s| (s.first_frame, s.end_frame));
        if scenes.is_empty() {
            scenes.push(SceneView {
                id: "film".into(),
                first_frame: first,
                end_frame: end,
                span: span(first, end, fps),
                intent: film.narrative_contract.to_string(),
                thumbnail: None,
            });
        }
        let tokens = doc
            .tokens
            .iter()
            .map(|(id, token)| TokenView {
                id: id.to_string(),
                kind: token_kind(token).to_owned(),
            })
            .collect();
        Ok(DocumentView {
            tokens,
            path: path.display().to_string(),
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            state_hash: StateHash::of(&canonical).to_string(),
            film: FilmView {
                width_px: film.canvas.width_px,
                height_px: film.canvas.height_px,
                fps,
                first_frame: first,
                end_frame: end,
                duration: timecode(end - first, fps),
                genre: name(&film.genre),
                narrative_contract: film.narrative_contract.to_string(),
                language: film.language.to_string(),
                tempo: film.tempo.map(|t| TempoView {
                    bpm_milli: t.bpm_milli,
                    origin_ms: t.origin_ms,
                    beats_per_bar: t.beats_per_bar,
                }),
            },
            scenes,
            layers,
            assets: asset_views(doc, supplied),
        })
    }
}

/// A token's kind as the document writes it.
fn token_kind(token: &atelier_doc::Token) -> &'static str {
    match token {
        atelier_doc::Token::Spring(_) => "spring",
        atelier_doc::Token::Bezier(_) => "bezier",
        atelier_doc::Token::ExpIn(_) => "exp_in",
        atelier_doc::Token::Linear(_) => "linear",
        atelier_doc::Token::Color(_) => "color",
        atelier_doc::Token::Palette(_) => "palette",
        atelier_doc::Token::Type(_) => "type",
    }
}

/// A parameter's schema with the document's choices for it.
fn param_view(param: &atelier_motion::Param, doc: &Document) -> ParamView {
    use atelier_motion::Param;
    let (min, max) = match param {
        Param::Int(r) | Param::Px(r) | Param::Milli(r) | Param::Mdeg(r) => (r.min, r.max),
        Param::Time(r) => (r.min_ms, r.max_ms),
        _ => (None, None),
    };
    let options = match param {
        Param::Enum(variants) => variants.keys().map(ToString::to_string).collect(),
        Param::Token(kinds) => doc
            .tokens
            .iter()
            .filter(|(_, t)| kinds.kinds.contains(&atelier_motion::TokenKind::of(t)))
            .map(|(id, _)| id.to_string())
            .collect(),
        _ => Vec::new(),
    };
    ParamView {
        kind: param.name().to_owned(),
        min,
        max,
        options,
    }
}

fn layer_view(
    doc: &Document,
    solution: &Solution,
    fps: Fps,
    id: &str,
    layer: &atelier_doc::Layer,
    first: i64,
    end: i64,
) -> LayerView {
    let contract = atelier_motion::contract(layer.primitive.as_str());
    let params = contract
        .map(|c| {
            c.props
                .iter()
                .map(|(k, p)| (k.to_string(), param_view(p, doc)))
                .collect()
        })
        .unwrap_or_default();
    let timing = match &layer.timing {
        atelier_doc::Timing::Hug => TimingView {
            mode: "hug".into(),
            duration_ms: None,
        },
        atelier_doc::Timing::Fill => TimingView {
            mode: "fill".into(),
            duration_ms: None,
        },
        atelier_doc::Timing::Fixed(f) => TimingView {
            mode: "fixed".into(),
            duration_ms: match f.duration {
                atelier_doc::Time::Ms(ms) => Some(ms.ms),
                atelier_doc::Time::Beats(_) => None,
            },
        },
    };
    LayerView {
        id: id.to_owned(),
        primitive: layer.primitive.to_string(),
        role: crate::tracks::Role::of(layer.primitive.as_str())
            .name()
            .to_owned(),
        parent: layer.parent.to_string(),
        text_role: name(&layer.text_role),
        first_frame: first,
        end_frame: end,
        props: layer
            .props
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
        params,
        timing,
        motions: layer
            .motions
            .iter()
            .map(|(slot, m)| {
                let at = |edge: &str| {
                    solution
                        .frame(&format!("{id}.{slot}.{edge}"), fps)
                        .unwrap_or(first)
                };
                let duration_ms = match (&m.duration, doc.tokens.get(&m.curve)) {
                    (Some(atelier_doc::Time::Ms(ms)), _) => Some(ms.ms),
                    (None, Some(atelier_doc::Token::Spring(s))) => Some(s.duration_ms),
                    _ => None,
                };
                MotionView {
                    slot: slot.to_string(),
                    role: name(&m.role),
                    curve: m.curve.to_string(),
                    cause: m.cause.to_string(),
                    start_frame: at("start"),
                    end_frame: at("end"),
                    duration_ms,
                }
            })
            .collect(),
    }
}

fn asset_views(doc: &Document, supplied: &BTreeSet<String>) -> Vec<AssetView> {
    doc.assets
        .iter()
        .map(|(id, asset)| AssetView {
            id: id.to_string(),
            kind: name(&asset.kind),
            hash: asset.hash.as_ref().map(ToString::to_string),
            supplied: asset
                .hash
                .as_ref()
                .is_some_and(|h| supplied.contains(h.as_str())),
            note: asset.note.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");

    #[test]
    fn the_view_of_the_first_frame_document() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let solution = atelier_solver::solve(&doc).unwrap();
        let supplied: BTreeSet<String> =
            ["22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec".to_owned()].into();
        let view =
            DocumentView::of(&doc, &solution, Path::new("/x/first-frame.json"), &supplied).unwrap();
        assert_eq!(view.name, "first-frame.json");
        assert_eq!(view.state_hash.len(), 64);
        assert_eq!((view.film.first_frame, view.film.end_frame), (0, 60));
        assert_eq!(view.film.duration, "00:02:00");
        assert_eq!(view.film.genre, "brand");
        assert!(view.film.tempo.is_none());
        // No scene nodes: the film is the one row.
        assert_eq!(view.scenes.len(), 1);
        assert_eq!(view.scenes[0].id, "film");
        assert_eq!(view.scenes[0].span, "0:00 – 0:02");
        let ids: Vec<&str> = view.layers.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["fade", "mark"]);
        let mark = &view.layers[1];
        assert_eq!(mark.primitive, "mark@1");
        assert_eq!(mark.text_role, "none");
        assert_eq!((mark.first_frame, mark.end_frame), (0, 60));
        assert_eq!(mark.props["size"], PropValue::Px(240));
        assert_eq!(mark.role, "shape");
        assert_eq!(mark.params["size"].kind, "px");
        assert_eq!(mark.params["size"].min, Some(1));
        assert_eq!(
            mark.params["color"].options,
            ["color.field", "color.ink", "color.paper"]
        );
        assert_eq!(mark.timing.mode, "fixed");
        assert_eq!(mark.timing.duration_ms, Some(2000));
        let fade = &view.layers[0];
        assert_eq!((fade.first_frame, fade.end_frame), (42, 60));
        assert_eq!(fade.motions[0].role, "enter");
        assert_eq!(fade.motions[0].curve, "ease.glide");
        assert_eq!(
            (fade.motions[0].start_frame, fade.motions[0].end_frame),
            (42, 60)
        );
        assert_eq!(fade.motions[0].duration_ms, Some(600));
        assert!(
            view.tokens
                .iter()
                .any(|t| t.id == "ease.glide" && t.kind == "bezier")
        );
        assert_eq!(view.assets.len(), 1);
        assert!(view.assets[0].supplied);
        assert_eq!(view.assets[0].kind, "vector");
        let none = DocumentView::of(&doc, &solution, Path::new("x"), &BTreeSet::new()).unwrap();
        assert!(!none.assets[0].supplied);
    }

    #[test]
    fn the_schema_has_the_three_parts_and_no_null() {
        let schema = json_schema().unwrap();
        let defs = schema["$defs"].as_object().unwrap();
        for t in [
            "Projection",
            "Command",
            "Layout",
            "DocumentView",
            "PropValue",
            "ShownFrame",
        ] {
            assert!(defs.contains_key(t), "{t}");
        }
        let text = schema.to_string();
        assert!(!text.contains("\"null\""), "{text}");
        // A command round-trips through its tag.
        let open = Command::Open {
            path: "a.json".into(),
            assets: vec!["b.svg".into()],
        };
        let json = serde_json::to_string(&open).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"open","path":"a.json","assets":["b.svg"]}"#
        );
        assert_eq!(serde_json::from_str::<Command>(&json).unwrap(), open);
        assert_eq!(
            serde_json::from_str::<Command>(r#"{"kind":"step","frames":-10}"#).unwrap(),
            Command::Step { frames: -10 }
        );
        assert_eq!(
            serde_json::from_str::<Command>(
                r#"{"kind":"set_prop","layer":"mark","prop":"size","value":{"px":300}}"#
            )
            .unwrap(),
            Command::SetProp {
                layer: "mark".into(),
                prop: "size".into(),
                value: PropValue::Px(300)
            }
        );
        assert_eq!(
            serde_json::from_str::<Command>(r#"{"kind":"select"}"#).unwrap(),
            Command::Select { layer: None }
        );
        let ready = serde_json::to_value(ProofView::Ready {
            label: "mark: size".into(),
            kind: "edit".into(),
            changed: 60,
            unchanged: 0,
            mismatched: 0,
        })
        .unwrap();
        assert_eq!(ready["state"], "ready");
    }
}
