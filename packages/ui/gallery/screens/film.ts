// One sample film shared by every screen, so every number on screen is consistent with the
// others (GRS-16, tasarim-sistemi.md §2 ilke 9). The brand, the project and the people are
// examples and the screens say so; the frames, times, beats and hashes are computed from here,
// never typed. The spring is the solver's spring (packages/tokens/src/spring.ts).
import { type SpringParams, springProgress } from "@atelier/tokens/spring";

export const FPS = 24;
/** 10 s. */
export const FRAMES = 240;
export const BPM = 120;
/** Frames per beat: 24 fps · 60 s / 120 bpm. */
export const BEAT = (FPS * 60) / BPM;

/** The film's own motion tokens (mimari.md §3.2); not the panels' tokens. */
export const FILM_SPRING = {
  smooth: { response: 0.5, bounce: 0 },
  snappy: { response: 0.5, bounce: 0.15 },
  bouncy: { response: 0.5, bounce: 0.3 },
} as const satisfies Record<string, SpringParams>;
export type FilmSpring = keyof typeof FILM_SPRING;

export type Role = "text" | "shape" | "media" | "audio";

export interface Scene {
  readonly id: string;
  readonly name: string;
  readonly from: number;
  readonly to: number;
}

/** A layer with one entry: it appears at `from` and settles over `entry` frames on `spring`. */
export interface Layer {
  readonly id: string;
  readonly name: string;
  readonly role: Role;
  readonly scene: string;
  readonly from: number;
  readonly to: number;
  readonly entry: number;
  readonly spring: FilmSpring;
  /** Rectangle in film pixels (1920 × 1080). */
  readonly rect: { readonly x: number; readonly y: number; readonly w: number; readonly h: number };
  /** The entry's travel in film pixels; text rises, shapes slide in from the right. */
  readonly travel: { readonly x: number; readonly y: number };
}

export interface Doc {
  readonly title: string;
  readonly version: number;
  /** Length in frames at {@link FPS}. */
  readonly frames: number;
  readonly scenes: readonly Scene[];
  readonly layers: readonly Layer[];
}

/** The example brand's palette: content, not chrome. It is the only color on the home screen. */
export const BRAND = {
  name: "Kuzey",
  note: "örnek marka",
  colors: [
    { name: "Lacivert", value: "#0e1726" },
    { name: "Krem", value: "#f3ead8" },
    { name: "Turuncu", value: "#ff6a3d" },
    { name: "Kurşun", value: "#5b6578" },
  ],
  fonts: [
    { family: "Fraunces", role: "başlık", license: "OFL 1.1, kayıtlı" },
    { family: "JetBrains Mono", role: "değer", license: "OFL 1.1, kayıtlı" },
  ],
  version: 3,
  lockedOn: "22 Ekim 2026",
} as const;

const [NAVY, CREAM, ORANGE, SLATE] = BRAND.colors.map((c) => c.value) as [
  string,
  string,
  string,
  string,
];
export const INK = { navy: NAVY, cream: CREAM, orange: ORANGE, slate: SLATE } as const;

