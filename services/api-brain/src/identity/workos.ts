// WorkOS's HTTP API, as the service uses it (ADR 0079, 0080): no SDK, a handful of calls with
// the environment's API key. The key goes only in the `Authorization` header and is never
// logged; an answer is read field by field into the shapes below, so an unexpected payload is a
// typed error, not a silently wrong row.

import { ApiError } from "../api/errors.ts";

/** A WorkOS user (only what the mirror keeps). */
export interface WorkosUser {
  readonly id: string;
  readonly email: string;
  readonly email_verified: boolean;
  readonly first_name: string | null;
  readonly last_name: string | null;
  readonly updated_at: string;
}

/** A WorkOS organization. */
export interface WorkosOrganization {
  readonly id: string;
  readonly name: string;
  readonly external_id: string | null;
  readonly updated_at: string;
}

/** A WorkOS organization membership. */
export interface WorkosMembership {
  readonly id: string;
  readonly user_id: string;
  readonly organization_id: string;
  readonly role: string;
  readonly status: "active" | "pending" | "inactive";
  readonly updated_at: string;
}

/** A WorkOS event: the webhook's body and the Events API's item. */
export interface WorkosEvent {
  readonly id: string;
  readonly event: string;
  readonly data: Readonly<Record<string, unknown>>;
  readonly created_at: string;
}

/** The events the mirror applies; the Events API is asked for these. */
export const MIRRORED_EVENTS = [
  "user.created",
  "user.updated",
  "user.deleted",
  "organization.created",
  "organization.updated",
  "organization.deleted",
  "organization_membership.created",
  "organization_membership.updated",
  "organization_membership.deleted",
  "session.revoked",
] as const;

/** The web callback's code exchange: who signed in. The tokens are not kept. */
export interface CodeExchange {
  readonly user: WorkosUser;
  readonly organizationId: string | undefined;
}

/** What `fetch` is to the client: the service passes the global one, the tests a fake's. */
export type Fetch = (url: string, init: RequestInit) => Promise<Response>;

/** The client. */
export class Workos {
  readonly #base: string;
  readonly #key: string;
  readonly #clientId: string;
  readonly #fetch: Fetch;

  constructor(options: {
    readonly baseUrl: string;
    readonly apiKey: string;
    readonly clientId: string;
    readonly fetch?: Fetch;
  }) {
    this.#base = options.baseUrl.replace(/\/$/, "");
    this.#key = options.apiKey;
    this.#clientId = options.clientId;
    this.#fetch = options.fetch ?? ((url, init) => fetch(url, init));
  }

  /** The environment's client id (public). */
  get clientId(): string {
    return this.#clientId;
  }

  /** The JWKS URL of the environment's access tokens. */
  get jwksUrl(): string {
    return `${this.#base}/sso/jwks/${encodeURIComponent(this.#clientId)}`;
  }

  /** The authorization URL of AuthKit's hosted page, for the web. */
  authorizeUrl(redirectUri: string, state: string, screen: "sign-in" | "sign-up"): string {
    const q = new URLSearchParams({
      response_type: "code",
      provider: "authkit",
      client_id: this.#clientId,
      redirect_uri: redirectUri,
      state,
      screen_hint: screen,
    });
    return `${this.#base}/user_management/authorize?${q}`;
  }

  /** Exchanges a web sign in's code (a confidential client: the API key is the secret). */
  async exchangeCode(code: string): Promise<CodeExchange> {
    const body = await this.#call("POST", "/user_management/authenticate", {
      grant_type: "authorization_code",
      client_id: this.#clientId,
      client_secret: this.#key,
      code,
    });
    const organizationId = optionalString(body, "organization_id");
    return { user: readUser(field(body, "user")), organizationId };
  }

  async user(id: string): Promise<WorkosUser | undefined> {
    const body = await this.#call("GET", `/user_management/users/${encodeURIComponent(id)}`);
    return body === undefined ? undefined : readUser(body);
  }

  async organization(id: string): Promise<WorkosOrganization | undefined> {
    const body = await this.#call("GET", `/organizations/${encodeURIComponent(id)}`);
    return body === undefined ? undefined : readOrganization(body);
  }

  async organizationByExternalId(externalId: string): Promise<WorkosOrganization | undefined> {
    const path = `/organizations/external_id/${encodeURIComponent(externalId)}`;
    const body = await this.#call("GET", path);
    return body === undefined ? undefined : readOrganization(body);
  }

  async createOrganization(name: string, externalId: string): Promise<WorkosOrganization> {
    const body = await this.#call("POST", "/organizations", { name, external_id: externalId });
    return readOrganization(body);
  }

  async membership(id: string): Promise<WorkosMembership | undefined> {
    const path = `/user_management/organization_memberships/${encodeURIComponent(id)}`;
    const body = await this.#call("GET", path);
    return body === undefined ? undefined : readMembership(body);
  }

  /** The user's memberships, every status. */
  async memberships(userId: string): Promise<WorkosMembership[]> {
    const q = new URLSearchParams({ user_id: userId, limit: "100" });
    for (const s of ["active", "pending", "inactive"]) q.append("statuses", s);
    const body = await this.#call("GET", `/user_management/organization_memberships?${q}`);
    return list(body).map(readMembership);
  }

  async createMembership(
    userId: string,
    organizationId: string,
    role: string,
  ): Promise<WorkosMembership> {
    const body = await this.#call("POST", "/user_management/organization_memberships", {
      user_id: userId,
      organization_id: organizationId,
      role_slug: role,
    });
    return readMembership(body);
  }

  /** Ends a session: its refresh token stops working. */
  async revokeSession(sessionId: string): Promise<void> {
    await this.#call("POST", "/user_management/sessions/revoke", { session_id: sessionId });
  }

  /** Events after `after` (an event id), oldest first. */
  async events(
    after: string | undefined,
  ): Promise<{ readonly data: WorkosEvent[]; readonly after: string | undefined }> {
    const q = new URLSearchParams({ limit: "100", order: "asc" });
    for (const e of MIRRORED_EVENTS) q.append("events", e);
    if (after !== undefined) q.set("after", after);
    const body = await this.#call("GET", `/events?${q}`);
    const metadata = field(body, "list_metadata");
    return { data: list(body).map(readEvent), after: optionalString(metadata, "after") };
  }

  /** One call; `undefined` for a 404 on a GET. */
  async #call(method: "GET" | "POST", path: string, body?: unknown): Promise<unknown> {
    let response: Response;
    try {
      response = await this.#fetch(`${this.#base}${path}`, {
        method,
        headers: {
          Authorization: `Bearer ${this.#key}`,
          Accept: "application/json",
          ...(body === undefined ? {} : { "Content-Type": "application/json" }),
        },
        ...(body === undefined ? {} : { body: JSON.stringify(body) }),
        signal: AbortSignal.timeout(15_000),
      });
    } catch (e) {
      throw new ApiError("unavailable", `WorkOS ${method} ${route(path)}: ${errorName(e)}`);
    }
    if (method === "GET" && response.status === 404) return undefined;
    const text = await response.text();
    if (!response.ok) {
      const code = response.status >= 500 || response.status === 429 ? "unavailable" : "internal";
      throw new WorkosError(code, response.status, `${method} ${route(path)}`, errorCode(text));
    }
    if (text === "") return {};
    try {
      return JSON.parse(text) as unknown;
    } catch {
      throw new ApiError("internal", `WorkOS ${method} ${route(path)}: not JSON`);
    }
  }
}

