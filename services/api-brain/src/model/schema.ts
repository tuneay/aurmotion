// Strict schemas from the generated agent schema (ADR 0075): `packages/types/schema/agent.schema.json`
// is the one source; this file only cuts it down to what structured outputs and strict tools can
// compile. Nothing here writes a type: it removes constraints the grammar compiler does not take
// (lengths, patterns, numeric bounds, integer formats), turns `oneOf` into `anyOf`, drops map-shaped
// branches (`additionalProperties` as a schema) and unrolls recursion once. What it removes, the
// Rust reader (`Core.check`) still enforces on every output.

import { readFileSync } from "node:fs";

/** A schema node: the keywords this file reads by name, any others as they come. */
interface Schema {
  type?: unknown;
  properties?: Record<string, Schema>;
  required?: string[];
  additionalProperties?: unknown;
  anyOf?: Schema[];
  [keyword: string]: unknown;
}

const AGENT_SCHEMA: { $defs: Record<string, Schema> } = JSON.parse(
  readFileSync(
    new URL("../../../../packages/types/schema/agent.schema.json", import.meta.url),
    "utf8",
  ),
);

/** Keywords the grammar compiler does not take; the Rust reader enforces them. */
const DROPPED = new Set([
  "$schema",
  "title",
  "pattern",
  "minLength",
  "maxLength",
  "minimum",
  "maximum",
  "exclusiveMinimum",
  "exclusiveMaximum",
  "multipleOf",
  "minItems",
  "maxItems",
  "uniqueItems",
  "format",
]);

/** String formats structured outputs accept. */
const FORMATS = new Set([
  "date-time",
  "time",
  "date",
  "duration",
  "email",
  "hostname",
  "uri",
  "ipv4",
  "ipv6",
  "uuid",
]);

/** A map-shaped object: free keys, which strict mode cannot say. */
function isMap(node: Schema): boolean {
  const extra = node.additionalProperties;
  return typeof extra === "object" && extra !== null;
}

/** The strict schema of the agent type `root`, with `omit` removed from its top level and the
 * fields `prune` names removed from those types wherever they appear: fields the brain fills (a
 * route set's brief hash; a plan's author, its empty critiques and events). `kinds` narrows a
 * tagged union to the kinds its gate allows. The brain puts pruned fields back before the engine
 * core reads the output with the whole type and its gate. */
export function strictSchema(
  root: string,
  omit: readonly string[] = [],
  prune: Readonly<Record<string, readonly string[]>> = {},
  kinds: Readonly<Record<string, readonly string[]>> = {},
): Schema {
  const defs = Object.fromEntries(
    Object.entries(AGENT_SCHEMA.$defs).map(([name, def]): [string, Schema] => {
      let out = def;
      const keep = kinds[name];
      if (keep !== undefined) {
        // A union narrowed to the kinds its gate allows (a look's tokens are never curves).
        const kindOf = (b: Schema): unknown =>
          (b.properties?.["kind"] as Schema | undefined)?.["const"];
        const branches = ((def["oneOf"] ?? def.anyOf ?? []) as Schema[]).filter((b) =>
          keep.includes(String(kindOf(b))),
        );
        const { oneOf: _o, anyOf: _a, ...rest } = def;
        out = { ...rest, anyOf: branches };
      }
      const cut = prune[name];
      if (cut !== undefined) {
        const properties = { ...out.properties };
        for (const key of cut) {
          delete properties[key];
        }
        out = {
          ...out,
          properties,
          required: (out.required ?? []).filter((k) => !cut.includes(k)),
        };
      }
      return [name, out];
    }),
  );
  const used = new Map<string, Schema>();
  const stack: string[] = [];

  const ref = (name: string): Schema => {
    if (stack.includes(name)) {
      // A recursive type (`JsonValue`): its recursive branches end here, once unrolled.
      return { $ref: `#/$defs/${name}__leaf` };
    }
    if (!used.has(name)) {
      const def = defs[name];
      if (def === undefined) {
        throw new Error(`strictSchema: no $defs/${name} in agent.schema.json`);
      }
      stack.push(name);
      used.set(name, {});
      used.set(name, walk(def));
      stack.pop();
    }
    return { $ref: `#/$defs/${name}` };
  };

  const walk = (node: unknown): Schema => {
    if (typeof node !== "object" || node === null || Array.isArray(node)) {
      throw new Error(`strictSchema: a schema node is an object, not ${JSON.stringify(node)}`);
    }
    const out: Schema = {};
    for (const [key, value] of Object.entries(node as Schema)) {
      if (key === "format" && typeof value === "string" && FORMATS.has(value)) {
        out[key] = value;
        continue;
      }
      if (DROPPED.has(key)) {
        continue;
      }
      if (key === "$ref" && typeof value === "string") {
        Object.assign(out, ref(value.replace("#/$defs/", "")));
        continue;
      }
      if (key === "oneOf" || key === "anyOf") {
        const branches = (value as Schema[]).filter((b) => !isMap(b)).map(walk);
        out.anyOf = branches;
        continue;
      }
      if (key === "allOf") {
        out[key] = (value as Schema[]).map(walk);
        continue;
      }
      if (key === "items") {
        out[key] = walk(value);
        continue;
      }
      if (key === "properties") {
        out[key] = Object.fromEntries(
          Object.entries(value as Record<string, Schema>).map(([k, v]) => [k, walk(v)]),
        );
        continue;
      }
      if (key === "additionalProperties") {
        if (value !== false) {
          throw new Error("strictSchema: a map-shaped object outside a union cannot be strict");
        }
        out[key] = false;
        continue;
      }
      out[key] = value;
    }
    if (out.type === "object" && out.properties !== undefined) {
      out.additionalProperties = false;
    }
    return out;
  };

  const top = { ...(defs[root] ?? {}) };
  if (Object.keys(top).length === 0) {
    throw new Error(`strictSchema: no $defs/${root}`);
  }
  if (omit.length > 0) {
    const properties = { ...top.properties };
    for (const key of omit) {
      delete properties[key];
    }
    top.properties = properties;
    top.required = (top.required ?? []).filter((k) => !omit.includes(k));
  }
  stack.push(root);
  const body = walk(top);
  stack.pop();

  // Each recursive type's leaf: the type without its recursive branches.
  const $defs: Record<string, Schema> = {};
  for (const [name, def] of used) {
    $defs[name] = def;
    const leaf = leafOf(def, name);
    if (leaf !== undefined) {
      $defs[`${name}__leaf`] = leaf;
    }
  }
  return Object.keys($defs).length === 0 ? body : { ...body, $defs };
}

/** `def` without the branches that refer to `name` itself; `undefined` when it never does. */
function leafOf(def: Schema, name: string): Schema | undefined {
  const self = `#/$defs/${name}__leaf`;
  const mentions = (node: unknown): boolean => JSON.stringify(node).includes(JSON.stringify(self));
  if (!mentions(def)) {
    return undefined;
  }
  const branches = def.anyOf;
  if (!Array.isArray(branches)) {
    throw new Error(`strictSchema: ${name} recurses outside a union`);
  }
  return { ...def, anyOf: branches.filter((b) => !mentions(b)) };
}