export const DOC: Doc = {
  title: "Lansman filmi",
  version: 12,
  frames: FRAMES,
  scenes: [
    { id: "open", name: "Açılış", from: 0, to: 48 },
    { id: "product", name: "Ürün", from: 48, to: 144 },
    { id: "close", name: "Kapanış", from: 144, to: 240 },
  ],
  layers: [
    {
      id: "open-title",
      name: "Açılış başlığı",
      role: "text",
      scene: "open",
      from: 6,
      to: 48,
      entry: 18,
      spring: "smooth",
      rect: { x: 160, y: 460, w: 900, h: 120 },
      travel: { x: 0, y: 40 },
    },
    {
      id: "title",
      name: "Başlık",
      role: "text",
      scene: "product",
      from: 58,
      to: 144,
      entry: 18,
      spring: "smooth",
      rect: { x: 160, y: 240, w: 760, h: 200 },
      travel: { x: 0, y: 40 },
    },
    {
      id: "subtitle",
      name: "Alt başlık",
      role: "text",
      scene: "product",
      from: 72,
      to: 144,
      entry: 18,
      spring: "smooth",
      rect: { x: 160, y: 660, w: 520, h: 48 },
      travel: { x: 0, y: 24 },
    },
    {
      id: "card",
      name: "Ürün kartı",
      role: "shape",
      scene: "product",
      from: 58,
      to: 144,
      entry: 18,
      spring: "snappy",
      rect: { x: 1340, y: 240, w: 384, h: 480 },
      travel: { x: 160, y: 0 },
    },
    {
      id: "logo",
      name: "Logo",
      role: "media",
      scene: "close",
      from: 147,
      to: 240,
      entry: 18,
      spring: "snappy",
      rect: { x: 880, y: 380, w: 160, h: 160 },
      travel: { x: 0, y: 0 },
    },
    {
      id: "close-text",
      name: "Kapanış metni",
      role: "text",
      scene: "close",
      from: 168,
      to: 240,
      entry: 18,
      spring: "smooth",
      rect: { x: 760, y: 600, w: 400, h: 60 },
      travel: { x: 0, y: 24 },
    },
    {
      id: "music",
      name: "Müzik",
      role: "audio",
      scene: "film",
      from: 0,
      to: 240,
      entry: 0,
      spring: "smooth",
      rect: { x: 0, y: 0, w: 0, h: 0 },
      travel: { x: 0, y: 0 },
    },
  ],
};

/** A layer's state at a frame: visible, and how far its entry has settled (0 to 1). */
export interface LayerState {
  readonly visible: boolean;
  readonly progress: number;
  readonly dx: number;
  readonly dy: number;
  readonly opacity: number;
}

export function layerState(layer: Layer, frame: number): LayerState {
  if (frame < layer.from || frame >= layer.to) {
    return { visible: false, progress: 0, dx: 0, dy: 0, opacity: 0 };
  }
  const t = (frame - layer.from) / FPS;
  const progress =
    layer.entry === 0
      ? 1
      : frame - layer.from >= layer.entry
        ? 1
        : springProgress(FILM_SPRING[layer.spring], t);
  // Rounded to the film's own precision so a frame's state is a finite, printable value.
  const r = (v: number) => Math.round(v * 1000) / 1000;
  return {
    visible: true,
    progress: r(progress),
    dx: r((1 - progress) * layer.travel.x),
    dy: r((1 - progress) * layer.travel.y),
    opacity: r(
      Math.min(1, Math.max(0, (frame - layer.from + 1) / Math.max(1, Math.min(layer.entry, 8)))),
    ),
  };
}

/** FNV-1a over the frame's state, as 8 hex digits; the proof compares these. */
export function frameHash(doc: Doc, frame: number): string {
  let h = 0x811c9dc5;
  const put = (s: string) => {
    for (let i = 0; i < s.length; i += 1) {
      h ^= s.charCodeAt(i);
      h = Math.imul(h, 0x01000193) >>> 0;
    }
  };
  for (const layer of doc.layers) {
    const s = layerState(layer, frame);
    if (!s.visible) continue;
    put(
      `${layer.id}|${layer.rect.x}|${layer.rect.y}|${layer.rect.w}|${layer.rect.h}|${s.dx}|${s.dy}|${s.opacity};`,
    );
  }
  return h.toString(16).padStart(8, "0");
}

/** Frames whose hash differs between two versions of the document. */
export function changedFrames(before: Doc, after: Doc): number[] {
  const out: number[] = [];
  for (let f = 0; f < Math.max(before.frames, after.frames); f += 1) {
    if (frameHash(before, f) !== frameHash(after, f)) out.push(f);
  }
  return out;
}

