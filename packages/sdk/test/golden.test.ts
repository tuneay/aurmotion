// The golden examples (`docs/altin-ornekler-raporu.md`): each script compiles to its committed
// batch, and every node and map entry of it has a line in the script. The engine's half (accepted,
// rendered, measured) is the report's; `scripts/golden.ts` reruns its first step.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { locate } from "@atelier/sdk";
import { runScript } from "@atelier/sdk/node";
import { GOLDEN } from "../examples/golden/index.ts";
import { batchText } from "../examples/index.ts";

const examples = new URL("../examples/", import.meta.url);

for (const name of GOLDEN) {
  test(`golden ${name}: the committed batch is the script's`, async () => {
    const { op, map } = await runScript(fileURLToPath(new URL(`golden/${name}.ts`, examples)));
    const committed = await readFile(new URL(`out/golden/${name}.batch.json`, examples), "utf8");
    assert.equal(
      batchText(op),
      committed,
      `${name}: stale; run \`pnpm --filter @atelier/sdk build\``,
    );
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
