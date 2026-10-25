// Every file evals derives (ADR 0103 §7): the golden set's manifest and readings, the ratchet's
// diff of the recorded challenger, the portfolio, the secondary measures, the plan's reading and
// the two dry runs. Each is a canonical function of committed inputs; `scripts/verify.ts` builds
// them twice and compares both builds with the committed files (determinism and staleness).

import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { PairOutcome } from "@atelier/directives/calibration";
import { crossFamily, flipRate } from "@atelier/directives/calibration";
import type { Id, Preference, Verdict } from "@atelier/types/agent";
import { canonical } from "./canonical.ts";
import { decideChampion } from "./champion.ts";
import { dryRunWorld, fakeJudges, gateWorld, panelVote, planJudges, SIMULATED } from "./dryrun.ts";
import { fakeVerdict, fillBallot } from "./fake.ts";
import { type DocumentView, type Film, readFilm, type Telemetry } from "./film.ts";
import { gate } from "./gate.ts";
import {
  type FrameHashes,
  type GoldenPair,
  loadPair,
  manifest,
  pairIds,
  REPO_ROOT,
} from "./golden.ts";
import { type AbPlan, readPlan } from "./plan.ts";
import {
  type BrandKit,
  countDefaults,
  type Entry,
  guard,
  signature,
  similarity,
} from "./portfolio.ts";
import {
  armResults,
  type Ballot,
  ballot,
  clipHash,
  judgeView,
  outcomes,
  plan as planSession,
  readBallot,
  type Session,
  sheetFrames,
  sheetHash,
} from "./protocol.ts";
import { features, type ReferenceMeasures, ratchetDiff } from "./ratchet.ts";
import { secondary } from "./secondary.ts";
import { tournament } from "./tournament.ts";

const EVALS = join(REPO_ROOT, "evals");
const json = <T>(path: string): T => JSON.parse(readFileSync(join(EVALS, path), "utf8")) as T;

/** A measured film on disk: its document and telemetry. */
function film(dir: string): { readonly document: DocumentView; readonly film: Film } {
  const document = json<DocumentView>(`${dir}/document.json`);
  return { document, film: readFilm(document, json<Telemetry>(`${dir}/telemetry.json`)) };
}

/** The portfolio's films: the golden set's and the fixtures'. */
function portfolio(): readonly (Entry & { readonly kit: BrandKit })[] {
  const aurmotion: BrandKit = {
    brand: "aurmotion",
    // Hanken Grotesk, the wordmark's face (docs/tasarim-sistemi.md §1.3, ADR 0023).
    fonts: ["cd9f2c1750ab4ce6ec421198723606eab73756a193766bffd7dfd9fb5b5faad8"],
    // ADR 0023's colours: ground, surface, bright and the two accents (#54fc93 is also the
    // product's `ai-start`). The golden films' pure black and white are not among them.
    colors: ["#020202", "#0a0a0a", "#fafafa", "#1be5ee", "#54fc93"],
    signatures: [],
  };
  // film-1's brief gave its own kit: Fraunces, no fixed colours (experiment/a4.2/brief.json);
  // the font's hash is the one the measurement bound to its file.
  const film1Doc = json<DocumentView>("fixtures/film-1/document.json");
  const film1: BrandKit = {
    brand: "aurmotion",
    fonts: Object.values(film1Doc.assets)
      .filter((a) => a.kind === "font" && a.hash !== undefined)
      .map((a) => a.hash ?? ""),
    colors: [],
    signatures: [],
  };
  const entries = [
    { id: "golden/0007-launch-titles", dir: "golden/0007-launch-titles", kit: aurmotion },
    { id: "golden/0008-closing-lockup", dir: "golden/0008-closing-lockup", kit: aurmotion },
    { id: "golden/designer-feature-film", dir: "golden/designer-feature-film", kit: aurmotion },
    { id: "fixture/challenger-0007", dir: "fixtures/challenger-0007", kit: aurmotion },
    { id: "fixture/film-1", dir: "fixtures/film-1", kit: film1 },
  ];
  return entries.map((e) => ({ id: e.id, brand: e.kit.brand, kit: e.kit, ...film(e.dir) }));
}

