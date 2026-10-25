// The identity's pure parts (ADR 0079–0080), without network or database: access token
// verification refuses every wrong token before trusting a claim; the webhook signature binds
// the body and the time; the log never carries a credential.

import assert from "node:assert/strict";
import { generateKeyPairSync, sign as rsaSign } from "node:crypto";
import { test } from "node:test";
import { Log, redact } from "../../src/api/log.ts";
import { actorOf } from "../../src/identity/session.ts";
import { Jwks, TokenError, verifyAccessToken } from "../../src/identity/token.ts";
import { sign, verifySignature } from "../../src/identity/webhook.ts";

const keys = generateKeyPairSync("rsa", { modulusLength: 2048 });
const other = generateKeyPairSync("rsa", { modulusLength: 2048 });
const ISS = "https://api.workos.com";
const NOW = 1_761_400_000;

function jwt(
  claims: Record<string, unknown>,
  header: Record<string, unknown> = { alg: "RS256", kid: "k1" },
  key = keys.privateKey,
): string {
  const part = (v: unknown) => Buffer.from(JSON.stringify(v)).toString("base64url");
  const head = `${part(header)}.${part(claims)}`;
  return `${head}.${rsaSign("RSA-SHA256", Buffer.from(head), key).toString("base64url")}`;
}

function jwks(now = () => 0): { jwks: Jwks; fetched: () => number } {
  let fetched = 0;
  const set = new Jwks(
    "https://api.workos.com/sso/jwks/client_1",
    async () => {
      fetched += 1;
      return { keys: [{ ...keys.publicKey.export({ format: "jwk" }), kid: "k1", use: "sig" }] };
    },
    now,
  );
  return { jwks: set, fetched: () => fetched };
}

const good = {
  iss: ISS,
  sub: "user_1",
  sid: "session_1",
  org_id: "org_1",
  role: "owner",
  exp: NOW + 300,
  iat: NOW,
};

async function fault(token: string, issuers = [ISS], set = jwks().jwks): Promise<string> {
  try {
    await verifyAccessToken(token, set, issuers, NOW);
    return "accepted";
  } catch (e) {
    assert.ok(e instanceof TokenError);
    return e.fault;
  }
}

test("a WorkOS access token verifies and gives its user, session and organization", async () => {
  const claims = await verifyAccessToken(jwt(good), jwks().jwks, [ISS, `${ISS}/`], NOW);
  assert.deepEqual(claims, {
    sub: "user_1",
    sid: "session_1",
    orgId: "org_1",
    role: "owner",
    exp: NOW + 300,
  });
  const { org_id: _, role: __, ...unscoped } = good;
  const plain = await verifyAccessToken(jwt(unscoped), jwks().jwks, [ISS], NOW);
  assert.equal(plain.orgId, undefined);
});

test("every wrong token is refused for what is wrong with it", async () => {
  const none = `${Buffer.from('{"alg":"none"}').toString("base64url")}.${Buffer.from(JSON.stringify(good)).toString("base64url")}.`;
  assert.equal(await fault(none), "algorithm");
  assert.equal(await fault(jwt(good, { alg: "HS256", kid: "k1" })), "algorithm");
  assert.equal(await fault(jwt(good, { alg: "RS256" })), "malformed");
  assert.equal(await fault("a.b"), "malformed");
  assert.equal(await fault(jwt(good, { alg: "RS256", kid: "k2" })), "unknown_key");
  assert.equal(await fault(jwt(good, undefined, other.privateKey)), "signature");
  assert.equal(await fault(jwt({ ...good, exp: NOW - 31 })), "expired");
  assert.equal(await fault(jwt({ ...good, exp: NOW - 29 })), "accepted");
  assert.equal(await fault(jwt({ ...good, iat: NOW + 31 })), "not_yet_valid");
  assert.equal(await fault(jwt({ ...good, iss: "https://evil.example" })), "issuer");
  assert.equal(await fault(jwt(good), ["https://other.example"]), "issuer");
  const { sid: _, ...noSession } = good;
  assert.equal(await fault(jwt(noSession)), "claims");
  const [head, body] = jwt(good).split(".");
  const swapped = Buffer.from(JSON.stringify({ ...good, sub: "user_2" })).toString("base64url");
  assert.equal(await fault(`${head}.${swapped}.${jwt(good).split(".")[2]}`), "signature");
  assert.ok(body);
});

