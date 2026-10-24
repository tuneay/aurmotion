// The SDK's own behaviour: units, anchor arithmetic, order keys, the batch a draft compiles to,
// the source map and the errors the SDK raises before the pipeline would.
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  anchor,
  beats,
  compileScript,
  explain,
  fixed,
  type Host,
  hug,
  labelPath,
  locate,
  mdeg,
  ms,
  orderKey,
  permille,
  px,
  SdkError,
  script,
  text,
} from "@atelier/sdk";
import type { Rejection } from "@atelier/types";

/** A host that numbers SDK calls: call n is "line n" of `test.ts`. */
function counting(): Host {
  let n = 0;
  return {
    locate() {
      n += 1;
      return { file: "test.ts", line: n, column: 1 };
    },
  };
}

const none: Host = { locate: () => undefined };

/** A one-shot film: 01 in miniature. */
const tiny = script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, exit] = f.lib("spring.smooth", "ease.exit");
  const font = f.asset("font_display", { kind: "font", note: "n" });
  const display = f.type("type.display", {
    font,
    size_px: 96,
    weight: 600,
    tracking_milli_em: -15,
    line_height_milli: 1050,
  });
  const film = f.film({
    genre: "brand",
    narrative_contract: "n",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    timing: hug,
    arrange: "sequence",
  });
  const s1 = film.shot("s1", { intent: "i", product_truth: "p", timing: hug, arrange: "parallel" });
  const title = s1.layer(
    "title",
    text({ text: "t", style: display, color: ink, align: "center", x: px(960), y: px(540) }),
    { text_role: "read", timing: hug },
  );
  const titleIn = title.enter({ style: "reveal", curve: smooth, because: "b1" });
  const titleOut = title.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "b2",
  });
  f.constraint("title_hold", titleOut.start.after(titleIn.end, ms(1700)), "b3");
});

test("units build the generated value shapes; beats reduce to lowest terms", () => {
  assert.deepEqual(ms(120), { ms: 120 });
  assert.deepEqual(beats(5), { beats: 5, div: 1 });
  assert.deepEqual(beats(13, 2), { beats: 13, div: 2 });
  assert.deepEqual(beats(6, 4), { beats: 3, div: 2 });
  assert.deepEqual(beats(0, 4), { beats: 0, div: 1 });
  assert.deepEqual(px(960), { px: 960 });
  assert.deepEqual(permille(900), { milli: 900 });
  assert.deepEqual(mdeg(45000), { mdeg: 45000 });
  assert.deepEqual(hug, { mode: "hug" });
  assert.deepEqual(fixed(beats(8)), { mode: "fixed", duration: { beats: 8, div: 1 } });
});

test("anchor arithmetic writes the four constraint kinds of spec/03 §3", () => {
  const a = anchor("card.enter.start");
  const b = anchor("title.enter.end");
  assert.deepEqual(a.after(b, ms(120)), {
    kind: "order",
    from: "title.enter.end",
    to: "card.enter.start",
    min_gap: { ms: 120 },
  });
  assert.deepEqual(a.before(b, ms(0)), {
    kind: "order",
    from: "card.enter.start",
    to: "title.enter.end",
    min_gap: { ms: 0 },
  });
  assert.deepEqual(a.offset(b, ms(-120)), {
    kind: "offset",
    from: "title.enter.end",
    to: "card.enter.start",
    delta: { ms: -120 },
  });
  assert.deepEqual(a.snap("bar", ms(0)), {
    kind: "snap",
    anchor: "card.enter.start",
    grid: "bar",
    shift: { ms: 0 },
  });
  assert.deepEqual(a.pin(2000), { kind: "pin", anchor: "card.enter.start", at_ms: 2000 });
  assert.deepEqual(a.plus(ms(400)), { anchor: "card.enter.start", offset: { ms: 400 } });
});

