// Golden example: 0008's closing signature (74.000–80.667 s) rewritten for our own brand. A
// two-line slogan settles up, collapses from its edges into a point, the point becomes the mark,
// the mark slides left as the wordmark opens out of it, and the lock-up holds. The craft is
// 0008's, measured frame by frame (`docs/altin-ornekler-raporu.md` §3); the words, type, mark,
// colours and lock-up are ours (docs/tasarim-sistemi.md §1).
import { fill, fixed, hug, mark, ms, permille, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const ground = f.color("color.ground", "#000000");
  const ink = f.color("color.ink", "#ffffff");
  const [glide, exit, standard] = f.lib("ease.glide", "ease.exit", "ease.system_standard");
  const font = f.asset("font_display", {
    kind: "font",
    hash: "cd9f2c1750ab4ce6ec421198723606eab73756a193766bffd7dfd9fb5b5faad8",
    note: "Hanken Grotesk (variable: wght), SIL OFL 1.1; fonts/manifest.json, family hanken-grotesk. The face of the brand's wordmark (docs/tasarim-sistemi.md §1.3)",
  });
  const symbol = f.asset("mark", {
    kind: "vector",
    hash: "b87178c5ac1fef413e8e24be4a44dfe151589129de75c2252676db390e3ebeb7",
    note: "aurmotion's mark, main drawing (48 px and up): docs/marka/simge.svg, ADR 0023",
  });
  // 0008's slogan: baselines 96 px apart at 1080, 78 px from cap to descender: 88 px here.
  const slogan = f.type("type.slogan", {
    font,
    size_px: 88,
    weight: 560,
    tracking_milli_em: -10,
    line_height_milli: 1091,
  });
  // The wordmark: Hanken Grotesk 700, -0.035 em (docs/tasarim-sistemi.md §1.3). At 120 px the
  // mark is 0.76 em, 91 px, and the lock-up 642 px wide.
  const wordmarkType = f.type("type.wordmark", {
    font,
    size_px: 120,
    weight: 700,
    tracking_milli_em: -35,
    line_height_milli: 1000,
  });

  const film = f.film({
    genre: "brand",
    narrative_contract:
      "The user directs the film and aurmotion measures every frame; the film closes on the brand.",
    language: "en",
    canvas: { width_px: 1920, height_px: 1080 },
    // 0008 is 24 fps; HRK-22 (standard) asks for at least 30.
    fps: { num: 30, den: 1 },
    background: ground,
    timing: hug,
    arrange: "sequence",
  });

  const close = film.shot("close", {
    intent: "Say who does what, then sign the film",
    product_truth:
      "The user writes the brief; aurmotion measures each render with motion telemetry and linters",
    // 0008 holds the lock-up 2.4 s in silence to the film's last frame, 80.667 s.
    timing: fixed(ms(6667)),
    arrange: "parallel",
  });
  const first = close.layer(
    "close_first",
    text({
      text: "You direct.",
      style: slogan,
      color: ink,
      align: "center",
      x: px(960),
      y: px(492),
    }),
    { text_role: "read", timing: fixed(ms(2708)) },
  );
  const second = close.layer(
    "close_second",
    text({
      text: "Every frame, measured.",
      style: slogan,
      color: ink,
      align: "center",
      x: px(960),
      y: px(588),
    }),
    { text_role: "read", timing: fixed(ms(2917)) },
  );
  // 0008 74.04–74.58: the lines settle up 22 px while they fade up, the second 250 ms after the
  // first. text@1 has no fade: here each line is whole on its first frame and settles up. A
  // ground-coloured solid fading out over them would fade both at once, and its opaque first
  // frame fails the empty-frame gate.
  for (const [line, y] of [
    [first, 492],
    [second, 588],
  ] as const) {
    const from = line.keyframe(`${line.id}_low`, {
      property: "y",
      at: line.start.plus(ms(0)),
      value: px(y + 22),
    });
    line.keyframe(`${line.id}_set`, {
      property: "y",
      at: line.start.plus(ms(540)),
      value: px(y),
      from,
      curve: glide,
    });
  }
  const symbolLayer = close.layer(
    "close_mark",
    mark({
      shape: symbol,
      color: ink,
      size: px(99),
      scale: permille(1000),
      x: px(960),
      y: px(540),
    }),
    { text_role: "none", timing: fill },
  );
  first.exit({
    style: "collapse_edges",
    into: symbolLayer,
    curve: exit,
    duration: ms(500),
    because: "The first line closes from its edges toward the point the mark will grow from",
  });
  second.exit({
    style: "collapse_edges",
    into: symbolLayer,
    curve: exit,
    duration: ms(700),
    because: "The second line follows and shuts at the point: the slogan becomes the mark",
  });
  // 0008 77.17–77.42: the point grows into the mark on an ease-out.
  const seed = symbolLayer.keyframe("mark_seed", {
    property: "scale",
    at: symbolLayer.start.plus(ms(0)),
    value: permille(1),
  });
  symbolLayer.keyframe("mark_grown", {
    property: "scale",
    at: symbolLayer.start.plus(ms(360)),
    value: permille(1000),
    from: seed,
    curve: glide,
  });
  // 0008 77.67–77.96: the mark slides left into the lock-up in and out, its fastest frames in
  // the middle (53 px a frame at 24 fps); its place is the lock-up's (kilit-yatay.svg at 0.12 px
  // a unit, centred).
  const centre = symbolLayer.keyframe("mark_centre", {
    property: "x",
    at: symbolLayer.start.plus(ms(500)),
    value: px(960),
  });
  symbolLayer.keyframe("mark_locked", {
    property: "x",
    at: symbolLayer.start.plus(ms(875)),
    value: px(688),
    from: centre,
    curve: standard,
  });
  const wordmark = close.layer(
    "close_wordmark",
    text({
      text: "aurmotion",
      style: wordmarkType,
      color: ink,
      align: "start",
      x: px(761),
      y: px(544),
    }),
    { text_role: "read", timing: fill },
  );
  wordmark.enter({
    style: "bridge_from",
    source: symbolLayer,
    curve: glide,
    duration: ms(360),
    because: "The name opens out of the mark as the mark makes room: one lock-up",
  });

  f.constraint(
    "second_line_follows",
    second.start.offset(first.start, ms(250)),
    "The second line arrives 250 ms after the first, as in 0008",
  );
  f.constraint(
    "mark_from_the_point",
    symbolLayer.start.offset(second.end, ms(0)),
    "The mark grows from the point the slogan closed into, on the same frame",
  );
  f.constraint(
    "name_after_the_mark",
    wordmark.start.offset(symbolLayer.start, ms(708)),
    "The name opens as the mark's slide is at its fastest",
  );
  f.lock("wordmark_text", wordmark.propPath("text"), "The product's name; agents cannot change it");
});