/** A change the director proposes; applied to a document it gives a new one. */
export interface Op {
  readonly id: string;
  readonly label: string;
  readonly why: string;
  readonly apply: (doc: Doc) => Doc;
}

function moveEntry(doc: Doc, id: string, from: number): Doc {
  return {
    ...doc,
    layers: doc.layers.map((l) => (l.id === id ? { ...l, from } : l)),
  };
}

/** Delaying the card 120 ms is 3 frames at 24 fps; its end stays, so only the entry changes. */
export const DELAY_FRAMES = Math.round((0.12 * FPS) / 1);
const card = DOC.layers.find((l) => l.id === "card");
const logo = DOC.layers.find((l) => l.id === "logo");
if (!card || !logo) throw new Error("sample film is missing a layer");
export const CARD = card;
export const LOGO = logo;

/** The beat nearest a frame, in frames. */
export function nearestBeat(frame: number): number {
  return Math.round(frame / BEAT) * BEAT;
}

export const OPS: readonly Op[] = [
  {
    id: "delay-card",
    label: `Kartı ${DELAY_FRAMES} kare geciktir`,
    why: `${clock(CARD.from)}'te başlık ile kart aynı karede giriyor; göz önce başlığı okur.`,
    apply: (doc) => moveEntry(doc, "card", CARD.from + DELAY_FRAMES),
  },
  {
    id: "snap-logo",
    label: "Logoyu vuruşa yapıştır",
    why: `${clock(LOGO.from)}'de logo vuruştan ${msBetween(nearestBeat(LOGO.from), LOGO.from)} ms sonra giriyor.`,
    apply: (doc) => moveEntry(doc, "logo", nearestBeat(LOGO.from)),
  },
];

export function applyOps(doc: Doc, ops: readonly Op[]): Doc {
  return ops.reduce((d, op) => op.apply(d), doc);
}

/** Frames as a whole number of milliseconds. */
export function msBetween(a: number, b: number): number {
  return Math.round((Math.abs(b - a) / FPS) * 1000);
}

/** "0:02,4": seconds with one decimal, Turkish comma. */
export function clock(frame: number): string {
  const s = frame / FPS;
  const whole = Math.floor(s);
  const tenth = Math.floor((s - whole) * 10);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")},${tenth}`;
}

