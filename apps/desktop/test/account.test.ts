// The account's words and color (ADR 0079): roles in Turkish, one color per person, the status
// bar's word for the cloud.
import assert from "node:assert/strict";
import { test } from "node:test";
import { cloudStatus, memberRoleName, personColor } from "../src/account.ts";

test("roles are named as urun-akisi.md §7 names them", () => {
  assert.equal(memberRoleName("owner"), "sahip");
  assert.equal(memberRoleName("editor"), "editör");
  assert.equal(memberRoleName("commenter"), "yorumcu");
  assert.equal(memberRoleName("member"), "member");
});

test("a person has one of the six colors, the same every time", () => {
  const color = personColor("tuna@example.com");
  assert.ok(color >= 1 && color <= 6);
  assert.equal(personColor("tuna@example.com"), color);
});

test("the status bar says offline, or why the sign in failed, and nothing otherwise", () => {
  assert.equal(cloudStatus({ state: "offline" })?.text, "çevrimdışı");
  assert.equal(cloudStatus({ state: "offline" })?.error, false);
  const failed = cloudStatus({
    state: "signed_out",
    problem: { text: "Giriş tamamlanmadı.", detail: "access_denied" },
  });
  assert.deepEqual(failed, { text: "Giriş tamamlanmadı.", detail: "access_denied", error: true });
  assert.equal(cloudStatus({ state: "signed_out" }), null);
  assert.equal(cloudStatus({ state: "unconfigured" }), null);
  assert.equal(cloudStatus({ state: "signed_in", name: "Tuna", email: "t@e.com" }), null);
});