/** WorkOS answered with an error status. */
export class WorkosError extends ApiError {
  readonly httpStatus: number;
  readonly workosCode: string;

  constructor(
    code: "unavailable" | "internal",
    httpStatus: number,
    what: string,
    workosCode: string,
  ) {
    super(code, `WorkOS ${what}: ${httpStatus} ${workosCode}`);
    this.httpStatus = httpStatus;
    this.workosCode = workosCode;
  }
}

/** A path without its query: queries name users and organizations, which are not logged. */
function route(path: string): string {
  return path.split("?")[0] ?? path;
}

function errorName(e: unknown): string {
  return e instanceof Error ? e.name : "error";
}

/** The `error` or `code` of an error body; never the body itself. */
function errorCode(text: string): string {
  try {
    const value: unknown = JSON.parse(text);
    if (isRecord(value)) {
      const code = value["error"] ?? value["code"];
      if (typeof code === "string") return code;
    }
  } catch {
    // Not JSON: no code.
  }
  return "";
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function shapeError(what: string): ApiError {
  return new ApiError("internal", `WorkOS answer: ${what}`);
}

function field(value: unknown, key: string): unknown {
  if (!isRecord(value)) throw shapeError(`not an object at ${key}`);
  return value[key];
}

function string(value: unknown, key: string): string {
  const v = field(value, key);
  if (typeof v !== "string") throw shapeError(`${key} is not a string`);
  return v;
}

function optionalString(value: unknown, key: string): string | undefined {
  const v = field(value, key);
  if (v === undefined || v === null) return undefined;
  if (typeof v !== "string") throw shapeError(`${key} is not a string`);
  return v;
}

function nullableString(value: unknown, key: string): string | null {
  return optionalString(value, key) ?? null;
}

function list(value: unknown): unknown[] {
  const data = field(value, "data");
  if (!Array.isArray(data)) throw shapeError("data is not a list");
  return data;
}

/** A WorkOS user from its JSON. */
export function readUser(value: unknown): WorkosUser {
  const verified = field(value, "email_verified");
  return {
    id: string(value, "id"),
    email: string(value, "email"),
    email_verified: verified === true,
    first_name: nullableString(value, "first_name"),
    last_name: nullableString(value, "last_name"),
    updated_at: string(value, "updated_at"),
  };
}

/** A WorkOS organization from its JSON. */
export function readOrganization(value: unknown): WorkosOrganization {
  return {
    id: string(value, "id"),
    name: string(value, "name"),
    external_id: nullableString(value, "external_id"),
    updated_at: string(value, "updated_at"),
  };
}

/** A WorkOS membership from its JSON; the role is its slug. */
export function readMembership(value: unknown): WorkosMembership {
  const status = string(value, "status");
  if (status !== "active" && status !== "pending" && status !== "inactive") {
    throw shapeError(`membership status ${status}`);
  }
  return {
    id: string(value, "id"),
    user_id: string(value, "user_id"),
    organization_id: string(value, "organization_id"),
    role: string(field(value, "role"), "slug"),
    status,
    updated_at: string(value, "updated_at"),
  };
}

/** A WorkOS event from its JSON. */
export function readEvent(value: unknown): WorkosEvent {
  const data = field(value, "data");
  if (!isRecord(data)) throw shapeError("event data is not an object");
  return {
    id: string(value, "id"),
    event: string(value, "event"),
    data,
    created_at: string(value, "created_at"),
  };
}
