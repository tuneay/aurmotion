// The panels' side of the bridge (ADR 0067): they subscribe to the projection and the layout
// the shell emits, and act only through typed commands. The types are generated from the Rust
// ones in apps/desktop/src-tauri (ADR 0016); nothing here is typed by hand.
import type { Command, Focus, Layout, Projection } from "@atelier/types/desktop";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { limiter } from "./keys";
import { sent } from "./latency";

/** The event carrying the projection; the same string as `bridge::PROJECTION_EVENT`. */
const PROJECTION = "projection";
/** The event carrying the layout; the same string as `bridge::LAYOUT_EVENT`. */
const LAYOUT = "layout";
/** The command invoke; the same string as `bridge::COMMAND`. */
const COMMAND = "command";
/** The event giving the keyboard back to the panel; the same string as `bridge::FOCUS_EVENT`. */
const FOCUS = "focus";

/** Ten reports a second at most. */
const reporting = limiter(10, 1000);

/**
 * Sends the panel's error to the shell's telemetry log, so a blank panel has a reason on
 * record. Never through `send` and never rethrown: a report that cannot be delivered is
 * dropped, so a failing bridge cannot feed its own error back in a loop.
 */
function report(what: string): void {
  if (!reporting(performance.now())) return;
  const command: Command = { kind: "report", what: what.slice(0, 500), width: 0, height: 0 };
  invoke(COMMAND, { command }).catch(() => undefined);
}

/** Sends a command to the shell. The projection that follows is the answer. */
export function send(command: Command): void {
  sent(command);
  invoke(COMMAND, { command }).catch((e: unknown) => report(`${command.kind}: ${String(e)}`));
}

/** The panel's errors go to the shell's telemetry log. */
export function reportErrors(): void {
  window.addEventListener("error", (e) => report(`error: ${e.message}`));
  window.addEventListener("unhandledrejection", (e) => report(`rejection: ${String(e.reason)}`));
}

/** Calls `f` each time the keyboard leaves the surface for the panel; returns the unsubscribe. */
export function onFocusBack(f: (back: boolean) => void): () => void {
  let active = true;
  const off = listen<Focus>(FOCUS, (e) => {
    if (active) f(e.payload.back);
  });
  return () => {
    active = false;
    void off.then((unlisten) => unlisten());
  };
}

/** The shell's projection as React state; the empty projection until the first event. */
export function useProjection(): Projection {
  const [projection, setProjection] = useState<Projection>(EMPTY);
  useEffect(() => {
    let active = true;
    const off = listen<Projection>(PROJECTION, (e) => {
      if (active) setProjection(e.payload);
    });
    return () => {
      active = false;
      void off.then((unlisten) => unlisten());
    };
  }, []);
  return projection;
}

/**
 * The window's visible size as React state (ADR 0019, rule 2): the web view is the screen's
 * size, so the page lays itself out to this width and height, not to the viewport's.
 */
export function useLayout(): Layout {
  const [layout, setLayout] = useState<Layout>({
    width: window.innerWidth,
    visible_height: window.innerHeight,
    scale: window.devicePixelRatio,
    lights_width: 0,
    sidebar: true,
    inspector: true,
  });
  useEffect(() => {
    let active = true;
    const off = listen<Layout>(LAYOUT, (e) => {
      if (!active) return;
      setLayout(e.payload);
      // The first animation frame at the new height: how far the panel trails the window.
      requestAnimationFrame(() => {
        send({
          kind: "report",
          what: "raf",
          width: e.payload.width,
          height: e.payload.visible_height,
        });
      });
    });
    // The shell's first layout and projection went out before this page listened: ask again.
    void off.then(() => send({ kind: "ready" }));
    return () => {
      active = false;
      void off.then((unlisten) => unlisten());
    };
  }, []);
  return layout;
}

const EMPTY: Projection = {
  playback: { playing: false, frame: 0, timecode: "00:00:00", clock: "0:00,0" },
  cached: { frames: 0, bytes: 0 },
  edit: {
    can_undo: false,
    can_redo: false,
    entries: 0,
    seq: 0,
    proof: { state: "none" },
    save: { state: "none" },
    versions: [],
  },
  canvas: { ground: "black", tool: "select", zoom: "%100", fit: true, role_tints: true },
  findings: [],
  account: { state: "unconfigured" },
  report: { state: "none" },
  director: { place: { frame: 0, scene: "film" }, suggestions: [], focus: 0 },
};
