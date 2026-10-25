// The animatic (docs/mimari.md §3.1: rough layout, real timing, chosen music) as the brain can make
// it today: an SVG sheet from the accepted document and its solved timeline. Every shot and layer
// is a bar at its solved times, every motion a darker window inside it, on the brief's beat grid;
// below, each shot's layout places its text where the document puts it. Pixels wait for the text
// motion channels (A3.3) and the music for A5; the timing is the engine's, not a sketch.

import type { Rational } from "@atelier/types";
import type { Timeline } from "./engine/core.ts";

interface Node {
  readonly kind: string;
  readonly parent?: string;
  readonly order?: string;
  readonly use?: string;
  readonly intent?: string;
  readonly props?: {
    readonly text?: { readonly text?: unknown };
    readonly x?: { readonly px?: unknown };
    readonly y?: { readonly px?: unknown };
    readonly align?: { readonly enum?: unknown };
  };
  readonly motions?: Record<string, unknown>;
  readonly tempo?: {
    readonly bpm_milli: number;
    readonly origin_ms: number;
    readonly beats_per_bar: number;
  };
  readonly canvas?: { readonly width_px: number; readonly height_px: number };
}

const WIDTH = 1600;
const LEFT = 220;
const ROW = 26;
const ms = (r: Rational | undefined): number => (r === undefined ? 0 : r.num / r.den);
/** `text` cut to about `width` pixels of 12 px type (6.5 px a character), with an ellipsis. */
const fit = (text: string, width: number): string => {
  const room = Math.max(0, Math.floor(width / 6.5));
  return text.length <= room ? text : `${text.slice(0, Math.max(0, room - 1))}…`;
};
const esc = (s: string): string =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** The animatic of a document (its canonical text) with its timeline. */
export function animatic(
  canonical: string,
  timeline: Extract<Timeline, { timeline: unknown }>,
): string {
  const doc = JSON.parse(canonical) as { nodes: Record<string, Node> };
  const anchors = timeline.timeline.anchors;
  const children = (parent: string): string[] =>
    Object.entries(doc.nodes)
      .filter(([, n]) => n.parent === parent)
      .sort(([, a], [, b]) => ((a.order ?? "") < (b.order ?? "") ? -1 : 1))
      .map(([id]) => id);
  const film = Object.entries(doc.nodes).find(([, n]) => n.kind === "film");
  if (film === undefined) {
    throw new Error("animatic: the document has no film node");
  }
  const [filmId, filmNode] = film;
  const end = ms(anchors[`${filmId}.end`]);
  const x = (t: number): number => LEFT + ((WIDTH - LEFT - 20) * t) / Math.max(end, 1);
  const rows: string[] = [];
  let y = 40;
  for (const shot of children(filmId)) {
    const s0 = ms(anchors[`${shot}.start`]);
    const s1 = ms(anchors[`${shot}.end`]);
    rows.push(
      `<rect x="${x(s0)}" y="${y}" width="${x(s1) - x(s0)}" height="${ROW - 6}" fill="var(--shot)"/>`,
      `<text x="12" y="${y + 15}" class="shot">${esc(shot)}</text>`,
      `<text x="${x(s0) + 6}" y="${y + 15}" class="intent">${esc(fit(doc.nodes[shot]?.intent ?? "", x(s1) - x(s0) - 12))}</text>`,
    );
    y += ROW;
    for (const layer of children(shot)) {
      const node = doc.nodes[layer];
      const l0 = ms(anchors[`${layer}.start`]);
      const l1 = ms(anchors[`${layer}.end`]);
      const text = node?.props?.text?.text;
      const label =
        typeof text === "string" ? `${layer} · ${text}` : `${layer} · ${node?.use ?? ""}`;
      rows.push(
        `<rect x="${x(l0)}" y="${y}" width="${Math.max(x(l1) - x(l0), 1)}" height="${ROW - 10}" fill="var(--layer)"/>`,
        `<text x="24" y="${y + 13}" class="layer">${esc(label.slice(0, 26))}</text>`,
      );
      for (const slot of Object.keys(node?.motions ?? {})) {
        const m0 = ms(anchors[`${layer}.${slot}.start`]);
        const m1 = ms(anchors[`${layer}.${slot}.end`]);
        rows.push(
          `<rect x="${x(m0)}" y="${y}" width="${Math.max(x(m1) - x(m0), 1)}" height="${ROW - 10}" fill="var(--motion)"><title>${esc(`${layer}.${slot} ${m0}–${m1} ms`)}</title></rect>`,
        );
      }
      y += ROW;
    }
    y += 8;
  }
  const grid: string[] = [];
  const tempo = filmNode.tempo;
  if (tempo !== undefined) {
    const beat = 60_000_000 / tempo.bpm_milli;
    for (let i = 0, t = tempo.origin_ms; t <= end; i += 1, t += beat) {
      const bar = i % tempo.beats_per_bar === 0;
      grid.push(
        `<line x1="${x(t)}" y1="30" x2="${x(t)}" y2="${y}" stroke="var(--grid)" stroke-width="${bar ? 1.5 : 0.5}"/>`,
      );
    }
  }
  for (let t = 0; t <= end; t += 1000) {
    grid.push(`<text x="${x(t)}" y="22" class="tick">${t / 1000} s</text>`);
  }
  const layouts = layoutRow(doc.nodes, children, filmId, filmNode, y + 20);
  const height = layouts.bottom + 20;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${WIDTH}" height="${height}" viewBox="0 0 ${WIDTH} ${height}">
<style>
  svg { --bg: #f4f2ee; --ink: #1d1c1a; --soft: #6f6b64; --shot: #d9d4cb; --layer: #e7e3dc; --motion: #8f877b; --grid: #c9c3b8; --frame: #ffffff; }
  text { font: 12px ui-sans-serif, system-ui, sans-serif; fill: var(--ink); }
  .intent, .tick, .layer { fill: var(--soft); }
  .shot { font-weight: 600; }
</style>
<rect width="100%" height="100%" fill="var(--bg)"/>
${grid.join("\n")}
${rows.join("\n")}
${layouts.svg}
</svg>
`;
}

/** Each shot's layout: the canvas scaled down, each text layer at its position and alignment. */
function layoutRow(
  nodes: Record<string, Node>,
  children: (parent: string) => string[],
  filmId: string,
  film: Node,
  top: number,
): { readonly svg: string; readonly bottom: number } {
  const canvas = film.canvas ?? { width_px: 1920, height_px: 1080 };
  const w = 300;
  const h = (w * canvas.height_px) / canvas.width_px;
  const k = w / canvas.width_px;
  const out: string[] = [];
  children(filmId).forEach((shot, i) => {
    const ox = 20 + i * (w + 20);
    out.push(
      `<rect x="${ox}" y="${top}" width="${w}" height="${h}" fill="var(--frame)" stroke="var(--grid)"/>`,
      `<text x="${ox}" y="${top - 6}" class="shot">${shot}</text>`,
    );
    for (const layer of children(shot)) {
      const props = nodes[layer]?.props ?? {};
      const text = props.text?.text;
      const px = props.x?.px;
      const py = props.y?.px;
      if (typeof text !== "string" || typeof px !== "number" || typeof py !== "number") {
        continue;
      }
      const align = props.align?.enum;
      const anchor = align === "center" ? "middle" : align === "end" ? "end" : "start";
      out.push(
        `<text x="${ox + px * k}" y="${top + py * k}" text-anchor="${anchor}" style="font-size:9px">${esc(text)}</text>`,
      );
    }
  });
  return { svg: out.join("\n"), bottom: top + h };
}
