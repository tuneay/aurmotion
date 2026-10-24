// A scripted Messages API and a stand-in core for the unit tests: no network, no WebAssembly.

import type Anthropic from "@anthropic-ai/sdk";
import type { Core } from "../../src/engine/core.ts";
import type { Messages } from "../../src/model/client.ts";

/** A message as the API would return it, with the given content and stop reason. */
export function message(
  content: Anthropic.ContentBlock[],
  stop: Anthropic.StopReason = "end_turn",
): Anthropic.Message {
  return {
    id: "msg_test",
    type: "message",
    role: "assistant",
    model: "claude-opus-5-5",
    content,
    stop_reason: stop,
    stop_sequence: null,
    stop_details: null,
    container: null,
    usage: {
      input_tokens: 100,
      output_tokens: 50,
      cache_read_input_tokens: 1000,
      cache_creation_input_tokens: 0,
      cache_creation: { ephemeral_5m_input_tokens: 0, ephemeral_1h_input_tokens: 0 },
      output_tokens_details: { thinking_tokens: 20 },
      inference_geo: null,
      server_tool_use: null,
      service_tier: "standard",
      speed: "standard",
    },
  } as unknown as Anthropic.Message;
}

/** A text block. */
export function text(t: string): Anthropic.TextBlock {
  return { type: "text", text: t, citations: null } as unknown as Anthropic.TextBlock;
}

/** A tool call. */
export function toolUse(id: string, name: string, input: unknown): Anthropic.ToolUseBlock {
  return { type: "tool_use", id, name, input } as unknown as Anthropic.ToolUseBlock;
}

/** Answers with `replies` in order and keeps every request. */
export function scripted(replies: Anthropic.Message[]): Messages & {
  readonly requests: Anthropic.MessageCreateParamsNonStreaming[];
} {
  const requests: Anthropic.MessageCreateParamsNonStreaming[] = [];
  return {
    requests,
    async create(params) {
      requests.push(structuredClone(params));
      const next = replies.shift();
      if (next === undefined) {
        throw new Error("the script has no more replies");
      }
      return next;
    },
    async countTokens() {
      return 7;
    },
  };
}

/** A core that accepts every agent output and hashes to a fixed value. */
export function permissiveCore(hash = "0".repeat(64)): Core {
  return {
    hash: () => hash,
    check: (output: unknown) => ({ ok: output }),
  } as unknown as Core;
}
