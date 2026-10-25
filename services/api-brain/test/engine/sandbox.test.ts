// The QuickJS host gives what the Node host gives (ADR 0058 §7, ADR 0074): for the five example
// scripts the same batch and the same source map, line for line and column for column; and the
// sandbox refuses what a script may not touch. Needs `build:engine`.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { runScript } from "@atelier/sdk/node";
import { compileInSandbox } from "../../src/engine/sandbox.ts";

const examples = new URL("../../../../packages/sdk/examples/", import.meta.url);

test("the sandbox compiles the five examples exactly as the Node host does", async () => {
  for (const name of [
    "01-tek-baslik",
    "02-kart-basliktan-sonra",
    "03-m2-0001-54-67",
    "04-celiski",
    "05-elle-sabitleme",
  ]) {
    const file = new URL(`${name}.ts`, examples).href;
    const node = await runScript(file);
    const result = compileInSandbox(readFileSync(new URL(file), "utf8"), file);
    assert.ok("compiled" in result, `${name}: ${JSON.stringify(result)}`);
    assert.deepEqual(result.compiled.op, node.op, `${name}: batch`);
    assert.deepEqual(result.compiled.map, node.map, `${name}: source map`);
  }
});

const head = 'import { script } from "@atelier/sdk";\n\nexport default script((f) => {\n';

test("the sandbox refuses the clock, the network and randomness by code", () => {
  for (const [body, code] of [
    ["  Date.now();\n", "clock"],
    ['  fetch("https://example.com");\n', "network"],
    ["  Math.random();\n", "random"],
    ["  while (true) {}\n", "time_limit"],
  ] as const) {
    const result = compileInSandbox(`${head}${body}});\n`, "file:///s.ts");
    assert.ok("refused" in result, `${body}: ${JSON.stringify(result)}`);
    assert.equal(result.refused.code, code, body);
  }
});

test("an SDK error and a runtime error come back on the script's line", () => {
  const twice = `${head}  f.color("color.ink", "#141311");\n  f.color("color.ink", "#141311");\n});\n`;
  const sdk = compileInSandbox(twice, "file:///s.ts");
  assert.ok("error" in sdk, JSON.stringify(sdk));
  assert.equal(sdk.error.loc?.line, 5, sdk.error.message);

  const thrown = compileInSandbox(`${head}  const x = undefined;\n  x.y();\n});\n`, "file:///s.ts");
  assert.ok("error" in thrown, JSON.stringify(thrown));
  assert.equal(thrown.error.loc?.line, 5, thrown.error.message);
});
