// The script's grammar in the sandbox (ADR 0074): types stripped in place so lines and columns
// stay the script's own; only `@atelier/sdk` imports; one default export of a script.

import assert from "node:assert/strict";
import { test } from "node:test";
import { bundle, linkScript, ScriptShapeError } from "../../src/engine/bundle.ts";

const script = `import { ms, script } from "@atelier/sdk";
import type { Compiled } from "@atelier/sdk";

export default script((f) => {
  const x: number = 1;
  f.color("color.paper", "#f2efe8");
});
`;

test("the linked script keeps every line where it was", () => {
  const linked = linkScript(script);
  const before = script.split("\n");
  const after = linked.split("\n");
  assert.equal(after.length, before.length);
  assert.equal(after[0], "const { ms, script } = __sdk;");
  assert.equal(after[3], "const __main = script((f) => {");
  // The color call's column is unchanged.
  assert.equal(after[5]?.indexOf("f.color"), before[5]?.indexOf("f.color"));
  assert.equal(after[4]?.indexOf("= 1"), before[4]?.indexOf("= 1"));
});

test("a script outside the sandbox's grammar is refused by name", () => {
  assert.throws(
    () => linkScript(`import { readFileSync } from "node:fs";\nexport default 1;\n`),
    ScriptShapeError,
  );
  assert.throws(() => linkScript(`import { script } from "@atelier/sdk";\n`), ScriptShapeError);
  assert.throws(() => linkScript(`export default 1;\nexport default 2;\n`), ScriptShapeError);
  assert.throws(
    () => linkScript(`import * as fs from "node:fs";\nexport default 1;\n`),
    ScriptShapeError,
  );
});

test("the module has the SDK, the script after it and one entry", () => {
  const module = bundle(script, "file:///s.ts");
  assert.equal(module.match(/^export function compile\(\)/gm)?.length, 1);
  assert.ok(module.includes('__m["film"]'));
  assert.ok(module.includes('__m["quickjs"]'));
  assert.ok(!module.includes('__m["node"]'), "the Node host never enters the sandbox");
  const from = module.indexOf("const region = ") + "const region = ".length;
  const region = module.slice(from, module.indexOf(";\n", from));
  const { first, lines, source } = JSON.parse(region) as {
    first: number;
    lines: number;
    source: string;
  };
  assert.equal(source, linkScript(script), "the host reads the text the sandbox runs");
  const moduleLines = module.split("\n");
  assert.equal(moduleLines[first - 1], "const { ms, script } = __sdk;");
  assert.equal(lines, script.split("\n").length);
});
