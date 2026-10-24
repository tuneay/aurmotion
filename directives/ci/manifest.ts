// A directive set on disk: every file's header (id, layer, version, owner, source, pins), the
// body, and one hash over all of them. Agents are identified as `role@version` in the operation
// log (`spec/04` §1); the version is the role directive's, and the role pins the constitution
// and craft versions it was evaluated with, so a craft change without a re-evaluated role is
// a red check (ADR 0065).

import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";

/** A pin on a lower-layer directive: `constitution@1`. */
export interface Pin {
  readonly id: string;
  readonly version: number;
}

/** The front matter of a directive file. */
export interface Header {
  /** The directive's id; for a role, the actor's role name. */
  readonly id: string;
  /** 1 constitution, 2 craft, 3 role (docs/direktif-mimarisi.md §1). */
  readonly layer: number;
  /** Monotonic; bumps on every content change that reaches an evaluation. */
  readonly version: number;
  /** Who approves changes. */
  readonly owner: string;
  /** Where the content is derived from: FELSEFE.md, a research section, an ADR. */
  readonly source: string;
  /** The lower-layer versions this directive was evaluated with. */
  readonly requires: readonly Pin[];
}

/** One directive file. */
export interface DirectiveFile {
  /** Relative to the set's root: `roles/director.md`. */
  readonly path: string;
  readonly header: Header;
  /** Everything after the front matter. */
  readonly body: string;
}

/** A loaded set. */
export interface DirectiveSet {
  readonly root: string;
  readonly files: readonly DirectiveFile[];
  /** SHA-256 over every file's path and content, in path order. */
  readonly hash: string;
}

const KEYS = new Set(["id", "layer", "version", "owner", "source", "requires"]);
const ID = /^[a-z][a-z0-9_-]{0,63}$/;
/** The actor id grammar: `Source` (`spec/01` §3.2). */
const SOURCE = /^[a-z0-9_.:@/-]{1,128}$/;
const LAYER_OF_FOLDER: Readonly<Record<string, number>> = {
  "constitution.md": 1,
  craft: 2,
  roles: 3,
};

/** Reads the `---` front matter of a directive; throws on a malformed one. */
export function parseHeader(text: string, path: string): { header: Header; body: string } {
  const lines = text.split("\n");
  if (lines[0] !== "---") {
    throw new Error(`${path}: a directive starts with a \`---\` front matter`);
  }
  const end = lines.indexOf("---", 1);
  if (end < 0) {
    throw new Error(`${path}: the front matter is not closed`);
  }
  const fields = new Map<string, string>();
  for (const line of lines.slice(1, end)) {
    const colon = line.indexOf(":");
    if (colon < 0) {
      throw new Error(`${path}: \`${line}\` is not \`key: value\``);
    }
    const key = line.slice(0, colon).trim();
    const value = line.slice(colon + 1).trim();
    if (!KEYS.has(key)) {
      throw new Error(`${path}: unknown front matter key \`${key}\``);
    }
    if (fields.has(key)) {
      throw new Error(`${path}: \`${key}\` twice`);
    }
    fields.set(key, value);
  }
  const need = (key: string): string => {
    const value = fields.get(key);
    if (value === undefined || value === "") {
      throw new Error(`${path}: the front matter needs \`${key}\``);
    }
    return value;
  };
  const integer = (key: string): number => {
    const value = need(key);
    if (!/^[1-9][0-9]*$/.test(value)) {
      throw new Error(`${path}: \`${key}\` is a positive integer, not \`${value}\``);
    }
    return Number(value);
  };
  const id = need("id");
  if (!ID.test(id)) {
    throw new Error(`${path}: \`${id}\` is not a directive id`);
  }
  const requires = (fields.get("requires") ?? "")
    .split(/\s+/)
    .filter((s) => s !== "")
    .map((pin): Pin => {
      const m = /^([a-z][a-z0-9_-]{0,63})@([1-9][0-9]*)$/.exec(pin);
      if (m === null || m[1] === undefined || m[2] === undefined) {
        throw new Error(`${path}: \`${pin}\` is not \`id@version\``);
      }
      return { id: m[1], version: Number(m[2]) };
    });
  return {
    header: {
      id,
      layer: integer("layer"),
      version: integer("version"),
      owner: need("owner"),
      source: need("source"),
      requires,
    },
    body: lines.slice(end + 1).join("\n"),
  };
}

