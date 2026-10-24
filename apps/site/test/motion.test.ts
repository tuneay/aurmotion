import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { motion as ui } from "@atelier/tokens";
import { spring as motionSpring } from "motion";
import { readMs, type Spring, spring, springAt, springs, t } from "../src/motion/tokens.ts";

const UI_SPRINGS: Record<string, Spring> = {
  quick: ui.quick,
  exit: ui.exit,
  move: ui.move,
  drag: ui.drag,
};

test("Motion's spring with our parameters is Apple's spring from the tokens", () => {
  for (const [name, s] of Object.entries({ ...UI_SPRINGS, ...springs })) {
    const params = spring(s);
    const generator = motionSpring({ keyframes: [0, 1], ...params });
    for (let ms = 0; ms <= 1500; ms += 10) {
      const step = generator.next(ms);
      // Motion snaps to the target once the spring is at rest; compare every frame before that.
      if (step.done) break;
      assert.ok(
        Math.abs(step.value - springAt(s, ms / 1000)) < 1e-4,
        `${name} at ${ms} ms: motion ${step.value}, tokens ${springAt(s, ms / 1000)}`,
      );
    }
  }
});

test("every site transition is a token spring or a token Bézier, never Motion's default", () => {
  for (const [name, value] of Object.entries(t)) {
    if (typeof value === "function") continue;
    const keys = Object.keys(value).sort().join(",");
    assert.ok(
      keys === "damping,mass,stiffness,type" || keys === "duration,ease",
      `${name} has keys ${keys}`,
    );
  }
});

test("film springs come from atelier.motion@1 unchanged", () => {
  // The base spring is HRK-10's floor: T 0.5 s, zero bounce.
  assert.deepEqual(springs.smooth, { response: 0.5, bounce: 0 });
  assert.deepEqual(springs.snappy, { response: 0.5, bounce: 0.15 });
  assert.deepEqual(springs.calm, { response: 0.55, bounce: 0 });
  assert.deepEqual(springs.bouncy, { response: 0.5, bounce: 0.3 });
});

test("the site's UI springs stay inside ADR 0025's bands", () => {
  for (const [name, s] of Object.entries(UI_SPRINGS)) {
    assert.ok(s.response >= 0.1 && s.response <= 0.5, `${name} response ${s.response}`);
    assert.ok(s.bounce <= 0.15, `${name} bounce ${s.bounce}`);
  }
  assert.ok(ui.exit.response <= ui.quick.response, "exit is never slower than entry");
});

test("reading time follows TYP-01", () => {
  assert.equal(readMs("ok"), 833);
  // The hero's first line pair: 29 characters at 17 per second.
  assert.equal(readMs("Direct motion with keyframes."), 1706);
});

test("no style sheet sets text in capitals (ADR 0025)", () => {
  const files: string[] = [];
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith(".css")) files.push(path);
    }
  };
  walk(new URL("../src", import.meta.url).pathname);
  assert.ok(files.length > 0);
  for (const file of files) {
    assert.doesNotMatch(readFileSync(file, "utf8"), /uppercase|small-caps/, file);
  }
});
