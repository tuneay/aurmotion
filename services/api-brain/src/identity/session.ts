// Who a request is from (ADR 0079): the access token verified, its user and organization
// resolved to our rows, its session alive. Every authenticated route and every brain call
// works from the resulting principal; its user id is the `actor` of what they write
// (`spec/04` §1: our UUID, lowercase, so it is in the `Source` grammar WorkOS's ids are not).

import { ApiError } from "../api/errors.ts";
import type { Mirror } from "./mirror.ts";
import type { IdentityStore, MemberOf } from "./store.ts";
import { type Jwks, TokenError, verifyAccessToken } from "./token.ts";

/** The person behind a request. */
export interface Principal {
  /** Our user id. */
  readonly userId: string;
  /** WorkOS's user id. */
  readonly workosUserId: string;
  /** The WorkOS session. */
  readonly sessionId: string;
  /** The organization the token acts for and the role in it, if the token names one. */
  readonly organization: MemberOf | undefined;
}

/** The operation log's actor (`spec/04` §1) for what the principal writes. */
export function actorOf(principal: Principal): { readonly kind: "user"; readonly id: string } {
  return { kind: "user", id: principal.userId };
}

/** Resolves requests to principals. */
export class Sessions {
  readonly #jwks: Jwks;
  readonly #issuers: readonly string[];
  readonly #store: IdentityStore;
  readonly #mirror: Mirror;
  readonly #nowS: () => number;

  constructor(options: {
    readonly jwks: Jwks;
    readonly issuers: readonly string[];
    readonly store: IdentityStore;
    readonly mirror: Mirror;
    readonly nowS?: () => number;
  }) {
    this.#jwks = options.jwks;
    this.#issuers = options.issuers;
    this.#store = options.store;
    this.#mirror = options.mirror;
    this.#nowS = options.nowS ?? (() => Math.floor(Date.now() / 1000));
  }

  /** The principal of `authorization` (the header's value). */
  async principal(authorization: string | undefined): Promise<Principal> {
    const token = /^Bearer ([^\s]+)$/i.exec(authorization ?? "")?.[1];
    if (token === undefined) throw new ApiError("unauthenticated", "no bearer token");
    let claims: Awaited<ReturnType<typeof verifyAccessToken>>;
    try {
      claims = await verifyAccessToken(token, this.#jwks, this.#issuers, this.#nowS());
    } catch (e) {
      if (e instanceof TokenError) throw new ApiError("unauthenticated", e.message);
      throw e;
    }
    const sql = this.#store.sql;
    const user = await this.#mirror.user(sql, claims.sub);
    if (user.deleted) throw new ApiError("unauthenticated", "the user was deleted");
    let organization: MemberOf | undefined;
    if (claims.orgId !== undefined) {
      organization = await this.#store.memberOf(sql, user.id, claims.orgId);
      if (organization === undefined) {
        // The token may be newer than the mirror: catch up once before refusing.
        await this.#mirror.catchUp(claims.sub);
        organization = await this.#store.memberOf(sql, user.id, claims.orgId);
      }
      if (organization === undefined) {
        throw new ApiError("forbidden", "not an active member of the token's organization");
      }
    }
    const session = await this.#store.touchSession(claims.sid, user.id, organization?.id);
    if (session.owner !== user.id) throw new ApiError("unauthenticated", "session of another user");
    if (session.ended) throw new ApiError("session_ended", "the session was ended");
    return {
      userId: user.id,
      workosUserId: claims.sub,
      sessionId: claims.sid,
      organization,
    };
  }
}
