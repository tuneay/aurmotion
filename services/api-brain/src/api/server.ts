// The API (A8.2, ADR 0079, 0080): Node's own HTTP server, no framework. Identity first:
//
//   GET  /me                who the token's person is, their organizations and roles
//   POST /auth/logout       ends the token's session (WorkOS revokes it; the API refuses it)
//   POST /webhooks/workos   WorkOS's events into the mirror (signed)
//   GET  /auth/sign-in      the web's way to AuthKit's hosted pages (and /auth/sign-up)
//   GET  /auth/callback     where AuthKit sends the web back: the person is mirrored, their
//                           organization made, and the browser goes on to the web's page
//
// Refusals are typed (`errors.ts`): `{ "error": { "code" } }` with its status. A request is
// logged by method, route, status and time; never by its headers, query or body.

import { randomBytes } from "node:crypto";
import { createServer, type IncomingMessage, type Server, type ServerResponse } from "node:http";
import type { Mirror } from "../identity/mirror.ts";
import { ensureWorkspace } from "../identity/provision.ts";
import type { Principal, Sessions } from "../identity/session.ts";
import type { IdentityStore } from "../identity/store.ts";
import { SIGNATURE_HEADER, verifySignature } from "../identity/webhook.ts";
import { readEvent, type Workos } from "../identity/workos.ts";
import { ApiError } from "./errors.ts";
import type { Log } from "./log.ts";

/** The most of a request body read: WorkOS's events are a few kilobytes. */
const MAX_BODY = 1 << 20;
/** The cookie that carries a web sign in's state from `/auth/sign-in` to `/auth/callback`. */
const STATE_COOKIE = "atelier_auth_state";

/** What the API is built from. */
export interface ApiOptions {
  readonly store: IdentityStore;
  readonly mirror: Mirror;
  readonly sessions: Sessions;
  readonly workos: Workos;
  readonly log: Log;
  /** The webhook endpoint's secret; without one the route is off. */
  readonly webhookSecret: string | undefined;
  /** The web sign in: where AuthKit returns, where the browser goes after; off without it. */
  readonly web: { readonly callbackUrl: string; readonly returnUrl: string } | undefined;
  readonly nowMs?: () => number;
}

/** The API's server; `listen` it. */
export function createApi(options: ApiOptions): Server {
  return createServer((req, res) => {
    const started = performance.now();
    const route = (req.url ?? "/").split("?")[0] ?? "/";
    handle(options, req, res, route)
      .catch((e: unknown) => {
        const error =
          e instanceof ApiError ? e : new ApiError("internal", e instanceof Error ? e.name : "?");
        if (error.status >= 500) {
          options.log.error("request_failed", { route, code: error.code, detail: error.message });
        }
        if (!res.headersSent) json(res, error.status, { error: { code: error.code } });
        else res.end();
      })
      .finally(() => {
        options.log.info("request", {
          method: req.method ?? "",
          route,
          status: res.statusCode,
          ms: Math.round((performance.now() - started) * 10) / 10,
        });
      });
  });
}