/** "00:03:18": minutes, seconds and frames, as the transport shows it. */
export function timecode(frame: number): string {
  const s = Math.floor(frame / FPS);
  const f = frame % FPS;
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(Math.floor(s / 60))}:${pad(s % 60)}:${pad(f)}`;
}

/** "0:00 – 0:02" for a scene. */
export function span(from: number, to: number): string {
  const t = (f: number) => {
    const s = Math.round(f / FPS);
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  };
  return `${t(from)} – ${t(to)}`;
}

export const credits = new Intl.NumberFormat("tr-TR");

/** The example account: a plan, what the month used, what a running job holds (urun-akisi.md §12). */
export const ACCOUNT = {
  plan: { name: "Stüdyo", monthly: 3000, renews: "1 Kasım 2026" },
  usage: [
    { id: "launch", film: "Lansman filmi", step: "Rota üretimi", credits: 40 },
    { id: "launch-animatic", film: "Lansman filmi", step: "Animatik", credits: 60 },
    { id: "launch-production", film: "Lansman filmi", step: "Üretim", credits: 620 },
    { id: "launch-edits", film: "Lansman filmi", step: "Yapay zekâlı düzenleme (2)", credits: 40 },
    { id: "launch-render", film: "Lansman filmi", step: "Final render, Web 1080p", credits: 60 },
    { id: "share-routes", film: "Paylaşım özelliği", step: "Rota üretimi", credits: 40 },
    { id: "share-animatic", film: "Paylaşım özelliği", step: "Animatik", credits: 40 },
    { id: "share-production", film: "Paylaşım özelliği", step: "Üretim", credits: 380 },
    { id: "share-render", film: "Paylaşım özelliği", step: "Final render, Web 1080p", credits: 40 },
    { id: "brand", film: "Marka kurulumu", step: "Hareket kişiliği önizlemeleri", credits: 120 },
    { id: "variants", film: "Lansman filmi", step: "Varyasyon paketi (3 türev)", credits: 320 },
  ],
  /** Held by the running Master 4K render until it finishes (urun-akisi.md §12, rezerv). */
  reserved: 180,
  team: [
    { name: "Tuna", color: 2 as const, role: "sahip" },
    { name: "Ece", color: 1 as const, role: "editör" },
    { name: "Deniz", color: 3 as const, role: "yorumcu" },
  ],
} as const;

export const USED = ACCOUNT.usage.reduce((sum, u) => sum + u.credits, 0);
export const BALANCE = ACCOUNT.plan.monthly - USED;
export const AVAILABLE = BALANCE - ACCOUNT.reserved;

/** Estimates shown before each paid step of the new-film flow; the brand's films so far set them. */
export const ESTIMATE = { routes: 40, animatic: 60, production: 620, render: 60 } as const;

export const PEOPLE = {
  tuna: ACCOUNT.team[0],
  ece: ACCOUNT.team[1],
  deniz: ACCOUNT.team[2],
} as const;

/** Export profiles (urun-akisi.md §10). Credits are the brand's last prices for this film. */
export const PROFILES = [
  { id: "web", name: "Web 1080p", detail: "H.264 · 1920 × 1080 · 24 fps", credits: 60 },
  {
    id: "master",
    name: "Master 4K ProRes",
    detail: "ProRes 422 HQ · 3840 × 2160 · 24 fps",
    credits: 180,
  },
  { id: "social", name: "Sosyal paket", detail: "9:16, 1:1 ve 16:9 · 1080p", credits: 150 },
] as const;

/** A second and a third example project, so the home screen's tiles are three different films. */
export const SHARE_DOC: Doc = {
  title: "Paylaşım özelliği",
  version: 4,
  frames: 30 * FPS,
  scenes: [
    { id: "hook", name: "Kanca", from: 0, to: 72 },
    { id: "flow", name: "Akış", from: 72, to: 600 },
    { id: "end", name: "Kapanış", from: 600, to: 720 },
  ],
  layers: [
    {
      id: "hook-title",
      name: "Kanca başlığı",
      role: "text",
      scene: "hook",
      from: 4,
      to: 72,
      entry: 18,
      spring: "smooth",
      rect: { x: 160, y: 420, w: 1100, h: 200 },
      travel: { x: 0, y: 40 },
    },
    {
      id: "panel",
      name: "Paylaşım paneli",
      role: "shape",
      scene: "flow",
      from: 84,
      to: 600,
      entry: 18,
      spring: "snappy",
      rect: { x: 560, y: 180, w: 800, h: 720 },
      travel: { x: 0, y: 120 },
    },
    {
      id: "end-logo",
      name: "Logo",
      role: "media",
      scene: "end",
      from: 600,
      to: 720,
      entry: 18,
      spring: "snappy",
      rect: { x: 880, y: 460, w: 160, h: 160 },
      travel: { x: 0, y: 0 },
    },
    {
      id: "share-music",
      name: "Müzik",
      role: "audio",
      scene: "film",
      from: 0,
      to: 720,
      entry: 0,
      spring: "smooth",
      rect: { x: 0, y: 0, w: 0, h: 0 },
      travel: { x: 0, y: 0 },
    },
  ],
};

export const WELCOME_DOC: Doc = {
  title: "Karşılama akışı",
  version: 1,
  frames: 15 * FPS,
  scenes: [
    { id: "w-open", name: "Açılış", from: 0, to: 60 },
    { id: "w-steps", name: "Adımlar", from: 60, to: 300 },
    { id: "w-end", name: "Kapanış", from: 300, to: 360 },
  ],
  layers: [
    {
      id: "w-mark",
      name: "Marka işareti",
      role: "media",
      scene: "w-open",
      from: 0,
      to: 60,
      entry: 18,
      spring: "smooth",
      rect: { x: 880, y: 460, w: 160, h: 160 },
      travel: { x: 0, y: 0 },
    },
    {
      id: "w-step-1",
      name: "Adım kartı 1",
      role: "shape",
      scene: "w-steps",
      from: 66,
      to: 300,
      entry: 18,
      spring: "snappy",
      rect: { x: 220, y: 300, w: 440, h: 480 },
      travel: { x: 160, y: 0 },
    },
    {
      id: "w-step-2",
      name: "Adım kartı 2",
      role: "shape",
      scene: "w-steps",
      from: 90,
      to: 300,
      entry: 18,
      spring: "snappy",
      rect: { x: 740, y: 300, w: 440, h: 480 },
      travel: { x: 160, y: 0 },
    },
    {
      id: "w-step-3",
      name: "Adım kartı 3",
      role: "shape",
      scene: "w-steps",
      from: 114,
      to: 300,
      entry: 18,
      spring: "snappy",
      rect: { x: 1260, y: 300, w: 440, h: 480 },
      travel: { x: 160, y: 0 },
    },
    {
      id: "w-text",
      name: "Kapanış metni",
      role: "text",
      scene: "w-end",
      from: 306,
      to: 360,
      entry: 18,
      spring: "smooth",
      rect: { x: 560, y: 480, w: 800, h: 120 },
      travel: { x: 0, y: 32 },
    },
  ],
};

/** A project as the home screen lists it. */
export interface Project {
  readonly id: string;
  readonly doc: Doc;
  /** The frame the tile shows. */
  readonly poster: number;
  readonly edited: string;
  /** The film's quality state, said in words (urun-akisi.md §4, B5 rozetleri). */
  readonly state: { readonly label: string; readonly level?: "ok" | "warn" | "error" };
}

export const PROJECTS: readonly Project[] = [
  {
    id: "launch",
    doc: DOC,
    poster: 100,
    edited: "bugün, 17:42",
    state: { label: "L3 geçti", level: "ok" },
  },
  {
    id: "share",
    doc: SHARE_DOC,
    poster: 200,
    edited: "bugün, 11:05",
    state: { label: "üretimde · 4 / 7 çekim" },
  },
  {
    id: "welcome",
    doc: WELCOME_DOC,
    poster: 150,
    edited: "22 Ekim",
    state: { label: "animatik" },
  },
];

/** The library's primitives: the engine's own set (crates/atelier-motion/primitives). */
export const PRIMITIVES = [
  {
    id: "burst@1",
    name: "burst",
    about: "Bir anı işaretleyen ince ışın demeti; vuruş başına bir kez",
  },
  { id: "grain_gradient@1", name: "grain gradient", about: "Grenli, ölçülmüş gradyan zemin" },
  { id: "iris@1", name: "iris", about: "Dairesel açılış ve kapanış maskesi" },
  { id: "mark@1", name: "mark", about: "Logonun oturması; marka işaretinin girişi" },
  { id: "solid@1", name: "solid", about: "Düz zemin ve renk geçişi" },
  { id: "text@1", name: "text", about: "Okunma süresine bağlı metin girişi" },
  {
    id: "word_swap@1",
    name: "word swap",
    about: "Cümlede bir kelimenin çözülüp yenisinin netleşmesi",
  },
] as const;

/** The user's own references, as the library shows them: the technique is taken, never the identity. */
export const REFERENCES = [
  { id: "0001", name: "Ürün açıklayıcı, A çıtası", meta: "67,2 sn · açık zemin · 20 çekim" },
  { id: "0007", name: "Lansman filmi, A çıtası", meta: "89,4 sn · açık zemin · 16 çekim" },
] as const;
