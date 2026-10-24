import { beats, fill, fixed, hug, ms, px, permille, script, text, wordSwap, grainGradient, mark } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f1ece2");
  const ink = f.color("color.ink", "#17150f");
  const red = f.color("color.correction", "#b8361f");
  const palPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const [smooth, glide, exit] = f.lib("spring.smooth", "ease.glide", "ease.exit");
  const font = f.asset("font_display", { kind: "font", note: "Fraunces" });
  const code = f.type("type.code", { font, size_px: 44, weight: 440, tracking_milli_em: 15, line_height_milli: 1200 });
  const stripShape = f.asset("serit_sekli", { kind: "vector", note: "Film şeridi motifi" });

  const film = f.film({
    genre: "brand",
    narrative_contract: "x",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 100000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });
  const s1 = film.shot("sh01_serit", { intent: "x", product_truth: "x", timing: fixed(beats(4)), arrange: "parallel" });
  const z1 = s1.layer("zemin_1", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const serit = s1.layer("serit", mark({ shape: stripShape, color: ink, size: px(1800), scale: permille(1000), x: px(1080), y: px(400) }), { text_role: "none", timing: fill });
  serit.keyframe("a", { property: "x", value: px(1080), at: serit.start.plus(ms(0)) });
  const fir = serit.motion("cover", "standard", { to_size: px(220), curve: smooth, because: "x" });
  const k = s1.layer("kodlar", text({ text: "a", style: code, color: red, align: "center", x: px(960), y: px(600) }), { text_role: "texture", timing: fill });
  const kin = k.enter({ style: "reveal", curve: glide, duration: ms(480), because: "x" });
  const kout = k.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "x" });
  const w = s1.layer("w", wordSwap({ words: ["a", "b"], every: ms(1200), palettes: [palPaper, palPaper], bg_sync: z1, style: code, color: ink, align: "center", x: px(960), y: px(600) }), { text_role: "texture", timing: fill });
  w.motion("swap_out", "standard", { curve: exit, duration: ms(300), because: "x" });
  const s2 = film.shot("sh02", { intent: "x", product_truth: "x", timing: fixed(beats(4)), arrange: "parallel" });
  s2.transition({ bond: "persistent_element", via: serit, overlap: ms(0), because: "x" });
  f.constraint("c", kin.start.offset(s1.start, ms(300)), "x");
  f.constraint("d", fir.start.after(kout.end, ms(0)), "x");
  f.constraint("e", s1.end.snap("beat", ms(0)), "x");
});