test("an unknown key refetches the set at most once a minute", async () => {
  let now = 0;
  const { jwks: set, fetched } = jwks(() => now);
  assert.equal(await fault(jwt(good, { alg: "RS256", kid: "k9" }), [ISS], set), "unknown_key");
  assert.equal(await fault(jwt(good, { alg: "RS256", kid: "k9" }), [ISS], set), "unknown_key");
  assert.equal(fetched(), 1);
  assert.equal(await fault(jwt(good), [ISS], set), "accepted");
  assert.equal(fetched(), 1, "a known key needs no fetch");
  now = 61_000;
  assert.equal(await fault(jwt(good, { alg: "RS256", kid: "k9" }), [ISS], set), "unknown_key");
  assert.equal(fetched(), 2);
});

test("a webhook signature binds the body, the secret and the time", () => {
  const body = '{"id":"event_1"}';
  const t = 1_761_400_000_000;
  const header = sign(body, "whsec_s", t);
  assert.match(header, /^t=1761400000000, v1=[0-9a-f]{64}$/);
  verifySignature(header, body, "whsec_s", t + 299_000);
  verifySignature(header.replace(", ", ","), body, "whsec_s", t);
  const refused = (h: string | undefined, b = body, now = t) => {
    assert.throws(() => verifySignature(h, b, "whsec_s", now), { code: "bad_signature" });
  };
  refused(undefined);
  refused("v1=abc");
  refused(header, '{"id":"event_2"}');
  refused(header, body, t + 301_000);
  refused(header, body, t - 301_000);
  refused(sign(body, "whsec_other", t));
});

test("the log redacts credentials and keeps fields plain", () => {
  const jwtLike = jwt(good);
  assert.equal(redact(`token ${jwtLike} end`), "token [redacted] end");
  assert.equal(redact("key sk_test_abc123 and whsec_xyz"), "key [redacted] and [redacted]");
  assert.equal(redact("Authorization: Bearer abc.def"), "Authorization: [redacted]");
  assert.equal(redact("/callback?code=xyz&state=1"), "/callback?[redacted]&state=1");
  const lines: string[] = [];
  const log = new Log(
    (l) => lines.push(l),
    () => new Date(0),
  );
  log.info("request", { route: "/me", detail: `bad ${jwtLike}`, status: 401 });
  assert.deepEqual(JSON.parse(lines[0] ?? ""), {
    t: "1970-01-01T00:00:00.000Z",
    level: "info",
    event: "request",
    route: "/me",
    detail: "bad [redacted]",
    status: 401,
  });
});

test("what a person writes is written by our user id, in the log's Source grammar", () => {
  const actor = actorOf({
    userId: "0b9a5c3e-6a1f-4f8e-9a51-2f4e7c8d9a10",
    workosUserId: "user_01JBZ3Q4K7M9N2P5R8S1T4V7W0",
    sessionId: "session_01JBZ3Q4K7M9N2P5R8S1T4V7W0",
    organization: undefined,
  });
  assert.deepEqual(actor, { kind: "user", id: "0b9a5c3e-6a1f-4f8e-9a51-2f4e7c8d9a10" });
  // spec/01 §3.2: `Source`. WorkOS's own ids have capitals and would not fit.
  assert.match(actor.id, /^[a-z0-9_.:@/-]{1,128}$/);
  assert.doesNotMatch("user_01JBZ3Q4K7M9N2P5R8S1T4V7W0", /^[a-z0-9_.:@/-]{1,128}$/);
});

test("requests that arrive while the keys load share one load, and a failed load is retried", async () => {
  let calls = 0;
  let fail = true;
  const set = new Jwks("https://api.workos.com/sso/jwks/client_1", async () => {
    calls += 1;
    await new Promise((resolve) => setTimeout(resolve, 20));
    if (fail) throw new Error("unreachable");
    return { keys: [{ ...keys.publicKey.export({ format: "jwk" }), kid: "k1", use: "sig" }] };
  });
  await assert.rejects(set.key("k1"), /unreachable/);
  fail = false;
  const token = jwt(good);
  const results = await Promise.all([1, 2, 3, 4].map(() => fault(token, [ISS], set)));
  assert.deepEqual(results, ["accepted", "accepted", "accepted", "accepted"]);
  assert.equal(calls, 2, "one failed load, then one load for four requests");
});
