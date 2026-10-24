// The layers of a call (docs/direktif-mimarisi.md §1, ADR 0075), most permanent first, so the
// cache holds what does not change: layers 1–2 (constitution and craft) are one system block,
// the same bytes for every role; layer 3 (the role) is the second; each closes with a one-hour
// cache breakpoint. Layers 4–6 (library, project lock, references) open the first user message
// and close with a third breakpoint; layer 7, the task, comes last and is never cached alone.

import type Anthropic from "@anthropic-ai/sdk";
import type { DirectiveFile, DirectiveSet } from "@atelier/directives/ci";

const HOUR: Anthropic.CacheControlEphemeral = { type: "ephemeral", ttl: "1h" };

function render(file: DirectiveFile): string {
  const h = file.header;
  return `<directive id="${h.id}" version="${h.version}" layer="${h.layer}" path="${file.path}">\n${file.body.trim()}\n</directive>`;
}

/** The directive files of `set` in layers 1–2, in path order. */
export function sharedLayers(set: DirectiveSet): string {
  return set.files
    .filter((f) => f.header.layer < 3)
    .map(render)
    .join("\n\n");
}

/** The role directive of `role` (`roles/<role>.md`). */
export function roleFile(set: DirectiveSet, role: string): DirectiveFile {
  const file = set.files.find((f) => f.header.layer === 3 && f.header.id === role);
  if (file === undefined) {
    throw new Error(`no role directive \`${role}\` in the set`);
  }
  return file;
}

/** `role@version`, the actor id of the role's agent (ADR 0065 §5). */
export function actorOf(set: DirectiveSet, role: string): string {
  const file = roleFile(set, role);
  return `${file.header.id}@${file.header.version}`;
}

/** The system blocks of a call for `role`: layers 1–2, then layer 3. `roleText` replaces the
 * role directive's body for an experiment arm (ADR 0076); the brain itself never passes it. */
export function system(
  set: DirectiveSet,
  role: string,
  roleText?: string,
): Anthropic.TextBlockParam[] {
  const file = roleFile(set, role);
  const layer3 = roleText === undefined ? render(file) : render({ ...file, body: roleText });
  return [
    { type: "text", text: sharedLayers(set), cache_control: HOUR },
    { type: "text", text: layer3, cache_control: HOUR },
  ];
}

/** The first user message: layers 4–6 as one cached block (when there are any), then the task. */
export function opening(context: string, task: string): Anthropic.MessageParam {
  const content: Anthropic.TextBlockParam[] = [];
  if (context !== "") {
    content.push({ type: "text", text: context, cache_control: HOUR });
  }
  content.push({ type: "text", text: task });
  return { role: "user", content };
}

/** A labelled section of a context or task text. */
export function section(title: string, body: string): string {
  return `<${title}>\n${body.trim()}\n</${title}>`;
}
