// Generated from the Rust types in apps/desktop/src-tauri (ADR 0016, ADR 0067). Do not edit;
// run scripts/check.sh types.

/**
 * The director's answer.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Answer".
 */
export type Answer =
  | {
      kind: "proposed";
      /**
       * One or two readings.
       */
      proposals: BrainProposal[];
    }
  | {
      kind: "declined";
      /**
       * Why, in the film's language.
       */
      words: string;
    }
  | {
      /**
       * The brain's own words.
       */
      detail: string;
      kind: "failed";
      /**
       * What happened and what to do, in Turkish.
       */
      words: string;
    };
/**
 * What is asked: the user's words, or the feel sliders.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Ask".
 */
export type Ask =
  | {
      kind: "say";
      /**
       * What they wrote.
       */
      words: string;
    }
  | {
      /**
       * The feels moved, each 1–3 steps.
       */
      feels: FeelStep[];
      kind: "feel";
      /**
       * The scene's id, or `film`.
       */
      scope: string;
    };
/**
 * The feels (`urun-akisi.md` §5). Their meaning is the brain's: the feel lexicon is the
 * directives' (`directives/lexicon/feel.json`, A9); the desktop only says which and how far.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Feel".
 */
export type Feel = "premium" | "energetic" | "calm";
/**
 * What the panels ask of the shell, through the `command` invoke.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Command".
 */
export type Command =
  | {
      kind: "ready";
    }
  | {
      kind: "open_dialog";
    }
  | {
      /**
       * The asset files; each is matched to the document's assets by its BLAKE3.
       */
      assets: string[];
      kind: "open";
      /**
       * The document's path.
       */
      path: string;
    }
  | {
      kind: "add_assets_dialog";
    }
  | {
      kind: "play";
    }
  | {
      kind: "pause";
    }
  | {
      kind: "toggle_play";
    }
  | {
      /**
       * The frame.
       */
      frame: number;
      kind: "go_to";
    }
  | {
      /**
       * Frames to step.
       */
      frames: number;
      kind: "step";
    }
  | {
      kind: "home";
    }
  | {
      kind: "end";
    }
  | {
      kind: "select";
      /**
       * The layer.
       */
      layer?: string;
    }
  | {
      kind: "set_prop";
      /**
       * The layer.
       */
      layer: string;
      /**
       * The parameter.
       */
      prop: string;
      /**
       * The value, as the document writes it.
       */
      value: PropValue;
    }
  | {
      kind: "set_duration";
      /**
       * Milliseconds.
       */
      ms: number;
      /**
       * The node.
       */
      node: string;
    }
  | {
      /**
       * The token.
       */
      curve: string;
      kind: "set_curve";
      /**
       * The layer.
       */
      layer: string;
      /**
       * The motion slot.
       */
      slot: string;
    }
  | {
      kind: "focus_surface";
    }
  | {
      kind: "title_double_click";
    }
  | {
      kind: "undo";
    }
  | {
      kind: "redo";
    }
  | {
      kind: "open_palette";
    }
  | {
      /**
       * The ground.
       */
      ground: string;
      kind: "set_ground";
    }
  | {
      kind: "set_tool";
      /**
       * The tool.
       */
      tool: string;
    }
  | {
      kind: "set_role_tints";
      /**
       * On.
       */
      on: boolean;
    }
  | {
      /**
       * Steps; 0 fits.
       */
      by: number;
      kind: "zoom";
    }
  | {
      kind: "latency";
      /**
       * Input to the paint after the answer, milliseconds.
       */
      ms: number;
      /**
       * What the input was.
       */
      what: string;
    }
  | {
      kind: "sign_in";
    }
  | {
      kind: "sign_up";
    }
  | {
      kind: "cancel_sign_in";
    }
  | {
      kind: "sign_out";
    }
  | {
      kind: "save_as";
    }
  | {
      kind: "name_version";
      /**
       * The name.
       */
      name?: string;
    }
  | {
      kind: "compare_version";
      /**
       * The version's name.
       */
      name: string;
    }
  | {
      kind: "compare_last";
    }
  | {
      kind: "close_compare";
    }
  | {
      kind: "restore_version";
      /**
       * The version's name.
       */
      name: string;
    }
  | {
      kind: "hash_report";
    }
  | {
      kind: "toggle_panel";
      /**
       * Which.
       */
      panel: string;
    }
  | {
      kind: "insert_text";
      /**
       * The words.
       */
      text: string;
    }
  | {
      kind: "cancel_text";
    }
  | {
      kind: "ask_director";
      /**
       * The user's words.
       */
      words: string;
    }
  | {
      /**
       * Each feel moved and how far.
       */
      feels: FeelStep[];
      kind: "ask_feel";
      /**
       * The scene's id, or `film`.
       */
      scope: string;
    }
  | {
      kind: "stop_asking";
    }
  | {
      /**
       * The suggestion's index.
       */
      index: number;
      kind: "try_suggestion";
    }
  | {
      /**
       * The changes, by index.
       */
      changes: number[];
      /**
       * The suggestion's index.
       */
      index: number;
      kind: "take_suggestion";
    }
  | {
      /**
       * The suggestion's index.
       */
      index: number;
      kind: "reject_suggestion";
    }
  | {
      /**
       * The panel's height in CSS pixels.
       */
      height: number;
      kind: "report";
      /**
       * What was measured.
       */
      what: string;
      /**
       * The panel's width in CSS pixels.
       */
      width: number;
    };