async function handle(
  o: ApiOptions,
  req: IncomingMessage,
  res: ServerResponse,
  route: string,
): Promise<void> {
  const method = req.method ?? "GET";
  const only = (allowed: string) => {
    if (method !== allowed) throw new ApiError("method_not_allowed", `${method} ${route}`);
  };
  switch (route) {
    case "/me": {
      only("GET");
      const principal = await o.sessions.principal(req.headers.authorization);
      json(res, 200, await me(o, principal));
      return;
    }
    case "/auth/logout": {
      only("POST");
      await logout(o, req);
      res.writeHead(204).end();
      return;
    }
    case "/webhooks/workos": {
      only("POST");
      if (o.webhookSecret === undefined) throw new ApiError("not_found", "webhooks are off");
      const body = await readBody(req);
      const header = req.headers[SIGNATURE_HEADER];
      verifySignature(
        typeof header === "string" ? header : undefined,
        body,
        o.webhookSecret,
        (o.nowMs ?? Date.now)(),
      );
      let event: ReturnType<typeof readEvent>;
      try {
        event = readEvent(JSON.parse(body));
      } catch {
        throw new ApiError("bad_request", "not a WorkOS event");
      }
      await o.mirror.apply(event);
      if (event.event === "user.created" && typeof event.data["id"] === "string") {
        await ensureWorkspace(o.store, o.workos, o.mirror, event.data["id"]);
      }
      json(res, 200, { ok: true });
      return;
    }
    case "/auth/sign-in":
    case "/auth/sign-up": {
      only("GET");
      if (o.web === undefined) throw new ApiError("not_found", "the web sign in is off");
      const state = randomBytes(16).toString("base64url");
      const secure = o.web.callbackUrl.startsWith("https:") ? "; Secure" : "";
      res.writeHead(302, {
        Location: o.workos.authorizeUrl(
          o.web.callbackUrl,
          state,
          route === "/auth/sign-up" ? "sign-up" : "sign-in",
        ),
        "Set-Cookie": `${STATE_COOKIE}=${state}; Path=/auth; HttpOnly; SameSite=Lax; Max-Age=600${secure}`,
        "Cache-Control": "no-store",
      });
      res.end();
      return;
    }
    case "/auth/callback": {
      only("GET");
      if (o.web === undefined) throw new ApiError("not_found", "the web sign in is off");
      const outcome = await webCallback(o, req);
      const back = new URL(o.web.returnUrl);
      back.searchParams.set("account", outcome);
      res.writeHead(303, {
        Location: back.toString(),
        "Set-Cookie": `${STATE_COOKIE}=; Path=/auth; HttpOnly; SameSite=Lax; Max-Age=0`,
        "Cache-Control": "no-store",
        "Referrer-Policy": "no-referrer",
      });
      res.end();
      return;
    }
    default:
      throw new ApiError("not_found", route);
  }
}

/** `/me`: an organization made first if the person has none (the first sign in). */
async function me(o: ApiOptions, principal: Principal) {
  const active = await o.store.activeMemberships(o.store.sql, principal.userId);
  if (active === 0) await ensureWorkspace(o.store, o.workos, o.mirror, principal.workosUserId);
  return await o.store.me(principal.userId, principal.organization);
}

/** Ends the token's session; an already ended one is fine (signing out twice is one sign out). */
async function logout(o: ApiOptions, req: IncomingMessage): Promise<void> {
  let principal: Principal;
  try {
    principal = await o.sessions.principal(req.headers.authorization);
  } catch (e) {
    if (e instanceof ApiError && e.code === "session_ended") return;
    throw e;
  }
  await o.store.endSession(o.store.sql, principal.sessionId);
  await o.workos.revokeSession(principal.sessionId);
}

/**
 * AuthKit's redirect back to the web: the code is exchanged (the tokens are dropped: there is no
 * web session before A9), the person mirrored and their organization made.
 */
async function webCallback(o: ApiOptions, req: IncomingMessage): Promise<"ready" | "error"> {
  const url = new URL(req.url ?? "/", "http://api");
  const expected = cookie(req, STATE_COOKIE);
  const state = url.searchParams.get("state");
  // A sign in started at our /auth/sign-in carries the cookie's state; one started on AuthKit's
  // own page carries none.
  if (expected !== undefined && state !== expected) {
    throw new ApiError("bad_request", "the state does not match the sign in's");
  }
  const code = url.searchParams.get("code");
  if (url.searchParams.has("error") || code === null || code === "") return "error";
  const { user } = await o.workos.exchangeCode(code);
  await o.store.sql.begin(async (tx) => {
    await o.store.applyUser(tx, user);
  });
  await ensureWorkspace(o.store, o.workos, o.mirror, user.id);
  return "ready";
}

function cookie(req: IncomingMessage, name: string): string | undefined {
  for (const part of (req.headers.cookie ?? "").split(";")) {
    const [key, ...value] = part.trim().split("=");
    if (key === name) return value.join("=");
  }
  return undefined;
}

async function readBody(req: IncomingMessage): Promise<string> {
  const chunks: Buffer[] = [];
  let size = 0;
  for await (const chunk of req) {
    const buffer = chunk as Buffer;
    size += buffer.length;
    if (size > MAX_BODY) throw new ApiError("bad_request", "body too large");
    chunks.push(buffer);
  }
  return Buffer.concat(chunks).toString("utf8");
}

function json(res: ServerResponse, status: number, body: unknown): void {
  const text = JSON.stringify(body);
  res.writeHead(status, {
    "Content-Type": "application/json; charset=utf-8",
    "Content-Length": Buffer.byteLength(text),
    "Cache-Control": "no-store",
  });
  res.end(text);
}
