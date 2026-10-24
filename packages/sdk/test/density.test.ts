// The ratchet of ADR 0062 §2: over the five examples, the SDK's scripts stay at least as dense
// as the first experiment measured them against the hand-written raw batches
// (docs/a4.0-sdk-deney-raporu.md §3). A change to the SDK or the example scripts that makes them
// wordier fails here; a denser SDK raises these floors (FELSEFE principle 1).
import assert from "node:assert/strict";
import { test } from "node:test";
import { measure, total } from "../experiment/density.ts";

/** The floors: the 2026-10-24 measurement, rounded down to one decimal. */
const FLOORS = {
  readableBytes: 2.2,
  readableTokens: 1.9,
  compactBytes: 1.2,
  compactTokens: 1.5,
};

test("the SDK scripts are at least as dense as first measured (ADR 0062)", async () => {
  const rows = await measure();
  assert.equal(rows.length, 5);
  const sdkBytes = total(rows, "sdkBytes");
  const sdkTokens = total(rows, "sdkTokens");
  const ratios = {
    readableBytes: total(rows, "rawBytes") / sdkBytes,
    readableTokens: total(rows, "rawTokens") / sdkTokens,
    compactBytes: total(rows, "rawCompactBytes") / sdkBytes,
    compactTokens: total(rows, "rawCompactTokens") / sdkTokens,
  };
  for (const [name, floor] of Object.entries(FLOORS)) {
    const got = ratios[name as keyof typeof FLOORS];
    assert.ok(got >= floor, `${name}: ${got.toFixed(3)} fell under the floor ${floor}`);
  }
});
