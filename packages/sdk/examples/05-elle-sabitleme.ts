// `spec/ornekler/05-elle-sabitleme.json`: the mark lands at a pinned instant, the sentence's
// exit hands over to it, and hand-pinned keyframes ride the mark's start.
import { fixed, hug, mark, ms, permille, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, glide, exit] = f.lib("spring.smooth", "ease.glide", "ease.exit");
  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Görüntü yazısı; P2'de doğrulanan çekirdek aileden atanacak",
  });
  const logo = f.asset("logo_mark", {
    kind: "vector",
    note: "aurmotion işareti; A6.1'de logo yönü belirlenince çizilecek, o zamana kadar boş",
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
      "Müşteri bir anı sabitler, aurmotion geri kalanı o ana göre çözer, sabit an hiç kaymaz.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    timing: hug,
    arrange: "sequence",
  });

  const s1 = film.shot("s1", {
    intent: "İşaretin inişini müşterinin onayladığı ana bağla",
    product_truth: "aurmotion'da her özellik elle anahtar kareye sabitlenebilir",
    timing: hug,
    arrange: "parallel",
  });
  const title = s1.layer(
    "title",
    text({
      text: "Bu an sabit",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: hug },
  );
  title.enter({
    style: "reveal",
    curve: smooth,
    because: "Cümle yerleşir; işaretin inişini haber verir",
  });
  const titleOut = title.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Cümle, işaret inerken kadrajı boşaltır",
  });
  const hero = s1.layer(
    "hero",
    mark({ shape: logo, color: ink, size: px(160), scale: permille(1000), x: px(960), y: px(540) }),
    { text_role: "none", timing: fixed(ms(1500)) },
  );
  const scaleFrom = hero.keyframe("scale_from", {
    property: "scale",
    at: hero.start.plus(ms(0)),
    value: permille(900),
  });
  hero.keyframe("scale_to", {
    property: "scale",
    at: hero.start.plus(ms(400)),
    value: permille(1000),
    from: scaleFrom,
    curve: glide,
  });

  f.constraint(
    "hero_lands",
    hero.start.pin(2000),
    "İşaret, müşterinin onayladığı anda, tam 2,000 sn'de iner",
  );
  f.constraint(
    "title_clears_for_hero",
    hero.start.offset(titleOut.end, ms(0)),
    "Cümlenin çıkışı işaretin inişiyle biter; ikisi aynı karede el değiştirir",
  );
});
