// WorkOS's webhook signature (ADR 0080): `WorkOS-Signature: t=<ms>, v1=<hex>`, the HMAC-SHA256
// of `<t>.<raw body>` with the endpoint's secret. The body is checked as received, before it is
// parsed; a signature older than the tolerance is refused, so a captured delivery cannot be
// replayed later (one replayed inside the window is a duplicate event id and changes nothing).

import { createHmac, timingSafeEqual } from "node:crypto";
import { ApiError } from "../api/errors.ts";

/** How old a signature may be, in milliseconds: the WorkOS SDKs' own default. */
export const TOLERANCE_MS = 300_000;

/** The header's name. */
export const SIGNATURE_HEADER = "workos-signature";

/** The signature of `body` at `timestampMs`, as WorkOS writes it. */
export function sign(body: string, secret: string, timestampMs: number): string {
  const digest = createHmac("sha256", secret).update(`${timestampMs}.${body}`).digest("hex");
  return `t=${timestampMs}, v1=${digest}`;
}

/** Refuses `body` unless `header` signs it with `secret` within the tolerance of `nowMs`. */
export function verifySignature(
  header: string | undefined,
  body: string,
  secret: string,
  nowMs: number,
): void {
  if (header === undefined) throw new ApiError("bad_signature", "no signature header");
  const parts = new Map(
    header.split(",").map((part) => {
      const [key, ...rest] = part.trim().split("=");
      return [key ?? "", rest.join("=")] as const;
    }),
  );
  const t = Number(parts.get("t"));
  const v1 = parts.get("v1") ?? "";
  if (!Number.isSafeInteger(t) || !/^[0-9a-f]{64}$/.test(v1)) {
    throw new ApiError("bad_signature", "malformed signature header");
  }
  if (Math.abs(nowMs - t) > TOLERANCE_MS) {
    throw new ApiError("bad_signature", "signature outside the tolerance");
  }
  const expected = createHmac("sha256", secret).update(`${t}.${body}`).digest();
  if (!timingSafeEqual(expected, Buffer.from(v1, "hex"))) {
    throw new ApiError("bad_signature", "signature does not match");
  }
}
