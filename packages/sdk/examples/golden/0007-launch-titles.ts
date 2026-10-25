// Golden example: 0007's title run (5.800–15.933 s) rewritten for our own brand. Three title
// cards cut on the beat by momentum swaps: a chunk, then the product's name typed while the line
// glides to centre; a two-line block whose second line joins at the fastest frame of the block's
// rise; a long chunk and a typed ending. The craft is 0007's, measured in its
// `motion-measurements.json` (M02–M08); the words, type, colours and rhythm grid are ours.
// Report: `docs/altin-ornekler-raporu.md` §2.
import { beats, fill, hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const ground = f.color("color.ground", "#000000");
  const ink = f.color("color.ink", "#ffffff");
  const [glide, exit, layout, settle] = f.lib(
    "ease.glide",
    "ease.exit",
    "ease.layout",
    "ease.system_enter",
  );
  const font = f.asset("font_display", {
    kind: "font",
    hash: "cd9f2c1750ab4ce6ec421198723606eab73756a193766bffd7dfd9fb5b5faad8",
    note: "Hanken Grotesk (variable: wght), SIL OFL 1.1; fonts/manifest.json, family hanken-grotesk. The face of the brand's wordmark (docs/tasarim-sistemi.md §1.3)",
  });
  // 0007's titles: cap height 158 px at 2160, 79 px here; Hanken Grotesk's cap height is
  // 0.697 em, so 113 px. Baselines 216 px apart at 2160 (M05), 108 here.
  const title = f.type("type.title", {
    font,
    size_px: 113,
    weight: 560,
    tracking_milli_em: -10,
    line_height_milli: 956,
  });

  const film = f.film({
    genre: "brand",
    narrative_contract:
      "The user describes a film and aurmotion writes it; when the user changes one word, every other pixel stays the same.",
    language: "en",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 30, den: 1 },
    background: ground,
    // 0007's cuts lock to a 94.04 BPM grid (circular SD 66 ms, Rayleigh p 4e-10); this run's
    // four cuts sit 3, 7 and 6 beats apart (1.833, 4.500, 3.800 s measured).
    tempo: { bpm_milli: 94040, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // 1 (0007 5.800–7.633, M02–M04): the name, typed after a one-word chunk.
  const s1 = film.shot("s1", {
    intent: "Name the product in one breath",
    product_truth: "aurmotion is a motion design studio whose films are written by an AI",
    timing: hug,
    arrange: "parallel",
  });
  const name = s1.layer(
    "s1_name",
    text({
      text: "Meet aurmotion",
      style: title,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  // M02: the chunk lands 38 px (at 2160) right of its place and settles on the house ease-out in
  // 543 ms, the direction the previous card left in. text@1 has no entering half of T69, so the
  // offset is pinned by hand on x; the reveal's own glide adds to it.
  const nameFrom = name.keyframe("name_from", {
    property: "x",
    at: name.start.plus(ms(0)),
    value: px(979),
  });
  name.keyframe("name_settled", {
    property: "x",
    at: name.start.plus(ms(543)),
    value: px(960),
    from: nameFrom,
    curve: glide,
  });
  // The reveal's glide runs from the first typed glyph to the motion's end, so it lasts at most
  // 780 ms minus the chunk's 333 ms (compressed here to 294): 473 ms against 0007's 671, and its
  // first moving frame takes 46 % of the 273 px (0007: 27 % of 164). Report §5, Z1.
  name.enter({
    style: "reveal",
    curve: glide,
    duration: ms(767),
    because:
      "The name is typed after its chunk while the line glides to centre: the product introduces itself the way an answer arrives",
  });
  name.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because:
      "The line speeds up to the left and the cut takes its fastest frame, so the next card inherits the motion",
  });

  // 2 (0007 7.633–12.133, M04–M06): a block, its rise, and a second line typed at the rise's
  // fastest frame.
  const s2 = film.shot("s2", {
    intent: "Say what the user does: describe, then edit by the word",
    product_truth:
      "The user describes the film in words and edits it the same way; the engine applies each change as an operation on one document",
    timing: hug,
    arrange: "parallel",
  });
  const first = s2.layer(
    "s2_first",
    text({
      text: "Describe it,",
      style: title,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  // M04: the block arrives whole, 47 px (at 2160) right, settling in 499 ms.
  const firstFrom = first.keyframe("first_from", {
    property: "x",
    at: first.start.plus(ms(0)),
    value: px(984),
  });
  first.keyframe("first_settled", {
    property: "x",
    at: first.start.plus(ms(499)),
    value: px(960),
    from: firstFrom,
    curve: glide,
  });
  // M05: 473 ms after the cut the block rises by half the baseline distance on the layout curve,
  // 629 ms; a group cannot carry motion, so each line pins the same rise.
  const riseFrom = first.keyframe("rise_from", {
    property: "y",
    at: first.start.plus(ms(473)),
    value: px(540),
  });
  first.keyframe("rise_to", {
    property: "y",
    at: first.start.plus(ms(1102)),
    value: px(486),
    from: riseFrom,
    curve: layout,
  });
  // M05: the second line's first glyph lands 50 ms after the rise's midpoint, u = 0.574 of the
  // curve, when the block has 16.4 % of its 54 px left: the content change hides in the fastest
  // frames (T71). Set from its start so it types in place and never glides; its left edge is the
  // centred line's, measured (`docs/altin-ornekler-raporu.md` §2.3).
  const second = s2.layer(
    "s2_second",
    text({
      text: "change one word",
      style: title,
      color: ink,
      align: "start",
      x: px(535),
      y: px(594),
    }),
    { text_role: "read", timing: fill },
  );
  const joinFrom = second.keyframe("join_from", {
    property: "y",
    at: second.start.plus(ms(0)),
    value: px(603),
  });
  second.keyframe("join_to", {
    property: "y",
    at: first.start.plus(ms(1102)),
    value: px(594),
    from: joinFrom,
    curve: settle,
  });
  second.enter({
    style: "reveal",
    curve: glide,
    duration: ms(534),
    because: "The edit is typed in place under the claim, its last word last",
  });
  first.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(600),
    because: "The block leaves to the left as one, the cut on its fastest frame",
  });
  second.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(600),
    because: "The second line leaves with the first: one block, one motion",
  });
  s2.transition({
    bond: "match_cut",
    via: first,
    overlap: ms(0),
    because:
      "Momentum swap: the block enters from the right while the name leaves to the left, so the eye follows one speed across the cut",
  });

  // 3 (0007 12.133–15.933, M06–M08): a long chunk and a typed ending, then the title steps back.
  const s3 = film.shot("s3", {
    intent: "Promise what an edit leaves alone",
    product_truth:
      "After an edit the engine reports the frames that changed and the hash equality of every frame outside them",
    timing: hug,
    arrange: "parallel",
  });
  const promise = s3.layer(
    "s3_promise",
    text({
      text: "Every other pixel stays",
      style: title,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  // M06: 24 px (at 2160) right, settled in 268 ms; the house ease-out's shortest is 360 ms.
  const promiseFrom = promise.keyframe("promise_from", {
    property: "x",
    at: promise.start.plus(ms(0)),
    value: px(972),
  });
  promise.keyframe("promise_settled", {
    property: "x",
    at: promise.start.plus(ms(360)),
    value: px(960),
    from: promiseFrom,
    curve: glide,
  });
  promise.enter({
    style: "reveal",
    curve: glide,
    duration: ms(780),
    because: "The chunk states the subject and the ending is typed as the line centres",
  });
  // M08 steps back by scale alone (1 to 0.989, tau 111 ms, 400 ms); text@1's only momentum exit
  // also travels left.
  promise.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(400),
    because: "The promise steps back and the cut takes its fastest frame",
  });
  s3.transition({
    bond: "match_cut",
    via: promise,
    overlap: ms(0),
    because: "Momentum swap again: the leftward exit carries into the rightward entry",
  });

  f.constraint(
    "s1_three_beats",
    s1.end.offset(s1.start, beats(3)),
    "The first cut falls three beats in, on the grid",
  );
  f.constraint(
    "s2_seven_beats",
    s2.end.offset(s2.start, beats(7)),
    "The two-line card holds seven beats, its cut on the grid",
  );
  f.constraint(
    "s3_six_beats",
    s3.end.offset(s3.start, beats(6)),
    "The promise holds six beats and leaves on the grid",
  );
  f.constraint(
    "second_joins_mid_rise",
    second.start.offset(first.start, ms(834)),
    "The second line appears at the rise's fastest frames, 50 ms past its midpoint",
  );
});
