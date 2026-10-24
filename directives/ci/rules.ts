// Rule codes: every `HRK-10`-style code a directive cites must be a row of the research report's
// §8 tables (docs/arastirma/01-motion-design-ve-ai-slop.md). A number a directive gives comes
// with such a code or an ADR number; a code that is not in the report is an invented rule.

import { readFile } from "node:fs/promises";
import type { DirectiveSet } from "./manifest.ts";

/** A rule code of the research report. */
export const RULE_CODE = /\b(?:HRK|TYP|GRS|SRK|SES|MRK)-[0-9]{2}\b/g;

/** The codes the report's tables define: rows that start with `| XXX-NN |`. */
export async function researchCodes(report: URL): Promise<ReadonlySet<string>> {
  const text = await readFile(report, "utf8");
  const codes = new Set<string>();
  for (const line of text.split("\n")) {
    const m = /^\| ((?:HRK|TYP|GRS|SRK|SES|MRK)-[0-9]{2}) \|/.exec(line);
    if (m?.[1] !== undefined) {
      codes.add(m[1]);
    }
  }
  return codes;
}

/** Every code a set cites, with the files that cite it. */
export function citedCodes(set: DirectiveSet): ReadonlyMap<string, readonly string[]> {
  const cited = new Map<string, string[]>();
  for (const file of set.files) {
    for (const code of new Set(file.body.match(RULE_CODE) ?? [])) {
      const files = cited.get(code) ?? [];
      files.push(file.path);
      cited.set(code, files);
    }
  }
  return cited;
}

/** The cited codes the report does not define, each with its citing files. */
export function unknownCodes(
  cited: ReadonlyMap<string, readonly string[]>,
  known: ReadonlySet<string>,
): readonly string[] {
  const out: string[] = [];
  for (const [code, files] of cited) {
    if (!known.has(code)) {
      out.push(`${code} (${files.join(", ")})`);
    }
  }
  return out.sort();
}

/** A number with a unit, as a craft handbook writes thresholds: `300 ms`, `0.5 s`, `−1 dBTP`. */
const NUMBER_WITH_UNIT =
  /[−-]?\d+(?:[.,]\d+)?\s?(?:ms|s|sn|px|%|fps|LUFS|LU|dBTP|dB|em|Hz|frames?|kare|BPM|bpm|characters?|karakter|words?|kelime)\b/;
/** What makes a number sourced: a rule code, an ADR, a section or a reference id. */
const SOURCED = /(?:HRK|TYP|GRS|SRK|SES|MRK)-[0-9]{2}|ADR [0-9]{4}|§|\b0[0-9]{3}\b/;

/** Every line of a layer-2 file that gives a number with a unit without naming where it comes
 * from (FELSEFE, "varsayılana güvenme"; CLAUDE.md, "uydurma yok"). */
export function unsourcedNumbers(set: DirectiveSet): readonly string[] {
  const out: string[] = [];
  for (const file of set.files) {
    if (file.header.layer !== 2) {
      continue;
    }
    for (const [i, line] of file.body.split("\n").entries()) {
      if (NUMBER_WITH_UNIT.test(line) && !SOURCED.test(line)) {
        out.push(`${file.path}:${i + 1}: ${line.trim()}`);
      }
    }
  }
  return out;
}
