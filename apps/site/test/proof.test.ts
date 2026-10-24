import assert from "node:assert/strict";
import { test } from "node:test";
import {
  CHANGE,
  changedFrames,
  describeFrame,
  FILM,
  FRAMES,
  identicalFrames,
  LANDING,
} from "../src/content/proof.ts";
import { springs } from "../src/motion/tokens.ts";

test("the proof's numbers add up to the film", () => {
  assert.equal(FRAMES, 240);
  assert.equal(changedFrames.length + identicalFrames, FRAMES);
});

test("only the landing changes: nothing before it, nothing once both springs have settled", () => {
  assert.ok(changedFrames.length > 0);
  for (const frame of changedFrames) {
    assert.ok(frame > LANDING.frame, `frame ${frame} is before the landing`);
    assert.ok(frame < LANDING.frame + FILM.fps, `frame ${frame} is more than a second after it`);
  }
});

test("the change is the one the request names", () => {
  assert.deepEqual(CHANGE.before.spring, springs.bouncy);
  assert.deepEqual(CHANGE.after.spring, springs.snappy);
});

test("the counts the page prints are pinned", () => {
  // If a token or the model changes, this fails and the copy is re-read before it ships.
  assert.equal(changedFrames.length, 22);
  assert.equal(identicalFrames, 218);
  assert.deepEqual([changedFrames[0], changedFrames.at(-1)], [121, 142]);
});

test("the scrubber describes frames from the same model", () => {
  assert.deepEqual(describeFrame(0), { frame: 0, time: "0:00.00", changed: false });
  assert.deepEqual(describeFrame(121), { frame: 121, time: "0:05.04", changed: true });
  assert.deepEqual(describeFrame(FRAMES - 1), { frame: 239, time: "0:09.96", changed: false });
  const described = Array.from({ length: FRAMES }, (_, f) => describeFrame(f).changed);
  assert.equal(described.filter(Boolean).length, changedFrames.length);
});
