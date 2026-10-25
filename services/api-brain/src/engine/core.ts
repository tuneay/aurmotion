// The engine core in the brain (ADR 0051 §8, ADR 0074): `atelier-core` as WebAssembly, loaded
// once and called with JSON. The accept pipeline, the timeline, the linter and the agent checks
// run here, in milliseconds, without a round trip to the desktop or a process. The module
// imports nothing; every call allocates its two buffers, reads the result and frees all three.

import { readFileSync } from "node:fs";
import type { Issue, Proposal, Rational, Rejection } from "@atelier/types";
import type { AgentOutput, Claim, Critique, MotionSpec } from "@atelier/types/agent";
import { coreWasmPath } from "./paths.ts";

/** The part of the WebAssembly JavaScript API the core uses. The language's own types (lib
 * es2024) and @types/node 24 do not declare it; Node provides it at runtime. */
interface WasmModule {
  readonly __wasmModule: unique symbol;
}
declare const WebAssembly: {
  readonly Module: {
    new (bytes: Uint8Array): WasmModule;
    imports(module: WasmModule): readonly unknown[];
  };
  readonly Instance: new (module: WasmModule, imports: object) => { readonly exports: unknown };
};

interface Exports {
  readonly memory: { readonly buffer: ArrayBuffer };
  atelier_alloc(len: number): number;
  atelier_free(ptr: number, len: number): void;
  atelier_call(name: number, nameLen: number, input: number, inputLen: number): bigint;
}

/** What a birth or a log returns. */
export type Outcome =
  | {
      readonly accepted: {
        readonly canonical: string;
        readonly hash: string;
        readonly seq?: number;
      };
    }
  | { readonly rejected: Rejection; readonly index?: number }
  | { readonly invalid: readonly Issue[] };

/** One linter finding (`atelier_perception::lint`). */
export interface Finding {
  readonly rule: string;
  readonly level: "warning" | "error";
  readonly path: string;
  readonly detail: string;
}

/** The solved timeline: every anchor in exact milliseconds. */
export type Timeline =
  | {
      readonly timeline: {
        readonly anchors: Readonly<Record<string, Rational>>;
        readonly snaps: ReadonlyArray<{
          readonly constraint: string;
          readonly natural?: Rational;
          readonly placed?: Rational;
        }>;
      };
    }
  | { readonly unsolvable: { readonly issues: readonly Issue[]; readonly conflict?: unknown } }
  | { readonly invalid: readonly Issue[] };

/** An agent output read with its Rust type and its gate. */
export type Checked =
  | { readonly ok: AgentOutput }
  | { readonly gate: string }
  | { readonly invalid: readonly Issue[] };

/** A claim's reading of a measurement. */
export type ClaimResult =
  | "holds"
  | "unmeasured"
  | { readonly fails: { readonly measured_ms: Rational } };

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** The loaded core. */
export class Core {
  private readonly ex: Exports;

  private constructor(ex: Exports) {
    this.ex = ex;
  }

  /** Loads the module from `path` (the build product by default). */
  static load(path: string = coreWasmPath()): Core {
    const module = new WebAssembly.Module(readFileSync(path));
    if (WebAssembly.Module.imports(module).length > 0) {
      throw new Error(`${path}: the core imports nothing; this module does`);
    }
    const instance = new WebAssembly.Instance(module, {});
    return new Core(instance.exports as unknown as Exports);
  }

  /** The raw entry point: a function name and JSON text in, JSON text out. */
  callText(name: string, input: string): string {
    const n = encoder.encode(name);
    const i = encoder.encode(input);
    const np = this.put(n);
    const ip = this.put(i);
    try {
      const packed = this.ex.atelier_call(np, n.length, ip, i.length);
      const ptr = Number(packed >> 32n);
      const len = Number(packed & 0xffff_ffffn);
      const out = decoder.decode(new Uint8Array(this.ex.memory.buffer, ptr, len).slice());
      this.ex.atelier_free(ptr, len);
      return out;
    } finally {
      this.ex.atelier_free(np, n.length);
      this.ex.atelier_free(ip, i.length);
    }
  }

  /** `input` is sent as is when it is a string (JSON text: a canonical document), else as JSON. */
  private call<T>(name: string, input: unknown): T {
    const text = typeof input === "string" ? input : JSON.stringify(input);
    const out = JSON.parse(this.callText(name, text)) as Record<string, unknown>;
    if ("unknown" in out || "error" in out) {
      throw new Error(`atelier-core ${name}: ${JSON.stringify(out)}`);
    }
    return out as T;
  }

  private put(bytes: Uint8Array): number {
    const ptr = this.ex.atelier_alloc(bytes.length);
    new Uint8Array(this.ex.memory.buffer, ptr, bytes.length).set(bytes);
    return ptr;
  }

  /** A document's birth (`atelier_engine::apply::birth`, the same code). */
  birth(proposal: Proposal): Outcome {
    return this.call("birth", proposal);
  }

  /** A branch's log from the empty state; the outcome is the last proposal's. */
  log(proposals: readonly Proposal[]): Outcome {
    return this.call("log", proposals);
  }

  /** The linter's findings on a document (its canonical text). */
  lint(
    canonical: string,
  ): { readonly findings: readonly Finding[] } | { readonly invalid: readonly Issue[] } {
    return this.call("lint", canonical);
  }

  /** The solved timeline of a document (its canonical text). */
  timeline(canonical: string): Timeline {
    return this.call("timeline", canonical);
  }

  /** An agent output read with its type and gate. */
  check(output: AgentOutput): Checked {
    return this.call("agent", output);
  }

  /** The spec diff of a plan against a measurement. */
  diff(plan: MotionSpec, measured: MotionSpec): { readonly critiques: readonly Critique[] } {
    return this.call("diff", { plan, measured });
  }

  /** A claim against a measurement. */
  claim(claim: Claim, measured: MotionSpec): { readonly result: ClaimResult } {
    return this.call("claim", { claim, measured });
  }

  /** The BLAKE3 of a value's canonical bytes, in hex: a brief's content hash, a batch's id. A
   * string is a value too, never JSON text to parse. */
  hash(value: unknown): string {
    const out = this.call<{ hash?: string }>("hash", JSON.stringify(value));
    if (out.hash === undefined) {
      throw new Error(`atelier-core hash: ${JSON.stringify(out)}`);
    }
    return out.hash;
  }
}
