// BLAKE3 (the hash function spec/05 names for assets and documents), a direct port of the
// specification's reference implementation: one thread, the chunk chaining values merged on a
// stack; plain hashing and `derive_key`. The engine checks every asset file against its BLAKE3
// and names a document by `derive_key` over its canonical bytes (spec/05 §1); the golden set pins
// both, so the cheap check needs no `b3sum` and no cargo. Tested against the specification's
// vectors and the engine's own asset and state hashes.

const OUT_LEN = 32;
const BLOCK_LEN = 64;
const CHUNK_LEN = 1024;
const CHUNK_START = 1;
const CHUNK_END = 2;
const PARENT = 4;
const ROOT = 8;
const DERIVE_KEY_CONTEXT = 32;
const DERIVE_KEY_MATERIAL = 64;

const IV = new Uint32Array([
  0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
]);

const PERMUTATION = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];

function rotr(x: number, n: number): number {
  return ((x >>> n) | (x << (32 - n))) >>> 0;
}

function g(s: Uint32Array, a: number, b: number, c: number, d: number, mx: number, my: number) {
  s[a] = ((s[a] ?? 0) + (s[b] ?? 0) + mx) >>> 0;
  s[d] = rotr((s[d] ?? 0) ^ (s[a] ?? 0), 16);
  s[c] = ((s[c] ?? 0) + (s[d] ?? 0)) >>> 0;
  s[b] = rotr((s[b] ?? 0) ^ (s[c] ?? 0), 12);
  s[a] = ((s[a] ?? 0) + (s[b] ?? 0) + my) >>> 0;
  s[d] = rotr((s[d] ?? 0) ^ (s[a] ?? 0), 8);
  s[c] = ((s[c] ?? 0) + (s[d] ?? 0)) >>> 0;
  s[b] = rotr((s[b] ?? 0) ^ (s[c] ?? 0), 7);
}

function round(s: Uint32Array, m: Uint32Array) {
  const w = (i: number) => m[i] ?? 0;
  g(s, 0, 4, 8, 12, w(0), w(1));
  g(s, 1, 5, 9, 13, w(2), w(3));
  g(s, 2, 6, 10, 14, w(4), w(5));
  g(s, 3, 7, 11, 15, w(6), w(7));
  g(s, 0, 5, 10, 15, w(8), w(9));
  g(s, 1, 6, 11, 12, w(10), w(11));
  g(s, 2, 7, 8, 13, w(12), w(13));
  g(s, 3, 4, 9, 14, w(14), w(15));
}

/** The compression function: 16 words of state out. */
function compress(
  cv: Uint32Array,
  block: Uint32Array,
  counter: number,
  blockLen: number,
  flags: number,
): Uint32Array {
  const s = new Uint32Array(16);
  s.set(cv, 0);
  s.set(IV.subarray(0, 4), 8);
  s[12] = counter >>> 0;
  s[13] = Math.floor(counter / 0x100000000) >>> 0;
  s[14] = blockLen;
  s[15] = flags;
  let m = Uint32Array.from(block);
  for (let r = 0; r < 7; r += 1) {
    round(s, m);
    if (r < 6) {
      m = Uint32Array.from(PERMUTATION, (p) => m[p] ?? 0);
    }
  }
  for (let i = 0; i < 8; i += 1) {
    s[i] = ((s[i] ?? 0) ^ (s[i + 8] ?? 0)) >>> 0;
    s[i + 8] = ((s[i + 8] ?? 0) ^ (cv[i] ?? 0)) >>> 0;
  }
  return s;
}

function words(bytes: Uint8Array): Uint32Array {
  const out = new Uint32Array(16);
  for (let i = 0; i < 16; i += 1) {
    const at = i * 4;
    out[i] =
      ((bytes[at] ?? 0) |
        ((bytes[at + 1] ?? 0) << 8) |
        ((bytes[at + 2] ?? 0) << 16) |
        ((bytes[at + 3] ?? 0) << 24)) >>>
      0;
  }
  return out;
}

/** A node's inputs, kept until it is known whether it is the root. */
interface Output {
  readonly cv: Uint32Array;
  readonly block: Uint32Array;
  readonly counter: number;
  readonly blockLen: number;
  readonly flags: number;
}

function chainingValue(o: Output): Uint32Array {
  return compress(o.cv, o.block, o.counter, o.blockLen, o.flags).subarray(0, 8);
}

