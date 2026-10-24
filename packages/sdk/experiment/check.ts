// One attempt of the first experiment (ADR 0051, reopening condition): compiles or reads a
// batch, submits it as a birth, and compares the outcome with the example's golden bytes
// (`crates/atelier-doc/tests/golden/`); 04 must be rejected with its 8-edge, 200 ms cycle.
//
//   node experiment/check.ts <example-name> <script.ts | batch.json>

import { readFile } from "node:fs/promises";
import { relative } from "node:path";
import { fileURLToPath } from "node:url";
import { explain, format } from "@atelier/sdk";
import { proposal } from "@atelier/sdk/node";
import { EXAMPLE_ENVELOPE } from "../examples/index.ts";
import { applyBirth, loadOp, REPO_ROOT } from "../scripts/engine.ts";

const [name, file] = process.argv.slice(2);
if (name === undefined || file === undefined) {
  process.stderr.write("usage: node experiment/check.ts <example-name> <script.ts | batch.json>\n");
  process.exit(2);
}

const shorten = (f: string) => relative(REPO_ROOT, f.startsWith("file:") ? fileURLToPath(f) : f);
const say = (line: string) => process.stdout.write(`${line}\n`);
let compiled: Awaited<ReturnType<typeof loadOp>>;
try {
  compiled = await loadOp(file);
} catch (error) {
  say(`FAIL compile: ${error instanceof Error ? error.message : String(error)}`);
  process.exit(1);
}
const { outcome } = applyBirth(proposal(EXAMPLE_ENVELOPE, compiled.op));

if (name === "04-celiski") {
  if (!("rejected" in outcome)) {
    say(`FAIL: 04 must be rejected, got ${Object.keys(outcome).join(",")}`);
    process.exit(1);
  }
  const c = outcome.rejected.conflict;
  const ok =
    outcome.rejected.code === "infeasible" &&
    c !== undefined &&
    c.cycle.length === 8 &&
    c.excess_ms.num === 200 &&
    c.excess_ms.den === 1 &&
    c.remedies.length === 3;
  say(format(explain(outcome.rejected, compiled.map), shorten));
  say(
    ok
      ? "OK: 04 rejected as spec/ornekler/README.md §04 says"
      : "FAIL: the report differs from §04",
  );
  process.exit(ok ? 0 : 1);
}

if (!("accepted" in outcome)) {
  if ("rejected" in outcome) {
    say(format(explain(outcome.rejected, compiled.map), shorten));
  } else {
    say(`FAIL invalid proposal: ${JSON.stringify(outcome.invalid)}`);
  }
  process.exit(1);
}
const golden = await readFile(`${REPO_ROOT}crates/atelier-doc/tests/golden/${name}.canonical.json`);
const got = Buffer.from(outcome.accepted.canonical, "utf8");
if (got.equals(golden)) {
  say(`OK: ${name} accepted, ${got.length} bytes bit for bit, hash ${outcome.accepted.hash}`);
  process.exit(0);
}
let i = 0;
while (i < got.length && i < golden.length && got[i] === golden[i]) {
  i += 1;
}
const window = (b: Buffer) => b.subarray(Math.max(0, i - 80), i + 80).toString("utf8");
say(
  `FAIL: accepted but ${got.length} vs ${golden.length} golden bytes; first difference at byte ${i}`,
);
say(`  got:    …${window(got)}…`);
say(`  golden: …${window(golden)}…`);
process.exit(1);
