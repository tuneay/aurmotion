// The QuickJS host's two corrections (ADR 0074): QuickJS reports UTF-8 byte columns and the last
// source position before a call; the host turns them into V8's UTF-16 column of the called name.
// The sandbox itself is tested in the brain (`services/api-brain/test/engine/sandbox.test.ts`).

import assert from "node:assert/strict";
import { test } from "node:test";
import { callAt, calls, locOf, offsetOf } from "../src/quickjs.ts";

test("a byte column becomes a UTF-16 offset", () => {
  const source = 'a\n  const s = "ğğğğ"; f.color("x", s);\n';
  // `s` in the call: column 34 in characters, 38 in UTF-8 bytes (four two-byte letters before it).
  const offset = offsetOf(source, 2, 38);
  assert.equal(source[offset], "s");
  assert.deepEqual(locOf(source, offset), { line: 2, column: 34 });
});

test("the called name is found around the position QuickJS reports", () => {
  const source = [
    "f.constraint(",
    '  "title_hold",',
    "  out.start.after(inn.end, ms(1700)),",
    '  "Cümle (bir) ekranda kalır",',
    ");",
    'f.constraint("c", a.after(b, ms(0)), "x");',
  ].join("\n");
  const spans = calls(source);
  // QuickJS points at `ms` of the third line; the frame's function is `constraint`.
  const msAt = source.indexOf("ms(1700)");
  const call = callAt(spans, "constraint", msAt);
  assert.deepEqual(call && locOf(source, call.start), { line: 1, column: 3 });
  // The same position read for `after` finds `after`, not `constraint`.
  const after = callAt(spans, "after", msAt);
  assert.deepEqual(after && locOf(source, after.start), { line: 3, column: 13 });
  // On one line, the nearest call of the name holding the position wins.
  const one = callAt(spans, "constraint", source.indexOf("ms(0)"));
  assert.deepEqual(one && locOf(source, one.start), { line: 6, column: 3 });
});

test("strings, templates and comments hide their parentheses", () => {
  // The script text holds template literals; the dollar sign is joined in so this file has none.
  const d = "$";
  const source = [
    `f.a("not(a call", \`t ${d}{g(1)} (x\`, /* h( */ 2); // i(`,
    `f.b(\`${d}{ {k: j(2)}.k }\`);`,
  ].join("\n");
  const names = calls(source).map((c) => c.name);
  assert.deepEqual(names, ["a", "g", "b", "j"]);
});
