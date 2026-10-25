// A structured output, held twice (ADR 0075): the API holds the model to the strict schema cut
// from the generated agent schema, and the engine core reads the answer with its Rust type and
// gate. A refused answer goes back to the model with the reason, appended to the conversation
// (never an edit of it), at most `ROUNDS` times in all.

import type Anthropic from "@anthropic-ai/sdk";
import type { AgentOutput } from "@atelier/types/agent";
import type { Core } from "../engine/core.ts";
import { type Model, type Role, textOf } from "../model/client.ts";
import { strictSchema } from "../model/schema.ts";

/** How many answers an agent may give for one structured output. */
export const ROUNDS = 3;

/** The variant names of `AgentOutput`, as its JSON keys. */
type Variant = AgentOutput extends infer U ? (U extends unknown ? keyof U : never) : never;

/** Asks for one agent output of type `root` (a `$defs` name); `fill` adds the fields the brain
 * owns (left out of the schema with `omit`) before the core reads it. */
export async function ask<K extends Variant>(options: {
  readonly model: Model;
  readonly core: Core;
  readonly role: Role;
  readonly purpose: string;
  readonly system: Anthropic.TextBlockParam[];
  readonly messages: Anthropic.MessageParam[];
  readonly variant: K;
  readonly root: string;
  readonly omit?: readonly string[];
  readonly prune?: Readonly<Record<string, readonly string[]>>;
  readonly kinds?: Readonly<Record<string, readonly string[]>>;
  readonly fill?: (value: Record<string, unknown>) => Record<string, unknown>;
}): Promise<{
  readonly value: Extract<AgentOutput, Record<K, unknown>>[K];
  readonly rounds: number;
}> {
  const format: Anthropic.JSONOutputFormat = {
    type: "json_schema",
    schema: strictSchema(
      options.root,
      options.omit ?? [],
      options.prune ?? {},
      options.kinds ?? {},
    ),
  };
  const messages = [...options.messages];
  for (let round = 1; round <= ROUNDS; round += 1) {
    const message = await options.model.call(options.role, `${options.purpose}#${round}`, {
      system: options.system,
      messages,
      format,
      cache_control: { type: "ephemeral" },
    });
    messages.push({ role: "assistant", content: message.content });
    let reason: string;
    try {
      const raw = JSON.parse(textOf(message)) as Record<string, unknown>;
      const value = options.fill === undefined ? raw : options.fill(raw);
      const checked = options.core.check({ [options.variant]: value } as unknown as AgentOutput);
      if ("ok" in checked) {
        const ok = checked.ok as unknown as Record<K, Extract<AgentOutput, Record<K, unknown>>[K]>;
        return { value: ok[options.variant], rounds: round };
      }
      if ("invalid" in checked) {
        // A field the brain fills is the brain's mistake; the model is not asked to fix it.
        const omitted = options.omit ?? [];
        const own = checked.invalid.find(
          (i) =>
            omitted.includes(i.path.split("/")[1] ?? "") ||
            (i.path === options.variant && omitted.some((f) => i.detail.includes(`\`${f}\``))),
        );
        if (own !== undefined) {
          throw new Error(
            `${options.role} (${options.purpose}): the brain filled \`${own.path}\` wrongly: ${own.detail}`,
          );
        }
      }
      reason =
        "gate" in checked
          ? checked.gate
          : checked.invalid
              .map((i) => `${i.code} at ${i.path || "(root)"}: ${i.detail}`)
              .join("; ");
    } catch (e) {
      if (!(e instanceof SyntaxError)) {
        throw e;
      }
      reason = `the answer is not JSON: ${e.message}`;
    }
    messages.push({
      role: "user",
      content: `The engine refused that answer: ${reason}. Answer again with the whole output, fixing only that.`,
    });
  }
  throw new Error(`${options.role} (${options.purpose}): no acceptable answer in ${ROUNDS} rounds`);
}
