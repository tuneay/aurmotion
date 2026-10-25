// What the tests share: the package's surface, the derived files' builder, and a film read from a
// folder of the golden set or the fixtures.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { type Film, REPO_ROOT, readFilm } from "../src/index.ts";
import { buildReports } from "../src/reports.ts";

export * from "../src/index.ts";

/** The derived files, as `scripts/verify.ts` builds them. */
export const buildReportsForTest = buildReports;

/** A film measured into `evals/<dir>`. */
export function filmAt(dir: string): Film {
  const read = (name: string) =>
    JSON.parse(readFileSync(join(REPO_ROOT, "evals", dir, name), "utf8")) as never;
  return readFilm(read("document.json"), read("telemetry.json"));
}