/**
 * A self-describing value: one key, the key names the type (`spec/02` §4).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "PropValue".
 */
export type PropValue =
  | {
      text: Text;
    }
  | {
      int: number;
    }
  | {
      bool: boolean;
    }
  | {
      enum: Id;
    }
  | {
      px: number;
    }
  | {
      milli: number;
    }
  | {
      mdeg: number;
    }
  | {
      time: Time;
    }
  | {
      token: TokenId;
    }
  | {
      asset: Id;
    }
  | {
      node: Id;
    }
  | {
      list: PropValue[];
    };
/**
 * User-visible text (`{"text": …}`): 1–500 scalar values, line breaks allowed.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Text".
 */
export type Text = string;
/**
 * A node, constraint, motion, keyframe, asset, lock or property name; an enum value.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Id".
 */
export type Id = string;
/**
 * A time or time difference (`spec/01` §6.2): milliseconds or beats, never both.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Time".
 */
export type Time = Ms | Beats;
/**
 * `Id` parts joined by dots: `spring.smooth`.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "TokenId".
 */
export type TokenId = string;
/**
 * Who is signed in (ADR 0079): the title bar's account control and the status bar read it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "AccountView".
 */
export type AccountView =
  | {
      state: "unconfigured";
    }
  | {
      /**
       * Why the last sign in or sign out did not finish, if it did not.
       */
      problem?: ProblemView;
      state: "signed_out";
    }
  | {
      /**
       * `sign_in` or `sign_up`.
       */
      screen: string;
      state: "signing_in";
    }
  | {
      state: "offline";
    }
  | {
      /**
       * Their email.
       */
      email: string;
      /**
       * The person's name, or their email if they gave none.
       */
      name: string;
      /**
       * The organization the session acts for.
       */
      organization?: OrganizationView;
      state: "signed_in";
    };
/**
 * What a change does to the current state's frames, measured from their hashes.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "FramesView".
 */
export type FramesView =
  | {
      state: "unmeasured";
    }
  | {
      /**
       * Frames hashed.
       */
      done: number;
      state: "computing";
      /**
       * Frames needed.
       */
      total: number;
    }
  | {
      /**
       * Frames whose hash would change.
       */
      changed: number;
      /**
       * Changed frames outside what the change names: a leak, said in words.
       */
      outside: number;
      state: "ready";
      /**
       * Frames that would stay the same, bit for bit.
       */
      unchanged: number;
    }
  | {
      state: "refused";
      /**
       * Why.
       */
      text: string;
    };
