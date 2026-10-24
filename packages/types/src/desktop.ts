// Generated from the Rust types in apps/desktop/src-tauri (ADR 0016, ADR 0067). Do not edit;
// run scripts/check.sh types.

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
 * The bridge's root, for the schema only: every type the panels and the shell share.
 */
export interface DesktopBridge {
  command: Command;
  layout: Layout;
  projection: Projection;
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
   * The right edge of the window's standard buttons (close, minimize, zoom) in points, as the
   * window reports it; the title bar's leading content starts after it.
   */
  lights_width: number;
  /**
   * The display's scale.
   */
  scale: number;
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
   * Scenes whose frames are being rendered: how many are cached of how many.
   */
  cached: CacheView;
  /**
   * The open document, if any.
   */
  document?: DocumentView;
  /**
   * What last went wrong, for the status bar; cleared by the next command that succeeds.
   */
  error?: string;
  /**
   * The playhead and whether the film plays.
   */
  playback: PlaybackView;
  /**
   * The frame on the canvas, with its proof.
   */
  shown?: ShownFrame;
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
   * `read`, `texture` or `none`.
   */
  text_role: string;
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
   * `enter`, `exit` or another role.
   */
  role: string;
  /**
   * The primitive's motion slot.
   */
  slot: string;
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
