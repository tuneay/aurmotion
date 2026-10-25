// A fake WorkOS for the API's tests (ADR 0080): a real HTTP server with the calls the service and
// the desktop make, the wire shapes from WorkOS's documentation. AuthKit's page signs in whoever
// the test put on it; the code is bound to the PKCE challenge (S256) or redeemed with the API
// key; access tokens are RS256 JWTs its own JWKS verifies; refresh tokens are spent once; every
// change appends an event, delivered by the test as a signed webhook or pulled from `/events`.
// Every secret it hands out is kept, so the leak test can look for each one.

import { createHash, generateKeyPairSync, randomBytes, sign as rsaSign } from "node:crypto";
import { createServer, type IncomingMessage, type Server, type ServerResponse } from "node:http";
import { sign as signWebhook } from "../../src/identity/webhook.ts";

export const CLIENT_ID = "client_01JBZ3Q4K7M9N2P5R8S1T4V7W0";
export const API_KEY = `sk_test_${randomBytes(18).toString("hex")}`;
export const WEBHOOK_SECRET = `whsec_${randomBytes(18).toString("hex")}`;

interface User {
  id: string;
  email: string;
  email_verified: boolean;
  first_name: string | null;
  last_name: string | null;
  created_at: string;
  updated_at: string;
  deleted: boolean;
}
interface Organization {
  id: string;
  name: string;
  external_id: string | null;
  created_at: string;
  updated_at: string;
}
interface Membership {
  id: string;
  user_id: string;
  organization_id: string;
  role: { slug: string };
  status: "active" | "pending" | "inactive";
  created_at: string;
  updated_at: string;
}
interface Session {
  id: string;
  user_id: string;
  revoked: boolean;
}
interface Event {
  object: "event";
  id: string;
  event: string;
  data: Record<string, unknown>;
  created_at: string;
}

const ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/** A WorkOS id: the prefix and 26 characters of Crockford base32, like a ULID. */
function workosId(prefix: string, n: number): string {
  let tail = "";
  for (let i = 0, v = n; i < 10; i += 1, v = Math.floor(v / 32)) tail = ALPHABET[v % 32] + tail;
  const random = [...randomBytes(16)].map((b) => ALPHABET[b % 32]).join("");
  return `${prefix}_${tail}${random}`;
}

export class FakeWorkos {
  readonly users = new Map<string, User>();
  readonly organizations = new Map<string, Organization>();
  readonly memberships = new Map<string, Membership>();
  readonly sessions = new Map<string, Session>();
  readonly events: Event[] = [];
  /** Every token, code and key handed out. */
  readonly secrets: string[] = [API_KEY, WEBHOOK_SECRET];
  /** The person AuthKit's page signs in next. */
  onPage: string | undefined;
  /** Seconds an access token lives. */
  lifetime = 300;
  /** Requests by method and path, without queries or bodies. */
  readonly requests: string[] = [];
  #codes = new Map<
    string,
    { user: string; challenge: string | undefined; redirect: string; org: string | undefined }
  >();
  #refresh = new Map<string, { session: string; org: string | undefined; spent: boolean }>();
  #n = 0;
  #clock = Date.parse("2026-10-25T09:00:00.000Z");
  #keys = generateKeyPairSync("rsa", { modulusLength: 2048 });
  #server: Server | undefined;
  url = "";

