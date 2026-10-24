// Canvas 2D stand-ins for what the engine draws in the app: the film frame on the canvas sheet
// and the timeline's ruler, beats, clips, keyframes, playhead, markers, change band and thinking
// line (tasarim-sistemi.md §12, ADR 0043). Same tokens, same icons.json, same spring; A7
// replaces this file with wgpu drawing. Nothing in it is a product surface.
import { motion, opacity, size, space } from "@atelier/tokens";
import { springProgress } from "@atelier/tokens/spring";
import icons from "../../icons.json";
import { BEAT, clock, type Doc, FILM_SPRING, FPS, INK, type Layer, layerState } from "./film";

/** The theme's colors and fonts, read once from the token CSS variables on the stage. */
export interface Palette {
  readonly frame: string;
  readonly raised: string;
  readonly text: string;
  readonly textSecondary: string;
  readonly textTertiary: string;
  readonly line: string;
  readonly hover: string;
  readonly selected: string;
  readonly ring: string;
  readonly clip: string;
  readonly clipSelected: string;
  readonly keyframe: string;
  readonly beat: string;
  readonly waveform: string;
  readonly aiStart: string;
  readonly aiEnd: string;
  readonly warn: string;
  readonly onPerson: string;
  readonly person: readonly string[];
  readonly role: Readonly<Record<Layer["role"], string>>;
  readonly selectionLine: string;
  readonly selectionHalo: string;
  readonly selectionText: string;
  readonly fontCaption: string;
  readonly fontBody: string;
  readonly fontLabel: string;
  readonly fontPlayhead: string;
}

/** Canvas takes the shorthand without a line height. */
const canvasFont = (font: string) => font.replace(/\s*\/\s*[\d.]+px/, "").trim();

export function readPalette(el: Element): Palette {
  const css = getComputedStyle(el);
  const v = (name: string) => css.getPropertyValue(name).trim();
  return {
    frame: v("--color-frame"),
    raised: v("--color-raised"),
    text: v("--color-text"),
    textSecondary: v("--color-text-secondary"),
    textTertiary: v("--color-text-tertiary"),
    line: v("--color-line"),
    hover: v("--color-hover"),
    selected: v("--color-selected"),
    ring: v("--color-ring"),
    clip: v("--color-clip"),
    clipSelected: v("--color-clip-selected"),
    keyframe: v("--color-keyframe"),
    beat: v("--color-beat"),
    waveform: v("--color-waveform"),
    aiStart: v("--color-ai-start"),
    aiEnd: v("--color-ai-end"),
    warn: v("--color-warn"),
    onPerson: v("--color-on-person"),
    person: [1, 2, 3, 4, 5, 6].map((n) => v(`--color-person-${n}`)),
    role: {
      text: v("--color-role-text"),
      shape: v("--color-role-shape"),
      media: v("--color-role-media"),
      audio: v("--color-role-audio"),
    },
    selectionLine: v("--color-selection-line"),
    selectionHalo: v("--color-selection-halo"),
    selectionText: v("--color-selection-text"),
    fontCaption: canvasFont(v("--type-caption")),
    fontBody: canvasFont(v("--type-body")),
    fontLabel: canvasFont(v("--type-label")),
    fontPlayhead: canvasFont(v("--type-playhead")),
  };
}

/** Sizes a canvas to its box at the device pixel ratio and returns a context in CSS pixels. */
export function prepare(canvas: HTMLCanvasElement): CanvasRenderingContext2D | null {
  const w = canvas.clientWidth;
  const h = canvas.clientHeight;
  const dpr = window.devicePixelRatio || 1;
  if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) return null;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, w, h);
  return ctx;
}

function roundRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, Math.min(r, w / 2, h / 2));
}

/* ---------- the film ---------- */

const FILM_W = 1920;
const FILM_H = 1080;
const FILM_SERIF = "Georgia, 'Times New Roman', serif";