/**
 * The proof of the last change (FELSEFE, ilke 7): computed from the engine's frame hashes.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "ProofView".
 */
export type ProofView =
  | {
      state: "none";
    }
  | {
      /**
       * Frames hashed.
       */
      done: number;
      /**
       * What the change was.
       */
      label: string;
      state: "computing";
      /**
       * Frames needed: every frame of both states.
       */
      total: number;
    }
  | {
      /**
       * Frames whose hash changed.
       */
      changed: number;
      /**
       * `edit`, `undo` or `redo`.
       */
      kind: string;
      /**
       * What the change was.
       */
      label: string;
      /**
       * Changed frames outside the change's scope: the proof failed if any.
       */
      mismatched: number;
      state: "ready";
      /**
       * Frames in both states with the same hash.
       */
      unchanged: number;
    };
/**
 * Where the open document's log is kept.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "SaveView".
 */
export type SaveView =
  | {
      state: "none";
    }
  | {
      /**
       * Edits not in any package: the user's records, not a migration.
       */
      records: number;
      state: "memory";
    }
  | {
      /**
       * The package's folder name.
       */
      name: string;
      state: "package";
      /**
       * Its named versions.
       */
      versions: number;
      /**
       * The last record it holds.
       */
      written: number;
    };
/**
 * Where a hash report stands.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "ReportView".
 */
export type ReportView =
  | {
      state: "none";
    }
  | {
      /**
       * Frames rendered.
       */
      done: number;
      state: "writing";
      /**
       * Frames in all.
       */
      total: number;
    }
  | {
      /**
       * Frames whose hash the proofs had measured before, all equal.
       */
      checked: number;
      /**
       * Frames it holds.
       */
      frames: number;
      /**
       * The file.
       */
      path: string;
      state: "written";
    };

/**
 * The bridge's root, for the schema only: every type the panels and the shell share.
 */
export interface DesktopBridge {
  brain_reply: BrainReply;
  brain_request: BrainRequest;
  command: Command;
  focus: Focus;
  layout: Layout;
  projection: Projection;
}
/**
 * What the director answers.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "BrainReply".
 */
export interface BrainReply {
  /**
   * The answer.
   */
  answer: Answer;
  /**
   * What it cost: every model call of the request (ADR 0075's ledger).
   */
  cost: Cost;
  /**
   * The request's id.
   */
  id: string;
}
/**
 * One reading of the request and the records written for it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "BrainProposal".
 */
export interface BrainProposal {
  /**
   * The agent that wrote the records, `role@version`.
   */
  actor: string;
  /**
   * Its changes, in order: each is one record; a batch is one change.
   */
  changes: BrainChange[];
  /**
   * How the director read the request, in the film's language.
   */
  reading: string;
}
/**
 * One record the agent wrote.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "BrainChange".
 */
export interface BrainChange {
  /**
   * What it does, in the film's language.
   */
  label: string;
  /**
   * The operation (`spec/04` §2): `type` and `payload`.
   */
  op: {
    [k: string]: unknown | undefined;
  };
}
/**
 * What a request cost (ADR 0075's ledger): list prices; there is no credit ledger yet (A8),
 * so this is a measurement, not a charge.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Cost".
 */
export interface Cost {
  /**
   * Input tokens read from the cache.
   */
  cache_read_tokens: number;
  /**
   * Input tokens written to the cache.
   */
  cache_write_tokens: number;
  /**
   * Model calls.
   */
  calls: number;
  /**
   * Input tokens, uncached.
   */
  input_tokens: number;
  /**
   * The brain's time, milliseconds.
   */
  ms: number;
  /**
   * Output tokens.
   */
  output_tokens: number;
  /**
   * List price, US dollars.
   */
  usd: number;
}
/**
 * What the desktop asks the director.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "BrainRequest".
 */