test("order keys follow creation order and sort by bytes", () => {
  const keys = Array.from({ length: 80 }, (_, i) => orderKey(i));
  assert.equal(keys[0], "a");
  assert.equal(keys[25], "z");
  assert.equal(keys[26], "za");
  assert.equal(keys[51], "zz");
  assert.equal(keys[52], "zza");
  for (let i = 1; i < keys.length; i += 1) {
    assert.ok(
      Buffer.compare(Buffer.from(keys[i - 1] ?? ""), Buffer.from(keys[i] ?? "")) < 0,
      `${keys[i - 1]} < ${keys[i]}`,
    );
    assert.notEqual(keys[i]?.at(-1), "0");
  }
});

test("a draft compiles to one birth batch in the document's own vocabulary", () => {
  const { op } = compileScript(tiny, none);
  assert.equal(op.type, "batch");
  if (op.type !== "batch") {
    return;
  }
  const kinds = op.payload.ops.map((o) =>
    o.type === "set"
      ? `set ${o.payload.path}`
      : `${o.type} ${"id" in o.payload ? o.payload.id : ""}`,
  );
  assert.deepEqual(kinds, [
    "insert_node film",
    "insert_node s1",
    "insert_node title",
    "set constraints/title_hold",
    "set tokens/color.paper",
    "set tokens/color.ink",
    "set tokens/spring.smooth",
    "set tokens/ease.exit",
    "set tokens/type.display",
    "set assets/font_display",
  ]);
  const title = op.payload.ops[2];
  assert.ok(title?.type === "insert_node" && title.payload.node.kind === "layer");
  if (title?.type !== "insert_node" || title.payload.node.kind !== "layer") {
    return;
  }
  const node = title.payload.node;
  assert.equal(node.parent, "s1");
  assert.equal(node.order, "a");
  assert.deepEqual(node.props, {
    text: { text: "t" },
    style: { token: "type.display" },
    color: { token: "color.ink" },
    align: { enum: "center" },
    x: { px: 960 },
    y: { px: 540 },
  });
  // `because` is the document's `cause`; a spring motion carries no duration.
  assert.deepEqual(node.motions, {
    enter: {
      role: "enter",
      curve: "spring.smooth",
      cause: "b1",
      props: { style: { enum: "reveal" } },
    },
    exit: {
      role: "exit",
      curve: "ease.exit",
      duration: { ms: 300 },
      cause: "b2",
      props: { style: { enum: "accelerate_out" } },
    },
  });
  assert.deepEqual(node.keyframes, {});
  const smooth = op.payload.ops[6];
  assert.ok(smooth?.type === "set");
  if (smooth?.type === "set") {
    // The library's value, copied whole, with its source.
    assert.deepEqual(smooth.payload.value, {
      kind: "spring",
      duration_ms: 500,
      bounce_milli: 0,
      source: "atelier.motion@1",
    });
  }
});

test("the source map names the deepest path written at each call", () => {
  const { map } = compileScript(tiny, counting());
  const paths = map.entries.map((e) => e.path);
  assert.deepEqual(paths, [...paths].sort(), "sorted by path");
  assert.ok(paths.includes("nodes/title"));
  assert.ok(paths.includes("nodes/title/props"), "the primitive constructor's call");
  assert.ok(paths.includes("nodes/title/motions/enter"));
  assert.ok(paths.includes("constraints/title_hold"));
  assert.ok(paths.includes("tokens/spring.smooth"));
  const deep = locate(map, "nodes/title/motions/enter/duration");
  assert.equal(deep.via, "nodes/title/motions/enter");
  assert.equal(locate(map, "nodes/title/timing").via, "nodes/title");
  assert.equal(locate(map, "nodes/title/props/text").via, "nodes/title/props");
  assert.equal(locate(map, "constraints/title_hold/min_gap").via, "constraints/title_hold");
  assert.equal(locate(map, "nodes/nothing").via, "");
  assert.equal(locate(map, "nodes/nothing").loc, undefined);
  // Calls are numbered: the layer call comes after the shot call.
  const line = (path: string) => locate(map, path).loc?.line ?? 0;
  assert.ok(line("nodes/film") < line("nodes/s1"));
  assert.ok(line("nodes/s1") < line("nodes/title"));
  assert.ok(line("nodes/title/motions/enter") < line("nodes/title/motions/exit"));
});