/** Where the film sits inside a box of `w` × `h`, letterboxed at 16:9. */
export function filmBox(w: number, h: number) {
  const s = Math.min(w / FILM_W, h / FILM_H);
  const fw = FILM_W * s;
  const fh = FILM_H * s;
  return { x: (w - fw) / 2, y: (h - fh) / 2, w: fw, h: fh, s };
}

function textLines(layer: Layer): readonly string[] {
  switch (layer.id) {
    case "open-title":
    case "hook-title":
      return ["Kuzey"];
    case "title":
      return ["Her kare", "kanıtla gelir."];
    case "subtitle":
      return ["Örnek kare · örnek marka"];
    case "close-text":
    case "w-text":
      return ["kuzey"];
    default:
      return [layer.name];
  }
}

export interface FilmOptions {
  readonly selected?: string | null;
  /** Draws the selection and handles the engine would draw (§12.1). */
  readonly showSelection?: boolean;
}

/** One frame of the film, letterboxed into the canvas, in the brand's own colors. */
export function drawFilm(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  doc: Doc,
  frame: number,
  palette: Palette,
  options: FilmOptions = {},
) {
  const box = filmBox(w, h);
  const s = box.s;
  ctx.save();
  ctx.translate(box.x, box.y);
  ctx.fillStyle = INK.navy;
  ctx.fillRect(0, 0, box.w, box.h);
  ctx.beginPath();
  ctx.rect(0, 0, box.w, box.h);
  ctx.clip();

  for (const layer of doc.layers) {
    if (layer.role === "audio") continue;
    const st = layerState(layer, frame);
    if (!st.visible) continue;
    const x = (layer.rect.x + st.dx) * s;
    const y = (layer.rect.y + st.dy) * s;
    const lw = layer.rect.w * s;
    const lh = layer.rect.h * s;
    ctx.save();
    ctx.globalAlpha = st.opacity;
    if (layer.role === "text") {
      const lines = textLines(layer);
      const px = Math.max(8, (lh / lines.length) * 0.78);
      ctx.fillStyle = layer.id === "subtitle" ? INK.slate : INK.cream;
      ctx.font = `${layer.id === "subtitle" ? 400 : 600} ${px}px ${FILM_SERIF}`;
      ctx.textBaseline = "alphabetic";
      lines.forEach((line, i) => {
        ctx.fillText(line, x, y + px * (i + 0.95));
      });
    } else if (layer.role === "shape") {
      roundRect(ctx, x, y, lw, lh, 20 * s);
      ctx.fillStyle = INK.orange;
      ctx.fill();
      roundRect(ctx, x + lw * 0.14, y + lh * 0.79, lw * 0.72, lh * 0.08, 999);
      ctx.fillStyle = INK.cream;
      ctx.fill();
    } else {
      ctx.beginPath();
      ctx.arc(x + lw / 2, y + lh / 2, (lw / 2) * (0.6 + 0.4 * st.progress), 0, Math.PI * 2);
      ctx.fillStyle = INK.cream;
      ctx.fill();
      ctx.beginPath();
      ctx.arc(x + lw / 2, y + lh / 2, lw * 0.12, 0, Math.PI * 2);
      ctx.fillStyle = INK.navy;
      ctx.fill();
    }
    ctx.restore();
  }
  ctx.restore();

  if (options.showSelection && options.selected) {
    const layer = doc.layers.find((l) => l.id === options.selected);
    const st = layer ? layerState(layer, frame) : null;
    if (layer && st?.visible) {
      drawSelection(
        ctx,
        box.x + (layer.rect.x + st.dx) * s,
        box.y + (layer.rect.y + st.dy) * s,
        layer.rect.w * s,
        layer.rect.h * s,
        `${layer.rect.w} × ${layer.rect.h}`,
        palette,
      );
    }
  }
}