export interface BrainRequest {
  /**
   * What is asked.
   */
  ask: Ask;
  /**
   * The current state: the document's canonical JSON (`spec/01`). The brain writes on it.
   */
  document: {
    [k: string]: unknown | undefined;
  };
  /**
   * Its id: the reply carries it back.
   */
  id: string;
  /**
   * Where the user pointed.
   */
  place: Place;
  /**
   * The state's hash, hex.
   */
  state: string;
}
/**
 * One feel slider moved.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "FeelStep".
 */
export interface FeelStep {
  /**
   * Which feel.
   */
  feel: Feel;
  /**
   * How far: 1 a little, 2 clearly, 3 much.
   */
  steps: number;
}
/**
 * Where the user pointed when they asked.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Place".
 */
export interface Place {
  /**
   * The playhead's frame.
   */
  frame: number;
  /**
   * The selected layer, if any.
   */
  layer?: string;
  /**
   * That frame's start in film milliseconds, rounded down.
   */
  ms: number;
  /**
   * The scene the playhead is in, or `film`.
   */
  scene: string;
}
/**
 * Milliseconds.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Ms".
 */
export interface Ms {
  /**
   * Milliseconds.
   */
  ms: number;
}
/**
 * A musical duration: `beats/div` beats.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Beats".
 */
export interface Beats {
  /**
   * Numerator, |n| ≤ 10 000.
   */
  beats: number;
  /**
   * Denominator: 1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48 or 64.
   */
  div: number;
}
/**
 * The keyboard leaves the surface for the panels (Tab or ⇧Tab on the surface): the panel
 * focuses the control after the surface's place in its order, or the one before it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Focus".
 */
export interface Focus {
  /**
   * Backwards (⇧Tab): the control before.
   */
  back: boolean;
}
/**
 * What the shell tells the panel about the window (ADR 0019, rule 2): the web view is as
 * tall as the screen and the window clips it, so the panel lays its status bar out at the
 * visible height itself.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Layout".
 */
export interface Layout {
  /**
   * The inspector is shown; hidden, its column is the canvas's.
   */
  inspector: boolean;
  /**
   * The right edge of the window's standard buttons (close, minimize, zoom) in points, as the
   * window reports it; the title bar's leading content starts after it.
   */
  lights_width: number;
  /**
   * The display's scale.
   */
  scale: number;
  /**
   * The scene sidebar is shown (ADR 0091 §3); hidden, its column is the canvas's.
   */
  sidebar: boolean;
  /**
   * The window's height in points: where the status bar's bottom edge is.
   */
  visible_height: number;
  /**
   * The window's width in points.
   */
  width: number;
}
/**
 * Everything the panels see. Emitted whole; the panels keep no copy of the document.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Projection".
 */
export interface Projection {
  /**
   * Who is signed in, if anyone (ADR 0079). The app works without it; the cloud does not.
   */
  account: AccountView;
  /**
   * Scenes whose frames are being rendered: how many are cached of how many.
   */
  cached: CacheView;
  /**
   * The canvas's view state: ground, tool, zoom, role tints.
   */
  canvas: CanvasState;
  /**
   * An earlier state beside the current one on the sheet, if any (ADR 0094).
   */
  compare?: CompareView;
  /**
   * The director: asking it, and its suggestion branches (ADR 0098–0099).
   */
  director: DirectorView;
  /**
   * The open document, if any.
   */
  document?: DocumentView;
  /**
   * The selection, the history and the proof of the last change.
   */
  edit: EditView;
  /**
   * What last went wrong, for the status bar; cleared by the next command that succeeds.
   */
  error?: ProblemView;
  /**
   * The linters' findings and the director's open suggestions, for the status bar.
   */
  findings: FindingView[];
  /**
   * The playhead and whether the film plays.
   */
  playback: PlaybackView;
  /**
   * The hash report being written or last written (ADR 0094).
   */
  report: ReportView;
  /**
   * The frame on the canvas, with its proof.
   */
  shown?: ShownFrame;
  /**
   * Where the text tool was pressed: the inspector asks for the words (ADR 0093).
   */
  text?: TextPoint;
}
/**
 * A problem as the status bar says it (findings G2): a sentence of what happened and what to
 * do, without the engine's types; the full text behind it for the tooltip, the copy and the
 * log.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "ProblemView".
 */
