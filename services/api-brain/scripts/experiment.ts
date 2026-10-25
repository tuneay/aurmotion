// The correction-loop experiment (ADR 0062 §3, ADR 0076): the same brief, the same frozen shot list
// and look, the same ten edit requests, written (a) as raw operations and (b) as an SDK script, by
// agents that never see the document. Results land in `<out>/<arm>/` and `<out>/results.json`.
//
//   node services/api-brain/scripts/experiment.ts <film-run-dir> <out-dir> [--arms sdk,raw] [--edits N]
//     [--from <earlier-out-dir> --after <step>]
//
// `--from` continues an earlier run: the arm starts from that run's state after `<step>` (`birth`
// or an edit id) and runs the edits after it; an interrupted run keeps what it paid for.
//
// The frozen inputs are a film run's (scripts/film.ts): its brief (from provenance.json, or the
// experiment's brief.json beside an inputs folder), its last shot list and its look.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { loadSet } from "@atelier/directives/ci";
import type { Look, ShotList } from "@atelier/types/agent";
import type { Brief } from "../src/agents/context.ts";
import { Core } from "../src/engine/core.ts";
import { EDITS } from "../src/experiment/edits-a42.ts";
import { type ArmInput, rawArm, type Step, sdkArm } from "../src/experiment/run.ts";
import { anthropicMessages, Ledger, Model } from "../src/model/client.ts";
import { actorOf } from "../src/model/prompt.ts";
import { envelopeFor } from "../src/pipeline.ts";
import { requireKey } from "./env.ts";

const args = process.argv.slice(2);
const [filmDir, outDir] = args;
if (filmDir === undefined || outDir === undefined) {
  process.stderr.write(
    "usage: experiment.ts <film-run-dir> <out-dir> [--arms sdk,raw] [--edits N]\n",
  );
  process.exit(2);
}
const option = (name: string): string | undefined => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const arms = (option("--arms") ?? "sdk,raw").split(",");
const from = option("--from");
const after = option("--after") ?? "birth";
const skip = after === "birth" ? 0 : EDITS.findIndex((e) => e.id === after) + 1;
const edits = EDITS.slice(0, Number(option("--edits") ?? EDITS.length)).slice(
  from === undefined ? 0 : skip,
);
requireKey();

const read = <T>(name: string): T => JSON.parse(readFileSync(join(filmDir, name), "utf8")) as T;
const briefFile = (() => {
  try {
    return read<{ brief: Brief }>("provenance.json").brief;
  } catch {
    return JSON.parse(readFileSync(join(filmDir, "..", "brief.json"), "utf8")) as Brief;
  }
})();
const lists = read<ShotList[]>("shot-lists.json");
const list = lists.at(-1);
if (list === undefined) {
  throw new Error("the film run has no shot list");
}
const look = read<Look>("look.json");
const brief: Brief = {
  text: briefFile.text,
  language: briefFile.language,
  product: briefFile.product,
};
const briefHash = Core.load().hash(brief.text);
const set = await loadSet(new URL("../../../directives/", import.meta.url));
const core = Core.load();
const out = resolve(outDir);
mkdirSync(out, { recursive: true });
const results: Record<string, { steps: Step[]; calls: unknown; totals: unknown }> = {};
for (const arm of arms) {
  mkdirSync(join(out, arm), { recursive: true });
  // Every call is appended as it returns, so a stopped arm keeps its count.
  const model = new Model(anthropicMessages(), new Ledger(join(out, `${arm}.calls.jsonl`)));
  const input: ArmInput = {
    model,
    core,
    set,
    brief,
    list,
    look,
    edits,
    envelope: envelopeFor(core.hash({ arm, brief: briefHash }), actorOf(set, "editor")),
    dir: join(out, arm),
  };
  const start = (() => {
    if (from === undefined) {
      return undefined;
    }
    if (arm === "sdk") {
      return { script: readFileSync(join(from, arm, `${after}.ts`), "utf8") };
    }
    const done = ["birth", ...EDITS.slice(0, skip).map((e) => e.id)];
    return {
      ops: done.flatMap(
        (id) => JSON.parse(readFileSync(join(from, arm, `${id}.json`), "utf8")) as string[],
      ),
    };
  })();
  const armInput = start === undefined ? input : { ...input, start };
  const steps = arm === "sdk" ? await sdkArm(armInput) : await rawArm(armInput);
  results[arm] = { steps, calls: model.ledger.calls, totals: model.ledger.total() };
  writeFileSync(join(out, `${arm}.json`), `${JSON.stringify(results[arm], null, 2)}\n`);
  for (const s of steps) {
    process.stdout.write(
      `${arm} ${s.step}: ${s.done ? "done" : "NOT DONE"}, ${s.attempts} attempt(s), ${s.applies} apply, patch ${s.patch.tokens} tok, ${s.correct === undefined ? "" : `correct ${s.correct.ok}, `}${s.scope === undefined ? "" : `scope ${s.scope.ok}, `}${(s.wallMs / 1000).toFixed(1)} s, $${s.usd.toFixed(3)}\n`,
    );
  }
}
writeFileSync(join(out, "results.json"), `${JSON.stringify(results, null, 2)}\n`);