/** The canvas selection (§12.1): `space.xs` outside the object, white line, dark halo, handles. */
function drawSelection(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  tag: string,
  p: Palette,
) {
  const pad = space.xs;
  const sx = x - pad;
  const sy = y - pad;
  const sw = w + 2 * pad;
  const sh = h + 2 * pad;
  ctx.save();
  ctx.lineWidth = size.hairline;
  ctx.strokeStyle = p.selectionHalo;
  ctx.strokeRect(sx - 1.5, sy - 1.5, sw + 3, sh + 3);
  ctx.strokeStyle = p.selectionLine;
  ctx.strokeRect(sx - 0.5, sy - 0.5, sw + 1, sh + 1);
  const hs = size.handle;
  for (const [hx, hy] of [
    [sx, sy],
    [sx + sw, sy],
    [sx, sy + sh],
    [sx + sw, sy + sh],
  ] as const) {
    ctx.fillStyle = p.selectionLine;
    ctx.fillRect(hx - hs / 2, hy - hs / 2, hs, hs);
    ctx.strokeStyle = p.selectionHalo;
    ctx.strokeRect(hx - hs / 2 + 0.5, hy - hs / 2 + 0.5, hs - 1, hs - 1);
  }
  ctx.font = p.fontPlayhead;
  ctx.textBaseline = "middle";
  const tw = ctx.measureText(tag).width + 2 * space.xs;
  const th = 14 + 2 * space["2xs"];
  const tx = sx + sw / 2 - tw / 2;
  const ty = sy + sh + space.s;
  roundRect(ctx, tx, ty, tw, th, 4);
  ctx.fillStyle = p.selectionLine;
  ctx.fill();
  ctx.strokeStyle = p.selectionHalo;
  ctx.stroke();
  ctx.fillStyle = p.selectionText;
  ctx.textAlign = "center";
  ctx.fillText(tag, tx + tw / 2, ty + th / 2 + 0.5);
  ctx.restore();
}

/* ---------- the timeline ---------- */

/** A mark on the ruler (§12.2): the director, a warning, or a comment by a person. */
export type RulerMarker =
  | {
      readonly id: string;
      readonly kind: "director";
      readonly frame: number;
      readonly working?: boolean;
    }
  | { readonly id: string; readonly kind: "warning"; readonly frame: number }
  | {
      readonly id: string;
      readonly kind: "comment";
      readonly frame: number;
      readonly initial: string;
      readonly color: number;
    };

export interface TimelineState {
  readonly doc: Doc;
  readonly tracks: readonly Layer[];
  readonly selected: string | null;
  readonly hovered: string | null;
  /** May be fractional while the playhead follows the pointer. */
  readonly frame: number;
  readonly markers: readonly RulerMarker[];
  /** Changed frame ranges after an applied suggestion; `glow` is the aurora, `neutral` the proof. */
  readonly band?:
    | {
        readonly ranges: readonly { readonly from: number; readonly to: number }[];
        readonly state: "glow" | "neutral";
      }
    | undefined;
  /** The director's thinking line: how far it has crossed (0 to 1) and how visible it is. */
  readonly think?: { readonly progress: number; readonly opacity: number } | undefined;
  /** Clips on their way to a new start: drawn offset (in frames) from their document position. */
  readonly moving?: Readonly<Record<string, number>> | undefined;
  readonly roleTints: boolean;
}

export interface TimelineGeometry {
  readonly width: number;
  readonly height: number;
  readonly nameWidth: number;
  readonly laneX: number;
  readonly laneWidth: number;
  readonly rulerHeight: number;
  readonly trackHeight: number;
  readonly frames: number;
}

export function geometry(width: number, height: number, frames: number): TimelineGeometry {
  const laneX = size.sidebar;
  return {
    width,
    height,
    nameWidth: size.sidebar,
    laneX,
    laneWidth: Math.max(1, width - laneX - space.m),
    rulerHeight: size.ruler,
    trackHeight: size.track,
    frames,
  };
}

export const frameToX = (g: TimelineGeometry, frame: number) =>
  g.laneX + (frame / g.frames) * g.laneWidth;