export interface ProblemView {
  /**
   * The full text: paths, codes, the engine's own words.
   */
  detail: string;
  /**
   * What happened and what to do, in Turkish.
   */
  text: string;
}
/**
 * An organization the person is a member of, and their role in it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "OrganizationView".
 */
export interface OrganizationView {
  /**
   * Its name.
   */
  name: string;
  /**
   * `owner`, `editor` or `commenter` (urun-akisi.md §7).
   */
  role: string;
}
/**
 * The frame cache, for the status bar.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "CacheView".
 */
export interface CacheView {
  /**
   * Bytes they take.
   */
  bytes: number;
  /**
   * Frames rendered and kept.
   */
  frames: number;
}
/**
 * The canvas's view state.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "CanvasState".
 */
export interface CanvasState {
  /**
   * Whether the scale is the one that fits.
   */
  fit: boolean;
  /**
   * `checker`, `black`, `white` or `gray`.
   */
  ground: string;
  /**
   * Role tints on.
   */
  role_tints: boolean;
  /**
   * `select`, `hand` or `text`.
   */
  tool: string;
  /**
   * The scale the sheet is shown at: `"%100"`.
   */
  zoom: string;
}
/**
 * Two states on the sheet: an earlier one left of the curtain, the current one right of it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "CompareView".
 */
export interface CompareView {
  /**
   * A suggestion tried beside the current state (ADR 0098): its index; its head is right of
   * the curtain, the current state left.
   */
  branch?: number;
  /**
   * Once both are hashed: frames whose hash differs.
   */
  changed?: number;
  /**
   * The frames hashed of both states, and how many there are.
   */
  done: number;
  /**
   * The frame on the sheet: whether its hash is the same in both, once both are known.
   */
  frame_equal?: boolean;
  /**
   * The earlier state's name: a version's, or the last change's before.
   */
  label: string;
  /**
   * Where the curtain is, 0 (all current) to 1 (all earlier).
   */
  split: number;
  /**
   * The earlier state's hash, hex.
   */
  state: string;
  /**
   * Frames needed: every frame of both.
   */
  total: number;
  /**
   * Once both are hashed: frames with the same hash in both.
   */
  unchanged?: number;
  /**
   * A named version's: going back to it is offered.
   */
  version: boolean;
}
/**
 * The director as the panels see it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "DirectorView".
 */
export interface DirectorView {
  /**
   * The request on its way.
   */
  asking?: AskingView;
  /**
   * Counts the times the palette asked for the director's box: the panel shows its tab and
   * gives the box the keyboard when it changes.
   */
  focus: number;
  /**
   * Why the director cannot be asked in this build, if it cannot.
   */
  off?: string;
  /**
   * Where a request points now: the selected layer, the playhead's frame and scene.
   */
  place: PlaceView;
  /**
   * What the last answer said when it brought no suggestion.
   */
  said?: string;
  /**
   * The suggestions, newest first.
   */
  suggestions: SuggestionView[];
}
/**
 * A request on its way to the director.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "AskingView".
 */
export interface AskingView {
  /**
   * How long it has been, whole seconds.
   */
  seconds: number;
  /**
   * What was asked, in words.
   */
  words: string;
}
/**
 * Where a request points.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "PlaceView".
 */