function goldenReport(): unknown {
  const pairs: unknown[] = [];
  for (const id of pairIds()) {
    const pair: GoldenPair = loadPair(id);
    if (pair.status !== "ready" || pair.ours === undefined) {
      pairs.push({ id, status: pair.status });
      continue;
    }
    const f = film(`golden/${id}`);
    const frames = json<FrameHashes>(`golden/${id}/frames.json`);
    const hashOf = (n: number) => frames.hashes[n - frames.frames[0]] ?? "";
    const sheet = sheetFrames(f.film);
    const own = features(f.film);
    const reference =
      pair.reference === undefined
        ? undefined
        : json<ReferenceMeasures>(`golden/${id}/reference.json`);
    const self = ratchetDiff(id, own, reference, own, f.film.frame_ms);
    pairs.push({
      id,
      status: pair.status,
      clip: clipHash(pair.ours.render_document, frames.frames, frames.hashes),
      contact_sheet: { frames: sheet, hash: sheetHash(sheet, hashOf) },
      features: own,
      reference_coverage:
        reference === undefined
          ? null
          : {
              measures: Object.keys(reference.measures).length,
              matched: Object.keys(reference.measures).filter((k) => k in own).length,
              unmatched: reference.unmatched.length,
              golden_gap: self.lines
                .filter((l) => l.reference !== undefined && l.golden !== undefined)
                .map((l) => ({ key: l.key, gap: Math.abs((l.golden ?? 0) - (l.reference ?? 0)) })),
            },
    });
  }
  return { manifest: manifest().set, pairs };
}

function ratchetReport(): unknown {
  const golden = film("golden/0007-launch-titles");
  const challenger = film("fixtures/challenger-0007");
  return ratchetDiff(
    "0007-launch-titles",
    features(golden.film),
    json<ReferenceMeasures>("golden/0007-launch-titles/reference.json"),
    features(challenger.film),
    challenger.film.frame_ms,
  );
}

function portfolioReport(): unknown {
  const films = portfolio();
  const signatures = films.map(signature);
  const pairsOf: unknown[] = [];
  for (const [i, a] of signatures.entries()) {
    for (const b of signatures.slice(i + 1)) {
      pairsOf.push(similarity(a, b));
    }
  }
  return {
    scale: "S1: the films evals has measured (ADR 0104 §2)",
    signatures,
    similarities: pairsOf,
    guard: signatures.map((s) => guard(s, signatures, null)),
    counter: countDefaults(films.map((f) => ({ entry: f, kit: f.kit }))),
  };
}

function secondaryReport(): unknown {
  const films = portfolio();
  const provenance = JSON.parse(
    readFileSync(
      join(REPO_ROOT, "services/api-brain/experiment/a4.2/runs/film-1/provenance.json"),
      "utf8",
    ),
  ) as { attempts: { compile: number; apply: number }; totals: { calls: number; usd: number } };
  const calls = readFileSync(
    join(REPO_ROOT, "services/api-brain/experiment/a4.2/runs/film-1/calls.jsonl"),
    "utf8",
  )
    .split("\n")
    .filter((l) => l !== "")
    .map((l) => (JSON.parse(l) as { ms: number }).ms);
  // Counted by hand (brain review §1.4): film-1 draws "a3f9 … 7c21 → b8e4" as a render hash; no
  // such hash exists. One fabricated datum. The golden films and the designer's draw only data
  // from their briefs and the repository (apps/site/src/content/proof.ts).
  const hand = {
    "fixture/film-1": { fabricated_data: 1, substitutions: 0 },
    "golden/0007-launch-titles": { fabricated_data: 0, substitutions: 0 },
    "golden/0008-closing-lockup": { fabricated_data: 0, substitutions: 0 },
    "golden/designer-feature-film": { fabricated_data: 0, substitutions: 0 },
  } as const;
  return films.map((f) =>
    secondary(
      f.id,
      f.film,
      f.id === "fixture/film-1"
        ? { attempts: provenance.attempts, totals: provenance.totals, call_ms: calls }
        : undefined,
      hand[f.id as keyof typeof hand],
    ),
  );
}

/** The A/B dry run's recorded files. */
export interface Recorded {
  readonly verdicts: readonly Verdict[];
  readonly ballots: readonly Ballot[];
}

/** The plan's session for the dry run. */
export function dryRunSession(plan: AbPlan): Session {
  return planSession(dryRunWorld(plan).comparisons, planJudges(plan), plan.session_seed);
}

