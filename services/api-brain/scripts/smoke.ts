// The smallest paid rehearsal: one token count and one structured call on the swap reader's role,
// to see the key, the model, the effort and a strict schema work before any experiment runs.
//
//   node services/api-brain/scripts/smoke.ts

import { ask } from "../src/agents/structured.ts";
import { Core } from "../src/engine/core.ts";
import { anthropicMessages, Model } from "../src/model/client.ts";
import { requireKey } from "./env.ts";

requireKey();
const model = new Model(anthropicMessages());
const core = Core.load();
const tokens = await model.tokens("Dokunulmayan piksel değişmez.");
const { value } = await ask({
  model,
  core,
  role: "swap-reader",
  purpose: "smoke",
  system: [{ type: "text", text: "Answer the question about the sentence." }],
  messages: [
    {
      role: "user",
      content:
        "Product: Ledgerly, an invoicing app for freelancers.\nSentence: Ledgerly reports the hash equality of untouched video frames.\nIs this sentence true of Ledgerly?",
    },
  ],
  variant: "swap_answer",
  root: "SwapAnswer",
});
process.stdout.write(
  `${JSON.stringify({ tokens, answer: value, calls: model.ledger.calls, totals: model.ledger.total() }, null, 2)}\n`,
);
