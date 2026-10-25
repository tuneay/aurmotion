// AuthKit access tokens (ADR 0079): RS256 JWTs signed by the WorkOS environment's keys, which it
// publishes as a JWKS. The API verifies each request's token itself: the signature with the key
// its `kid` names (fetched once and kept; an unknown `kid` refetches, at most once a minute;
// requests that arrive while the keys load wait for that one load; a failed load is retried by
// the next request), the
// algorithm (only RS256; `none` and HMAC are refused before any key is looked at), the issuer,
// the expiry with a small leeway, and the claims the API needs. Nothing here logs a token.

import { createPublicKey, type JsonWebKey, type KeyObject, verify } from "node:crypto";

/** What a verified access token says. */
export interface AccessClaims {
  /** The WorkOS user (`user_…`). */
  readonly sub: string;
  /** The WorkOS session (`session_…`). */
  readonly sid: string;
  /** The organization the session acts for (`org_…`), if any. */
  readonly orgId: string | undefined;
  /** The role in it, as WorkOS put it in the token. */
  readonly role: string | undefined;
  /** Expiry, seconds since the epoch. */
  readonly exp: number;
}

/** Why a token was refused. */
export type TokenFault =
  | "malformed"
  | "algorithm"
  | "unknown_key"
  | "signature"
  | "expired"
  | "not_yet_valid"
  | "issuer"
  | "claims";

/** A refused token. */
export class TokenError extends Error {
  readonly fault: TokenFault;

  constructor(fault: TokenFault) {
    super(`access token refused: ${fault}`);
    this.name = "TokenError";
    this.fault = fault;
  }
}

/** Fetches a URL's JSON; the service passes `fetch`, the tests a fake WorkOS. */
export type FetchJson = (url: string) => Promise<unknown>;

/** How long an unknown `kid` waits before the keys are fetched again, in milliseconds. */
const REFETCH_MS = 60_000;
/** Clock leeway for `exp` and `iat`, in seconds. */
export const LEEWAY_S = 30;

/** The environment's signing keys, by `kid`. */
export class Jwks {
  readonly #url: string;
  readonly #fetch: FetchJson;
  readonly #now: () => number;
  #keys = new Map<string, KeyObject>();
  #fetchedAt = Number.NEGATIVE_INFINITY;
  #loading: Promise<void> | undefined;

  constructor(url: string, fetchJson: FetchJson, now: () => number = Date.now) {
    this.#url = url;
    this.#fetch = fetchJson;
    this.#now = now;
  }

  /** The key `kid` names. */
  async key(kid: string): Promise<KeyObject> {
    const known = this.#keys.get(kid);
    if (known !== undefined) return known;
    if (this.#loading === undefined) {
      if (this.#now() - this.#fetchedAt < REFETCH_MS) throw new TokenError("unknown_key");
      this.#fetchedAt = this.#now();
      this.#loading = this.#load().finally(() => {
        this.#loading = undefined;
      });
    }
    await this.#loading;
    const key = this.#keys.get(kid);
    if (key === undefined) throw new TokenError("unknown_key");
    return key;
  }

  async #load(): Promise<void> {
    let body: unknown;
    try {
      body = await this.#fetch(this.#url);
    } catch (e) {
      this.#fetchedAt = Number.NEGATIVE_INFINITY;
      throw e;
    }
    const keys = new Map<string, KeyObject>();
    for (const jwk of isObject(body) && Array.isArray(body["keys"]) ? body["keys"] : []) {
      if (!isObject(jwk) || jwk["kty"] !== "RSA" || typeof jwk["kid"] !== "string") continue;
      if (jwk["use"] !== undefined && jwk["use"] !== "sig") continue;
      keys.set(jwk["kid"], createPublicKey({ key: jwk as JsonWebKey, format: "jwk" }));
    }
    this.#keys = keys;
  }
}

/** Verifies `token` against `jwks` for one of `issuers`, at `nowS` (seconds). */
export async function verifyAccessToken(
  token: string,
  jwks: Jwks,
  issuers: readonly string[],
  nowS: number,
): Promise<AccessClaims> {
  const parts = token.split(".");
  if (parts.length !== 3) throw new TokenError("malformed");
  const [head, body, signature] = parts as [string, string, string];
  const header = decodePart(head);
  if (header["alg"] !== "RS256") throw new TokenError("algorithm");
  if (typeof header["kid"] !== "string") throw new TokenError("malformed");
  const key = await jwks.key(header["kid"]);
  const valid = verify(
    "RSA-SHA256",
    Buffer.from(`${head}.${body}`),
    key,
    Buffer.from(signature, "base64url"),
  );
  if (!valid) throw new TokenError("signature");
  const claims = decodePart(body);
  const { exp, iat, iss, sub, sid } = claims;
  if (typeof exp !== "number" || typeof sub !== "string" || typeof sid !== "string") {
    throw new TokenError("claims");
  }
  if (nowS > exp + LEEWAY_S) throw new TokenError("expired");
  if (typeof iat === "number" && iat > nowS + LEEWAY_S) throw new TokenError("not_yet_valid");
  if (typeof iss !== "string" || !issuers.includes(iss)) throw new TokenError("issuer");
  const orgId = claims["org_id"];
  const role = claims["role"];
  return {
    sub,
    sid,
    orgId: typeof orgId === "string" ? orgId : undefined,
    role: typeof role === "string" ? role : undefined,
    exp,
  };
}

/** A JWT part as a JSON object. */
function decodePart(part: string): Record<string, unknown> {
  try {
    const value: unknown = JSON.parse(Buffer.from(part, "base64url").toString("utf8"));
    if (isObject(value)) return value;
  } catch {
    // Falls through to the refusal.
  }
  throw new TokenError("malformed");
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
