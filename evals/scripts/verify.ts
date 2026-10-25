// The cheap check (ADR 0103 §7; `scripts/check.sh evals`): no GPU, no cargo, no network, no model.
//   1. The golden set's committed files pin themselves: each rendered document's state hash
//      (BLAKE3 `derive_key`, spec/05 §1) is the pair's, its frame hashes cover its range, its
//      telemetry is canonical, every asset file in the repository (and every font present under
//      ATELIER_FONTS) has its BLAKE3, every committed batch has its SHA-256.
//   2. Every derived file is built twice; the two builds are byte-identical (determinism) and
//      equal to the committed file (staleness).
//
//   node evals/scripts/verify.ts [--write]
//
// `--write` rewrites the derived files instead of comparing them; review the diff.

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { blake3, stateHash } from "../src/blake3.ts";
import { canonical, sha256 } from "../src/canonical.ts";
import { type FrameHashes, GOLDEN_DIR, loadPair, pairIds, REPO_ROOT } from "../src/golden.ts";
import { buildReports } from "../src/reports.ts";

const write = process.argv.includes("--write");
const fonts = process.env["ATELIER_FONTS"] ?? join(REPO_ROOT, "fonts");
const failures: string[] = [];
const notes: string[] = [];
const fail = (what: string) => failures.push(what);

for (const id of pairIds()) {
  const pair = loadPair(id);
  if (pair.status !== "ready" || pair.ours === undefined) {
    continue;
  }
  const dir = join(GOLDEN_DIR, id);
  const document = readFileSync(join(dir, "document.json"));
  if (stateHash(document) !== pair.ours.render_document) {
    fail(`${id}: document.json's state hash is not ${pair.ours.render_document}`);
  }
  const frames = JSON.parse(readFileSync(join(dir, "frames.json"), "utf8")) as FrameHashes;
  if (frames.hashes.length !== frames.frames[1] - frames.frames[0]) {
    fail(`${id}: ${frames.hashes.length} frame hashes for frames ${frames.frames.join("..")}`);
  }
  if (!frames.hashes.every((h) => /^[0-9a-f]{64}$/.test(h))) {
    fail(`${id}: a frame hash is not 64 lowercase hex digits`);
  }
  const telemetry = readFileSync(join(dir, "telemetry.json"), "utf8");
  if (canonical(JSON.parse(telemetry)) !== telemetry) {
    fail(`${id}: telemetry.json is not canonical`);
  }
  for (const [asset, a] of Object.entries(pair.ours.assets)) {
    for (const [file, hash] of [
      [a.file, a.blake3],
      [a.render, a.render_blake3],
    ] as const) {
      if (file === undefined || hash === undefined) {
        continue;
      }
      const path = file.startsWith("fonts/")
        ? join(fonts, file.slice("fonts/".length))
        : join(REPO_ROOT, file);
      if (!existsSync(path)) {
        notes.push(`${id} ${asset}: ${file} is outside the repository and not present; not hashed`);
        continue;
      }
      if (blake3(readFileSync(path)) !== hash) {
        fail(`${id} ${asset}: ${file} is not ${hash}`);
      }
    }
  }
  if (pair.ours.batch !== undefined) {
    if (sha256(readFileSync(join(REPO_ROOT, pair.ours.batch))) !== pair.ours.batch_sha256) {
      fail(`${id}: ${pair.ours.batch} is not the pair's batch`);
    }
  }
}

const first = buildReports();
const second = buildReports();
for (const [path, text] of Object.entries(first)) {
  if (second[path] !== text) {
    fail(`${path}: two builds differ`);
    continue;
  }
  const file = join(REPO_ROOT, "evals", path);
  if (write) {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
    continue;
  }
  if (!existsSync(file) || readFileSync(file, "utf8") !== text) {
    fail(`${path}: stale; run \`node evals/scripts/verify.ts --write\` and review the diff`);
  }
}

for (const n of notes) {
  process.stdout.write(`note ${n}\n`);
}
if (failures.length > 0) {
  process.stderr.write(`${failures.join("\n")}\n`);
  process.exit(1);
}
process.stdout.write(
  `evals: ${pairIds().length} golden entries pinned, ${Object.keys(first).length} derived files ${write ? "written" : "fresh and deterministic"}\n`,
);
