// The timeline stand-in: a canvas the engine will own in A7 (ADR 0043). Here it carries two of
// the feel prototypes: scrubbing with the playhead following the pointer on `motion.drag`, and
// the director moment (tasarim-sistemi.md §3.3). Markers open cards; names and clips select.
import { type KeyboardEvent, type PointerEvent, useRef, useState } from "react";
import { useSpringFollower } from "../../src/index";
import {
  drawTimeline,
  geometry,
  type Hit,
  hitTest,
  type RulerMarker,
  readPalette,
  type TimelineState,
  xToFrame,
} from "./draw";
import { clock, type Doc, FPS, type Layer, timecode } from "./film";
import { mark } from "./latency";
import { useCanvas } from "./shell";

export interface TimelineProps {
  readonly doc: Doc;
  readonly tracks: readonly Layer[];
  readonly selected: string | null;
  /** The playhead, possibly between frames while it follows the pointer. */
  readonly frame: number;
  readonly onScrub: (target: number, immediate: boolean) => void;
  readonly onScrubStart: () => void;
  readonly onSelectLayer: (id: string) => void;
  readonly onMarker: (marker: RulerMarker, x: number) => void;
  readonly onTogglePlay: () => void;
  readonly markers: readonly RulerMarker[];
  readonly band: TimelineState["band"];
  readonly think: TimelineState["think"];
  readonly moving: TimelineState["moving"];
  readonly roleTints: boolean;
}

export function Timeline(props: TimelineProps) {
  const [hovered, setHovered] = useState<string | null>(null);
  const scrubbing = useRef(false);
  const state: TimelineState = {
    doc: props.doc,
    tracks: props.tracks,
    selected: props.selected,
    hovered,
    frame: props.frame,
    markers: props.markers,
    band: props.band,
    think: props.think,
    moving: props.moving,
    roleTints: props.roleTints,
  };
  const ref = useCanvas(
    (ctx, w, h) => {
      const canvas = ref.current;
      if (!canvas) return;
      drawTimeline(ctx, geometry(w, h, props.doc.frames), state, readPalette(canvas));
    },
    [state, props.doc.frames],
  );

  const hit = (e: PointerEvent<HTMLCanvasElement>): { hit: Hit; x: number; y: number } => {
    const rect = e.currentTarget.getBoundingClientRect();
    // The stage may be scaled; map client pixels back to the canvas's CSS pixels.
    const x = ((e.clientX - rect.left) / rect.width) * e.currentTarget.clientWidth;
    const y = ((e.clientY - rect.top) / rect.height) * e.currentTarget.clientHeight;
    const g = geometry(e.currentTarget.clientWidth, e.currentTarget.clientHeight, props.doc.frames);
    return { hit: hitTest(g, state, x, y), x, y };
  };
  const frameAt = (e: PointerEvent<HTMLCanvasElement>, x: number) =>
    xToFrame(
      geometry(e.currentTarget.clientWidth, e.currentTarget.clientHeight, props.doc.frames),
      x,
    );

  const onPointerDown = (e: PointerEvent<HTMLCanvasElement>) => {
    if (e.button !== 0) return;
    const { hit: h, x } = hit(e);
    e.currentTarget.focus();
    switch (h.kind) {
      case "marker": {
        const m = props.markers.find((k) => k.id === h.id);
        if (m) {
          mark("zaman çizelgesi: işaret kartı", e);
          props.onMarker(m, x);
        }
        return;
      }
      case "name":
      case "clip":
        mark("zaman çizelgesi: katman seç", e);
        props.onSelectLayer(h.layer);
        return;
      case "ruler":
      case "lane":
        scrubbing.current = true;
        e.currentTarget.setPointerCapture(e.pointerId);
        props.onScrubStart();
        props.onScrub(frameAt(e, x), false);
        return;
      default:
        return;
    }
  };
  const onPointerMove = (e: PointerEvent<HTMLCanvasElement>) => {
    const { hit: h, x } = hit(e);
    if (scrubbing.current) {
      props.onScrub(frameAt(e, x), false);
      return;
    }
    setHovered(h.kind === "name" || h.kind === "clip" ? h.layer : null);
  };
  const onPointerUp = (e: PointerEvent<HTMLCanvasElement>) => {
    if (!scrubbing.current) return;
    scrubbing.current = false;
    e.currentTarget.releasePointerCapture(e.pointerId);
  };
  const onKeyDown = (e: KeyboardEvent<HTMLCanvasElement>) => {
    const step = e.shiftKey ? 10 : 1;
    const at = Math.round(props.frame);
    switch (e.key) {
      case "ArrowLeft":
        e.preventDefault();
        props.onScrub(Math.max(0, at - step), true);
        return;
      case "ArrowRight":
        e.preventDefault();
        props.onScrub(Math.min(props.doc.frames, at + step), true);
        return;
      case "Home":
        e.preventDefault();
        props.onScrub(0, true);
        return;
      case "End":
        e.preventDefault();
        props.onScrub(props.doc.frames, true);
        return;
      case " ":
        e.preventDefault();
        props.onTogglePlay();
        return;
      default:
    }
  };

  const at = Math.round(props.frame);
  return (
    <canvas
      ref={ref}
      className="s-timeline"
      role="slider"
      tabIndex={0}
      aria-label="Zaman çizelgesi, oynatma kafası"
      aria-valuemin={0}
      aria-valuemax={props.doc.frames}
      aria-valuenow={at}
      aria-valuetext={`${timecode(at)}, ${clock(at)}; ${props.tracks.length} iz`}
      data-probe="zaman-cizelgesi"
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
      onPointerLeave={() => setHovered(null)}
      onKeyDown={onKeyDown}
    />
  );
}

/** The playhead's two values: where the pointer or the clock put it, and where it is drawn. */
export function usePlayhead(initial: number) {
  const [shown, setShown] = useState(initial);
  const target = useRef(initial);
  const follower = useSpringFollower(setShown);
  return {
    shown,
    /** Starts following from the drawn position (a new scrub). */
    start() {
      follower.reset(shown);
    },
    /** Moves the target; the drawn playhead springs after it unless `immediate`. */
    to(frame: number, immediate: boolean) {
      target.current = frame;
      follower.to(frame, immediate || follower.reduced);
    },
    /** The clock's step while playing: no spring, the frame is the frame. */
    set(frame: number) {
      target.current = frame;
      follower.reset(frame);
      setShown(frame);
    },
    target,
  };
}

export const SECOND = FPS;
