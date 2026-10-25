// The example of `directives/drafts/roles/motion-designer.md` (motion-designer@2, a draft); the
// directive's code block is this file, byte for byte, so the example always compiles.
import { beats, fill, fixed, hug, mark, ms, permille, px, script, text } from "@atelier/sdk";

export default script((f) => {
  // Tokens, by the art director's names. Every declared ref is used: tsc runs with noUnusedLocals.
  const ground = f.color("color.ground", "#020202");
  const bar = f.color("color.bar", "#868686");
  const change = f.color("color.change", "#54fc93");
  const quiet = f.color("color.quiet", "#ababab");
  // A palette is a name and a list of hex strings, not a list of colour tokens.
  f.palette("palette.ground", ["#020202", "#0a0a0a"]);
  const [glide, exit] = f.lib("ease.glide", "ease.exit");
  const sans = f.asset("font_sans", { kind: "font", note: "Hanken Grotesk, SIL OFL 1.1" });
  const mono = f.asset("font_mono", { kind: "font", note: "IBM Plex Mono, SIL OFL 1.1" });
  const strip = f.asset("strip", { kind: "vector", note: "240 bars, one per frame, from data" });
  const changed = f.asset("changed", { kind: "vector", note: "The 22 changed bars, same grid" });
  const label = f.type("type.label", {
    font: sans,
    size_px: 44,
    weight: 500,
    tracking_milli_em: -5,
    line_height_milli: 1200,
  });
  const code = f.type("type.code", {
    font: mono,
    size_px: 60,
    weight: 450,
    tracking_milli_em: 0,
    line_height_milli: 1200,
  });

  const film = f.film({
    genre: "feature",
    narrative_contract:
      "Tasarımcı bir yayı sakinleştirir, aurmotion yalnızca değdiği 22 kareyi yeniden çizer, 218 kare aynı kalır.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: ground,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // The object first: the film itself, a strip of 240 frames, wide. The axis is its left edge.
  const wide = film.shot("s1", {
    intent: "Nesneyi kur: 240 karelik bir film, kare başına bir çubuk",
    product_truth: "aurmotion bir filmi kare kare ölçer ve her karenin hash'ini tutar",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  wide.layer(
    "strip",
    mark({
      shape: strip,
      color: bar,
      size: px(1438),
      scale: permille(1000),
      x: px(960),
      y: px(500),
    }),
    { text_role: "none", timing: fill },
  );
  const name = wide.layer(
    "name",
    text({
      text: "240 kare, 10 saniye.",
      style: label,
      color: quiet,
      align: "start",
      x: px(241),
      y: px(347),
    }),
    { text_role: "read", timing: fill },
  );
  const nameIn = name.enter({
    style: "reveal",
    curve: glide,
    duration: ms(480),
    because: "Şerit görününce adı yazılır: bu çubuklar bir filmin kareleri",
  });

  // Close on the cause: the same strip at 4×, the changed bars centred. The cut is on the object.
  const close = film.shot("s2", {
    intent: "Eylem: zıplayan yay sakin olanla değişir, değdiği kareler yanar",
    product_truth:
      "aurmotion'da düzeltme bir token'dır; yalnızca o yayın sürdüğü kareler etkilenir",
    timing: fixed(beats(5)),
    arrange: "parallel",
  });
  const stripClose = close.layer(
    "strip_close",
    mark({
      shape: strip,
      color: bar,
      size: px(1438),
      scale: permille(4000),
      x: px(672),
      y: px(420),
    }),
    { text_role: "none", timing: fill },
  );
  const lit = close.layer(
    "lit",
    mark({
      shape: changed,
      color: change,
      size: px(160),
      scale: permille(4000),
      x: px(960),
      y: px(420),
    }),
    { text_role: "none", timing: fill },
  );
  close.layer(
    "prefix",
    text({ text: "spring.", style: code, color: quiet, align: "start", x: px(726), y: px(870) }),
    { text_role: "read", timing: fill },
  );
  const before = close.layer(
    "before",
    text({ text: "bouncy", style: code, color: quiet, align: "start", x: px(978), y: px(870) }),
    { text_role: "read", timing: hug },
  );
  const after = close.layer(
    "after",
    text({ text: "snappy", style: code, color: quiet, align: "start", x: px(978), y: px(870) }),
    { text_role: "read", timing: fill },
  );
  const out = before.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(270),
    because: "Eski ad hızlanarak çıkar; yenisi en hızlı karede gelir (T69, T71)",
  });

  // Relations, each with its reason: the solver places everything.
  f.constraint(
    "name_after_strip",
    nameIn.start.offset(wide.start, ms(250)),
    "Önce nesne, sonra adı",
  );
  f.constraint(
    "swap_on_beat",
    out.end.offset(close.start, beats(3)),
    "Okunacak kadar kalır, vuruşta değişir",
  );
  f.constraint(
    "cut_at_peak",
    after.start.offset(out.end, ms(0)),
    "Yeni ad eskinin en hızlı karesinde",
  );
  f.constraint(
    "effect_a_beat_later",
    lit.start.offset(after.start, beats(1)),
    "Önce sebep, bir vuruş sonra sonuç",
  );
  f.constraint("close_on_beat", close.start.snap("beat", ms(0)), "Kesme vuruşta");
  close.transition({
    bond: "persistent_element",
    via: stripClose,
    overlap: ms(0),
    because: "Aynı şerit dört kat yakından: kesme ölçekte, nesne aynı",
  });
});
