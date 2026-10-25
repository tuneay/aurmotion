// lint.ts <document.json>…: the document linter (`atelier_perception::lint`) through the brain's
// WebAssembly core, as the brain's `lint` turn runs it.
import { readFileSync } from "node:fs";
import { Core } from "../../../services/api-brain/src/engine/core.ts";

const core = Core.load();
for (const path of process.argv.slice(2)) {
  const out = core.lint(readFileSync(path, "utf8"));
  process.stdout.write(`${path}\n${JSON.stringify(out, null, 1)}\n`);
}
