// The ten edit requests of A4.2's correction-loop experiment (ADR 0076), written against the frozen
// shot list and look of the film run `film-1` before either arm ran. Each request is in the user's
// words and one dimension; its check reads the documents and solved timelines before and after;
// its scope is every path it may change. Layers are found by the plan's id or, failing that, by
// their copy, so a birth that named a layer otherwise meets the same request.

import {
  all,
  curveIs,
  type Edit,
  gap,
  gapChangedBy,
  layerIn,
  textIs,
  textOf,
  tokenField,
  type View,
} from "./edits.ts";

/** A check on a layer found in the view before the edit. */
function onLayer(id: string, text: string, check: (layer: string) => Edit["check"]): Edit["check"] {
  return (before, after) => {
    const layer = layerIn(before, id, text);
    return layer === undefined
      ? { ok: false, detail: `no layer \`${id}\` or "${text}" before the edit` }
      : check(layer)(before, after);
  };
}

/** A scope on a layer found in the view before the edit. */
function layerScope(id: string, text: string, paths: (layer: string) => string[]): Edit["scope"] {
  return (before) => {
    const layer = layerIn(before, id, text);
    return layer === undefined ? [] : paths(layer);
  };
}

/** The text layers under `shot` that the edit added. */
function added(before: View, after: View, shot: string): string[] {
  return Object.keys(after.doc.nodes)
    .filter((k) => before.doc.nodes[k] === undefined && after.doc.nodes[k]?.parent === shot)
    .sort();
}

export const EDITS: readonly Edit[] = [
  {
    id: "e01",
    kind: "text",
    request: '"Bir kare düzelir." kartı "Tek kare düzelir." olsun.',
    scope: layerScope("kart_duzelir", "Bir kare düzelir.", (l) => [`nodes/${l}/props/text/`]),
    check: onLayer("kart_duzelir", "Bir kare düzelir.", (l) => textIs(l, "Tek kare düzelir.")),
  },
  {
    id: "e02",
    kind: "timing",
    request: '"Gerisi aynı kalır." kartı bir vuruş (600 ms) daha geç girsin.',
    // The shot is six fixed beats; a later card may not fit, and the writer decides how.
    scope: layerScope("kart_ayni", "Gerisi aynı kalır.", (l) => [
      "constraints/",
      `nodes/${l}/`,
      "nodes/sh04_kanit/timing/",
    ]),
    check: onLayer("kart_ayni", "Gerisi aynı kalır.", (l) =>
      gapChangedBy(`${l}.enter.start`, "sh04_kanit.start", 600, 1),
    ),
  },
  {
    id: "e03",
    kind: "timing",
    request: "İmza çekimi bir ölçü (dört vuruş) daha uzun sürsün.",
    scope: ["nodes/sh05_imza/timing/", "constraints/"],
    check: gapChangedBy("sh05_imza.end", "sh05_imza.start", 2400, 1),
  },
  {
    id: "e04",
    kind: "style",
    request: "Düzeltme kırmızısı biraz daha koyu olsun: #a02e1a.",
    scope: ["tokens/color.correction/"],
    check: tokenField("color.correction", "srgb", "#a02e1a"),
  },
  {
    id: "e05",
    kind: "style",
    request: "Kart yazıları biraz küçülsün: 132 px yerine 120 px.",
    scope: ["tokens/type.card/size_px"],
    check: tokenField("type.card", "size_px", 120),
  },
  {
    id: "e06",
    kind: "motion",
    request: '"aurmotion" imzası süzülme eğrisiyle (ease.glide) 700 ms\'de otursun.',
    scope: layerScope("imza", "aurmotion", (l) => [
      `nodes/${l}/motions/enter/`,
      "tokens/ease.glide",
    ]),
    check: onLayer("imza", "aurmotion", (l) =>
      all(curveIs(l, "enter", "ease.glide"), (_b, after) => {
        const duration = after.doc.nodes[l]?.motions?.["enter"]?.duration;
        return {
          ok: JSON.stringify(duration) === JSON.stringify({ ms: 700 }),
          detail: `${l}.enter duration ${JSON.stringify(duration)}`,
        };
      }),
    ),
  },
  {
    id: "e07",
    kind: "text",
    request: '"Gerisi aynı kalır." kartı "Gerisi bit bit aynı." olsun.',
    scope: layerScope("kart_ayni", "Gerisi aynı kalır.", (l) => [`nodes/${l}/props/text/`]),
    check: onLayer("kart_ayni", "Gerisi aynı kalır.", (l) => textIs(l, "Gerisi bit bit aynı.")),
  },
  {
    id: "e08",
    kind: "structure",
    request:
      'İmza çekimine, imzanın altına küçük bir satır ekle: "Kanıtı gör". İmza oturduktan sonra girsin.',
    scope: (before, after) => [
      ...added(before, after, "sh05_imza").map((k) => `nodes/${k}`),
      "constraints/",
      "tokens/",
    ],
    check: onLayer("imza", "aurmotion", (imza) => (before, after) => {
      const line = added(before, after, "sh05_imza").find((k) => textOf(after, k) === "Kanıtı gör");
      if (line === undefined) {
        return { ok: false, detail: 'no new layer "Kanıtı gör" under sh05_imza' };
      }
      const wait = gap(after, `${line}.enter.start`, `${imza}.enter.end`);
      return { ok: wait >= 0, detail: `${line} enters ${wait} ms after ${imza} settles` };
    }),
  },
  {
    id: "e09",
    kind: "bond",
    request: "Kanıt çekiminden imza çekimine geçişin bağı eşleşme kesmesi (match cut) olsun.",
    scope: ["nodes/sh05_imza/transition_in/"],
    check: (_before, after) => {
      const bond = after.doc.nodes["sh05_imza"]?.transition_in?.["bond"];
      return { ok: bond === "match_cut", detail: `sh05_imza bond ${JSON.stringify(bond)}` };
    },
  },
  {
    id: "e10",
    kind: "structure",
    request: '"Gerisi bit bit aynı." kartını kaldır; kanıt kendini anlatsın.',
    scope: layerScope("kart_ayni", "Gerisi bit bit aynı.", (l) => [
      `nodes/${l}`,
      "constraints/",
      "locks/",
    ]),
    check: onLayer("kart_ayni", "Gerisi bit bit aynı.", (l) => (_before, after) => ({
      ok: after.doc.nodes[l] === undefined,
      detail: after.doc.nodes[l] === undefined ? `${l} removed` : `${l} still there`,
    })),
  },
];