export const xToFrame = (g: TimelineGeometry, x: number) =>
  Math.min(g.frames, Math.max(0, ((x - g.laneX) / g.laneWidth) * g.frames));

interface IconData {
  readonly d: readonly string[];
  readonly filled?: boolean;
  readonly stroke?: number;
}
const ICONS = icons as unknown as Readonly<Record<string, IconData>>;
const paths = new Map<string, Path2D[]>();
function iconPaths(name: string): Path2D[] {
  let list = paths.get(name);
  if (!list) {
    list = (ICONS[name]?.d ?? []).map((d) => new Path2D(d));
    paths.set(name, list);
  }
  return list;
}

/** Draws an icon from icons.json at `px` wide, like the Icon component (stroke 1.5 on 16). */
export function drawIcon(
  ctx: CanvasRenderingContext2D,
  name: string,
  x: number,
  y: number,
  px: number,
  color: string,
) {
  const icon = ICONS[name];
  if (!icon) return;
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(px / 16, px / 16);
  ctx.lineWidth = icon.stroke ?? size.iconStroke;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  for (const path of iconPaths(name)) {
    if (icon.filled) ctx.fill(path);
    ctx.stroke(path);
  }
  ctx.restore();
}

/** Deterministic waveform amplitude per bar: the same bars every frame (no clock, no random). */
function amplitude(i: number): number {
  const t = i * 0.37;
  return (
    0.25 +
    0.75 * Math.abs(Math.sin(t) * 0.6 + Math.sin(t * 2.3 + 1) * 0.3 + Math.sin(t * 5.1) * 0.1)
  );
}

