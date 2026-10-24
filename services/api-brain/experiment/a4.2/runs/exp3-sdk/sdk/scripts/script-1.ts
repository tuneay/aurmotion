import { beats, fill, fixed, hug, ms, px, permille, script, text, wordSwap, grainGradient, mark } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f1ece2");
  const ink = f.color("color.ink", "#17150f");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const red = f.color("color.correction", "#b8361f");
  const palPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const palClose = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const [smooth, calm, glide, exit, layout] = f.lib("spring.smooth", "spring.calm", "ease.glide", "ease.exit", "ease.layout");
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
  const z1 = s1.layer("zemin_1", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  s1.transition({ bond: z1, via: "cut", overlap: ms(0), because: "x" });
});
