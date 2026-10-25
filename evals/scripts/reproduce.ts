// Reproduces the golden set bit for bit through the engine (ADR 0103): the script compiles to its
// batch, the accept pipeline gives the document's state hash, the render gives every frame's hash
// and the gates' outcomes, the telemetry gives the measured motion spec. Each is compared with
// what the pair's files pin; a difference fails the run. Needs the release binaries and the fonts
// (outside git, ADR 0020); renders on the GPU, so it is a local check, not CI's.
//
//   node evals/scripts/reproduce.ts [pair…] [--write]
//
// `--write` records the engine's outputs in the pair's files instead of comparing (`pair.json`'s
// hashes and gates, `document.json` the rendered document's canonical bytes, `frames.json`,
// `telemetry.json`): the first time, or after a deliberate change, reviewed in the diff. Frame hashes are compared only on the backend
// that wrote them ("the same input, the same bits on the same backend").
//
// Environment: ATELIER_FONTS (default <repo>/fonts), ATELIER_BIN (default <repo>/target/release),
// ATELIER_OUT (default <repo>/target/tmp/evals).

import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { blake3 } from "../src/blake3.ts";
import { canonical, compact, sha256 } from "../src/canonical.ts";
import {
  backendOf,
  type FrameHashes,
  GOLDEN_DIR,
  type GoldenPair,
  loadPair,
  pairIds,
  REPO_ROOT,
} from "../src/golden.ts";

const args = process.argv.slice(2);
const write = args.includes("--write");
const wanted = args.filter((a) => !a.startsWith("--"));
const fonts = process.env["ATELIER_FONTS"] ?? join(REPO_ROOT, "fonts");
const bin = process.env["ATELIER_BIN"] ?? join(REPO_ROOT, "target/release");
const outRoot = process.env["ATELIER_OUT"] ?? join(REPO_ROOT, "target/tmp/evals");

/** Runs a process; its stdout, or a thrown error with its stderr. */
function run(command: string, argv: readonly string[], input?: string): string {
  const r = spawnSync(command, argv, {
    cwd: REPO_ROOT,
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
    ...(input === undefined ? {} : { input }),
  });
  if (r.error !== undefined) {
    throw r.error;
  }
  if (r.status !== 0) {
    throw new Error(`${command} ${argv.join(" ")} failed (${r.status}):\n${r.stderr}${r.stdout}`);
  }
  return r.stdout;
}

/** A file of the pair's asset set: fonts resolve under ATELIER_FONTS, the rest under the repo. */
function assetPath(file: string): string {
  return file.startsWith("fonts/")
    ? join(fonts, file.slice("fonts/".length))
    : join(REPO_ROOT, file);
}

const failures: string[] = [];
function check(pair: string, what: string, expected: unknown, got: unknown) {
  const same = canonical(expected) === canonical(got);
  process.stdout.write(`${same ? "ok  " : "FAIL"} ${pair} ${what}\n`);
  if (!same) {
    failures.push(
      `${pair} ${what}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(got)}`,
    );
  }
}

