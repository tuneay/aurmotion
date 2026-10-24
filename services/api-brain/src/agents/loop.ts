// The compile loop as a conversation (ADR 0075): the model calls the brain's tools, the brain runs
// them in the order called and answers with every result in one message, until the work is done
// or the turns run out. `tool_choice` stays `auto` (Opus 5.5 refuses forced tool use); the tools
// are `strict`, so their inputs meet their schemas. The conversation only grows: no earlier turn is
// edited, so thinking blocks stay valid; the tail is cached by the request's own breakpoint.

import type Anthropic from "@anthropic-ai/sdk";
import type { Model, Role } from "../model/client.ts";

/** One tool the model may call. */
export interface Tool {
  readonly name: string;
  readonly description: string;
  readonly schema: Record<string, unknown>;
  /** Runs the call; the text is what the model reads back. */
  run(input: unknown): string;
}

/** A tool without input: the schema of an empty object. */
export const NO_INPUT: Record<string, unknown> = {
  type: "object",
  properties: {},
  required: [],
  additionalProperties: false,
};

/** How a loop ended. */
export interface LoopEnd {
  readonly done: boolean;
  /** Model turns taken. */
  readonly turns: number;
  /** Every tool call in order, with its input and the text it returned. */
  readonly calls: ReadonlyArray<{
    readonly tool: string;
    readonly input: unknown;
    readonly result: string;
  }>;
  readonly messages: Anthropic.MessageParam[];
}

/** Runs the conversation until `pending()` returns `undefined` after a turn that ended without a
 * tool call, or `maxTurns` model turns have been taken. `pending` says, in one line, what is still
 * missing; it is sent back when the model stops early. */
export async function toolLoop(options: {
  readonly model: Model;
  readonly role: Role;
  readonly purpose: string;
  readonly system: Anthropic.TextBlockParam[];
  readonly messages: Anthropic.MessageParam[];
  readonly tools: readonly Tool[];
  readonly pending: () => string | undefined;
  readonly maxTurns: number;
}): Promise<LoopEnd> {
  const messages = [...options.messages];
  const calls: Array<{ tool: string; input: unknown; result: string }> = [];
  const byName = new Map(options.tools.map((t) => [t.name, t]));
  const tools: Anthropic.Tool[] = options.tools.map((t) => ({
    name: t.name,
    description: t.description,
    input_schema: t.schema as Anthropic.Tool.InputSchema,
    strict: true,
  }));
  for (let turn = 1; turn <= options.maxTurns; turn += 1) {
    const message = await options.model.call(options.role, `${options.purpose}#${turn}`, {
      system: options.system,
      messages,
      tools,
      tool_choice: { type: "auto" },
      cache_control: { type: "ephemeral" },
    });
    messages.push({ role: "assistant", content: message.content });
    const uses = message.content.filter((b): b is Anthropic.ToolUseBlock => b.type === "tool_use");
    if (uses.length === 0) {
      const missing = options.pending();
      if (missing === undefined) {
        return { done: true, turns: turn, calls, messages };
      }
      messages.push({ role: "user", content: `Not done yet: ${missing}` });
      continue;
    }
    const results: Anthropic.ToolResultBlockParam[] = uses.map((use) => {
      const tool = byName.get(use.name);
      const result =
        tool === undefined ? `there is no tool \`${use.name}\`` : safely(() => tool.run(use.input));
      calls.push({ tool: use.name, input: use.input, result });
      return { type: "tool_result", tool_use_id: use.id, content: result };
    });
    messages.push({ role: "user", content: results });
  }
  return { done: options.pending() === undefined, turns: options.maxTurns, calls, messages };
}

/** A tool's own failure is a result the model reads, not a crash of the loop. */
function safely(run: () => string): string {
  try {
    return run();
  } catch (e) {
    return `the tool failed: ${e instanceof Error ? e.message : String(e)}`;
  }
}
