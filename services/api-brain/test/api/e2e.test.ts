// End to end (A8.2's definition of done, ADR 0079–0080), against the fake WorkOS and a real
// Postgres: a sign up on AuthKit's page → the webhook → the person and their own organization in
// Postgres → the desktop's sign in (PKCE) → `/me` → the refresh into the organization → the
// rotation → the sign out, after which neither the access token nor the refresh token works.
// Then the leak test: no token, code, key or secret in any log line or any row.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { call, deliverAll, desktopSignIn, refresh, type World, world } from "./harness.ts";
import { REDACTED_PATTERNS_FOR_TEST } from "./leak.ts";

let w: World;
before(async () => {
  w = await world();
});
after(async () => {
  await w.close();
});

const ME = JSON.parse(readFileSync(new URL("./me.json", import.meta.url), "utf8")) as unknown;

/** The same keys at every level and the same kinds of values: the desktop reads this shape. */
function sameShape(actual: unknown, expected: unknown, at = "me"): void {
  if (Array.isArray(expected)) {
    assert.ok(Array.isArray(actual), `${at} is a list`);
    for (const [i, item] of actual.entries()) sameShape(item, expected[0], `${at}[${i}]`);
    return;
  }
  if (typeof expected === "object" && expected !== null) {
    assert.ok(typeof actual === "object" && actual !== null, `${at} is an object`);
    assert.deepEqual(Object.keys(actual).sort(), Object.keys(expected).sort(), `${at}'s keys`);
    for (const [k, v] of Object.entries(expected)) {
      sameShape((actual as Record<string, unknown>)[k], v, `${at}.${k}`);
    }
    return;
  }
  assert.equal(typeof actual, typeof expected, `${at}'s type`);
}

test("sign up, webhook, Postgres, desktop sign in, /me, refresh, sign out", async (t) => {
  // The web sign up: AuthKit's page makes the user; WorkOS sends user.created.
  const person = w.workos.signUp("tuna@example.com", "Tuna", "Akgün");
  let delivered = await deliverAll(w, 0);
  // The webhook mirrored the person and made their organization in WorkOS, whose own events
  // (organization.created, organization_membership.created) come next; delivered twice, they
  // change nothing the second time.
  delivered = await deliverAll(w, 1);
  await deliverAll(w, 1);
  const rows = await w.api.sql<{ email: string; name: string; role: string; status: string }[]>`
    select u.email, o.name, m.role, m.status from users u
    join memberships m on m.user_id = u.id join organizations o on o.id = m.organization_id
    where u.workos_id = ${person.id}`;
  assert.deepEqual(
    [...rows],
    [{ email: "tuna@example.com", name: "Tuna Akgün", role: "owner", status: "active" }],
  );
  const [counts] = await w.api.sql<{ events: number; orgs: number }[]>`
    select (select count(*)::int from workos_events) as events,
           (select count(*)::int from organizations) as orgs`;
  assert.deepEqual(counts, { events: 3, orgs: 1 });

  // The desktop's sign in.
  w.workos.onPage = person.id;
  const started = performance.now();
  const first = await desktopSignIn(w.workos);
  const signedIn = performance.now();
  assert.equal(first.organization_id, undefined, "a first sign in carries no organization");
  const unscoped = await call(w.url, "/me", first.access_token);
  assert.equal(unscoped.status, 200);
  const me0 = unscoped.body as { organization: unknown; organizations: { workos_id: string }[] };
  assert.equal(me0.organization, null);
  const org = me0.organizations[0]?.workos_id ?? "";
  const scoped = await refresh(w.workos, first.refresh_token, org);
  const me = await call(w.url, "/me", scoped.access_token);
  const done = performance.now();
  assert.equal(me.status, 200);
  sameShape(me.body, ME);
  const body = me.body as {
    user: { email: string; name: string };
    organization: { name: string; role: string };
  };
  assert.equal(body.user.email, "tuna@example.com");
  assert.equal(body.user.name, "Tuna Akgün");
  assert.deepEqual(
    { name: body.organization.name, role: body.organization.role },
    { name: "Tuna Akgün", role: "owner" },
  );
  t.diagnostic(
    `sign in without the person: ${(done - started).toFixed(1)} ms ` +
      `(code ${(signedIn - started).toFixed(1)}, /me + refresh + /me ${(done - signedIn).toFixed(1)})`,
  );

  // The refresh rotates: the spent token is refused.
  const next = await refresh(w.workos, scoped.refresh_token);
  await assert.rejects(refresh(w.workos, scoped.refresh_token), /authenticate 400/);
  assert.equal((await call(w.url, "/me", next.access_token)).status, 200);

  // The sign out: the session ends at WorkOS and here.
  assert.equal((await call(w.url, "/auth/logout", next.access_token, "POST")).status, 204);
  assert.equal((await call(w.url, "/auth/logout", next.access_token, "POST")).status, 204);
  const after = await call(w.url, "/me", next.access_token);
  assert.deepEqual(after, { status: 401, body: { error: { code: "session_ended" } } });
  await assert.rejects(refresh(w.workos, next.refresh_token), /authenticate 400/);
  delivered = await deliverAll(w, delivered);
  assert.ok(delivered > 3);
});

test("nothing secret reaches a log line or a row", async () => {
  assert.ok(w.lines.length > 10, "the flow logged its requests");
  const log = w.lines.join("\n");
  for (const secret of w.workos.secrets) {
    assert.ok(!log.includes(secret), "a secret the fake handed out is in the log");
  }
  for (const pattern of REDACTED_PATTERNS_FOR_TEST) {
    assert.doesNotMatch(log, pattern);
  }
  // Every row of every table, as text.
  const tables = await w.api.sql<{ table_name: string }[]>`
    select table_name from information_schema.tables where table_schema = 'public'`;
  let dump = "";
  for (const { table_name } of tables) {
    const rows = await w.api.sql.unsafe(`select * from ${table_name}`);
    dump += JSON.stringify(rows);
  }
  assert.ok(dump.includes("tuna@example.com"), "the dump has the rows");
  for (const secret of w.workos.secrets) {
    assert.ok(!dump.includes(secret), "a secret the fake handed out is in a row");
  }
});
