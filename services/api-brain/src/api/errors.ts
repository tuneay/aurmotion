// The API's typed errors (ADR 0079): every refusal has a status and a code the desktop turns
// into a Turkish sentence; the detail is English, for the log, and never carries a credential.

/** What went wrong, as the client reads it. */
export type ErrorCode =
  /** No access token, or one that does not verify. */
  | "unauthenticated"
  /** The token verifies but its session was ended (signed out). */
  | "session_ended"
  /** The token's organization is not one the user is an active member of. */
  | "forbidden"
  /** The route needs an organization and the token has none. */
  | "organization_required"
  /** The WorkOS webhook's signature does not verify, or it is too old. */
  | "bad_signature"
  /** The request is not one this route reads. */
  | "bad_request"
  | "not_found"
  | "method_not_allowed"
  /** WorkOS or the database did not answer. */
  | "unavailable"
  | "internal";

const STATUS: Readonly<Record<ErrorCode, number>> = {
  unauthenticated: 401,
  session_ended: 401,
  forbidden: 403,
  organization_required: 403,
  bad_signature: 401,
  bad_request: 400,
  not_found: 404,
  method_not_allowed: 405,
  unavailable: 503,
  internal: 500,
};

/** A refusal the API answers with `{ "error": { "code": "…" } }` and its status. */
export class ApiError extends Error {
  readonly code: ErrorCode;
  readonly status: number;

  constructor(code: ErrorCode, detail: string) {
    super(detail);
    this.name = "ApiError";
    this.code = code;
    this.status = STATUS[code];
  }
}
