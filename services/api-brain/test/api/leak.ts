// What a leaked credential looks like in a log, for the leak tests: the log's own patterns plus
// the WorkOS webhook secret's prefix and an `Authorization` header.

import { SECRET_PATTERNS } from "../../src/api/log.ts";

export const REDACTED_PATTERNS_FOR_TEST: readonly RegExp[] = [
  ...SECRET_PATTERNS.map((p) => new RegExp(p.source, p.flags.replace("g", ""))),
  /whsec_/,
  /authorization/i,
];
