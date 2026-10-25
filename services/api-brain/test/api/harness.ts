// The API as the service builds it (src/api/app.ts), on a fresh database and the fake WorkOS,
// with its log kept in memory for the leak test; and the desktop's side of a sign in, as the
// Rust client does it (PKCE, loopback redirect, the code straight to WorkOS).

import { createHash, randomBytes } from "node:crypto";
import { createServer } from "node:net";
import { type Api, buildApi } from "../../src/api/app.ts";
import { readConfig } from "../../src/api/config.ts";
import { Log } from "../../src/api/log.ts";
import { freshDatabase } from "./db.ts";
import { API_KEY, CLIENT_ID, FakeWorkos, WEBHOOK_SECRET } from "./fake-workos.ts";

export interface World {
  readonly api: Api;
  readonly url: string;
  readonly workos: FakeWorkos;
  readonly lines: string[];
  readonly databaseUrl: string;
  readonly close: () => Promise<void>;
}

/** The API, the fake WorkOS and a database; `web` turns the web sign in on. */
export async function world(options: { readonly web?: boolean } = {}): Promise<World> {
  const db = await freshDatabase();
  await db.sql.end({ timeout: 5 });
  const workos = new FakeWorkos();
  await workos.start();
  const lines: string[] = [];
  const port = await freePort();
  const config = readConfig({
    DATABASE_URL: db.url,
    WORKOS_CLIENT_ID: CLIENT_ID,
    WORKOS_API_KEY: API_KEY,
    WORKOS_WEBHOOK_SECRET: WEBHOOK_SECRET,
    WORKOS_API_URL: workos.url,
    ATELIER_API_PORT: String(port),
    ATELIER_API_URL: `http://127.0.0.1:${port}`,
    ...(options.web ? { ATELIER_WEB_RETURN_URL: "http://site.test/hesap" } : {}),
  });
  const api = buildApi(config, new Log((line) => lines.push(line)));
  await new Promise<void>((resolve) => api.server.listen(port, "127.0.0.1", resolve));
  const url = `http://127.0.0.1:${port}`;
  return {
    api,
    url,
    workos,
    lines,
    databaseUrl: db.url,
    close: async () => {
      await new Promise((resolve) => api.server.close(resolve));
      await api.sql.end({ timeout: 5 });
      await workos.stop();
      await db.drop();
    },
  };
}

async function freePort(): Promise<number> {
  return await new Promise((resolve, reject) => {
    const server = createServer();
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      const port = typeof address === "object" && address !== null ? address.port : 0;
      server.close(() => resolve(port));
    });
  });
}

/** WorkOS's answer to the desktop: the tokens. */
export interface Tokens {
  readonly access_token: string;
  readonly refresh_token: string;
  readonly organization_id?: string;
}

/**
 * The desktop's sign in: a PKCE pair, the authorization URL, AuthKit's redirect to the loopback
 * URI (read here instead of listened for), the code and the verifier straight to WorkOS.
 */
export async function desktopSignIn(workos: FakeWorkos): Promise<Tokens> {
  const verifier = randomBytes(32).toString("base64url");
  const challenge = createHash("sha256").update(verifier).digest("base64url");
  const state = randomBytes(16).toString("base64url");
  const redirect = "http://127.0.0.1:49217/callback";
  const authorize = new URL(`${workos.url}/user_management/authorize`);
  for (const [k, v] of Object.entries({
    response_type: "code",
    provider: "authkit",
    client_id: CLIENT_ID,
    redirect_uri: redirect,
    code_challenge: challenge,
    code_challenge_method: "S256",
    state,
  })) {
    authorize.searchParams.set(k, v);
  }
  const page = await fetch(authorize, { redirect: "manual" });
  const back = new URL(page.headers.get("location") ?? "");
  if (back.searchParams.get("state") !== state) throw new Error("the state came back changed");
  const code = back.searchParams.get("code");
  if (code === null) throw new Error(`no code: ${back.searchParams.get("error")}`);
  return await authenticate(workos, {
    grant_type: "authorization_code",
    code,
    code_verifier: verifier,
  });
}

/** The desktop's refresh, optionally into an organization. */
export async function refresh(
  workos: FakeWorkos,
  token: string,
  organization?: string,
): Promise<Tokens> {
  return await authenticate(workos, {
    grant_type: "refresh_token",
    refresh_token: token,
    ...(organization === undefined ? {} : { organization_id: organization }),
  });
}

async function authenticate(workos: FakeWorkos, body: Record<string, string>): Promise<Tokens> {
  const response = await fetch(`${workos.url}/user_management/authenticate`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ client_id: CLIENT_ID, ...body }),
  });
  if (response.status !== 200) throw new Error(`authenticate ${response.status}`);
  return (await response.json()) as Tokens;
}

/** A call to the API with the access token. */
export async function call(
  url: string,
  path: string,
  token: string | undefined,
  method = "GET",
): Promise<{ readonly status: number; readonly body: unknown }> {
  const response = await fetch(`${url}${path}`, {
    method,
    headers: token === undefined ? {} : { Authorization: `Bearer ${token}` },
  });
  const text = await response.text();
  return { status: response.status, body: text === "" ? null : (JSON.parse(text) as unknown) };
}

/** Delivers every event not yet delivered, in the order given. */
export async function deliverAll(w: World, from: number): Promise<number> {
  const events = w.workos.events.slice(from);
  for (const e of events) {
    const response = await w.workos.deliver(w.url, e);
    if (response.status !== 200) throw new Error(`webhook ${e.event}: ${response.status}`);
  }
  return w.workos.events.length;
}
