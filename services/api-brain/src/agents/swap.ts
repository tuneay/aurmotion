// The product-swap hard gate (ADR 0054 §2; `MRK-05`): each shot's product truth is read with the
// product's name replaced by another product's, by a blind reader that sees nothing else: no
// brief, no directives, no knowledge of which product is ours. "Still true" refuses the shot; the
// director rewrites it. This is a rule, not a critic's opinion.

import type Anthropic from "@anthropic-ai/sdk";
import type { ShotList, SwapAnswer } from "@atelier/types/agent";
import type { Core } from "../engine/core.ts";
import type { Model } from "../model/client.ts";
import { ask } from "./structured.ts";

/** Another product: a name the reader has never seen and one line on what it is. Fictional, so no
 * real brand's reputation enters the answer; varied, so a generic truth meets an unrelated product
 * as often as a near one. */
export interface Other {
  readonly name: string;
  readonly what: string;
}

/** The products a shot's truth is swapped to (ADR 0054 §2: "a random other product"). */
export const OTHERS: readonly Other[] = [
  { name: "Ledgerly", what: "an invoicing and bookkeeping app for freelancers" },
  { name: "Northwind Notes", what: "a note-taking app with shared notebooks" },
  { name: "Cadence", what: "a video editor for social clips with templates and auto-captions" },
  { name: "Brightpath", what: "a project management tool with boards and timelines" },
  { name: "Loomstack", what: "a website builder with drag-and-drop pages" },
  { name: "Quillmark", what: "an AI writing assistant for emails and documents" },
  { name: "Kinetica", what: "a motion graphics plugin with preset animations for a video editor" },
  { name: "Harbor CRM", what: "a customer relationship manager for small sales teams" },
];

/** The verdict on one shot. */
export interface SwapVerdict {
  readonly shot: string;
  readonly truth: string;
  readonly other: Other;
  /** The truth with the other product's name. */
  readonly swapped: string;
  readonly answer: SwapAnswer;
}

/** `truth` with every occurrence of `product` (any case, any suffix after it) replaced by `other`;
 * a truth that never names the product is read as said of it. */
export function swapName(truth: string, product: string, other: string): string {
  const escaped = product.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const pattern = new RegExp(escaped, "giu");
  return pattern.test(truth) ? truth.replace(pattern, other) : `${other}: ${truth}`;
}

/** The other product for a shot: drawn from the hash of the shot's id and truth, so the draw is
 * random across shots and the same on every run. */
export function draw(core: Core, shot: string, truth: string): Other {
  const hash = core.hash({ shot, truth });
  const index = Number.parseInt(hash.slice(0, 8), 16) % OTHERS.length;
  const other = OTHERS[index];
  if (other === undefined) {
    throw new Error("the draw is an index into OTHERS");
  }
  return other;
}

const READER: Anthropic.TextBlockParam[] = [
  {
    type: "text",
    text: "You judge one claim about one product. You are told the product's name and what kind of product it is, and one sentence about it. Say whether the sentence would be true of that product, as far as anyone can tell from what such a product does. A sentence that is true of almost any product is true of this one. Answer in the sentence's language.",
  },
];

/** Asks the blind reader about every shot of `list`; the refused shots are the ones whose truth is
 * still true of the other product. */
export async function swapGate(
  model: Model,
  core: Core,
  list: ShotList,
  product: string,
): Promise<{
  readonly verdicts: readonly SwapVerdict[];
  readonly refused: readonly SwapVerdict[];
}> {
  const verdicts: SwapVerdict[] = [];
  for (const shot of list.shots) {
    const other = draw(core, shot.id, shot.product_truth);
    const swapped = swapName(shot.product_truth, product, other.name);
    const { value } = await ask({
      model,
      core,
      role: "swap-reader",
      purpose: `swap ${shot.id}`,
      system: READER,
      messages: [
        {
          role: "user",
          content: `Product: ${other.name}, ${other.what}.\nSentence: ${swapped}\nIs this sentence true of ${other.name}?`,
        },
      ],
      variant: "swap_answer",
      root: "SwapAnswer",
    });
    verdicts.push({ shot: shot.id, truth: shot.product_truth, other, swapped, answer: value });
  }
  return { verdicts, refused: verdicts.filter((v) => v.answer.still_true) };
}