for (const id of wanted.length > 0 ? wanted : pairIds()) {
  const pair = loadPair(id);
  if (pair.status !== "ready" || pair.ours === undefined) {
    process.stdout.write(`skip ${id}: ${pair.status}\n`);
    continue;
  }
  const ours = pair.ours;
  const out = join(outRoot, id);
  mkdirSync(out, { recursive: true });

  // 1. Script → batch → accepted document (the SDK's golden runner; the accept pipeline's binary).
  const accepted = run("node", ["packages/sdk/scripts/golden.ts", ours.script, out]);
  const batch = readFileSync(join(out, "batch.json"));
  const state = /accepted ([0-9a-f]{64})/.exec(accepted)?.[1];

  // 2. Every asset file against its hash; the render document carries the render's files.
  const document = JSON.parse(readFileSync(join(out, "document.json"), "utf8")) as {
    assets: Record<string, { hash?: string }>;
  };
  const files: string[] = [];
  const hashes: Record<string, string> = {};
  for (const [asset, a] of Object.entries(ours.assets)) {
    const path = assetPath(a.render ?? a.file);
    const hash = blake3(readFileSync(path));
    check(id, `asset ${asset} (${a.render ?? a.file})`, a.render_blake3 ?? a.blake3, hash);
    const declared = document.assets[asset];
    if (declared === undefined) {
      throw new Error(`${id}: the document has no asset ${asset}`);
    }
    declared.hash = hash;
    files.push(path);
    hashes[hash] = path;
  }
  const renderDocPath = join(out, "render-document.json");
  const renderDocument = compact(document);
  writeFileSync(renderDocPath, renderDocument);

  // 3. Render: every frame's hash and the gates (a failing gate fails the worker's exit, so its
  // outcome is read from the gates' file, not the exit code).
  const film = join(out, "film.mp4");
  spawnSync(join(bin, "atelier-render-worker"), [renderDocPath, "film", film, ...files], {
    cwd: REPO_ROOT,
    stdio: ["ignore", "ignore", "inherit"],
  });
  const record = JSON.parse(readFileSync(`${film}.render.json`, "utf8")) as {
    report: {
      document: string;
      frame_hash: string;
      frames: [number, number];
      hashes: string[];
      render: Record<string, unknown>;
    };
  };
  const gates = Object.fromEntries(
    (
      JSON.parse(readFileSync(`${film}.gates.json`, "utf8")) as {
        lines: { gate: string; passed: boolean }[];
      }
    ).lines.map((l) => [l.gate, l.passed]),
  );
  const frames: FrameHashes = {
    backend: backendOf(record.report.render),
    context: record.report.frame_hash,
    frames: record.report.frames,
    hashes: record.report.hashes,
  };

  // 4. Telemetry: the measured motion spec of every shot, natively (ADR 0082).
  const shots = Object.entries(
    JSON.parse(readFileSync(renderDocPath, "utf8")).nodes as Record<string, { kind: string }>,
  )
    .filter(([, n]) => n.kind === "scene")
    .map(([key]) => key)
    .sort();
  const telemetry = JSON.parse(
    run(
      join(bin, "atelier-telemetry"),
      [],
      JSON.stringify({
        document: JSON.parse(readFileSync(renderDocPath, "utf8")),
        assets: hashes,
        shots,
      }),
    ),
  ) as unknown;

  const dir = join(GOLDEN_DIR, id);
  if (write) {
    const next: GoldenPair = {
      ...pair,
      ours: {
        ...ours,
        batch_sha256: sha256(batch),
        document: state ?? "",
        render_document: record.report.document,
        gates,
      },
    };
    writeFileSync(join(dir, "pair.json"), canonical(next));
    writeFileSync(join(dir, "document.json"), renderDocument);
    writeFileSync(join(dir, "frames.json"), canonical(frames));
    writeFileSync(join(dir, "telemetry.json"), canonical(telemetry));
    process.stdout.write(`wrote ${id}\n`);
    continue;
  }
  check(id, "batch", ours.batch_sha256, sha256(batch));
  if (ours.batch !== undefined) {
    check(id, "committed batch", sha256(readFileSync(join(REPO_ROOT, ours.batch))), sha256(batch));
  }
  check(id, "document state hash", ours.document, state);
  check(id, "render document state hash", ours.render_document, record.report.document);
  check(
    id,
    "committed render document",
    sha256(readFileSync(join(dir, "document.json"))),
    sha256(renderDocument),
  );
  check(id, "gates", ours.gates, gates);
  const pinned = JSON.parse(readFileSync(join(dir, "frames.json"), "utf8")) as FrameHashes;
  if (pinned.backend === frames.backend) {
    check(id, `frame hashes (${frames.frames.join("..")})`, pinned, frames);
  } else {
    process.stdout.write(
      `note ${id}: frame hashes pinned on ${pinned.backend}, rendered on ${frames.backend}; not compared\n`,
    );
  }
  check(
    id,
    "telemetry",
    sha256(readFileSync(join(dir, "telemetry.json"))),
    sha256(canonical(telemetry)),
  );
}

if (failures.length > 0) {
  process.stderr.write(`\n${failures.length} difference(s):\n${failures.join("\n")}\n`);
  process.exit(1);
}