export interface PlaceView {
  /**
   * The playhead's frame.
   */
  frame: number;
  /**
   * The selected layer.
   */
  layer?: string;
  /**
   * The scene the playhead is in, or `film`.
   */
  scene: string;
}
/**
 * A suggestion branch (ADR 0098).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "SuggestionView".
 */
export interface SuggestionView {
  /**
   * The other reading of an ambiguous request.
   */
  alternative: boolean;
  /**
   * The request it answers, for the brain's.
   */
  ask?: string;
  /**
   * Its changes, in order.
   */
  changes: ChangeView[];
  /**
   * What its request cost, for the brain's.
   */
  cost?: CostView;
  /**
   * Every change together against the current state, while it is tried.
   */
  frames: FramesView;
  /**
   * Its index: the commands name it by this.
   */
  index: number;
  /**
   * Why its changes do not hold together on the current state, if they do not.
   */
  refused?: string;
  /**
   * `critique` (a file beside the document) or `director` (the brain).
   */
  source: string;
  /**
   * `open`, `accepted`, `partial` or `rejected`.
   */
  status: string;
  /**
   * What it is.
   */
  title: string;
  /**
   * Beside the current state on the sheet now.
   */
  trying: boolean;
}
/**
 * One change of a suggestion: one record of its branch.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "ChangeView".
 */
export interface ChangeView {
  /**
   * The change alone against the current state, while the suggestion is tried.
   */
  frames: FramesView;
  /**
   * What it does.
   */
  label: string;
  /**
   * Taken, once the suggestion is decided.
   */
  taken: boolean;
}
/**
 * What a request cost: list prices, a measurement (no credit ledger yet, A8).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "CostView".
 */
export interface CostView {
  /**
   * Model calls.
   */
  calls: number;
  /**
   * The brain's time, seconds.
   */
  seconds: number;
  /**
   * Tokens in and out, the cache's included.
   */
  tokens: number;
  /**
   * US dollars.
   */
  usd: number;
}
/**
 * The open document as the panels show it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "DocumentView".
 */
export interface DocumentView {
  /**
   * The asset slots and whether their files were supplied.
   */
  assets: AssetView[];
  /**
   * The film node.
   */
  film: FilmView;
  /**
   * Every layer, in document order.
   */
  layers: LayerView[];
  /**
   * The file's name, for the title bar.
   */
  name: string;
  /**
   * The file's path.
   */
  path: string;
  /**
   * The scenes in time order; a film without scenes is one row of its own.
   */
  scenes: SceneView[];
  /**
   * The document's state hash (`spec/05` §1).
   */
  state_hash: string;
  /**
   * The document's tokens: what a token parameter or a motion's curve can be.
   */
  tokens: TokenView[];
}
/**
 * An asset slot and whether its file came with the document.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "AssetView".
 */
export interface AssetView {
  /**
   * The content hash the document names, if any.
   */
  hash?: string;
  /**
   * The slot id.
   */
  id: string;
  /**
   * `vector`, `font`, …
   */
  kind: string;
  /**
   * The slot's note.
   */
  note: string;
  /**
   * Whether a file with that hash was supplied.
   */
  supplied: boolean;
}
/**
 * The film node (`spec/02` §1.1) and its solved range.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "FilmView".
 */
export interface FilmView {
  /**
   * The whole length as a timecode.
   */
  duration: string;
  /**
   * One past the last frame.
   */
  end_frame: number;
  /**
   * The first frame.
   */
  first_frame: number;
  /**
   * The master frame rate.
   */
  fps: Fps;
  /**
   * `feature` or `brand`.
   */
  genre: string;
  /**
   * Canvas height in design pixels.
   */
  height_px: number;
  /**
   * The film's language tag.
   */
  language: string;
  /**
   * The narrative contract.
   */
  narrative_contract: string;
  /**
   * The beat grid, if the film has one.
   */
  tempo?: TempoView;
  /**
   * Canvas width in design pixels.
   */
  width_px: number;
}
/**
 * A frame rate `num/den`, in lowest terms; `den` is 1 or 1001.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "Fps".
 */
