// The roundtrip's TypeScript half (ADR 0059): each example script compiles to its committed batch
// (`examples/out/`), which the Rust side then builds into the golden document. And 04's committed
// rejection, read against 04's source map, lands on the script lines that caused each edge.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { explain, locate } from "@atelier/sdk";
import { runScript } from "@atelier/sdk/node";
import type { Rejection } from "@atelier/types";
import { batchText, EXAMPLE_ENVELOPE, EXAMPLES } from "../examples/index.ts";

const examples = new URL("../examples/", import.meta.url);
const scriptPath = (name: string) => fileURLToPath(new URL(`${name}.ts`, examples));

for (const name of EXAMPLES) {
  test(`${name}: the committed batch is the script's`, async () => {
    const { op, map } = await runScript(scriptPath(name));
    const committed = await readFile(new URL(`out/${name}.batch.json`, examples), "utf8");
    assert.equal(
      batchText(op),
      committed,
      `${name}: stale; run \`pnpm --filter @atelier/sdk build\``,
    );
    // Every node and map entry the batch writes has a script line.
    assert.equal(op.type, "batch");
    if (op.type !== "batch") {
      return;
    }
    for (const o of op.payload.ops) {
      const path =
        o.type === "insert_node" ? `nodes/${o.payload.id}` : o.type === "set" ? o.payload.path : "";
      const at = locate(map, path);
      assert.equal(at.via, path, `${path} was written somewhere`);
      assert.ok(at.loc?.file.endsWith(`${name}.ts`), `${path} in the script`);
    }
  });
}

test("04: the conflict report lands on the script lines that caused it", async () => {
  const { map } = await runScript(scriptPath("04-celiski"));
  const source = await readFile(scriptPath("04-celiski"), "utf8");
  const lines = source.split("\n");
  const lineOf = (needle: string): number => {
    const i = lines.findIndex((l) => l.includes(needle));
    assert.ok(i >= 0, `the script contains ${needle}`);
    return i + 1;
  };
  /** The line of the `call(` that opens the statement holding `needle`: V8 reports the call. */
  const callLineBefore = (needle: string, call: string): number => {
    let i = lineOf(needle) - 1;
    while (i >= 0 && !(lines[i] ?? "").includes(call)) {
      i -= 1;
    }
    assert.ok(i >= 0, `${call} opens the statement with ${needle}`);
    return i + 1;
  };
  const fixture = JSON.parse(
    await readFile(new URL("out/04-celiski.rejection.json", examples), "utf8"),
  ) as {
    rejected: Rejection;
  };
  const rejection = fixture.rejected;
  assert.equal(rejection.op_id, EXAMPLE_ENVELOPE.op_id);
  assert.equal(rejection.code, "infeasible");
  const explained = explain(rejection, map);
  const conflict = explained.conflict;
  assert.ok(conflict !== undefined);
  assert.deepEqual(conflict.excess_ms, { num: 200, den: 1 });
  assert.equal(conflict.cycle.length, 8);

  const shotLine = lineOf('film.shot("s2"');
  const closingLine = lineOf("s2.layer(");
  const textLine = callLineBefore('text: "Film kendini yeniden çözer"', "text({");
  const enterLine = lineOf("closing.enter({");
  const exitLine = lineOf("closing.exit({");
  const expected: Record<string, number> = {
    "timing:closing": closingLine,
    "containment:closing": closingLine,
    "timing:s2": shotLine,
    "motion_role:closing.enter": enterLine,
    "containment:closing.enter": enterLine,
    "motion_duration:closing.enter": enterLine,
    "reading:closing": textLine,
    "motion_duration:closing.exit": exitLine,
    "motion_role:closing.exit": exitLine,
    "containment:closing.exit": exitLine,
  };
  let placed = 0;
  for (const { sources } of conflict.cycle) {
    for (const { label, at } of sources) {
      assert.ok(at.loc?.file.endsWith("04-celiski.ts"), `${label} in the script`);
      assert.equal(at.loc?.line, expected[label], `${label} on its line`);
      placed += 1;
    }
  }
  assert.equal(placed, 11, "every source of the eight edges is placed");

  // The three remedies, each on the line that would change.
  const remedyLines = conflict.remedies.map((r) =>
    r.options.map((o) => [o.fix.path, o.at.loc?.line] as const),
  );
  assert.deepEqual(remedyLines, [
    [
      ["nodes/s2/timing", shotLine],
      ["nodes/s2/timing", shotLine],
    ],
    [["nodes/closing/motions/enter/duration", enterLine]],
    [["nodes/closing/props/text", textLine]],
  ]);
});
