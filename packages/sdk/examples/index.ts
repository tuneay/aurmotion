// The five example documents of `spec/ornekler/`, as scripts, and the envelope their birth
// records travel in. The Rust side (`crates/atelier-engine/tests/sdk`) uses the same envelope,
// so the committed outcome of 04 names the same `op_id`.

import type { Envelope } from "@atelier/sdk/node";

/** The example names; `<name>.ts` is the script, `out/<name>.batch.json` its compiled batch. */
export const EXAMPLES = [
  "01-tek-baslik",
  "02-kart-basliktan-sonra",
  "03-m2-0001-54-67",
  "04-celiski",
  "05-elle-sabitleme",
] as const;

/** The envelope the examples' birth records use: the one `atelier-doc`'s tests use. */
export const EXAMPLE_ENVELOPE: Envelope = {
  op_id: "0192e4c8-0000-7000-8000-000000000001",
  document_id: "0192e4c8-0000-7000-8000-00000000d0c0",
  branch_id: "0192e4c8-0000-7000-8000-0000000b0001",
  parent_seq: 0,
  actor: { kind: "user", id: "user_1" },
  hlc: { ms: 1761264000000, counter: 0 },
  schema_ver: 1,
};

/** The committed form of a batch: readable JSON, two-space indent, one trailing newline. */
export function batchText(op: unknown): string {
  return `${JSON.stringify(op, null, 2)}\n`;
}