/** Everything under the transport bar: ruler, markers, band, tracks, playhead, thinking line. */
export function drawTimeline(
  ctx: CanvasRenderingContext2D,
  g: TimelineGeometry,
  st: TimelineState,
  p: Palette,
) {
  const { rulerHeight: rh, trackHeight: th } = g;
  const tracksTop = rh;
  const tracksBottom = rh + st.tracks.length * th;

  // Beat grid behind the tracks.
  ctx.fillStyle = p.beat;
  for (let b = 0; b <= g.frames; b += BEAT) {
    ctx.fillRect(Math.round(frameToX(g, b)), tracksTop, size.hairline, tracksBottom - tracksTop);
  }

  // Ruler: a tick each second, its label above.
  ctx.font = p.fontCaption;
  ctx.textAlign = "center";
  ctx.textBaseline = "alphabetic";
  for (let s = 0; s * FPS <= g.frames; s += 1) {
    const x = Math.round(frameToX(g, s * FPS));
    ctx.fillStyle = p.line;
    ctx.fillRect(x, rh - space.xs, size.hairline, space.xs);
    ctx.fillStyle = p.textTertiary;
    ctx.fillText(`0:${String(s).padStart(2, "0")}`, x + 0.5, rh - space.xs - space["2xs"] - 2);
  }

  // Change band (after a suggestion): aurora while it glows, then the neutral proof.
  if (st.band) {
    for (const range of st.band.ranges) {
      const x0 = frameToX(g, range.from);
      const x1 = frameToX(g, range.to);
      ctx.save();
      roundRect(ctx, x0, space["2xs"], x1 - x0, rh - 2 * space["2xs"], 6);
      if (st.band.state === "glow") {
        const grad = ctx.createLinearGradient(x0, 0, x1, 0);
        grad.addColorStop(0, p.aiStart);
        grad.addColorStop(1, p.aiEnd);
        ctx.globalAlpha = opacity.bandGlow;
        ctx.fillStyle = grad;
      } else {
        ctx.fillStyle = p.selected;
      }
      ctx.fill();
      ctx.restore();
    }
  }

  // Tracks.
  st.tracks.forEach((layer, i) => {
    const y = tracksTop + i * th;
    const on = layer.id === st.selected;
    if (on || layer.id === st.hovered) {
      ctx.fillStyle = p.hover;
      ctx.fillRect(0, y, g.width, th);
    }
    drawIcon(
      ctx,
      layer.role,
      space.l,
      y + (th - size.icon) / 2,
      size.icon,
      on ? p.text : p.textTertiary,
    );
    ctx.font = p.fontBody;
    ctx.textAlign = "left";
    ctx.textBaseline = "middle";
    ctx.fillStyle = on ? p.text : p.textSecondary;
    ctx.fillText(
      layer.name,
      space.l + size.icon + space.s,
      y + th / 2 + 0.5,
      g.nameWidth - space.l * 2 - size.icon - space.s,
    );

    const offset = st.moving?.[layer.id] ?? 0;
    const from = layer.from + offset;
    const cx0 = frameToX(g, from);
    const cx1 = frameToX(g, layer.to);
    if (layer.role === "audio") {
      ctx.save();
      roundRect(ctx, cx0, y + space.xs, cx1 - cx0, th - 2 * space.xs, 6);
      ctx.fillStyle = st.roleTints ? p.role.audio : p.clip;
      ctx.fill();
      ctx.clip();
      ctx.fillStyle = st.roleTints ? p.text : p.waveform;
      if (st.roleTints) ctx.globalAlpha = 0.3;
      const step = size.waveBar + space["2xs"];
      const mid = y + th / 2;
      const half = (th - 2 * space.xs) / 2 - space["2xs"];
      for (let bx = cx0, i = 0; bx < cx1; bx += step, i += 1) {
        const a = amplitude(i) * half;
        ctx.fillRect(bx, mid - a, size.waveBar, 2 * a);
      }
      ctx.restore();
    } else {
      roundRect(ctx, cx0, y + space.xs, cx1 - cx0, th - 2 * space.xs, 6);
      ctx.fillStyle = on ? p.clipSelected : st.roleTints ? p.role[layer.role] : p.clip;
      ctx.fill();
      if (on) {
        ctx.save();
        ctx.lineWidth = size.hairline;
        ctx.strokeStyle = p.ring;
        roundRect(ctx, cx0 + 0.5, y + space.xs + 0.5, cx1 - cx0 - 1, th - 2 * space.xs - 1, 5.5);
        ctx.stroke();
        // The entry curve, sampled from the layer's own spring over its entry frames.
        const ex1 = frameToX(g, from + layer.entry);
        const top = y + space.xs + space["2xs"];
        const bottom = y + th - space.xs - space["2xs"];
        ctx.beginPath();
        const spring = FILM_SPRING[layer.spring];
        for (let k = 0; k <= 24; k += 1) {
          const t = (layer.entry / FPS) * (k / 24);
          const v = springProgress(spring, t);
          const px = cx0 + (ex1 - cx0) * (k / 24);
          const py = bottom - (bottom - top) * v;
          if (k === 0) ctx.moveTo(px, py);
          else ctx.lineTo(px, py);
        }
        ctx.lineTo(cx1 - space["2xs"], top);
        ctx.lineWidth = size.iconStroke;
        ctx.strokeStyle = p.textSecondary;
        ctx.stroke();
        ctx.restore();
      }
      // Keyframes: the entry's start and end.
      const kfs = layer.entry > 0 ? [from, from + layer.entry] : [from];
      kfs.forEach((kf, k) => {
        const kx = frameToX(g, kf);
        const ky = y + th / 2;
        ctx.save();
        ctx.translate(kx, ky);
        ctx.rotate(Math.PI / 4);
        const d = size.keyframe;
        if (on && k === 0) {
          ctx.fillStyle = p.frame;
          ctx.fillRect(
            -d / 2 - size.ring,
            -d / 2 - size.ring,
            d + 2 * size.ring,
            d + 2 * size.ring,
          );
          ctx.fillStyle = p.text;
        } else {
          ctx.fillStyle = p.keyframe;
        }
        ctx.fillRect(-d / 2, -d / 2, d, d);
        ctx.restore();
      });
    }
  });

  // Track separators are implicit (same plane); the ruler ends with a hairline.
  ctx.fillStyle = p.line;
  ctx.fillRect(g.laneX, rh - size.hairline, g.laneWidth, size.hairline);

  // Markers on the ruler, covering the label under them with a frame-colored disc.
  for (const m of st.markers) {
    const mx = frameToX(g, m.frame);
    const my = rh / 2;
    ctx.beginPath();
    ctx.arc(mx, my, size.marker / 2, 0, Math.PI * 2);
    ctx.fillStyle =
      m.kind === "comment" ? (p.person[m.color - 1] ?? p.person[0] ?? p.text) : p.frame;
    ctx.fill();
    const ip = size.marker - space.xs;
    if (m.kind === "director") {
      if (m.working) {
        const grad = ctx.createLinearGradient(mx - ip / 2, my - ip / 2, mx + ip / 2, my + ip / 2);
        grad.addColorStop(0, p.aiStart);
        grad.addColorStop(1, p.aiEnd);
        ctx.save();
        ctx.translate(mx - ip / 2, my - ip / 2);
        ctx.scale(ip / 16, ip / 16);
        ctx.fillStyle = grad;
        ctx.strokeStyle = grad;
        ctx.lineWidth = 0.92;
        for (const path of iconPaths("sparkle")) {
          ctx.fill(path);
          ctx.stroke(path);
        }
        ctx.restore();
      } else {
        drawIcon(ctx, "sparkle", mx - ip / 2, my - ip / 2, ip, p.text);
      }
    } else if (m.kind === "warning") {
      drawIcon(ctx, "warning", mx - ip / 2, my - ip / 2, ip, p.warn);
    } else {
      ctx.font = canvasFont(p.fontCaption).replace(/^\d+/, "600");
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillStyle = p.onPerson;
      ctx.fillText(m.initial, mx, my + 0.5);
    }
  }

  // Playhead: a hairline from the ruler's bottom to the last track, the time above it.
  const px = Math.round(frameToX(g, st.frame)) + 0.5;
  ctx.fillStyle = p.text;
  ctx.fillRect(px - 0.5, rh, size.hairline, tracksBottom - rh);
  const label = clock(Math.round(st.frame));
  ctx.font = p.fontPlayhead;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  const lw = ctx.measureText(label).width + 2 * space.xs;
  const lh = 14 + 2 * space["2xs"];
  const lx = Math.min(g.width - lw - space.xs, Math.max(g.laneX, px - lw / 2));
  const ly = rh - lh - space["2xs"];
  roundRect(ctx, lx, ly, lw, lh, 4);
  ctx.fillStyle = p.text;
  ctx.fill();
  ctx.fillStyle = p.frame;
  ctx.fillText(label, lx + lw / 2, ly + lh / 2 + 0.5);

  // The thinking line along the top edge, name column to the right edge.
  if (st.think && st.think.opacity > 0) {
    ctx.save();
    ctx.globalAlpha = st.think.opacity;
    const grad = ctx.createLinearGradient(g.laneX, 0, g.width, 0);
    grad.addColorStop(0, p.aiStart);
    grad.addColorStop(1, p.aiEnd);
    ctx.fillStyle = grad;
    ctx.fillRect(g.laneX, 0, (g.width - g.laneX) * st.think.progress, size.thinkLine);
    ctx.restore();
  }
}

