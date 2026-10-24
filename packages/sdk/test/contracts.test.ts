// The constructors' kind tables are what the contract files say (ADR 0058): every parameter,
// its kind, every slot, its roles and its own parameters, the animatable list. A contract change
// the SDK does not follow fails here.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { type Kind, type ParamKind, tables } from "@atelier/sdk";

const primitives = new URL("../../../crates/atelier-motion/primitives/", import.meta.url);

/** A parameter schema: one key, the kind; a list carries `items`, an enum its symbols. */
type ContractParam = Record<string, unknown>;
interface ContractList {
  readonly items: ContractParam;
}
type ContractEnum = Record<string, { readonly props: Record<string, ContractParam> }>;
interface ContractSlot {
  readonly roles: readonly string[];
  readonly props: Record<string, ContractParam>;
}
interface Contract {
  readonly id: string;
  readonly props: Record<string, ContractParam>;
  readonly slots: Record<string, ContractSlot>;
  readonly animatable: readonly string[];
}

/** The one key of a self-describing parameter schema: its kind. */
function kindOf(param: ContractParam): ParamKind {
  const keys = Object.keys(param);
  assert.equal(keys.length, 1, `a parameter has one kind: ${JSON.stringify(param)}`);
  const kind = keys[0] as Kind | "list";
  if (kind === "list") {
    const items = kindOf((param[kind] as ContractList).items);
    assert.equal(typeof items, "string", "list items are scalars");
    return { list: items as Kind };
  }
  return kind;
}

/** A schema's kinds, with an enum symbol's own parameters beside it (ADR 0028 §3). */
function kinds(schema: Record<string, ContractParam>): Record<string, ParamKind> {
  const out: Record<string, ParamKind> = {};
  for (const [name, param] of Object.entries(schema)) {
    const kind = kindOf(param);
    out[name] = kind;
    if (kind === "enum") {
      for (const variant of Object.values(param[kind] as ContractEnum)) {
        Object.assign(out, kinds(variant.props));
      }
    }
  }
  return out;
}

for (const table of tables) {
  test(`${table.use} follows its contract file`, async () => {
    const contract = JSON.parse(
      await readFile(new URL(`${table.use}.json`, primitives), "utf8"),
    ) as Contract;
    assert.equal(contract.id, table.use);
    assert.deepEqual(table.props, kinds(contract.props), "parameters and kinds");
    assert.deepEqual(Object.keys(table.slots).sort(), Object.keys(contract.slots).sort(), "slots");
    for (const [name, slot] of Object.entries(contract.slots)) {
      assert.deepEqual(
        [...(table.slots[name]?.roles ?? [])].sort(),
        [...slot.roles].sort(),
        `${name}: roles`,
      );
      assert.deepEqual(table.slots[name]?.props, kinds(slot.props), `${name}: parameters`);
    }
    assert.deepEqual([...table.animatable].sort(), [...contract.animatable].sort(), "animatable");
  });
}
