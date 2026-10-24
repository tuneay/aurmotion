// `spec/ornekler/01-tek-baslik.json`: one scene, one sentence; the hold is an explicit order.
import { hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, exit] = f.lib("spring.smooth", "ease.exit");
  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Görüntü yazısı; P2'de doğrulanan çekirdek aileden atanacak",
  });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 96,
    weight: 600,
    tracking_milli_em: -15,
    line_height_milli: 1050,
  });

  const film = f.film({
    genre: "brand",
    narrative_contract:
      "Kullanıcı bir noktayı düzeltir, aurmotion yalnızca o noktayı değiştirir, gerisi bit bit aynı kalır.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    timing: hug,
    arrange: "sequence",
  });

  const s1 = film.shot("s1", {
    intent: "Ürünün tek vaadini tek cümleyle söyle",
    product_truth:
      "aurmotion cerrahi düzenlemede kapsam dışı karelerin değişmediğini hash ile kanıtlar",
    timing: hug,
    arrange: "parallel",
  });

  const title = s1.layer(
    "title",
    text({
      text: "Dokunulmayan piksel değişmez",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: hug },
  );
  const titleIn = title.enter({
    style: "reveal",
    curve: smooth,
    because: "Cümle sahneye yerleşir; dikkat tek odağa toplanır",
  });
  const titleOut = title.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Cümle hızlanarak çıkar; kesme en hızlı karede olur",
  });

  f.constraint(
    "title_hold",
    titleOut.start.after(titleIn.end, ms(1700)),
    "Cümle, okuma süresinin uyarı eşiğinin (1647 ms) üstünde ekranda kalır",
  );
});
