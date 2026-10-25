// The API's refusals and the web sign in (ADR 0079–0080): every route answers a typed error; a
// webhook is applied only with a fresh, matching signature; the web's way through AuthKit's
// pages mirrors the person and makes their organization.

import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { sign } from "../../src/identity/webhook.ts";
import { WEBHOOK_SECRET } from "./fake-workos.ts";
import { call, deliverAll, desktopSignIn, refresh, type World, world } from "./harness.ts";

let w: World;
before(async () => {
  w = await world({ web: true });
});
after(async () => {
  await w.close();
});

const unauthenticated = { status: 401, body: { error: { code: "unauthenticated" } } };

test("a request without a valid token is refused, and a wrong route or method is said", async () => {
  assert.deepEqual(await call(w.url, "/me", undefined), unauthenticated);
  assert.deepEqual(await call(w.url, "/me", "not-a-jwt"), unauthenticated);
  assert.deepEqual(await call(w.url, "/me", "eyJhbGciOiJub25lIn0.e30."), unauthenticated);
  const person = w.workos.signUp("ece@example.com", "Ece", null);
  w.workos.onPage = person.id;
  const tokens = await desktopSignIn(w.workos);
  const [head, body] = tokens.access_token.split(".");
  assert.deepEqual(await call(w.url, "/me", `${head}.${body}.AAAA`), unauthenticated);
  assert.deepEqual(await call(w.url, "/nowhere", tokens.access_token), {
    status: 404,
    body: { error: { code: "not_found" } },
  });
  assert.deepEqual(await call(w.url, "/me", tokens.access_token, "POST"), {
    status: 405,
    body: { error: { code: "method_not_allowed" } },
  });
  // The person was not mirrored yet (no webhook): the token's user is fetched from WorkOS and
  // given an organization on the first /me.
  const me = await call(w.url, "/me", tokens.access_token);
  assert.equal(me.status, 200);
  assert.equal((me.body as { user: { name: string } }).user.name, "Ece");
});

test("a token for an organization the person is not in is forbidden", async () => {
  const owner = w.workos.signUp("deniz@example.com", "Deniz", "Kaya");
  const outsider = w.workos.signUp("ayse@example.com", "Ayşe", null);
  const team = w.workos.team("Stüdyo", [[owner.id, "owner"]]);
  await deliverAll(w, 0);
  w.workos.onPage = outsider.id;
  const tokens = await desktopSignIn(w.workos);
  // WorkOS itself refuses to scope a refresh to an organization the person is not in; a token
  // that names one anyway (a membership removed after it was issued) is refused here.
  await assert.rejects(refresh(w.workos, tokens.refresh_token, team.id), /authenticate 400/);
  w.workos.onPage = owner.id;
  const ownerTokens = await refresh(
    w.workos,
    (await desktopSignIn(w.workos)).refresh_token,
    team.id,
  );
  assert.equal((await call(w.url, "/me", ownerTokens.access_token)).status, 200);
  for (const m of w.workos.memberships.values()) {
    if (m.organization_id === team.id) w.workos.memberships.delete(m.id);
  }
  await w.api.sql`update memberships set status = 'inactive'
    where organization_id = (select id from organizations where workos_id = ${team.id})`;
  assert.deepEqual(await call(w.url, "/me", ownerTokens.access_token), {
    status: 403,
    body: { error: { code: "forbidden" } },
  });
});

test("a webhook needs a fresh signature over the body as sent", async () => {
  const person = w.workos.signUp("mert@example.com", "Mert", null);
  const event = w.workos.events.at(-1);
  assert.ok(event);
  const body = JSON.stringify(event);
  const post = async (signature: string | undefined, payload = body) =>
    await fetch(`${w.url}/webhooks/workos`, {
      method: "POST",
      headers: signature === undefined ? {} : { "WorkOS-Signature": signature },
      body: payload,
    });
  const bad = { error: { code: "bad_signature" } };
  for (const signature of [
    undefined,
    "t=1, v1=00",
    sign(body, "whsec_wrong", Date.now()),
    sign(body, WEBHOOK_SECRET, Date.now() - 301_000),
  ]) {
    const response = await post(signature);
    assert.equal(response.status, 401);
    assert.deepEqual(await response.json(), bad);
  }
  // A signature over another body.
  const tampered = body.replace("mert@example.com", "evil@example.com");
  assert.equal((await post(sign(body, WEBHOOK_SECRET, Date.now()), tampered)).status, 401);
  const [none] = await w.api.sql`select 1 from users where workos_id = ${person.id}`;
  assert.equal(none, undefined, "no refused delivery changed anything");
  assert.equal((await w.workos.deliver(w.url, event)).status, 200);
  const [mirrored] = await w.api.sql<{ email: string }[]>`
    select email from users where workos_id = ${person.id}`;
  assert.equal(mirrored?.email, "mert@example.com");
});

test("the web signs up through AuthKit's page and comes back with an organization", async () => {
  const start = await fetch(`${w.url}/auth/sign-up`, { redirect: "manual" });
  assert.equal(start.status, 302);
  const authorize = new URL(start.headers.get("location") ?? "");
  assert.equal(authorize.pathname, "/user_management/authorize");
  assert.equal(authorize.searchParams.get("screen_hint"), "sign-up");
  assert.equal(authorize.searchParams.get("redirect_uri"), `${w.url}/auth/callback`);
  const cookie = (start.headers.get("set-cookie") ?? "").split(";")[0] ?? "";
  assert.match(cookie, /^atelier_auth_state=[\w-]{22}$/);
  // The person signs up on the page and is sent back with a code.
  const person = w.workos.signUp("zeynep@example.com", "Zeynep", "Ak");
  w.workos.onPage = person.id;
  const page = await fetch(authorize, { redirect: "manual" });
  const callback = page.headers.get("location") ?? "";
  const back = await fetch(callback, { redirect: "manual", headers: { cookie } });
  assert.equal(back.status, 303);
  assert.equal(back.headers.get("location"), "http://site.test/hesap?account=ready");
  const rows = await w.api.sql<{ name: string; role: string }[]>`
    select o.name, m.role from users u join memberships m on m.user_id = u.id
    join organizations o on o.id = m.organization_id where u.workos_id = ${person.id}`;
  assert.deepEqual([...rows], [{ name: "Zeynep Ak", role: "owner" }]);
  // Another sign in's state is refused; a page error goes back as an error.
  const forged = await fetch(callback.replace(/state=[^&]+/, "state=forged"), {
    redirect: "manual",
    headers: { cookie },
  });
  assert.equal(forged.status, 400);
  const denied = await fetch(`${w.url}/auth/callback?error=access_denied`, { redirect: "manual" });
  assert.equal(denied.headers.get("location"), "http://site.test/hesap?account=error");
});
