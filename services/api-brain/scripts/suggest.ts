// The director as the desktop's process (ADR 0099): one request on standard input (the desktop's
// `BrainRequest`), one reply on standard output (`BrainReply`). The model calls are paid: the key
// is the brain's, from the environment or the repository's `.env`, never the app's. Every call is
// appended to `<runs>/<id>/calls.jsonl` as it returns (`ATELIER_BRAIN_RUNS`, by default
// `services/api-brain/runs/suggest`), with the request, the reply and the conversation beside
// it: the run's record (ADR 0075 §10). A failure is a reply too, said in a sentence.
//
//   node services/api-brain/scripts/suggest.ts < request.json > reply.json

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { loadSet } from "@atelier/directives/ci";
import type { BrainReply, BrainRequest } from "@atelier/types/desktop";
import { suggest } from "../src/agents/suggest.ts";
import { Core } from "../src/engine/core.ts";
import { anthropicMessages, Ledger, Model } from "../src/model/client.ts";
import { loadEnv } from "./env.ts";

const input = readFileSync(0, "utf8");
const request = JSON.parse(input) as BrainRequest;
const fail = (words: string, detail: string): BrainReply => ({
  id: request.id,
  answer: { kind: "failed", words, detail },
  cost: {
    calls: 0,
    input_tokens: 0,
    output_tokens: 0,
    cache_read_tokens: 0,
    cache_write_tokens: 0,
    usd: 0,
    ms: 0,
  },
});
loadEnv();
if ((process.env["ANTHROPIC_API_KEY"] ?? "") === "") {
  process.stdout.write(
    JSON.stringify(
      fail(
        "Yönetmen bağlı değil: beynin model anahtarı yok. Doğrudan düzenleme çalışır.",
        "ANTHROPIC_API_KEY is not set (environment or the repository's .env)",
      ),
    ),
  );
  process.exit(0);
}
const runs = resolve(
  process.env["ATELIER_BRAIN_RUNS"] ?? fileURLToPath(new URL("../runs/suggest/", import.meta.url)),
);
const dir = resolve(runs, request.id.replace(/[^a-z0-9-]/gi, "_"));
mkdirSync(dir, { recursive: true });
writeFileSync(resolve(dir, "request.json"), input);
const model = new Model(anthropicMessages(), new Ledger(resolve(dir, "calls.jsonl")));
let reply: BrainReply;
try {
  const set = await loadSet(new URL("../../../directives/", import.meta.url));
  const done = await suggest({ model, core: Core.load(), set, request });
  reply = done.reply;
  writeFileSync(resolve(dir, "claims.json"), `${JSON.stringify(done.claims, null, 2)}\n`);
  if (done.loop !== undefined) {
    writeFileSync(
      resolve(dir, "conversation.json"),
      `${JSON.stringify(done.loop.messages, null, 2)}\n`,
    );
  }
} catch (e) {
  reply = fail(
    "Yönetmen cevap veremedi. Ayrıntıyı kopyalayıp bildir.",
    e instanceof Error ? e.message : String(e),
  );
  const total = model.ledger.total();
  reply = {
    ...reply,
    cost: { ...reply.cost, calls: total.calls, usd: total.usd },
  };
}
writeFileSync(resolve(dir, "reply.json"), `${JSON.stringify(reply, null, 2)}\n`);
process.stdout.write(JSON.stringify(reply));
