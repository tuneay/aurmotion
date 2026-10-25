import { fill, fixed, hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, exit] = f.lib("spring.smooth", "ease.exit");
  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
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
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  const s1 = film.shot("s1", {
    intent:
      "Kağıt zeminde tek bir cümle düz bir yayla yerine oturur, okunacak kadar kalır, sonra hızlanarak çıkar. Kesme, çıkışın en hızlı karesine düşer. Film boyunca başka hiçbir şey kıpırdamaz; sözün kendisi de kanıtın kendisi olur.",
    product_truth:
      "aurmotion bir düzeltmede yalnızca kapsamdaki kareleri yeniden çizer. Kapsam dışındaki her karenin hash eşitliği kullanıcıya kanıt olarak gösterilir.",
    timing: fixed(ms(3000)),
    arrange: "parallel",
  });

  const cumle = s1.layer(
    "cumle",
    text({
      text: "Dokunulmayan piksel değişmez",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );

  const cumleIn = cumle.enter({
    style: "reveal",
    curve: smooth,
    because: "Cümle kağıda düz bir yayla yerleşir; sahnenin tek odağı, sıçramasız",
  });
  const cumleOut = cumle.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Okunan cümle hızlanarak çıkar, hiç yavaşlamaz; kesme en hızlı karesine düşer",
  });

  f.constraint(
    "cumle_okunur",
    cumleOut.start.after(cumleIn.end, ms(1700)),
    "Cümle girişin bitişinden çıkışa en az 1700 ms kalır; okuma eşiğinin üstünde, tasarım kararı",
  );
  f.constraint(
    "cumle_sahneyle_baslar",
    cumle.start.after(s1.start, ms(0)),
    "Cümle sahne başlamadan girmez; yönetmenin planı",
  );
  f.constraint(
    "kesme_en_hizli_karede",
    cumleOut.end.offset(s1.end, ms(0)),
    "Çıkış sahnenin son karesinde biter; kesme çıkışın en hızlı karesine düşer",
  );

  f.lock("cumle_metni", cumle.propPath("text"), "Filmin tek cümlesi ve vaadi; ajanlar değiştiremez");
});
