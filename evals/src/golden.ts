// The golden set (ADR 0103): each entry is a pair, a section of a reference film beside our own
// rewrite of it, with everything that pins our side bit for bit: the script, its batch, the
// document's state hash, the asset files' BLAKE3, every frame's hash on the backend that rendered
// it, the gates' outcomes and the measured motion spec. The reference side is a window of a video
// that stays outside git (ADR 0014), pinned by the video's SHA-256 (`references/sources.sha256`),
// and the measurements taken from its frames. An entry may have no reference (an anchor) or no
// film yet (reserved).

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Moment, Tier } from "@atelier/types/agent";
import { canonical, sha256 } from "./canonical.ts";

/** The repository root. */
export const REPO_ROOT: string = fileURLToPath(new URL("../../", import.meta.url));

/** The golden set's folder. */
export const GOLDEN_DIR: string = join(REPO_ROOT, "evals/golden");

/** A window of a reference film. */
export interface ReferenceWindow {
  /** Its id in `references/catalog.json`. */
  readonly id: string;
  readonly tier: Tier;
  /** The video under the references folder (outside git). */
  readonly video: string;
  /** The video's SHA-256 as `references/sources.sha256` pins it. */
  readonly source_sha256: string;
  readonly fps: number;
  /** The window in the reference's seconds, as milliseconds. */
  readonly start_ms: number;
  readonly end_ms: number;
  /** The same as frames of the video, `[first, end)`. */
  readonly frames: readonly [number, number];
}

/** One asset file of our film. */
export interface GoldenAsset {
  /** The file the document names (fonts under the fonts folder, ADR 0020). */
  readonly file: string;
  readonly blake3: string;
  /** A file the render reads in its place, when the engine cannot draw the named one. */
  readonly render?: string;
  readonly render_blake3?: string;
  /** Why the render reads another file. */
  readonly note?: string;
}

/** Our side of a pair. */
export interface OurFilm {
  readonly script: string;
  /** The committed batch the SDK's test pins, when there is one. */
  readonly batch?: string;
  readonly batch_sha256: string;
  /** The accepted document's state hash. */
  readonly document: string;
  /** The rendered document's state hash: the document with the render's asset hashes. */
  readonly render_document: string;
  readonly assets: Readonly<Record<string, GoldenAsset>>;
  /** Every gate's outcome on the final video (ADR 0057). */
  readonly gates: Readonly<Record<string, boolean>>;
}

/** A pair of the golden set. */
export interface GoldenPair {
  readonly id: string;
  /** `ready`: reproduced and measured; `reserved`: a place for a section not written yet. */
  readonly status: "ready" | "reserved";
  /** The kind of moment; `whole_film` for a short film from opening to close. */
  readonly moment: Moment | "whole_film";
  /** The brief the brain gets for the ratchet, in the film's language. */
  readonly brief: string;
  readonly brief_source: string;
  /** `no_reference`: an anchor of our own, with no reference section beside it. */
  readonly anchor?: "no_reference";
  readonly note?: string;
  readonly reference?: ReferenceWindow;
  readonly ours?: OurFilm;
}

/** Every frame's hash of one render (ADR 0050), and the backend it belongs to. */
export interface FrameHashes {
  /** `backend · adapter · OS build`: the bits are the same only on the same backend. */
  readonly backend: string;
  readonly context: string;
  readonly frames: readonly [number, number];
  readonly hashes: readonly string[];
}

/** The backend key of a render record. */
export function backendOf(render: Readonly<Record<string, unknown>>): string {
  const field = (k: string) => String(render[k] ?? "");
  return `${field("backend")} · ${field("adapter")} · ${field("os_build")}`;
}

/** The pairs' ids, in order. */
export function pairIds(): readonly string[] {
  return readdirSync(GOLDEN_DIR, { withFileTypes: true })
    .filter((e) => e.isDirectory())
    .map((e) => e.name)
    .sort();
}

/** A pair's `pair.json`. */
export function loadPair(id: string): GoldenPair {
  const pair = JSON.parse(readFileSync(join(GOLDEN_DIR, id, "pair.json"), "utf8")) as GoldenPair;
  if (pair.id !== id) {
    throw new Error(`${id}/pair.json names ${pair.id}`);
  }
  return pair;
}

/** A file of a pair, parsed. */
export function pairFile<T>(id: string, name: string): T {
  return JSON.parse(readFileSync(join(GOLDEN_DIR, id, name), "utf8")) as T;
}

/** The set's manifest: every committed file of every pair with its SHA-256, and the set's hash. */
export interface Manifest {
  readonly files: Readonly<Record<string, string>>;
  readonly pairs: readonly { readonly id: string; readonly status: GoldenPair["status"] }[];
  /** SHA-256 of the canonical `files` and `pairs`: the set's identity. */
  readonly set: string;
}

/** Builds the manifest from the files on disk. */
export function manifest(): Manifest {
  const files: Record<string, string> = {};
  const pairs: { id: string; status: GoldenPair["status"] }[] = [];
  for (const id of pairIds()) {
    pairs.push({ id, status: loadPair(id).status });
    const walk = (rel: string) => {
      for (const e of readdirSync(join(GOLDEN_DIR, rel), { withFileTypes: true })) {
        const path = `${rel}/${e.name}`;
        if (e.isDirectory()) {
          walk(path);
        } else {
          files[path] = sha256(readFileSync(join(GOLDEN_DIR, path)));
        }
      }
    };
    walk(id);
  }
  return { files, pairs, set: sha256(canonical({ files, pairs })) };
}