export interface Fps {
  /**
   * Denominator.
   */
  den: number;
  /**
   * Numerator.
   */
  num: number;
}
/**
 * The beat grid (`spec/02` §1.1).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "TempoView".
 */
export interface TempoView {
  /**
   * Beats in a bar.
   */
  beats_per_bar: number;
  /**
   * Thousandths of a BPM.
   */
  bpm_milli: number;
  /**
   * The film time of a downbeat.
   */
  origin_ms: number;
}
/**
 * A layer and its document values, read only.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "LayerView".
 */
export interface LayerView {
  /**
   * One past its last frame.
   */
  end_frame: number;
  /**
   * The first frame the layer is on.
   */
  first_frame: number;
  /**
   * The node id.
   */
  id: string;
  /**
   * The motion intents.
   */
  motions: MotionView[];
  /**
   * Each parameter's schema from the primitive's contract: what the inspector may write.
   */
  params: {
    [k: string]: ParamView | undefined;
  };
  /**
   * The parent node.
   */
  parent: string;
  /**
   * The primitive at its version.
   */
  primitive: string;
  /**
   * The primitive's parameters, as the document writes them.
   */
  props: {
    [k: string]: PropValue | undefined;
  };
  /**
   * `text`, `shape`, `media` or `audio`: the panels' icon and the role tint.
   */
  role: string;
  /**
   * `read`, `texture` or `none`.
   */
  text_role: string;
  /**
   * The time size.
   */
  timing: TimingView;
}
/**
 * A motion intent of a layer.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "MotionView".
 */
export interface MotionView {
  /**
   * Why.
   */
  cause: string;
  /**
   * The curve token.
   */
  curve: string;
  /**
   * Its duration in milliseconds as written; a spring's is its T.
   */
  duration_ms?: number;
  /**
   * Its end frame.
   */
  end_frame: number;
  /**
   * `enter`, `exit` or another role.
   */
  role: string;
  /**
   * The primitive's motion slot.
   */
  slot: string;
  /**
   * The motion's first frame.
   */
  start_frame: number;
}
/**
 * A parameter's schema (`spec/02` §10.1), as the inspector reads it.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "ParamView".
 */
export interface ParamView {
  /**
   * `text`, `int`, `bool`, `enum`, `px`, `milli`, `mdeg`, `time`, `token`, `asset`, `node` or
   * `list`.
   */
  kind: string;
  /**
   * The greatest value, if bounded.
   */
  max?: number;
  /**
   * The least value, if bounded.
   */
  min?: number;
  /**
   * An enum's symbols; a token's choices: the document's tokens of the kinds it takes.
   */
  options: string[];
}
/**
 * A node's time size (`spec/02` §2).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "TimingView".
 */
export interface TimingView {
  /**
   * A fixed duration in milliseconds; absent for a beat duration or another mode.
   */
  duration_ms?: number;
  /**
   * `hug`, `fill` or `fixed`.
   */
  mode: string;
}
/**
 * A scene row of the sidebar.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "SceneView".
 */
export interface SceneView {
  /**
   * One past the last frame.
   */
  end_frame: number;
  /**
   * The first frame.
   */
  first_frame: number;
  /**
   * The node id; `film` for a film without scenes.
   */
  id: string;
  /**
   * Why the shot exists.
   */
  intent: string;
  /**
   * `"0:00 – 0:02"`.
   */
  span: string;
  /**
   * The scene's first frame as the engine rendered it, a PNG data URL; absent until
   * rendered.
   */
  thumbnail?: string;
}
/**
 * A token of the document.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "TokenView".
 */
export interface TokenView {
  /**
   * Its id.
   */
  id: string;
  /**
   * `spring`, `bezier`, `exp_in`, `linear`, `color`, `palette` or `type`.
   */
  kind: string;
}
/**
 * The selection, the history and the proof (ADR 0073).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "EditView".
 */
