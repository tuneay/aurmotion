import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { test } from "node:test";
import { questions } from "../src/content/faq.ts";
import { formats, reel } from "../src/content/films.ts";
import {
  bestYearlySaving,
  dollars,
  plans,
  priceOf,
  YEARLY_MONTHS_PAID,
  yearlySavingOf,
} from "../src/content/pricing.ts";
import { daysLeft, endsLabel, promo } from "../src/content/promo.ts";

const ROOT = new URL("../../../", import.meta.url);

test("exactly one plan is recommended, and it is a paid one", () => {
  const recommended = plans.filter((p) => p.recommended);
  assert.equal(recommended.length, 1);
  assert.ok((recommended[0]?.monthly ?? 0) > 0);
});

test("yearly billing is ten months for twelve, in whole dollars", () => {
  for (const plan of plans) {
    const yearly = priceOf(plan, "yearly", null);
    assert.equal(yearly.charge, plan.monthly * YEARLY_MONTHS_PAID, plan.id);
    assert.ok(Number.isInteger(yearly.perMonth), `${plan.id}: ${yearly.perMonth} a month`);
    assert.equal(yearly.before, null);
  }
});

test("the offer comes off whole dollars, so no price on the page is rounded", () => {
  for (const plan of plans.filter((p) => p.monthly > 0)) {
    const base = priceOf(plan, "yearly", null).perMonth;
    const exact = base * (1 - promo.yearlyOff);
    assert.ok(Math.abs(exact - Math.round(exact)) < 1e-9, `${plan.id}: ${exact}`);
    const offer = priceOf(plan, "yearly", promo.yearlyOff);
    assert.equal(offer.before, base);
    assert.equal(offer.charge, offer.perMonth * 12);
  }
  // The offer never touches monthly billing or the free plan.
  for (const plan of plans) {
    assert.equal(priceOf(plan, "monthly", promo.yearlyOff).before, null);
  }
});

test("the billing switch names the saving the plans really give", () => {
  // Two months free is 16.7%; with the offer, Pro goes from $36 to $21 a month.
  assert.equal(bestYearlySaving(null), 17);
  assert.equal(bestYearlySaving(0.3), 42);
});

test("the dollars a plan saves yearly are twelve months less what yearly charges", () => {
  const pro = plans.find((p) => p.id === "pro");
  assert.ok(pro);
  // $36 a month is $432 a year; yearly is $360, or $252 in the offer's first year.
  assert.equal(yearlySavingOf(pro, null), 72);
  assert.equal(yearlySavingOf(pro, 0.3), 180);
  const free = plans.find((p) => p.id === "free");
  assert.ok(free);
  assert.equal(yearlySavingOf(free, 0.3), 0);
});

test("dollars print whole when whole, with thousands separated", () => {
  assert.equal(dollars(0), "$0");
  assert.equal(dollars(2000), "$2,000");
  assert.equal(dollars(32.5), "$32.50");
});

test("the offer's end counts the last day and names the date until the final week", () => {
  const day = (iso: string) => Date.parse(iso);
  assert.equal(daysLeft("2026-12-01", day("2026-12-01T23:59:00Z")), 1);
  assert.equal(daysLeft("2026-12-01", day("2026-12-02T00:00:00Z")), 0);
  assert.equal(endsLabel("2026-12-01", null), "Ends Dec 1");
  assert.equal(endsLabel("2026-12-01", day("2026-10-25T12:00:00Z")), "Ends Dec 1");
  assert.equal(endsLabel("2026-12-01", day("2026-11-27T12:00:00Z")), "Ends in 5 days");
  assert.equal(endsLabel("2026-12-01", day("2026-12-01T08:00:00Z")), "Ends today");
});

test("every answer names the document it rests on", () => {
  for (const { q, source } of questions) {
    if (source === "draft") continue;
    const path = source.split(" ")[0] ?? "";
    assert.ok(existsSync(new URL(path, ROOT)), `${q}: ${source}`);
  }
});

test("film slots are unique and play from public/films", () => {
  const all = [reel, formats.lead, formats.side, ...formats.row];
  assert.equal(new Set(all.map((f) => f.slot)).size, all.length);
  for (const f of all) {
    assert.equal(f.src, `/films/${f.slot}.mp4`);
    assert.equal(f.poster, `/films/${f.slot}.jpg`);
  }
});
