// Measures a film without rendering it (ADR 0103): the script compiles to its batch, the accept
// pipeline gives the document, the telemetry gives the measured motion spec. The fixtures' films
// (a challenger for the ratchet's diff, the brain's film-1 for the portfolio) are measured this
// way; their files are rewritten only by running this again, and a test pins their hashes.
//
//   node evals/scripts/measure.ts <script.ts | document.json> <out-dir> [<asset id>=<file>…]
//
// A `.json` input is an accepted document (a brain run's record); a script goes through the SDK's
// golden runner. Fonts resolve under ATELIER_FONTS (default <repo>/fonts); the binaries under
// ATELIER_BIN (default <repo>/target/release).

import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { blake3 } from "../src/blake3.ts";
import { canonical, compact } from "../src/canonical.ts";
import { REPO_ROOT } from "../src/golden.ts";

const [input, outDir, ...pairs] = process.argv.slice(2);
if (input === undefined || outDir === undefined) {
  process.stderr.write("usage: measure.ts <script.ts | document.json> <out-dir> [id=file…]\n");
  process.exit(2);
}
const fonts = process.env["ATELIER_FONTS"] ?? join(REPO_ROOT, "fonts");
const bin = process.env["ATELIER_BIN"] ?? join(REPO_ROOT, "target/release");
const out = resolve(outDir);
mkdirSync(out, { recursive: true });

let documentText: string;
if (input.endsWith(".json")) {
  documentText = readFileSync(input, "utf8");
} else {
  const scratch = join(REPO_ROOT, "target/tmp/evals/measure");
  mkdirSync(scratch, { recursive: true });
  const r = spawnSync("node", ["packages/sdk/scripts/golden.ts", resolve(input), scratch], {
    cwd: REPO_ROOT,
    encoding: "utf8",
  });
  if (r.status !== 0) {
    process.stderr.write(`${r.stdout}${r.stderr}`);
    process.exit(1);
  }
  documentText = readFileSync(join(scratch, "document.json"), "utf8");
}
const document = JSON.parse(documentText) as {
  assets: Record<string, { hash?: string }>;
  nodes: Record<string, { kind: string }>;
};
const assets: Record<string, string> = {};
for (const pair of pairs) {
  const [id, file] = pair.split("=");
  const declared = id === undefined ? undefined : document.assets[id];
  if (declared === undefined || file === undefined) {
    throw new Error(`${pair}: not an asset of the document`);
  }
  const path = file.startsWith("fonts/") ? join(fonts, file.slice(6)) : join(REPO_ROOT, file);
  const hash = blake3(readFileSync(path));
  if (declared.hash !== undefined && declared.hash !== "" && declared.hash !== hash) {
    throw new Error(`${id}: the document pins ${declared.hash}, ${file} is ${hash}`);
  }
  declared.hash = hash;
  assets[hash] = path;
}
const shots = Object.entries(document.nodes)
  .filter(([, n]) => n.kind === "scene")
  .map(([id]) => id)
  .sort();
const t = spawnSync(join(bin, "atelier-telemetry"), [], {
  cwd: REPO_ROOT,
  encoding: "utf8",
  input: JSON.stringify({ document, assets, shots }),
  maxBuffer: 256 * 1024 * 1024,
});
if (t.status !== 0) {
  process.stderr.write(t.stderr);
  process.exit(1);
}
const telemetry = JSON.parse(t.stdout) as Record<string, unknown>;
if (!("measured" in telemetry)) {
  process.stderr.write(`the telemetry did not measure: ${t.stdout}\n`);
  process.exit(1);
}
writeFileSync(join(out, "document.json"), compact(document));
writeFileSync(join(out, "telemetry.json"), canonical(telemetry));
process.stdout.write(`measured ${shots.length} shots into ${out}\n`);
