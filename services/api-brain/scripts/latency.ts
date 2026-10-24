// The edit → returns latency without a model (A4.2's "< 1 s" with telemetry, measured here as
// compile + accept + lint + the timing read until A3.2): each example script is compiled in the
// sandbox, born in the engine core, linted and read on its timeline, with and without `tsc`.
//
//   node services/api-brain/scripts/latency.ts

import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Core } from "../src/engine/core.ts";
import { envelopeFor } from "../src/pipeline.ts";
import { FilmSession } from "../src/tools/session.ts";

const examples = new URL("../../../packages/sdk/examples/", import.meta.url);
const runs = fileURLToPath(new URL("../runs/latency/", import.meta.url));
mkdirSync(runs, { recursive: true });
const core = Core.load();
const ROUNDS = 10;
const rows: string[] = [];

/** The median of `xs`. */
const median = (xs: number[]): number =>
  [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)] ?? 0;

for (const name of [
  "01-tek-baslik",
  "02-kart-basliktan-sonra",
  "03-m2-0001-54-67",
  "05-elle-sabitleme",
]) {
  const script = readFileSync(new URL(`${name}.ts`, examples), "utf8");
  const parts = {
    tsc: [] as number[],
    sandbox: [] as number[],
    apply: [] as number[],
    lint: [] as number[],
    timing: [] as number[],
  };
  for (let i = 0; i < ROUNDS; i += 1) {
    // The user's actor: 03 locks the product's name, which an agent's birth may not (spec/04 §4).
    const envelope = {
      ...envelopeFor("a".repeat(64), "motion-designer@1"),
      actor: { kind: "user", id: "user_1" },
    } as const;
    const s = new FilmSession(core, join(runs, `${name}-${i}`), envelope);
    // Return 1 with tsc, then the same without (the sandbox alone), by timing compile's two halves.
    let t = performance.now();
    const compiled = s.compile({ script, claims: [] });
    const full = performance.now() - t;
    if (compiled.kind !== "compiled") {
      throw new Error(`${name}: ${JSON.stringify(compiled)}`);
    }
    t = performance.now();
    const { compileInSandbox } = await import("../src/engine/sandbox.ts");
    compileInSandbox(script, "file:///latency.ts");
    const sandbox = performance.now() - t;
    parts.sandbox.push(sandbox);
    parts.tsc.push(full - sandbox);
    t = performance.now();
    const applied = s.apply();
    parts.apply.push(performance.now() - t);
    if (applied.kind !== "accepted") {
      throw new Error(`${name}: ${JSON.stringify(applied).slice(0, 300)}`);
    }
    t = performance.now();
    s.lint();
    parts.lint.push(performance.now() - t);
    t = performance.now();
    s.telemetry();
    parts.timing.push(performance.now() - t);
  }
  const m = Object.fromEntries(Object.entries(parts).map(([k, v]) => [k, median(v)])) as Record<
    keyof typeof parts,
    number
  >;
  const without = m.sandbox + m.apply + m.lint + m.timing;
  rows.push(
    `| ${name} | ${m.tsc.toFixed(0)} | ${m.sandbox.toFixed(1)} | ${m.apply.toFixed(1)} | ${m.lint.toFixed(2)} | ${m.timing.toFixed(1)} | ${without.toFixed(1)} | ${(without + m.tsc).toFixed(0)} |`,
  );
}
process.stdout.write(
  [
    `Median of ${ROUNDS} rounds, milliseconds (${process.platform} ${process.arch}, Node ${process.version}).`,
    "",
    "| Example | tsc | sandbox | accept | lint | timing read | edit → returns without tsc | with tsc |",
    "|---|---|---|---|---|---|---|---|",
    ...rows,
    "",
  ].join("\n"),
);
