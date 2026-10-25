// What each arm reads about its format (ADR 0076). Both arms get the same system prompt (the
// directive set as it is) and the same library cards, look and shot list; only the format's
// reference differs, built mechanically from sources the repository already holds:
//
// - the SDK arm: the motion designer directive's own SDK section ("The SDK, by example" and the
//   surface list), which the system prompt already carries; the editor gets it as its reference;
// - the raw arm: `spec/04` §2–§3 (operations and paths, verbatim) and the same example film the
//   SDK section shows, compiled to its batch: the identical film in the other format.

import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { compileInSandbox } from "../engine/sandbox.ts";
import { section } from "../model/prompt.ts";

const ROOT = new URL("../../../../", import.meta.url);
const read = (path: string): string => readFileSync(new URL(path, ROOT), "utf8");

/** A part of a Markdown file from one heading to the next heading of the same level or above. */
function part(text: string, heading: string): string {
  const start = text.indexOf(heading);
  if (start < 0) {
    throw new Error(`no \`${heading}\` to take`);
  }
  const level = heading.match(/^#+/)?.[0].length ?? 2;
  const rest = text.slice(start + heading.length);
  const next = rest.search(new RegExp(`\\n#{1,${level}} `));
  return text.slice(start, next < 0 ? text.length : start + heading.length + next).trim();
}

/** The SDK arm's reference: the directive's SDK section. */
export function sdkReference(): string {
  const role = read("directives/roles/motion-designer.md");
  return section("format-reference", part(role, "## The SDK, by example"));
}

/** The raw arm's reference: the operations and paths of `spec/04`, and the directive's example
 * film as the batch the SDK compiles it to. */
export function rawReference(): string {
  const spec = read("spec/04-operasyonlar.md");
  const fixture = new URL("directives/fixtures/motion-designer-example.ts", ROOT);
  const result = compileInSandbox(
    readFileSync(fixture, "utf8"),
    pathToFileURL(fixture.pathname).href,
  );
  if (!("compiled" in result)) {
    throw new Error(`the directive's example does not compile: ${JSON.stringify(result)}`);
  }
  return section(
    "format-reference",
    [
      "You write operations (`spec/04`, the operation log's grammar), not a script. Below: the operations and the writable paths, then the example film of your directive as one `batch` operation, the same film its script describes.",
      part(spec, "## 2. Operasyon türleri"),
      part(spec, "## 3. Yollar"),
      "### The directive's example film as operations",
      JSON.stringify(result.compiled.op, null, 2),
    ].join("\n\n"),
  );
}