/** What is under a point on the timeline canvas. */
export type Hit =
  | { readonly kind: "marker"; readonly id: string }
  | { readonly kind: "ruler" }
  | { readonly kind: "name"; readonly layer: string }
  | { readonly kind: "clip"; readonly layer: string }
  | { readonly kind: "lane" }
  | { readonly kind: "none" };

export function hitTest(g: TimelineGeometry, st: TimelineState, x: number, y: number): Hit {
  if (y < g.rulerHeight) {
    for (const m of st.markers) {
      // The visible mark is 16 px; the target is the ruler's full height and 24 px wide.
      if (Math.abs(x - frameToX(g, m.frame)) <= size.row / 2 - 2)
        return { kind: "marker", id: m.id };
    }
    return x >= g.laneX ? { kind: "ruler" } : { kind: "none" };
  }
  const row = Math.floor((y - g.rulerHeight) / g.trackHeight);
  const layer = st.tracks[row];
  if (!layer) return { kind: "none" };
  if (x < g.laneX) return { kind: "name", layer: layer.id };
  const offset = st.moving?.[layer.id] ?? 0;
  if (x >= frameToX(g, layer.from + offset) && x <= frameToX(g, layer.to)) {
    return { kind: "clip", layer: layer.id };
  }
  return { kind: "lane" };
}

