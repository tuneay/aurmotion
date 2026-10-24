// The patch of each experiment step in the format alone (ADR 0076), counted with the real
// tokenizer and without the claims (the claims are the same JSON in both arms):
//
// - contributing: what reached the final document. SDK: every `revise` of the step that compiled
//   (each one edits the working copy the next one starts from; a refused one leaves it as it was)
//   or the birth's last compiled script; raw: every accepted operation.
// - written: every authoring payload of the step, whatever came of it.
//
//   node services/api-brain/scripts/experiment-effective.ts <out-dir>...

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { anthropicMessages, Model } from "../src/model/client.ts";
import { requireKey } from "./env.ts";

interface ToolCall {
  readonly tool: string;
  readonly input: Record<string, unknown>;
  readonly result: string;
}

/** An authoring payload without its claims, as written. */
function payload(call: ToolCall): string {
  if (call.tool === "compile") {
    return String(call.input["script"] ?? "");
  }
  if (call.tool === "apply_ops") {
    return String(call.input["ops"] ?? "");
  }
  return JSON.stringify(call.input["edits"] ?? []);
}

/** The payloads that reached the step's final document. */
function contributing(step: string, calls: readonly ToolCall[]): string[] {
  if (calls.some((c) => c.tool === "apply_ops")) {
    return calls
      .filter((c) => c.tool === "apply_ops" && c.result.startsWith("accepted"))
      .map(payload);
  }
  if (step === "birth") {
    const compiled = calls.filter((c) => c.tool === "compile" && c.result.startsWith("compiled"));
    const last = compiled.at(-1);
    return last === undefined ? [] : [payload(last)];
  }
  return calls.filter((c) => c.tool === "revise" && c.result.startsWith("compiled")).map(payload);
}

requireKey();
const model = new Model(anthropicMessages());
const count = async (texts: readonly string[]): Promise<number> => {
  let n = 0;
  for (const t of texts) {
    n += t === "" || t === "[]" ? 0 : await model.tokens(t);
  }
  return n;
};
const rows = ["| Run | Arm | Step | Contributing (tok) | Written (tok) |", "|---|---|---|---|---|"];
const totals = new Map<string, { contributing: number[]; written: number[] }>();
for (const out of process.argv.slice(2)) {
  for (const arm of ["sdk", "raw"]) {
    let files: string[];
    try {
      files = readdirSync(join(out, arm)).filter((f) => f.endsWith(".tools.json"));
    } catch {
      continue;
    }
    for (const file of files.sort()) {
      const step = file.replace(".tools.json", "");
      const calls = JSON.parse(readFileSync(join(out, arm, file), "utf8")) as ToolCall[];
      const authoring = calls.filter((c) => ["compile", "revise", "apply_ops"].includes(c.tool));
      const c = await count(contributing(step, calls));
      const w = await count(authoring.map(payload));
      rows.push(`| ${out.split("/").pop()} | ${arm} | ${step} | ${c} | ${w} |`);
      if (step !== "birth") {
        const key = `${out.split("/").pop()} ${arm}`;
        const t = totals.get(key) ?? { contributing: [], written: [] };
        t.contributing.push(c);
        t.written.push(w);
        totals.set(key, t);
      }
    }
  }
}
const median = (xs: number[]): number => {
  const s = [...xs].sort((a, b) => a - b);
  const m = Math.floor(s.length / 2);
  return s.length % 2 === 1 ? (s[m] ?? 0) : ((s[m - 1] ?? 0) + (s[m] ?? 0)) / 2;
};
const sum = (xs: number[]): number => xs.reduce((a, b) => a + b, 0);
process.stdout.write(`${rows.join("\n")}\n\n`);
for (const [arm, t] of totals) {
  process.stdout.write(
    `${arm}: ${t.contributing.length} edits; contributing median ${median(t.contributing)} tok, total ${sum(t.contributing)}; written median ${median(t.written)} tok, total ${sum(t.written)}\n`,
  );
}
process.stdout.write(`token counts: ${model.ledger.counts} (free)\n`);
