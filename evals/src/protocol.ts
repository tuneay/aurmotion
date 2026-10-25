// The judge protocol's run (ADR 0053 §1–§3, ADR 0103 §4): what each judge is asked, in which
// order, and how the answers come back. A comparison is between two arms (a champion and a
// challenger, a reference and our rewrite); the judge never learns which is which:
//   - the pair's id is opaque (a seeded hash), so it names no arm, brief or version;
//   - which arm is the pair's `a` is drawn per pair, so `a` and `b` carry no meaning;
//   - every pair is asked in both orders, in two rounds: round 1 asks each pair once in a drawn
//     order, round 2 asks the other order, each round shuffled per judge, so the two answers on
//     one pair are never next to each other;
//   - a human answers on a ballot that shows the brief and the two clips as first and second,
//     under an opaque ask id; the key that maps answers back stays with the protocol.
// What a clip shows a judge is a `ClipView`: hashes of its sheet and clip and its measured spec,
// nothing of its author (`directives/calibration` builds it and refuses a plan or a critique).

import { outcome, type PairOutcome, view } from "@atelier/directives/calibration";
import type {
  CalibrationPair,
  ClipView,
  Id,
  JudgeView,
  Order,
  Preference,
  Verdict,
} from "@atelier/types/agent";
import { sha256 } from "./canonical.ts";
import type { Film } from "./film.ts";
import { mulberry32, shuffle } from "./random.ts";

/** One clip in a comparison, with what only the protocol may know. */
export interface Entrant {
  /** The arm it belongs to: `v1`, `v2`, `reference`, `golden`… Never shown. */
  readonly arm: string;
  readonly view: ClipView;
  /** The author's material, kept beside the view and never put in it. */
  readonly author?: string;
  readonly script?: string;
}

/** Two clips of one brief to compare. */
export interface Comparison {
  /** Its readable id, never shown: `b03-seed2`. */
  readonly id: string;
  readonly brief: string;
  /** Comparisons in one cluster are not independent (the same brief and seed judged by several
   * judges): the interval resamples clusters (`tournament.ts`). */
  readonly cluster: string;
  readonly entrants: readonly [Entrant, Entrant];
}

/** A judge of the panel. */
export interface Judge {
  /** `opus-5-5`, `panel-1`… */
  readonly id: string;
  readonly kind: "model" | "human";
  /** A model judge's model id; its family is the id's first word (ADR 0053 §3). */
  readonly model?: string;
}

/** A comparison as the judges see it: an opaque id and its two entrants as `a` and `b`. */
export interface BlindPair {
  readonly pair: Id;
  readonly comparison: string;
  readonly brief: string;
  readonly a: Entrant;
  readonly b: Entrant;
}

/** One question to one judge. */
export interface Ask {
  /** Opaque: it names neither the pair nor the order. */
  readonly ask: string;
  readonly judge: string;
  readonly pair: Id;
  readonly order: Order;
  readonly round: 1 | 2;
}

/** The session: the blind pairs, every judge's asks in the order asked. The key is the blind
 * pairs' arms; it is written to a separate file from the ballots. */
export interface Session {
  readonly seed: number;
  readonly pairs: readonly BlindPair[];
  readonly asks: readonly Ask[];
}

function opaque(seed: number, ...words: readonly string[]): string {
  return sha256(`${seed}:${words.join(":")}`).slice(0, 12);
}

/** Plans a session: opaque pair ids, a drawn `a`/`b` per pair, two rounds per judge. */
export function plan(
  comparisons: readonly Comparison[],
  judges: readonly Judge[],
  seed: number,
): Session {
  const random = mulberry32(seed);
  const pairs: BlindPair[] = [...comparisons]
    .sort((x, y) => x.id.localeCompare(y.id))
    .map((c) => {
      const swap = random() < 0.5;
      const [first, second] = c.entrants;
      return {
        pair: `p-${opaque(seed, "pair", c.id)}`,
        comparison: c.id,
        brief: c.brief,
        a: swap ? second : first,
        b: swap ? first : second,
      };
    });
  const asks: Ask[] = [];
  for (const judge of [...judges].sort((x, y) => x.id.localeCompare(y.id))) {
    const firstOrder = new Map(pairs.map((p) => [p.pair, random() < 0.5 ? "ab" : "ba"] as const));
    for (const round of [1, 2] as const) {
      for (const p of shuffle(pairs, random)) {
        const drawn = firstOrder.get(p.pair) ?? "ab";
        const order: Order = round === 1 ? drawn : drawn === "ab" ? "ba" : "ab";
        asks.push({
          ask: opaque(seed, "ask", judge.id, p.pair, order),
          judge: judge.id,
          pair: p.pair,
          order,
          round,
        });
      }
    }
  }
  return { seed, pairs, asks };
}

