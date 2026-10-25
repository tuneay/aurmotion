// A challenger fixture for the ratchet's diff (ADR 0103 §3): the brief of the golden pair
// 0007-launch-titles written the generic way, by hand, so the diff is tested on a film the engine
// accepted and the telemetry measured, not on invented numbers. Every card enters the same way
// (20 px up on one curve, the cliché HRK-21 names), the cuts sit on round seconds rather than the
// beat grid, and no transition is bound. Not a brain output and not a champion: a test input.
import { fill, hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const ground = f.color("color.ground", "#000000");
  const ink = f.color("color.ink", "#ffffff");
  const [glide, exit] = f.lib("ease.glide", "ease.exit");
  const font = f.asset("font_display", {
    kind: "font",
    hash: "cd9f2c1750ab4ce6ec421198723606eab73756a193766bffd7dfd9fb5b5faad8",
    note: "Hanken Grotesk (variable: wght), SIL OFL 1.1; fonts/manifest.json, family hanken-grotesk",
  });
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
    tempo: { bpm_milli: 94040, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  const card = (
    id: string,
    words: string,
    y: number,
    shot: ReturnType<typeof film.shot>,
    because: string,
  ) => {
    const layer = shot.layer(
      id,
      text({ text: words, style: title, color: ink, align: "center", x: px(960), y: px(y) }),
      { text_role: "read", timing: fill },
    );
    const from = layer.keyframe(`${id}_from`, {
      property: "y",
      at: layer.start.plus(ms(0)),
      value: px(y + 20),
    });
    layer.keyframe(`${id}_to`, {
      property: "y",
      at: layer.start.plus(ms(600)),
      value: px(y),
      from,
      curve: glide,
    });
    layer.enter({ style: "reveal", curve: glide, duration: ms(600), because });
    layer.exit({
      style: "accelerate_out",
      curve: exit,
      duration: ms(400),
      because: "The card leaves before the next one",
    });
    return layer;
  };

  const s1 = film.shot("s1", {
    intent: "Name the product",
    product_truth: "aurmotion is a motion design studio whose films are written by an AI",
    timing: hug,
    arrange: "parallel",
  });
  card("s1_name", "Meet aurmotion", 540, s1, "The name rises into place");
  const s2 = film.shot("s2", {
    intent: "Say what the user does",
    product_truth:
      "The user describes the film in words and edits it the same way; the engine applies each change as an operation on one document",
    timing: hug,
    arrange: "parallel",
  });
  const first = card("s2_first", "Describe it,", 486, s2, "The claim rises into place");
  const second = card("s2_second", "change one word", 594, s2, "The second line follows");
  const s3 = film.shot("s3", {
    intent: "Promise what an edit leaves alone",
    product_truth:
      "After an edit the engine reports the frames that changed and the hash equality of every frame outside them",
    timing: hug,
    arrange: "parallel",
  });
  card("s3_promise", "Every other pixel stays", 540, s3, "The promise rises into place");

  f.constraint("s1_three_seconds", s1.end.offset(s1.start, ms(3000)), "A round three seconds");
  f.constraint("s2_four_seconds", s2.end.offset(s2.start, ms(4000)), "A round four seconds");
  f.constraint("s3_three_seconds", s3.end.offset(s3.start, ms(3000)), "A round three seconds");
  f.constraint(
    "second_follows",
    second.start.offset(first.start, ms(400)),
    "The second line follows the first",
  );
});