function parentOutput(
  left: Uint32Array,
  right: Uint32Array,
  key: Uint32Array,
  mode: number,
): Output {
  const block = new Uint32Array(16);
  block.set(left, 0);
  block.set(right, 8);
  return { cv: key, block, counter: 0, blockLen: BLOCK_LEN, flags: PARENT | mode };
}

/** The output of one chunk: its blocks compressed in order, the last one kept as the output. */
function chunkOutput(bytes: Uint8Array, counter: number, key: Uint32Array, mode: number): Output {
  let cv: Uint32Array = key;
  const blocks = Math.max(1, Math.ceil(bytes.length / BLOCK_LEN));
  for (let b = 0; b < blocks; b += 1) {
    const slice = bytes.subarray(b * BLOCK_LEN, Math.min((b + 1) * BLOCK_LEN, bytes.length));
    const padded = new Uint8Array(BLOCK_LEN);
    padded.set(slice);
    const flags = mode | (b === 0 ? CHUNK_START : 0) | (b === blocks - 1 ? CHUNK_END : 0);
    const block = words(padded);
    if (b === blocks - 1) {
      return { cv, block, counter, blockLen: slice.length, flags };
    }
    cv = compress(cv, block, counter, BLOCK_LEN, flags).subarray(0, 8);
  }
  throw new Error("unreachable: a chunk has at least one block");
}

/** The root's 32 bytes of `bytes` under `key` and `mode`. */
function root(bytes: Uint8Array, key: Uint32Array, mode: number): Uint8Array {
  const chunks = Math.max(1, Math.ceil(bytes.length / CHUNK_LEN));
  const stack: Uint32Array[] = [];
  for (let c = 0; c < chunks - 1; c += 1) {
    let cv = chainingValue(
      chunkOutput(bytes.subarray(c * CHUNK_LEN, (c + 1) * CHUNK_LEN), c, key, mode),
    );
    let total = c + 1;
    while ((total & 1) === 0) {
      const left = stack.pop();
      if (left === undefined) {
        throw new Error("unreachable: the stack holds the left subtree");
      }
      cv = chainingValue(parentOutput(left, cv, key, mode));
      total /= 2;
    }
    stack.push(cv);
  }
  let output = chunkOutput(bytes.subarray((chunks - 1) * CHUNK_LEN), chunks - 1, key, mode);
  for (let i = stack.length - 1; i >= 0; i -= 1) {
    output = parentOutput(stack[i] ?? key, chainingValue(output), key, mode);
  }
  const words = compress(output.cv, output.block, 0, output.blockLen, output.flags | ROOT);
  const out = new Uint8Array(OUT_LEN);
  for (let i = 0; i < OUT_LEN / 4; i += 1) {
    const w = words[i] ?? 0;
    out[i * 4] = w & 0xff;
    out[i * 4 + 1] = (w >>> 8) & 0xff;
    out[i * 4 + 2] = (w >>> 16) & 0xff;
    out[i * 4 + 3] = (w >>> 24) & 0xff;
  }
  return out;
}

const encode = (input: Uint8Array | string) =>
  typeof input === "string" ? new TextEncoder().encode(input) : input;

/** The 32-byte BLAKE3 hash of `input`, lowercase hex. */
export function blake3(input: Uint8Array | string): string {
  return Buffer.from(root(encode(input), IV, 0)).toString("hex");
}

/** BLAKE3's `derive_key`: the key derived from `context` hashes `material` (spec/05 §1, ADR 0050). */
export function deriveKey(context: string, material: Uint8Array | string): string {
  const derived = root(encode(context), IV, DERIVE_KEY_CONTEXT);
  const key = new Uint32Array(8);
  for (let i = 0; i < 8; i += 1) {
    key[i] =
      ((derived[i * 4] ?? 0) |
        ((derived[i * 4 + 1] ?? 0) << 8) |
        ((derived[i * 4 + 2] ?? 0) << 16) |
        ((derived[i * 4 + 3] ?? 0) << 24)) >>>
      0;
  }
  return Buffer.from(root(encode(material), key, DERIVE_KEY_MATERIAL)).toString("hex");
}

/** The context of a document's state hash (spec/05 §1). */
export const STATE_HASH_CONTEXT = "atelier 2026-10-23 intent document state hash v1";

/** A document's state hash from its canonical bytes. */
export function stateHash(canonicalBytes: Uint8Array | string): string {
  return deriveKey(STATE_HASH_CONTEXT, canonicalBytes);
}
