// Generates src/index.ts, tokens.css and crates/atelier-tokens/src/lib.rs from tokens.json (ADR 0026).
// Run through `scripts/check.sh tokens`, which also formats the outputs and checks they are fresh.
// No dependencies: the single source is plain JSON and every output is written as text. Spring
// tokens become CSS `linear()` easings through src/spring.ts, the panels' own spring.
import { readFile, writeFile } from "node:fs/promises";
import { springLinear, springSettleMs } from "../src/spring.ts";

const root = new URL("../", import.meta.url);
const repo = new URL("../../", root);
const t = JSON.parse(await readFile(new URL("tokens.json", root), "utf8"));

/* ---------- validation: fail loudly on a malformed source ---------- */
const fail = (msg) => {
  throw new Error(`tokens.json: ${msg}`);
};
const isColor = (v) =>
  Array.isArray(v) && (v.length === 3 || v.length === 4) && v.every((n) => typeof n === "number");
for (const [name, c] of Object.entries(t.color)) {
  if (!c.doc || !isColor(c.dark) || !isColor(c.light)) fail(`color ${name} needs doc, dark, light`);
}
for (const [name, c] of Object.entries(t.canvas)) {
  if (!c.doc || !/^#[0-9a-f]{6}$/.test(c.srgb)) fail(`canvas ${name} needs doc and #rrggbb`);
}
for (const [name, s] of Object.entries(t.typography)) {
  if (!t.font[s.font]) fail(`typography ${name} uses unknown font ${s.font}`);
}
const KINDS = new Set(["instant", "spring", "bezier", "hold"]);
for (const [name, m] of Object.entries(t.motion)) {
  if (!m.doc || !KINDS.has(m.kind)) fail(`motion ${name} needs doc and a known kind`);
}
for (const [name, o] of Object.entries(t.opacity)) {
  if (!o.doc || !(o.value > 0 && o.value <= 1))
    fail(`opacity ${name} needs doc and a value in (0, 1]`);
}

/* ---------- naming ---------- */
const camel = (k) => k.replace(/-([a-z0-9])/g, (_, ch) => ch.toUpperCase());
const snake = (k) => k.replaceAll("-", "_");
const SIZE_WORDS = { "2xs": "xxs", "2xl": "xxl" };
const upper = (k) => snake(SIZE_WORDS[k] ?? k).toUpperCase();
const tsKey = (k) => (/^[a-z][a-zA-Z0-9]*$/.test(camel(k)) ? camel(k) : JSON.stringify(k));
const rf = (n) => (Number.isInteger(n) ? `${n}.0` : String(n));
const oklchCss = ([l, c, h, a]) =>
  a === undefined ? `oklch(${l} ${c} ${h})` : `oklch(${l} ${c} ${h} / ${a})`;
const oklchRs = ([l, c, h, a = 1]) => `Oklch::new(${rf(l)}, ${rf(c)}, ${rf(h)}, ${rf(a)})`;
const shadowCss = (layers) =>
  layers.map((s) => `${s.x}px ${s.y}px ${s.blur}px ${s.spread}px ${oklchCss(s.color)}`).join(", ");
const doc = (text, indent = "") => `${indent}/** ${text} */\n`;
const rdoc = (text, indent = "") => `${indent}/// ${text}\n`;
const BANNER = "Generated from packages/tokens/tokens.json by scripts/generate.mjs (ADR 0026).";

/* ---------- TypeScript ---------- */
let ts = `// ${BANNER}\n// Do not edit; run scripts/check.sh tokens.\n\n`;
for (const theme of ["dark", "light"]) {
  ts += `/** ${theme === "dark" ? "Dark" : "Light"} theme colors as CSS strings. */\nexport const ${theme} = {\n`;
  for (const [name, c] of Object.entries(t.color)) {
    ts += doc(c.doc, "  ");
    ts += `  ${tsKey(name)}: "${oklchCss(c[theme])}",\n`;
  }
  ts += "} as const;\n\n";
}
ts += "/** A color token name. */\nexport type ColorName = keyof typeof dark;\n\n";
ts +=
  "/** Canvas backgrounds the user can pick; the same in both themes. */\nexport const canvas = {\n";
for (const [name, c] of Object.entries(t.canvas))
  ts += `${doc(c.doc, "  ")}  ${tsKey(name)}: "${c.srgb}",\n`;
ts += "} as const;\n\n";
ts +=
  "/** CSS font stacks; the fonts come from the operating system (ADR 0024). */\nexport const font = {\n";
for (const [name, f] of Object.entries(t.font))
  ts += `${doc(f.doc, "  ")}  ${tsKey(name)}: ${JSON.stringify(f.css)},\n`;
ts += "} as const;\n\n";
ts +=
  "/** The type scale; sizes, line heights and tracking in pixels. */\nexport const typography = {\n";
for (const [name, s] of Object.entries(t.typography)) {
  ts += `${doc(s.doc, "  ")}  ${tsKey(name)}: { font: "${s.font}", size: ${s.size}, line: ${s.line}, weight: ${s.weight}, tracking: ${s.tracking} },\n`;
}
ts += "} as const;\n\n";
for (const group of ["space", "radius", "size"]) {
  ts += `/** ${group === "space" ? "Spacing" : group === "radius" ? "Corner radii" : "Fixed sizes"} in pixels. */\nexport const ${group} = {\n`;
  for (const [name, v] of Object.entries(t[group]))
    ts += `${doc(v.doc, "  ")}  ${tsKey(name)}: ${v.px},\n`;
  ts += "} as const;\n\n";
}
ts += "/** Box shadows per theme, as CSS values. */\nexport const shadow = {\n";
for (const [name, s] of Object.entries(t.shadow)) {
  ts += `${doc(s.doc, "  ")}  ${tsKey(name)}: { dark: "${shadowCss(s.dark)}", light: "${shadowCss(s.light)}" },\n`;
}
ts += "} as const;\n\n";
ts +=
  "/** UI motion: springs in Apple's model (response T, bounce b), Béziers and holds. */\nexport const motion = {\n";
for (const [name, m] of Object.entries(t.motion)) {
  const { doc: d, ...rest } = m;
  const body = Object.entries(rest)
    .map(([k, v]) => `${k}: ${Array.isArray(v) ? `[${v.join(", ")}]` : JSON.stringify(v)}`)
    .join(", ");
  ts += `${doc(d, "  ")}  ${tsKey(name)}: { ${body} },\n`;
}
ts += "} as const;\n\n";
ts += `${doc(t["scale-from"].doc)}export const scaleFrom = ${t["scale-from"].value};\n\n`;
ts += "/** Opacities, 0–1. */\nexport const opacity = {\n";
for (const [name, o] of Object.entries(t.opacity))
  ts += `${doc(o.doc, "  ")}  ${tsKey(name)}: ${o.value},\n`;
ts += "} as const;\n";

/* ---------- CSS ---------- */
const colorVars = (theme, indent) =>
  Object.entries(t.color)
    .map(([name, c]) => `${indent}--color-${name}: ${oklchCss(c[theme])};`)
    .join("\n");
const shadowVars = (theme, indent) =>
  Object.entries(t.shadow)
    .map(([name, s]) => `${indent}--shadow-${name}: ${shadowCss(s[theme])};`)
    .join("\n");
let css = `/* ${BANNER} Do not edit; run scripts/check.sh tokens. */\n`;
css += "/* Light values on :root; dark under prefers-color-scheme and [data-theme]. */\n";
css += ":root {\n  color-scheme: light;\n";
css += `${colorVars("light", "  ")}\n${shadowVars("light", "  ")}\n`;
for (const [name, c] of Object.entries(t.canvas)) css += `  --canvas-${name}: ${c.srgb};\n`;
for (const [name, f] of Object.entries(t.font)) css += `  --font-${name}: ${f.css};\n`;
for (const [name, s] of Object.entries(t.typography)) {
  css += `  --type-${name}: ${s.weight} ${s.size}px / ${s.line}px var(--font-${s.font});\n`;
  css += `  --type-${name}-tracking: ${s.tracking}px;\n`;
}
for (const group of ["space", "radius", "size"]) {
  for (const [name, v] of Object.entries(t[group])) css += `  --${group}-${name}: ${v.px}px;\n`;
}
// Motion: a spring runs for its settle time along its own curve; Béziers keep theirs; holds are
// durations. Instant has no animation and no variable.
for (const [name, m] of Object.entries(t.motion)) {
  if (m.kind === "spring") {
    css += `  --motion-${name}-duration: ${springSettleMs(m)}ms;\n`;
    css += `  --motion-${name}-easing: ${springLinear(m)};\n`;
  }
  if (m.kind === "bezier") {
    css += `  --motion-${name}-duration: ${m.ms}ms;\n`;
    css += `  --motion-${name}-easing: cubic-bezier(${m.curve.join(", ")});\n`;
  }
  if (m.kind === "hold") css += `  --motion-${name}-duration: ${m.ms}ms;\n`;
}
css += `  --scale-from: ${t["scale-from"].value};\n`;
for (const [name, o] of Object.entries(t.opacity)) css += `  --opacity-${name}: ${o.value};\n`;
css += "}\n\n";
css += `@media (prefers-color-scheme: dark) {\n  :root:not([data-theme="light"]) {\n    color-scheme: dark;\n${colorVars("dark", "    ")}\n${shadowVars("dark", "    ")}\n  }\n}\n\n`;
css += `:root[data-theme="dark"] {\n  color-scheme: dark;\n${colorVars("dark", "  ")}\n${shadowVars("dark", "  ")}\n}\n`;

/* ---------- Rust ---------- */
let rs = `//! Desktop UI design tokens (ADR 0026): the values the engine uses when it draws the canvas
//! and the timeline, the same values the panels get as TypeScript and CSS.
//!
//! ${BANNER}
//! Do not edit; run \`scripts/check.sh tokens\`. The value types are in \`model.rs\`; the rules
//! the values must meet (WCAG AA contrast, motion bands) are tested in \`tests/\`.

mod model;

pub use model::{
    Motion, Oklch, Shadow, Spring, Srgb8, SystemFont, TypeStyle, contrast_ratio, relative_luminance,
};

/// The colors of one theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
`;
for (const [name, c] of Object.entries(t.color))
  rs += `${rdoc(c.doc, "    ")}    pub ${snake(name)}: Oklch,\n`;
rs += "}\n\n";
for (const theme of ["dark", "light"]) {
  rs += `/// ${theme === "dark" ? "Dark" : "Light"} theme colors.\npub const ${theme.toUpperCase()}: Palette = Palette {\n`;
  for (const [name, c] of Object.entries(t.color))
    rs += `    ${snake(name)}: ${oklchRs(c[theme])},\n`;
  rs += "};\n\n";
}
rs +=
  "/// Canvas backgrounds the user can pick; the same in both themes.\npub mod canvas {\n    use crate::Srgb8;\n\n";
for (const [name, c] of Object.entries(t.canvas)) {
  const [r, g, b] = [1, 3, 5].map((i) => `0x${c.srgb.slice(i, i + 2)}`);
  rs += `${rdoc(c.doc, "    ")}    pub const ${upper(name)}: Srgb8 = Srgb8::new(${r}, ${g}, ${b});\n`;
}
rs += "}\n\n";
rs +=
  "/// The type scale. Fonts come from the operating system (ADR 0024).\npub mod typography {\n    use crate::{SystemFont, TypeStyle};\n\n";
for (const [name, s] of Object.entries(t.typography)) {
  const font = s.font === "mono" ? "SystemFont::Monospace" : "SystemFont::Ui";
  rs += `${rdoc(s.doc, "    ")}    pub const ${upper(name)}: TypeStyle = TypeStyle {\n        font: ${font},\n        size: ${rf(s.size)},\n        line_height: ${rf(s.line)},\n        weight: ${s.weight},\n        tracking: ${rf(s.tracking)},\n    };\n`;
}
rs += "}\n\n";
const groupDocs = {
  space: "Spacing in pixels.",
  radius: "Corner radii in pixels.",
  size: "Fixed sizes in pixels.",
};
for (const group of ["space", "radius", "size"]) {
  rs += `/// ${groupDocs[group]}\npub mod ${group} {\n`;
  for (const [name, v] of Object.entries(t[group]))
    rs += `${rdoc(v.doc, "    ")}    pub const ${upper(name)}: f32 = ${rf(v.px)};\n`;
  rs += "}\n\n";
}
rs +=
  "/// Box shadows, one slice of layers per theme.\npub mod shadow {\n    use crate::{Oklch, Shadow};\n\n";
for (const [name, s] of Object.entries(t.shadow)) {
  for (const theme of ["dark", "light"]) {
    rs += `${rdoc(`${s.doc} ${theme === "dark" ? "Dark" : "Light"} theme.`, "    ")}    pub const ${upper(name)}_${theme.toUpperCase()}: &[Shadow] = &[\n`;
    for (const l of s[theme]) {
      rs += `        Shadow {\n            x: ${rf(l.x)},\n            y: ${rf(l.y)},\n            blur: ${rf(l.blur)},\n            spread: ${rf(l.spread)},\n            color: ${oklchRs(l.color)},\n        },\n`;
    }
    rs += "    ];\n";
  }
}
rs += "}\n\n";
rs +=
  "/// UI motion (`docs/tasarim-sistemi.md` §3). Springs use Apple's model; no framework default.\npub mod motion {\n    use crate::{Motion, Spring};\n\n";
for (const [name, m] of Object.entries(t.motion)) {
  let v;
  if (m.kind === "instant") v = "Motion::Instant";
  if (m.kind === "spring")
    v = `Motion::Spring(Spring {\n        response: ${rf(m.response)},\n        bounce: ${rf(m.bounce)},\n    })`;
  if (m.kind === "bezier")
    v = `Motion::Bezier {\n        curve: [${m.curve.map(rf).join(", ")}],\n        ms: ${m.ms},\n    }`;
  if (m.kind === "hold") v = `Motion::Hold { ms: ${m.ms} }`;
  rs += `${rdoc(m.doc, "    ")}    pub const ${upper(name)}: Motion = ${v};\n`;
}
rs += "}\n\n";
rs += `${rdoc(t["scale-from"].doc)}pub const SCALE_FROM: f32 = ${rf(t["scale-from"].value)};\n\n`;
rs += "/// Opacities, 0–1.\npub mod opacity {\n";
for (const [name, o] of Object.entries(t.opacity))
  rs += `${rdoc(o.doc, "    ")}    pub const ${upper(name)}: f32 = ${rf(o.value)};\n`;
rs += "}\n";

await writeFile(new URL("src/index.ts", root), ts);
await writeFile(new URL("tokens.css", root), css);
await writeFile(new URL("crates/atelier-tokens/src/lib.rs", repo), rs);
