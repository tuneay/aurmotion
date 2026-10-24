// Compiles every example script to its committed batch, `examples/out/<name>.batch.json`.
// `test/examples.test.ts` fails when a committed batch is stale; run `pnpm --filter @atelier/sdk build`.

import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { runScript } from "@atelier/sdk/node";
import { batchText, EXAMPLES } from "../examples/index.ts";

const examples = new URL("../examples/", import.meta.url);
for (const name of EXAMPLES) {
  const { op } = await runScript(fileURLToPath(new URL(`${name}.ts`, examples)));
  await writeFile(new URL(`out/${name}.batch.json`, examples), batchText(op));
  process.stdout.write(`${name}\n`);
}
