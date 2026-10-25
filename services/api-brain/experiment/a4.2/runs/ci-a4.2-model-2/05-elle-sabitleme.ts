import { fixed, hug, ms, permille, px, script, text, mark } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [glide, exit] = f.lib("ease.glide", "ease.exit");
  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
  const markShape = f.asset("mark_aurmotion", { kind: "vector", note: "aurmotion işareti, marka kitinden" });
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
      "Kullanıcı tek bir noktayı değiştirir, aurmotion yalnızca o noktayı yeniden çizer, dokunulmayan her kare bit bit aynı kalır ve işaret yerine oturur.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  const s1 = film.shot("s1", {
    intent:
      "Önce cümle okunur; çıkışı tam 2000 ms'de işaretin inişine bağlanır, işaret 900‰'den 1000‰'e süzülerek yerine oturur ve tutulur.",
    product_truth:
      "aurmotion bir düzeltmede kapsam dışındaki her karenin hash eşitliğini kullanıcıya rapor olarak gösterir; değişmeyen karenin değişmediğini kanıtlar.",
    timing: fixed(ms(3500)),
    arrange: "parallel",
  });

  const cumle = s1.layer(
    "cumle",
    text({
      text: "Kare sabit.",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: hug },
  );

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
    curve: glide,
    duration: ms(600),
    because: "Cümle uzun yumuşak bir kuyrukla yerine süzülür; sahnenin tek odağı o",
  });
  const cumleOut = cumle.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Okunan cümle hızlanarak çıkar; kesme en hızlı karesine, işaretin inişine düşer",
  });

  isaret.keyframe("isaret_olcek_bas", {
    property: "scale",
    value: permille(900),
    at: isaret.start.plus(ms(0)),
    because: "İşaret cümlenin yerine biraz küçük iner; oturacağı yer henüz boş",
  });
  isaret.keyframe("isaret_olcek_son", {
    property: "scale",
    value: permille(1000),
    at: isaret.start.plus(ms(400)),
    curve: glide,
    because: "İşaret süzülerek tam ölçüsüne oturur ve orada tutulur; değişmeyen kare gibi sabit kalır",
  });

  f.constraint(
    "cumle_sahneyle_baslar",
    cumle.start.offset(s1.start, ms(0)),
    "Cümle sahnenin ilk karesinde başlar; okuma hemen açılır",
  );
  f.constraint(
    "isaret_inisi_2000",
    isaret.start.pin(ms(2000)),
    "İşaretin inişi briefte 2000 ms'ye elle sabitlenmiştir",
  );
  f.constraint(
    "cikis_inise_bagli",
    cumleOut.end.offset(isaret.start, ms(0)),
    "Cümlenin çıkışı işaretin indiği ana bağlanır; göz cümleden işarete kesintisiz geçer",
  );
  f.constraint(
    "isaret_sahneyi_kapatir",
    isaret.end.offset(s1.end, ms(0)),
    "İşaret son kareye kadar tutulur; sahne onunla biter",
  );

  f.lock("cumle_metni", cumle.propPath("text"), "Filmin tek cümlesi; ajanlar değiştiremez");
});
