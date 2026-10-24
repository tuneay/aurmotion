// The brain's line to Claude (ADR 0075): one model for every role, an effort per role, every
// call streamed and counted. The key is read by the Anthropic SDK from `ANTHROPIC_API_KEY` and
// never passes through this code. Agents talk to the `Messages` interface, so the unit tests run
// them against a scripted fake without a network.

import { appendFileSync } from "node:fs";
import Anthropic from "@anthropic-ai/sdk";

/** Every role runs on Opus 5.5 (`docs/mimari.md` §4; the founder: "motion konusunda o model
 * usta"). A cheaper model per role only after the golden set shows no loss. */
export const MODEL = "claude-opus-5-5";

/** The roles the brain calls, and the product-swap gate's blind reader. */
export type Role = "director" | "art-director" | "motion-designer" | "editor" | "swap-reader";

/** Effort per role (`docs/mimari.md` §4; ADR 0075). Opus 5.5's default is `medium`; every role
 * sets its own. The swap reader answers one true-or-false question about one sentence. */
export const EFFORT: Readonly<Record<Role, NonNullable<Anthropic.OutputConfig["effort"]>>> = {
  director: "high",
  "art-director": "high",
  "motion-designer": "medium",
  editor: "medium",
  "swap-reader": "low",
};

/** The output ceiling per call: room for adaptive thinking and a 03-sized script. Streaming
 * keeps a long call inside the HTTP timeouts. */
export const MAX_TOKENS = 32_000;

/** List prices of Opus 5.5 in USD per million tokens (the Claude API skill's table, cached
 * 2026-10-06): input, output, cache read, cache write for 5 minutes and for an hour. */
export const PRICE = {
  input: 4,
  output: 20,
  cacheRead: 0.2,
  cacheWrite5m: 5,
  cacheWrite1h: 8,
} as const;

/** What the brain asks of the Messages API. */
export interface Messages {
  create(params: Anthropic.MessageCreateParamsNonStreaming): Promise<Anthropic.Message>;
  countTokens(params: Anthropic.MessageCountTokensParams): Promise<number>;
}

/** The real API: streamed, with the SDK's own retries. */
export function anthropicMessages(): Messages {
  const client = new Anthropic();
  return {
    async create(params) {
      return client.messages.stream(params).finalMessage();
    },
    async countTokens(params) {
      return (await client.messages.countTokens(params)).input_tokens;
    },
  };
}

/** One call, as the ledger keeps it. */
export interface Call {
  readonly role: Role;
  /** What the call was for: `routes`, `compile#2`, `edit 3`… */
  readonly purpose: string;
  /** The model that served it, from the response. */
  readonly model: string;
  readonly effort: string;
  readonly stop: string;
  readonly ms: number;
  readonly input: number;
  readonly output: number;
  readonly thinking: number;
  readonly cacheRead: number;
  readonly cacheWrite5m: number;
  readonly cacheWrite1h: number;
  readonly usd: number;
}

/** Every model call of a run, with its cost at list price. With a sink, each call is appended to
 * it as one JSON line the moment it returns, so a run that stops halfway still has its count. */
export class Ledger {
  readonly calls: Call[] = [];
  /** `count_tokens` requests: free, but counted so the report says how many. */
  counts = 0;
  private readonly sink: string | undefined;

  constructor(sink?: string) {
    this.sink = sink;
  }

  record(
    role: Role,
    purpose: string,
    effort: string,
    message: Anthropic.Message,
    ms: number,
  ): Call {
    const u = message.usage;
    const write5m = u.cache_creation?.ephemeral_5m_input_tokens ?? 0;
    const write1h = u.cache_creation?.ephemeral_1h_input_tokens ?? 0;
    const read = u.cache_read_input_tokens ?? 0;
    const usd =
      (u.input_tokens * PRICE.input +
        u.output_tokens * PRICE.output +
        read * PRICE.cacheRead +
        write5m * PRICE.cacheWrite5m +
        write1h * PRICE.cacheWrite1h) /
      1_000_000;
    const call: Call = {
      role,
      purpose,
      model: message.model,
      effort,
      stop: message.stop_reason ?? "none",
      ms,
      input: u.input_tokens,
      output: u.output_tokens,
      thinking: u.output_tokens_details?.thinking_tokens ?? 0,
      cacheRead: read,
      cacheWrite5m: write5m,
      cacheWrite1h: write1h,
      usd,
    };
    this.calls.push(call);
    if (this.sink !== undefined) {
      appendFileSync(this.sink, `${JSON.stringify(call)}\n`);
    }
    return call;
  }

  total(): { calls: number; counts: number; usd: number; input: number; output: number } {
    return {
      calls: this.calls.length,
      counts: this.counts,
      usd: this.calls.reduce((s, c) => s + c.usd, 0),
      input: this.calls.reduce(
        (s, c) => s + c.input + c.cacheRead + c.cacheWrite5m + c.cacheWrite1h,
        0,
      ),
      output: this.calls.reduce((s, c) => s + c.output, 0),
    };
  }
}

/** A model call that stopped somewhere the brain cannot use: a refusal, the token ceiling. */
export class StopError extends Error {
  readonly stop: string;
  constructor(role: Role, purpose: string, stop: string, detail: string) {
    super(`${role} (${purpose}) stopped on ${stop}${detail === "" ? "" : `: ${detail}`}`);
    this.name = "StopError";
    this.stop = stop;
  }
}

/** The brain's model access: the API, the ledger, the role's effort. */
export class Model {
  readonly messages: Messages;
  readonly ledger: Ledger;

  constructor(messages: Messages, ledger: Ledger = new Ledger()) {
    this.messages = messages;
    this.ledger = ledger;
  }

  /** One call for `role`. A refusal or the token ceiling throws: nothing downstream reads a
   * truncated or refused answer (no server-side fallback: every role is Opus 5.5, ADR 0075). */
  async call(
    role: Role,
    purpose: string,
    params: Omit<
      Anthropic.MessageCreateParamsNonStreaming,
      "model" | "max_tokens" | "output_config"
    > & {
      readonly format?: Anthropic.JSONOutputFormat;
    },
  ): Promise<Anthropic.Message> {
    const effort = EFFORT[role];
    const { format, ...rest } = params;
    const output_config: Anthropic.OutputConfig =
      format === undefined ? { effort } : { effort, format };
    const started = performance.now();
    const message = await this.messages.create({
      ...rest,
      model: MODEL,
      max_tokens: MAX_TOKENS,
      output_config,
    });
    this.ledger.record(role, purpose, effort, message, performance.now() - started);
    if (message.stop_reason === "refusal") {
      const why = message.stop_details?.explanation ?? message.stop_details?.category ?? "";
      throw new StopError(role, purpose, "refusal", why ?? "");
    }
    if (message.stop_reason === "max_tokens") {
      throw new StopError(role, purpose, "max_tokens", `${MAX_TOKENS} tokens`);
    }
    return message;
  }

  /** The real tokenizer's count of `text` as one user message (ADR 0062 §4). */
  async tokens(text: string): Promise<number> {
    this.ledger.counts += 1;
    return this.messages.countTokens({
      model: MODEL,
      messages: [{ role: "user", content: text }],
    });
  }
}

/** The text blocks of a message, joined. */
export function textOf(message: Anthropic.Message): string {
  return message.content
    .filter((b): b is Anthropic.TextBlock => b.type === "text")
    .map((b) => b.text)
    .join("");
}
