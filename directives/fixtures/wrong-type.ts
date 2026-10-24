// A script an author might write: the exit has no `because`, which `tsc` refuses (HRK-20).
import { hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [exit] = f.lib("ease.exit");
  const font = f.asset("font_display", { kind: "font", note: "fixture" });
  const display = f.type("type.display", {
    font,
    size_px: 96,
    weight: 600,
    tracking_milli_em: -15,
    line_height_milli: 1050,
  });
  const film = f.film({
    genre: "brand",
    narrative_contract: "fixture",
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
  title.exit({ style: "accelerate_out", curve: exit, duration: ms(300) });
});