/** A blind pair as `directives/calibration`'s package, so its `view` (which refuses a clip whose
 * spec is a plan or a critique) builds what the judge sees. `view` reads the id, the brief and
 * the two clip views; the windows and sources are placeholders it does not read. */
function asCalibration(p: BlindPair): Parameters<typeof view>[0] {
  const window = { start_ms: 0, end_ms: 1 };
  const pair: CalibrationPair = {
    id: p.pair,
    origin: "own",
    moment: "opening",
    brief: p.brief,
    a: { source: { own: { document: p.a.view.clip, render: p.a.view.clip } }, ...window },
    b: { source: { own: { document: p.b.view.clip, render: p.b.view.clip } }, ...window },
    status: "ready",
  };
  return { pair, a: { view: p.a.view }, b: { view: p.b.view } };
}

/** What one ask shows a model judge: the calibration harness's blind view. */
export function judgeView(session: Session, ask: Ask): JudgeView {
  const p = session.pairs.find((x) => x.pair === ask.pair);
  if (p === undefined) {
    throw new Error(`${ask.ask}: no pair ${ask.pair}`);
  }
  return view(asCalibration(p), ask.order);
}

/** A human's ballot: the asks in order, each with the brief and two clips, answers empty. */
export interface Ballot {
  readonly judge: string;
  readonly instructions: string;
  readonly items: readonly BallotItem[];
}

/** One question of a ballot. */
export interface BallotItem {
  readonly ask: string;
  readonly round: 1 | 2;
  readonly brief: string;
  readonly first: ClipView;
  readonly second: ClipView;
  /** `first`, `second` or `tie`; null until answered. */
  readonly preferred: "first" | "second" | "tie" | null;
  /** Why, as a critique in words: time, element, measure, suggestion (ADR 0053 §4). */
  readonly because: string;
}

/** The primary question of the protocol (beyin incelemesi §7), asked of every judge. */
export const QUESTION =
  "Hangisi brief'in istediği filmi anlatıyor ve bir motion designer'ın elinden çıkmış gibi? " +
  "İkisini de emsalin aynı türden anıyla yan yana izle. Cevap: first, second ya da tie " +
  "(tie eşit demektir, emin değilim değil). Gerekçeyi zaman, eleman, ölçüm ve öneriyle yaz.";

/** A judge's ballot. */
export function ballot(session: Session, judge: string): Ballot {
  const items = session.asks
    .filter((a) => a.judge === judge)
    .map((a) => {
      const v = judgeView(session, a);
      return {
        ask: a.ask,
        round: a.round,
        brief: v.brief,
        first: v.first,
        second: v.second,
        preferred: null,
        because: "",
      };
    });
  return { judge, instructions: QUESTION, items };
}

/** A ballot's answers as verdicts, mapped back to the pairs' `a` and `b`. An unanswered item is
 * an error: a ballot is read whole or not at all. */
export function readBallot(session: Session, filled: Ballot, by: string): readonly Verdict[] {
  const asks = new Map(session.asks.map((a) => [a.ask, a]));
  return filled.items.map((item) => {
    const ask = asks.get(item.ask);
    if (ask === undefined || ask.judge !== filled.judge) {
      throw new Error(`${item.ask}: not an ask of ${filled.judge}`);
    }
    if (item.preferred === null) {
      throw new Error(`${filled.judge} ${item.ask}: unanswered`);
    }
    const preferred: Preference =
      item.preferred === "tie"
        ? "tie"
        : (item.preferred === "first") === (ask.order === "ab")
          ? "a"
          : "b";
    return {
      by,
      model: `human-${filled.judge}`,
      pair: ask.pair,
      order: ask.order,
      preferred,
      dimensions: [],
    };
  });
}