/** The actor id a role directive gives its agent: `director@3` (`spec/04` §1). */
export function actorId(file: DirectiveFile): string {
  return `${file.header.id}@${file.header.version}`;
}

/** Loads `constitution.md`, `craft/*.md` and `roles/*.md` under `root`, in path order. */
export async function loadSet(root: URL): Promise<DirectiveSet> {
  const paths: string[] = [];
  for (const [folder, layer] of Object.entries(LAYER_OF_FOLDER)) {
    if (layer === 1) {
      paths.push(folder);
      continue;
    }
    let names: string[];
    try {
      names = await readdir(new URL(`${folder}/`, root));
    } catch {
      continue;
    }
    for (const name of names) {
      if (name.endsWith(".md") && name !== "README.md") {
        paths.push(`${folder}/${name}`);
      }
    }
  }
  paths.sort();
  const files: DirectiveFile[] = [];
  const hash = createHash("sha256");
  for (const path of paths) {
    let text: string;
    try {
      text = await readFile(new URL(path, root), "utf8");
    } catch {
      continue;
    }
    hash.update(`${path}\n`);
    hash.update(text);
    hash.update("\n");
    const { header, body } = parseHeader(text, path);
    files.push({ path, header, body });
  }
  return { root: root.href, files, hash: hash.digest("hex") };
}

/** Every problem of a set: duplicate ids, a layer that does not match its folder, a pin that
 * names a missing, higher-layer or stale directive, a role without its pins, a bad actor id. */
export function checkSet(set: DirectiveSet): readonly string[] {
  const problems: string[] = [];
  const byId = new Map<string, DirectiveFile>();
  for (const file of set.files) {
    const other = byId.get(file.header.id);
    if (other !== undefined) {
      problems.push(`${file.path}: id \`${file.header.id}\` is also ${other.path}`);
    }
    byId.set(file.header.id, file);
    const folder = file.path.includes("/") ? file.path.slice(0, file.path.indexOf("/")) : file.path;
    const expected = LAYER_OF_FOLDER[folder];
    if (expected !== undefined && expected !== file.header.layer) {
      problems.push(`${file.path}: layer ${file.header.layer}, but ${folder} is layer ${expected}`);
    }
    if (!SOURCE.test(actorId(file))) {
      problems.push(`${file.path}: \`${actorId(file)}\` is not an actor id`);
    }
  }
  const lower = (file: DirectiveFile): DirectiveFile[] =>
    set.files.filter((f) => f.header.layer < file.header.layer);
  for (const file of set.files) {
    for (const pin of file.header.requires) {
      const target = byId.get(pin.id);
      if (target === undefined) {
        problems.push(`${file.path}: pins \`${pin.id}\`, which is not in the set`);
      } else if (target.header.layer >= file.header.layer) {
        problems.push(`${file.path}: pins \`${pin.id}\`, which is not a lower layer`);
      } else if (target.header.version !== pin.version) {
        problems.push(
          `${file.path}: pins \`${pin.id}@${pin.version}\`, but it is at ${target.header.version}; re-evaluate and bump`,
        );
      }
    }
    if (file.header.layer === 3) {
      for (const target of lower(file)) {
        if (!file.header.requires.some((p) => p.id === target.header.id)) {
          problems.push(
            `${file.path}: a role pins every lower directive; \`${target.header.id}\` is missing`,
          );
        }
      }
    }
  }
  return problems;
}
