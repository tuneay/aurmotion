// The API's configuration, from the environment only (ADR 0079): the secrets (`WORKOS_API_KEY`,
// `WORKOS_WEBHOOK_SECRET`, the password in `DATABASE_URL`) are read here and handed to the
// parts that need them; nothing writes them anywhere.

/** What the API runs with. */
export interface Config {
  /** Postgres (`postgres://…`). */
  readonly databaseUrl: string;
  /** The WorkOS environment's client id (public). */
  readonly clientId: string;
  /** The WorkOS environment's API key (secret). */
  readonly apiKey: string;
  /** The webhook endpoint's secret, once there is an endpoint (A8.1). */
  readonly webhookSecret: string | undefined;
  /** The WorkOS API. */
  readonly workosUrl: string;
  /** The access tokens' issuers: WorkOS writes it with and without the slash, or a custom domain. */
  readonly issuers: readonly string[];
  /** The port to listen on. */
  readonly port: number;
  /** The API's own address, for the web callback. */
  readonly publicUrl: string;
  /** Where the browser goes after a web sign in; without it the web routes are off. */
  readonly webReturnUrl: string | undefined;
}

/** The port the API listens on in development (3100–3300 are the site, gallery and panel). */
export const DEFAULT_PORT = 3400;

/** The configuration in `env`; names every missing variable at once. */
export function readConfig(env: NodeJS.ProcessEnv): Config {
  const value = (k: string) => {
    const v = env[k];
    return v === undefined || v === "" ? undefined : v;
  };
  const missing = ["DATABASE_URL", "WORKOS_CLIENT_ID", "WORKOS_API_KEY"].filter(
    (k) => value(k) === undefined,
  );
  if (missing.length > 0) throw new Error(`missing in the environment: ${missing.join(", ")}`);
  const workosUrl = (value("WORKOS_API_URL") ?? "https://api.workos.com").replace(/\/$/, "");
  const port = Number(value("ATELIER_API_PORT") ?? DEFAULT_PORT);
  const issuers = value("WORKOS_ISSUER")?.split(",") ?? [workosUrl, `${workosUrl}/`];
  return {
    databaseUrl: value("DATABASE_URL") ?? "",
    clientId: value("WORKOS_CLIENT_ID") ?? "",
    apiKey: value("WORKOS_API_KEY") ?? "",
    webhookSecret: value("WORKOS_WEBHOOK_SECRET"),
    workosUrl,
    issuers,
    port,
    publicUrl: (value("ATELIER_API_URL") ?? `http://localhost:${port}`).replace(/\/$/, ""),
    webReturnUrl: value("ATELIER_WEB_RETURN_URL"),
  };
}