/** Every judge's outcome per pair, both orders combined (a disagreement is a tie). */
export function outcomes(
  verdicts: readonly Verdict[],
): ReadonlyMap<string, readonly PairOutcome[]> {
  const byJudge = new Map<string, Map<Id, { ab?: Verdict; ba?: Verdict }>>();
  for (const v of verdicts) {
    const pairs = byJudge.get(v.model) ?? new Map<Id, { ab?: Verdict; ba?: Verdict }>();
    const both = pairs.get(v.pair) ?? {};
    if (both[v.order] !== undefined) {
      throw new Error(`${v.model} answered ${v.pair} ${v.order} twice`);
    }
    pairs.set(v.pair, { ...both, [v.order]: v });
    byJudge.set(v.model, pairs);
  }
  const out = new Map<string, PairOutcome[]>();
  for (const [judge, pairs] of [...byJudge].sort(([x], [y]) => x.localeCompare(y))) {
    const list: PairOutcome[] = [];
    for (const [pair, both] of [...pairs].sort(([x], [y]) => x.localeCompare(y))) {
      if (both.ab === undefined || both.ba === undefined) {
        throw new Error(`${judge} answered ${pair} in one order only`);
      }
      list.push(outcome(both.ab, both.ba));
    }
    out.set(judge, list);
  }
  return out;
}

/** The arms' results: one comparison per judge and pair that is not a tie. */
export interface ArmResult {
  readonly winner: string;
  readonly loser: string;
  readonly cluster: string;
  readonly judge: string;
}

/** Maps outcomes back to the arms through the session's key. */
export function armResults(
  session: Session,
  byJudge: ReadonlyMap<string, readonly PairOutcome[]>,
  comparisons: readonly Comparison[],
): { readonly results: readonly ArmResult[]; readonly ties: number } {
  const pairs = new Map(session.pairs.map((p) => [p.pair, p]));
  const clusters = new Map(comparisons.map((c) => [c.id, c.cluster]));
  const results: ArmResult[] = [];
  let ties = 0;
  for (const [judge, list] of byJudge) {
    for (const o of list) {
      const p = pairs.get(o.pair);
      if (p === undefined) {
        throw new Error(`${o.pair}: not a pair of the session`);
      }
      if (o.preferred === "tie") {
        ties += 1;
        continue;
      }
      const [winner, loser] = o.preferred === "a" ? [p.a, p.b] : [p.b, p.a];
      results.push({
        winner: winner.arm,
        loser: loser.arm,
        cluster: clusters.get(p.comparison) ?? p.comparison,
        judge,
      });
    }
  }
  return { results, ties };
}

/** The frames of a film's contact sheet (ADR 0100 §3): every motion's start, middle and end and
 * both sides of every cut, as frame numbers in the film's range, without repeats. */
export function sheetFrames(film: Film): readonly number[] {
  const [first, end] = film.frames;
  // A frame index from a time; the epsilon absorbs a rational's last bit, never a frame.
  const floor = (t: number) => Math.floor(t / film.frame_ms + 1e-6);
  const ceil = (t: number) => Math.ceil(t / film.frame_ms - 1e-6);
  const at = new Set<number>();
  for (const shot of film.shots) {
    at.add(ceil(shot.start_ms));
    at.add(ceil(shot.end_ms) - 1);
    for (const e of shot.elements) {
      for (const m of [...e.enter, ...e.moves, ...e.exit]) {
        at.add(floor(m.start_ms));
        at.add(floor((m.start_ms + m.end_ms) / 2));
        at.add(Math.min(ceil(m.end_ms), end) - 1);
      }
    }
  }
  return [...at].filter((f) => f >= first && f < end).sort((x, y) => x - y);
}

/** The sheet's tile and the section's scale: a tile is 480 px wide (the golden examples' strips,
 * `docs/altin-ornekler/_tools/strips.sh`); the section is one frame at 1:2, because a smaller
 * scale erases fine pattern (brain review §8.3, ADR 0100 §3). */
export const SHEET = { tile_width_px: 480, section_scale: "1:2" } as const;

/** The content hash of a sheet of our film: its frames and their engine hashes, not its PNG's
 * bytes, so it is the same wherever the frames are the same. */
export function sheetHash(frames: readonly number[], hashes: (frame: number) => string): string {
  return sha256(JSON.stringify({ sheet: SHEET, frames: frames.map((f) => [f, hashes(f)]) }));
}

/** The content hash of a clip of our film: the render document and every frame's hash. */
export function clipHash(
  document: string,
  range: readonly [number, number],
  hashes: readonly string[],
): string {
  return sha256(JSON.stringify({ document, frames: range, hashes }));
}