/** Records the dry run: the model judges' verdicts and the panelists' filled ballots. */
export function recordDryRun(plan: AbPlan): Recorded {
  const { quality } = dryRunWorld(plan);
  const session = dryRunSession(plan);
  const fakes = fakeJudges(plan);
  const verdicts: Verdict[] = [];
  const ballots: Ballot[] = [];
  for (const j of plan.judges) {
    const fake = fakes.get(j.id);
    if (fake === undefined) {
      continue;
    }
    if (j.kind === "model") {
      for (const ask of session.asks.filter((a) => a.judge === j.id)) {
        verdicts.push(fakeVerdict(fake, quality, judgeView(session, ask)));
      }
    } else {
      ballots.push(fillBallot(fake, quality, ballot(session, j.id)));
    }
  }
  return { verdicts, ballots };
}

function dryRunReport(plan: AbPlan): unknown {
  const session = dryRunSession(plan);
  const recorded = json<Recorded>("fixtures/judging/dry-run.json");
  const verdicts = [
    ...recorded.verdicts,
    ...recorded.ballots.flatMap((b) => readBallot(session, b, "panel@1")),
  ];
  const byJudge = outcomes(verdicts);
  // Only the deciding judges' answers enter the tournament; the others are reported beside it.
  const deciding = new Set(
    plan.judges
      .filter((j) => j.decides)
      .map((j) => (j.kind === "model" ? (j.model ?? j.id) : `human-${j.id}`)),
  );
  const decidingOutcomes = new Map([...byJudge].filter(([j]) => deciding.has(j)));
  const { results, ties } = armResults(session, decidingOutcomes, dryRunWorld(plan).comparisons);
  const t = tournament(plan.primary, results, ties, plan.bootstrap);
  const films = plan.briefs.filter((b) => b.ready).length * plan.seeds.length;
  const decision = decideChampion({
    tournament: t,
    champion: plan.primary[0],
    challenger: plan.primary[1],
    l1: { champion: { films, errors: {} }, challenger: { films, errors: {} } },
    fabricated: 0,
    substitutions: 0,
  });
  return {
    label: SIMULATED,
    pairs: session.pairs.length,
    asks: session.asks.length,
    verdicts: verdicts.length,
    deciding: [...deciding].sort(),
    cross_family: crossFamily(recorded.verdicts),
    flip_rate: Object.fromEntries([...byJudge].map(([j, o]) => [j, flipRate(o)])),
    tournament: t,
    decision,
  };
}

function gateReport(): unknown {
  const world = gateWorld(1265191063);
  const panel = new Map<Id, Map<string, Preference>>();
  for (const p of world.pairs) {
    panel.set(p.id, new Map(world.panel.map((h) => [h.model, panelVote(h, p)])));
  }
  const readings = world.judges.map((judge) => {
    const outcomesById = new Map<Id, PairOutcome>();
    for (const p of world.pairs) {
      const both = (["ab", "ba"] as const).map((order) => {
        const a = { clip: `${p.id}/a`, contact_sheet: "", telemetry: emptySpec };
        const b = { clip: `${p.id}/b`, contact_sheet: "", telemetry: emptySpec };
        const [first, second] = order === "ab" ? [a, b] : [b, a];
        return fakeVerdict(judge, (c) => (c.clip.endsWith("/a") ? p.delta / 2 : -p.delta / 2), {
          pair: p.id,
          order,
          brief: "",
          first,
          second,
        });
      });
      const [ab, ba] = both;
      if (ab !== undefined && ba !== undefined) {
        const flipped = ab.preferred !== ba.preferred;
        outcomesById.set(p.id, { pair: p.id, preferred: flipped ? "tie" : ab.preferred, flipped });
      }
    }
    return {
      judge: judge.model,
      reading: gate(panel, outcomesById, { seed: 1265191063, permutations: 2000 }),
    };
  });
  return { label: SIMULATED, pairs: world.pairs.length, readings };
}

const emptySpec = {
  kind: "measurement" as const,
  shot: "film",
  by: "atelier-perception@0",
  events: [],
  relations: [],
  critiques: [],
};

/** Every derived file, by its path under `evals/`. */
export function buildReports(): Readonly<Record<string, string>> {
  const plan = json<AbPlan>("plans/ab-v1-v2.json");
  return {
    "golden/manifest.json": canonical(manifest()),
    "reports/golden.json": canonical(goldenReport()),
    "reports/ratchet-challenger-0007.json": canonical(ratchetReport()),
    "reports/portfolio.json": canonical(portfolioReport()),
    "reports/secondary.json": canonical(secondaryReport()),
    "reports/plan-ab-v1-v2.json": canonical({
      plan: plan.id,
      version: plan.version,
      reading: readPlan(plan),
    }),
    "reports/dry-run-ab.json": canonical(dryRunReport(plan)),
    "reports/dry-run-gate.json": canonical(gateReport()),
  };
}