test("source labels point at the field the rule reads (spec/03 §7.2)", () => {
  assert.equal(labelPath("constraint:card_overlaps_title"), "constraints/card_overlaps_title");
  assert.equal(labelPath("timing:s2"), "nodes/s2/timing");
  assert.equal(labelPath("sequence:film:s2"), "nodes/s2/transition_in");
  assert.equal(labelPath("motion_duration:closing.enter"), "nodes/closing/motions/enter/duration");
  assert.equal(labelPath("motion_role:closing.exit"), "nodes/closing/motions/exit/role");
  assert.equal(labelPath("reading:closing"), "nodes/closing/props");
  assert.equal(labelPath("primitive:s17_words:words"), "nodes/s17_words/props");
  assert.equal(labelPath("containment:closing"), "nodes/closing");
  assert.equal(labelPath("containment:closing.enter"), "nodes/closing/motions/enter");
  assert.equal(labelPath("span:s1"), "nodes/s1");
  assert.equal(labelPath("root"), "nodes/film");
  assert.equal(labelPath("something:new"), "");
});

test("explain places issues, cycle sources and remedies in the script", () => {
  const { map } = compileScript(tiny, counting());
  const rejection: Rejection = {
    op_id: "0192e4c8-0000-7000-8000-000000000001",
    code: "infeasible",
    issues: [{ code: "infeasible", path: "", detail: "a cycle" }],
    conflict: {
      code: "infeasible",
      excess_ms: { num: 200, den: 1 },
      cycle: [
        {
          from: "title.enter.start",
          to: "title.enter.end",
          bound_ms: { num: 500, den: 1 },
          sources: ["motion_duration:title.enter"],
        },
        {
          from: "title.enter.end",
          to: "title.exit.start",
          bound_ms: { num: 1700, den: 1 },
          sources: ["constraint:title_hold", "reading:title"],
        },
      ],
      remedies: [
        {
          edge: 1,
          source: "constraint:title_hold",
          options: [{ path: "constraints/title_hold/min_gap", change: { at_most: { ms: 1500 } } }],
        },
      ],
    },
  };
  const explained = explain(rejection, map);
  assert.equal(explained.issues[0]?.at.via, "");
  const [first, second] = explained.conflict?.cycle ?? [];
  assert.equal(first?.sources[0]?.at.via, "nodes/title/motions/enter");
  assert.equal(second?.sources[0]?.at.via, "constraints/title_hold");
  assert.equal(second?.sources[1]?.at.via, "nodes/title/props");
  assert.equal(explained.conflict?.remedies[0]?.options[0]?.at.via, "constraints/title_hold");
  assert.ok((explained.conflict?.remedies[0]?.options[0]?.at.loc?.line ?? 0) > 0);
});

test("a script error names its document path before the pipeline would", () => {
  const twice = script((f) => {
    f.color("color.ink", "#141311");
    f.color("color.ink", "#000000");
  });
  assert.throws(
    () => compileScript(twice, none),
    (e: unknown) => e instanceof SdkError && e.path === "tokens/color.ink",
  );
  const noFilm = script(() => {});
  assert.throws(
    () => compileScript(noFilm, none),
    (e: unknown) => e instanceof SdkError && e.path === "nodes/film",
  );
  const twoNodes = script((f) => {
    const paper = f.color("color.paper", "#f2efe8");
    const film = f.film({
      genre: "brand",
      narrative_contract: "n",
      language: "tr",
      canvas: { width_px: 1920, height_px: 1080 },
      fps: { num: 60, den: 1 },
      background: paper,
      timing: hug,
      arrange: "sequence",
    });
    film.shot("s1", { intent: "i", product_truth: "p", timing: hug, arrange: "parallel" });
    film.shot("s1", { intent: "i", product_truth: "p", timing: hug, arrange: "parallel" });
  });
  assert.throws(
    () => compileScript(twoNodes, none),
    (e: unknown) => e instanceof SdkError && e.path === "nodes/s1",
  );
});
