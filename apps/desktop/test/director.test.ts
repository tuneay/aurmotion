// The director panel's words (ADR 0098–0099): the frames each change would change, measured;
// a leak said as an error; the request's cost as a measurement; the feel sliders' request.
import assert from "node:assert/strict";
import { test } from "node:test";
import type { SuggestionView } from "@atelier/types/desktop";
import {
  costWords,
  feelRequest,
  framesWords,
  placeWords,
  statusWords,
  stepWords,
  takeable,
  takeWords,
} from "../src/director.ts";

test("a change's frames are said from their hashes, a leak as an error", () => {
  assert.equal(framesWords({ state: "unmeasured" }), null);
  assert.deepEqual(framesWords({ state: "computing", done: 30, total: 120 }), {
    text: "kareler hash'leniyor · 30 / 120",
    error: false,
  });
  assert.deepEqual(framesWords({ state: "ready", changed: 19, unchanged: 221, outside: 0 }), {
    text: "19 kare değişir · kalan 221 kare aynı, hash eşit",
    error: false,
  });
  const leak = framesWords({ state: "ready", changed: 22, unchanged: 218, outside: 3 });
  assert.equal(leak?.error, true);
  assert.match(leak?.text ?? "", /kapsam dışında 3 kare değişiyor$/);
  assert.equal(
    framesWords({ state: "ready", changed: 0, unchanged: 60, outside: 0 })?.text,
    "hiçbir kare değişmez · 60 kare aynı",
  );
  assert.deepEqual(framesWords({ state: "refused", text: "locked" }), {
    text: "şimdiki durumda uygulanamıyor: locked",
    error: true,
  });
});

test("the cost is a measurement in list dollars, seconds and calls", () => {
  const words = costWords({ usd: 0.6149, seconds: 41.4, calls: 4, tokens: 90_000 });
  assert.match(words, /0,61/);
  assert.match(words, /41 sn · 4 çağrı$/);
});

test("statuses and places are words, without capitals", () => {
  assert.equal(statusWords("partial"), "kısmen alındı");
  assert.equal(statusWords("rejected"), "reddedildi");
  assert.equal(placeWords({ frame: 36, layer: "mark", scene: "sh02" }), "kare 36 · mark · sh02");
  assert.equal(placeWords({ frame: 0, scene: "film" }), "kare 0 · bütün film");
});

test("the feel sliders ask for the feels moved, never a feel and its opposite", () => {
  assert.deepEqual(feelRequest({ premium: 2, energetic: 0, calm: 1 }), {
    feels: [
      { feel: "premium", steps: 2 },
      { feel: "calm", steps: 1 },
    ],
    problem: null,
  });
  const both = feelRequest({ premium: 0, energetic: 1, calm: 1 });
  assert.deepEqual(both.feels, []);
  assert.ok(both.problem);
  assert.equal(stepWords(0), "hiç");
  assert.equal(stepWords(3), "çok");
  assert.equal(stepWords(9), "çok");
});

test("a change the current state refuses is not offered; the action counts the chosen", () => {
  const s: SuggestionView = {
    index: 0,
    title: "işaret sağa",
    source: "director",
    alternative: false,
    status: "open",
    trying: true,
    frames: { state: "unmeasured" },
    changes: [
      { label: "x", taken: false, frames: { state: "unmeasured" } },
      { label: "boyut", taken: false, frames: { state: "refused", text: "yok" } },
      { label: "renk", taken: false, frames: { state: "computing", done: 1, total: 2 } },
    ],
  };
  assert.deepEqual(takeable(s), [0, 2]);
  assert.equal(takeWords(3, 3), "Hepsini al");
  assert.equal(takeWords(1, 3), "Seçilenleri al (1 / 3)");
});