export interface EditView {
  /**
   * Whether an entry can be redone.
   */
  can_redo: boolean;
  /**
   * Whether an entry can be undone.
   */
  can_undo: boolean;
  /**
   * History entries that can be undone.
   */
  entries: number;
  /**
   * The proof of the last change.
   */
  proof: ProofView;
  /**
   * Where the log is kept: in memory or in a project package (ADR 0090).
   */
  save: SaveView;
  /**
   * The selected layer.
   */
  selected?: string;
  /**
   * Records in the branch's log.
   */
  seq: number;
  /**
   * The package's named versions, newest first (ADR 0094); none for a plain JSON document.
   */
  versions: VersionView[];
}
/**
 * A named version of the package (ADR 0090): a point of the log.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "VersionView".
 */
export interface VersionView {
  /**
   * Whether it is the current state.
   */
  current: boolean;
  /**
   * The name the user gave it.
   */
  name: string;
  /**
   * The last record it includes.
   */
  seq: number;
  /**
   * The state hash there, hex.
   */
  state: string;
}
/**
 * A finding or an open suggestion.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "FindingView".
 */
export interface FindingView {
  /**
   * The frame it points at.
   */
  frame: number;
  /**
   * `info`, `warning` or `error`.
   */
  level: string;
  /**
   * The rule code.
   */
  rule: string;
  /**
   * `director` or `lint`.
   */
  source: string;
  /**
   * What it says.
   */
  text: string;
}
/**
 * The playhead.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "PlaybackView".
 */
export interface PlaybackView {
  /**
   * `"0:03,8"`.
   */
  clock: string;
  /**
   * The frame the playhead is on (its target while it springs).
   */
  frame: number;
  /**
   * Whether the film plays.
   */
  playing: boolean;
  /**
   * `"00:03:18"`.
   */
  timecode: string;
}
/**
 * The frame on the canvas and the proof it is the engine's (FELSEFE, ilke 7).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "ShownFrame".
 */
export interface ShownFrame {
  /**
   * The frame number.
   */
  frame: number;
  /**
   * `Frame::hash`, hex.
   */
  hash: string;
  /**
   * The render record of the frame.
   */
  record: RecordView;
  /**
   * How long the engine took to render it, in milliseconds.
   */
  render_ms: number;
}
/**
 * The render record as the panels show it (`atelier_render::RenderRecord`).
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "RecordView".
 */
export interface RecordView {
  /**
   * The adapter.
   */
  adapter: string;
  /**
   * The GPU backend.
   */
  backend: string;
  /**
   * The JavaScript engine of code-backed primitives.
   */
  code: string;
  /**
   * The driver's version, or empty on Metal.
   */
  driver_info: string;
  /**
   * This engine.
   */
  engine: string;
  /**
   * The fonts the frame sets text in.
   */
  fonts: FontView[];
  /**
   * The OS release and build: Metal's driver.
   */
  os_build: string;
  /**
   * The still format.
   */
  output: string;
  /**
   * The shaper.
   */
  text: string;
  /**
   * The vector rasterizer.
   */
  vector: string;
  /**
   * The GPU API layer.
   */
  wgpu: string;
  /**
   * The compositor's working space.
   */
  working_space: string;
}
/**
 * A font the frame uses.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "FontView".
 */
export interface FontView {
  /**
   * The axis values.
   */
  axes: string;
  /**
   * The file's content hash.
   */
  hash: string;
}
/**
 * A point on the sheet the text tool was pressed at, film pixels.
 *
 * This interface was referenced by `DesktopBridge`'s JSON-Schema
 * via the `definition` "TextPoint".
 */
export interface TextPoint {
  /**
   * From the left edge.
   */
  x: number;
  /**
   * From the top edge.
   */
  y: number;
}