  async start(): Promise<void> {
    this.#server = createServer((req, res) => {
      this.#handle(req, res).catch((e: unknown) => {
        res.writeHead(500).end(String(e));
      });
    });
    await new Promise<void>((resolve) => this.#server?.listen(0, "127.0.0.1", resolve));
    const address = this.#server.address();
    this.url = `http://127.0.0.1:${typeof address === "object" && address ? address.port : 0}`;
  }

  async stop(): Promise<void> {
    await new Promise((resolve) => this.#server?.close(resolve));
  }

  #id(prefix: string): string {
    this.#n += 1;
    return workosId(prefix, this.#n);
  }

  #now(): string {
    this.#clock += 1000;
    return new Date(this.#clock).toISOString();
  }

  #secret(prefix: string): string {
    const s = `${prefix}${randomBytes(24).toString("base64url")}`;
    this.secrets.push(s);
    return s;
  }

  #emit(event: string, data: object): Event {
    const e: Event = {
      object: "event",
      id: this.#id("event"),
      event,
      data: { ...data },
      created_at: this.#now(),
    };
    this.events.push(e);
    return e;
  }

  #userJson(u: User): Record<string, unknown> {
    const { deleted: _, ...rest } = u;
    return { object: "user", profile_picture_url: null, external_id: null, metadata: {}, ...rest };
  }

  #orgJson(o: Organization): Record<string, unknown> {
    return { object: "organization", domains: [], ...o };
  }

  #membershipJson(m: Membership): Record<string, unknown> {
    const org = this.organizations.get(m.organization_id);
    return { object: "organization_membership", organization_name: org?.name ?? "", ...m };
  }

  /** Someone signs up on AuthKit's page. */
  signUp(email: string, first: string | null, last: string | null): User {
    const at = this.#now();
    const user: User = {
      id: this.#id("user"),
      email,
      email_verified: true,
      first_name: first,
      last_name: last,
      created_at: at,
      updated_at: at,
      deleted: false,
    };
    this.users.set(user.id, user);
    this.#emit("user.created", this.#userJson(user));
    return user;
  }

  updateUser(id: string, change: Partial<Pick<User, "first_name" | "last_name">>): Event {
    const user = this.users.get(id);
    if (user === undefined) throw new Error(id);
    Object.assign(user, change, { updated_at: this.#now() });
    return this.#emit("user.updated", this.#userJson(user));
  }

  deleteUser(id: string): Event {
    const user = this.users.get(id);
    if (user === undefined) throw new Error(id);
    user.deleted = true;
    user.updated_at = this.#now();
    for (const m of this.memberships.values()) if (m.user_id === id) this.memberships.delete(m.id);
    return this.#emit("user.deleted", this.#userJson(user));
  }

  /** An organization made in WorkOS's dashboard, with `owner` in it as `role`. */
  team(name: string, members: readonly (readonly [string, string])[]): Organization {
    const org = this.#createOrganization(name, null);
    for (const [user, role] of members) this.#createMembership(user, org.id, role);
    return org;
  }

  #createOrganization(name: string, externalId: string | null): Organization {
    const at = this.#now();
    const org: Organization = {
      id: this.#id("org"),
      name,
      external_id: externalId,
      created_at: at,
      updated_at: at,
    };
    this.organizations.set(org.id, org);
    this.#emit("organization.created", this.#orgJson(org));
    return org;
  }

  #createMembership(user: string, org: string, role: string): Membership {
    const at = this.#now();
    const m: Membership = {
      id: this.#id("om"),
      user_id: user,
      organization_id: org,
      role: { slug: role },
      status: "active",
      created_at: at,
      updated_at: at,
    };
    this.memberships.set(m.id, m);
    this.#emit("organization_membership.created", this.#membershipJson(m));
    return m;
  }

  /** A signed webhook delivery of `event` to `url`. */
  async deliver(url: string, event: Event, timestampMs = Date.now()): Promise<Response> {
    const body = JSON.stringify(event);
    return await fetch(`${url}/webhooks/workos`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "WorkOS-Signature": signWebhook(body, WEBHOOK_SECRET, timestampMs),
      },
      body,
    });
  }

  #token(session: Session, org: string | undefined): Record<string, unknown> {
    const now = Math.floor(Date.now() / 1000);
    const role = [...this.memberships.values()].find(
      (m) => m.user_id === session.user_id && m.organization_id === org,
    )?.role.slug;
    const claims = {
      iss: this.url,
      sub: session.user_id,
      sid: session.id,
      jti: this.#id("jti"),
      iat: now,
      exp: now + this.lifetime,
      ...(org === undefined ? {} : { org_id: org, role }),
    };
    const head = Buffer.from(JSON.stringify({ alg: "RS256", kid: "key_1", typ: "JWT" })).toString(
      "base64url",
    );
    const body = Buffer.from(JSON.stringify(claims)).toString("base64url");
    const signature = rsaSign("RSA-SHA256", Buffer.from(`${head}.${body}`), this.#keys.privateKey);
    const access = `${head}.${body}.${signature.toString("base64url")}`;
    this.secrets.push(access);
    const refresh = this.#secret("");
    this.#refresh.set(refresh, { session: session.id, org, spent: false });
    const user = this.users.get(session.user_id);
    return {
      user: user === undefined ? null : this.#userJson(user),
      ...(org === undefined ? {} : { organization_id: org }),
      access_token: access,
      refresh_token: refresh,
      authentication_method: "Password",
    };
  }

  async #handle(req: IncomingMessage, res: ServerResponse): Promise<void> {
    const url = new URL(req.url ?? "/", this.url);
    const path = url.pathname;
    this.requests.push(`${req.method} ${path}`);
    const chunks: Buffer[] = [];
    for await (const c of req) chunks.push(c as Buffer);
    const text = Buffer.concat(chunks).toString("utf8");
    const body = text === "" ? {} : (JSON.parse(text) as Record<string, unknown>);
    const send = (status: number, value?: unknown) => {
      if (value === undefined) {
        res.writeHead(status).end();
        return;
      }
      res.writeHead(status, { "Content-Type": "application/json" }).end(JSON.stringify(value));
    };
    const invalid = (what: string) =>
      send(400, { error: "invalid_grant", error_description: what });

    if (req.method === "GET" && path === "/user_management/authorize") {
      const q = url.searchParams;
      if (q.get("client_id") !== CLIENT_ID || q.get("provider") !== "authkit") {
        return send(400, { error: "invalid_request" });
      }
      const redirect = q.get("redirect_uri") ?? "";
      const back = new URL(redirect);
      back.searchParams.set("state", q.get("state") ?? "");
      if (this.onPage === undefined) {
        back.searchParams.set("error", "access_denied");
      } else {
        const code = this.#secret("code_");
        this.#codes.set(code, {
          user: this.onPage,
          challenge: q.get("code_challenge") ?? undefined,
          redirect,
          org: undefined,
        });
        back.searchParams.set("code", code);
      }
      res.writeHead(302, { Location: back.toString() }).end();
      return;
    }
    if (req.method === "POST" && path === "/user_management/authenticate") {
      if (body["client_id"] !== CLIENT_ID) return send(401, { error: "invalid_client" });
      if (body["client_secret"] !== undefined && body["client_secret"] !== API_KEY) {
        return send(401, { error: "invalid_client" });
      }
      if (body["grant_type"] === "authorization_code") {
        const grant = this.#codes.get(String(body["code"]));
        if (grant === undefined) return invalid("unknown code");
        this.#codes.delete(String(body["code"]));
        if (body["client_secret"] === undefined) {
          const verifier = String(body["code_verifier"] ?? "");
          const challenge = createHash("sha256").update(verifier).digest("base64url");
          if (grant.challenge === undefined || challenge !== grant.challenge) {
            return invalid("code_verifier does not match");
          }
        }
        const session: Session = { id: this.#id("session"), user_id: grant.user, revoked: false };
        this.sessions.set(session.id, session);
        this.#emit("session.created", { object: "session", ...session });
        return send(200, this.#token(session, grant.org));
      }
      if (body["grant_type"] === "refresh_token") {
        const grant = this.#refresh.get(String(body["refresh_token"]));
        const session = grant === undefined ? undefined : this.sessions.get(grant.session);
        if (grant === undefined || session === undefined) return invalid("unknown token");
        if (grant.spent || session.revoked) return invalid("spent or revoked");
        grant.spent = true;
        let org = grant.org;
        if (typeof body["organization_id"] === "string") {
          org = body["organization_id"];
          const member = [...this.memberships.values()].some(
            (m) => m.user_id === session.user_id && m.organization_id === org,
          );
          if (!member) return invalid("not a member of the organization");
        }
        return send(200, this.#token(session, org));
      }
      return send(400, { error: "unsupported_grant_type" });
    }
    if (req.method === "GET" && path === `/sso/jwks/${CLIENT_ID}`) {
      const jwk = this.#keys.publicKey.export({ format: "jwk" });
      return send(200, { keys: [{ ...jwk, kid: "key_1", alg: "RS256", use: "sig" }] });
    }
    if (req.headers.authorization !== `Bearer ${API_KEY}`)
      return send(401, { code: "unauthorized" });

    const user = /^\/user_management\/users\/([^/]+)$/.exec(path)?.[1];
    if (req.method === "GET" && user !== undefined) {
      const u = this.users.get(decodeURIComponent(user));
      return u === undefined || u.deleted
        ? send(404, { code: "not_found" })
        : send(200, this.#userJson(u));
    }
    const external = /^\/organizations\/external_id\/([^/]+)$/.exec(path)?.[1];
    if (req.method === "GET" && external !== undefined) {
      const eid = decodeURIComponent(external);
      const o = [...this.organizations.values()].find((x) => x.external_id === eid);
      return o === undefined ? send(404, { code: "not_found" }) : send(200, this.#orgJson(o));
    }
    const org = /^\/organizations\/([^/]+)$/.exec(path)?.[1];
    if (req.method === "GET" && org !== undefined) {
      const o = this.organizations.get(decodeURIComponent(org));
      return o === undefined ? send(404, { code: "not_found" }) : send(200, this.#orgJson(o));
    }
    if (req.method === "POST" && path === "/organizations") {
      const eid = typeof body["external_id"] === "string" ? body["external_id"] : null;
      if (eid !== null && [...this.organizations.values()].some((x) => x.external_id === eid)) {
        return send(409, { code: "external_id_conflict" });
      }
      return send(201, this.#orgJson(this.#createOrganization(String(body["name"]), eid)));
    }
    if (req.method === "GET" && path === "/user_management/organization_memberships") {
      const of = url.searchParams.get("user_id");
      const data = [...this.memberships.values()].filter((m) => m.user_id === of);
      return send(200, {
        object: "list",
        data: data.map((m) => this.#membershipJson(m)),
        list_metadata: {},
      });
    }
    const membership = /^\/user_management\/organization_memberships\/([^/]+)$/.exec(path)?.[1];
    if (req.method === "GET" && membership !== undefined) {
      const m = this.memberships.get(decodeURIComponent(membership));
      return m === undefined
        ? send(404, { code: "not_found" })
        : send(200, this.#membershipJson(m));
    }
    if (req.method === "POST" && path === "/user_management/organization_memberships") {
      const [u, o] = [String(body["user_id"]), String(body["organization_id"])];
      if ([...this.memberships.values()].some((m) => m.user_id === u && m.organization_id === o)) {
        return send(422, { code: "organization_membership_already_exists" });
      }
      const m = this.#createMembership(u, o, String(body["role_slug"] ?? "member"));
      return send(201, this.#membershipJson(m));
    }
    if (req.method === "POST" && path === "/user_management/sessions/revoke") {
      const s = this.sessions.get(String(body["session_id"]));
      if (s === undefined) return send(404, { code: "not_found" });
      s.revoked = true;
      this.#emit("session.revoked", { object: "session", ...s });
      return send(200, {});
    }
    if (req.method === "GET" && path === "/events") {
      const kinds = url.searchParams.getAll("events");
      const after = url.searchParams.get("after");
      const limit = Number(url.searchParams.get("limit") ?? 10);
      const start = after === null ? 0 : this.events.findIndex((e) => e.id === after) + 1;
      const data = this.events
        .slice(start)
        .filter((e) => kinds.includes(e.event))
        .slice(0, limit);
      return send(200, {
        object: "list",
        data,
        list_metadata: { after: data.length === limit ? (data.at(-1)?.id ?? null) : null },
      });
    }
    return send(404, { code: "not_found" });
  }
}
