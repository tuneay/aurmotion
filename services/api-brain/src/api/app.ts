// The API assembled from its configuration: one Postgres pool, the WorkOS client, the keys, the
// mirror, the sessions, the server. The service's script and the end-to-end test both build it
// here, so the test runs the parts the service runs.

import type { Server } from "node:http";
import postgres, { type Sql } from "postgres";
import { Mirror } from "../identity/mirror.ts";
import { Sessions } from "../identity/session.ts";
import { IdentityStore } from "../identity/store.ts";
import { Jwks } from "../identity/token.ts";
import { type Fetch, Workos } from "../identity/workos.ts";
import type { Config } from "./config.ts";
import { ApiError } from "./errors.ts";
import type { Log } from "./log.ts";
import { createApi } from "./server.ts";

/** The running parts. */
export interface Api {
  readonly server: Server;
  readonly sql: Sql;
  readonly store: IdentityStore;
  readonly mirror: Mirror;
  readonly workos: Workos;
}

/** A Postgres pool that says nothing on its own (notices would bypass the log). */
export function connect(databaseUrl: string): Sql {
  return postgres(databaseUrl, { max: 10, onnotice: () => undefined });
}

/** Builds the API; `fetchImpl` reaches WorkOS (the tests pass a fake's). */
export function buildApi(config: Config, log: Log, fetchImpl?: Fetch): Api {
  const sql = connect(config.databaseUrl);
  const store = new IdentityStore(sql);
  const workos = new Workos({
    baseUrl: config.workosUrl,
    apiKey: config.apiKey,
    clientId: config.clientId,
    ...(fetchImpl === undefined ? {} : { fetch: fetchImpl }),
  });
  const mirror = new Mirror(store, workos, log);
  const jwks = new Jwks(workos.jwksUrl, async (url) => {
    let response: Response;
    try {
      response = await (fetchImpl ?? fetch)(url, { signal: AbortSignal.timeout(15_000) });
    } catch (e) {
      throw new ApiError("unavailable", `JWKS: ${e instanceof Error ? e.name : "error"}`);
    }
    if (!response.ok) throw new ApiError("unavailable", `JWKS ${response.status}`);
    return (await response.json()) as unknown;
  });
  const sessions = new Sessions({ jwks, issuers: config.issuers, store, mirror });
  const server = createApi({
    store,
    mirror,
    sessions,
    workos,
    log,
    webhookSecret: config.webhookSecret,
    web:
      config.webReturnUrl === undefined
        ? undefined
        : { callbackUrl: `${config.publicUrl}/auth/callback`, returnUrl: config.webReturnUrl },
  });
  return { server, sql, store, mirror, workos };
}
