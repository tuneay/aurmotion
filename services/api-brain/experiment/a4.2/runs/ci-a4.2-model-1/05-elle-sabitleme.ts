import { fixed, hug, mark, ms, permille, px, script, text } from "@atelier/sdk";

export default script((f) => {
  // Tokens: the art director's list.
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, exit, glide] = f.lib("spring.smooth", "ease.exit", "ease.glide");
  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
  const markShape = f.asset("aurmotion_isaret", { kind: "vector", note: "aurmotion işareti, marka kitinden" });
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
      "İzleyici «Kare kanıtı» cümlesini okur, cümle hızlanarak çıktığı karede aurmotion işareti iner ve ölçeğini %90'dan %100'e süzerek kilitlenir; söz, yerine kanıtını bırakır.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  const s1 = film.shot("sahne_1", {
    intent:
      "Önce söz okunur, sonra söz tam bittiği karede işarete devredilir: cümlenin çıkışı ile işaretin inişi tek bir an, 2000 ms; işaret 400 ms süzülerek yerine oturur ve tutulur.",
    product_truth:
      "aurmotion, dokunulmayan karelerin hash eşitliğini kullanıcıya kanıt olarak gösterir; «Kare kanıtı» bu kanıta, işaretin inişi ise o kanıtın imzasına bağlanır.",
    timing: fixed(ms(3500)),
    arrange: "parallel",
  });

  // The sentence: read first, then hands over.
  const cumle = s1.layer(
    "cumle",
    text({
      text: "Kare kanıtı",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: hug },
  );

  // The mark: lands at 2000 ms and holds to the shot's end, 1500 ms fixed.
  const isaret = s1.layer(
    "isaret",
    mark({
      shape: markShape,
      color: ink,
      size: px(240),
      scale: permille(900),
      x: px(960),
      y: px(540),
    }),
    { text_role: "none", timing: fixed(ms(1500)) },
  );

  const cumleIn = cumle.enter({
    style: "reveal",
    curve: smooth,
    because: "Söz sahneye sakin yerleşir; ilk ve tek odak cümle",
  });
  const cumleOut = cumle.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Söz hızlanarak çıkar ve hiç yavaşlamaz; işaret en hızlı karesine iner (T69)",
  });

  // Hand-pinned scale: 900‰ to 1000‰ on the library's glide, 400 ms, then held.
  isaret.keyframe("olcek_baslar", {
    property: "scale",
    value: permille(900),
    at: isaret.start.plus(ms(0)),
  });
  isaret.keyframe("olcek_oturur", {
    property: "scale",
    value: permille(1000),
    at: isaret.start.plus(ms(400)),
    curve: glide,
  });

  f.constraint(
    "isaret_iner_2000",
    isaret.start.pin(ms(2000)),
    "İşaretin inişi elle 2000 ms'ye sabitlenir; ikinci ölçünün başı, devrin anı",
  );
  f.constraint(
    "soz_isarete_devreder",
    cumleOut.end.offset(isaret.start, ms(0)),
    "Cümlenin çıkışı işaretin inişine bağlı; söz bittiği karede kanıt gelir",
  );
  f.constraint(
    "cumle_okunur",
    cumle.end.after(cumle.start, ms(1500)),
    "Söz önce okunur; en az 1500 ms ekranda, tasarım kararı",
  );

  f.lock("cumle_metni", cumle.propPath("text"), "Filmin sözü; ajanlar değiştiremez");
});
