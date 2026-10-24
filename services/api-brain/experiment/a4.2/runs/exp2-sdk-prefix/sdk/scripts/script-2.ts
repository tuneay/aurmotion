import { beats, fill, fixed, hug, ms, permille, px, script, text, grainGradient, iris } from "@atelier/sdk";

export default script((f) => {
  const ink = f.color("color.ink", "#17150f");
  const paper = f.color("color.paper", "#f1ece2");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const correction = f.color("color.correction", "#b8361f");
  const palPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const palClose = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const [calm, smooth, glide, exit, layout] = f.lib("spring.calm", "spring.smooth", "ease.glide", "ease.exit", "ease.layout");
  const font = f.asset("font_display", { kind: "font", note: "Fraunces" });
  const card = f.type("type.card", { font, size_px: 132, weight: 600, tracking_milli_em: -12, line_height_milli: 1040 });
  const code = f.type("type.code", { font, size_px: 44, weight: 440, tracking_milli_em: 15, line_height_milli: 1200 });
  const sig = f.type("type.signature", { font, size_px: 200, weight: 600, tracking_milli_em: -15, line_height_milli: 1000 });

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
  s1.layer("zemin_1", grainGradient({ palette: palClose, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const serit = s1.layer("serit", text({ text: "a", style: code, color: inkSoft, align: "center", x: px(1040), y: px(480) }), { text_role: "texture", timing: fill });
  const sIn = serit.enter({ style: "reveal", curve: glide, duration: ms(780), because: "x" });
  serit.keyframe("k1", { property: "x", value: px(1040), at: sIn.end.plus(ms(0)) });
  serit.keyframe("k2", { property: "x", value: px(1000), at: s1.end.plus(ms(0)) });
  const s2 = film.shot("sh02_isaret", { intent: "x", product_truth: "x", timing: fixed(beats(4)), arrange: "parallel" });
  s2.transition({ bond: "persistent_element", via: serit, overlap: ms(0), because: "x" });
  const ir = s2.layer("isaret", iris({ x: px(960), y: px(480), end_size: px(220) }), { text_role: "none", timing: fill });
  ir.motion("close", "exit", { curve: smooth, because: "x" });
  const t = s2.layer("t", text({ text: "a", style: card, color: ink, align: "center", x: px(1040), y: px(480) }), { text_role: "read", timing: hug });
  t.exit({ style: "collapse_edges", into: ir, curve: exit, duration: ms(300), because: "x" });
  t.enter({ style: "bridge_from", source: ir, curve: calm, because: "x" });
  void [sig, correction, layout];
});