/* ---------- moving previews ---------- */

/** A 5 s looping preview of a route or a motion personality: the brand's mark and a card. */
export function drawPreview(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  seconds: number,
  variant: "calm" | "bold" | "playful" | "reverse",
) {
  const t = seconds % 5;
  ctx.fillStyle = INK.navy;
  ctx.fillRect(0, 0, w, h);
  const spring =
    variant === "calm"
      ? FILM_SPRING.smooth
      : variant === "playful"
        ? FILM_SPRING.bouncy
        : FILM_SPRING.snappy;
  const enter = (start: number, travel: number) => {
    const p = t < start ? 0 : springProgress(spring, t - start);
    return { p, d: (1 - p) * travel };
  };
  // Beat one: the mark. Beat two: the card. Beat five: everything leaves on a hard cut (loop).
  const first = variant === "reverse" ? "card" : "mark";
  const mark = enter(first === "mark" ? 0.2 : 1.4, variant === "bold" ? 0 : h * 0.12);
  const card = enter(first === "card" ? 0.2 : 1.4, w * 0.18);
  ctx.save();
  ctx.globalAlpha = Math.min(1, mark.p * 2);
  ctx.beginPath();
  ctx.arc(w * 0.3, h * 0.5 + mark.d, h * 0.14 * (0.7 + 0.3 * mark.p), 0, Math.PI * 2);
  ctx.fillStyle = INK.cream;
  ctx.fill();
  ctx.restore();
  ctx.save();
  ctx.globalAlpha = Math.min(1, card.p * 2);
  roundRect(ctx, w * 0.55 + card.d, h * 0.22, w * 0.26, h * 0.56, h * 0.04);
  ctx.fillStyle = INK.orange;
  ctx.fill();
  ctx.restore();
  if (variant === "bold" && t > 3.2) {
    // Editorial: a hard cut to a full-bleed word.
    ctx.fillStyle = INK.cream;
    ctx.fillRect(0, 0, w, h);
    ctx.fillStyle = INK.navy;
    ctx.font = `600 ${h * 0.28}px ${FILM_SERIF}`;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText("Kuzey", w / 2, h / 2 + h * 0.02);
  }
}

/** Progress of a UI spring token after `ms`, for the director moment's clip move. */
export function uiSpring(token: "move" | "quick" | "exit", ms: number): number {
  const s = motion[token];
  return springProgress({ response: s.response, bounce: s.bounce }, ms / 1000);
}

/** A CSS cubic-bezier easing as a function of progress, for the thinking line (`motion.think`). */
export function bezier([x1, y1, x2, y2]: readonly [number, number, number, number]) {
  const cx = 3 * x1;
  const bx = 3 * (x2 - x1) - cx;
  const ax = 1 - cx - bx;
  const cy = 3 * y1;
  const by = 3 * (y2 - y1) - cy;
  const ay = 1 - cy - by;
  const sx = (u: number) => ((ax * u + bx) * u + cx) * u;
  const sy = (u: number) => ((ay * u + by) * u + cy) * u;
  return (x: number) => {
    if (x <= 0) return 0;
    if (x >= 1) return 1;
    let lo = 0;
    let hi = 1;
    let u = x;
    for (let i = 0; i < 40; i += 1) {
      if (sx(u) < x) lo = u;
      else hi = u;
      u = (lo + hi) / 2;
    }
    return sy(u);
  };
}
