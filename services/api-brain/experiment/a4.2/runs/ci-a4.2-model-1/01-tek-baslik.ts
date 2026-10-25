import { fill, fixed, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, exit] = f.lib("spring.smooth", "ease.exit");
  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 80,
    weight: 600,
    tracking_milli_em: -12,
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
    tempo: { bpm_milli: 96000, origin_ms: 0, beats_per_bar: 4 },
    timing: fixed(ms(2500)),
    arrange: "sequence",
  });

  const sahne = film.shot("cumle_sahnesi", {
    intent:
      "Tek cümle kâğıt zemine düz yayla yerleşir, okunacak kadar kalır ve hızlanarak çıkar; kesme en hızlı karede düşer. Söz, gösterilen dinginliğin kendisidir: hiçbir şey gereğinden fazla kımıldamaz.",
    product_truth:
      "aurmotion bir düzeltmede yalnızca kapsamdaki kareleri yeniden üretir ve kapsam dışındaki her karenin hash eşitliğini kullanıcıya kanıt olarak gösterir; cümle bu kanıtlı sözün adıdır.",
    timing: fixed(ms(2500)),
    arrange: "parallel",
  });

  const cumle = sahne.layer(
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

  const cumleGiris = cumle.enter({
    style: "reveal",
    curve: smooth,
    because: "Cümle kâğıda düz yayla, sekmeden yerleşir; sahnenin tek odağı, söz dinginliği gösterir",
  });
  const cumleCikis = cumle.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Cümle hiç yavaşlamadan hızlanarak çıkar; kesme en hızlı karesine düşer",
  });

  f.constraint(
    "giris_sahneyle",
    cumleGiris.start.offset(sahne.start, ms(0)),
    "Cümle sahnenin ilk karesinde girmeye başlar; zemin boş beklemez",
  );
  f.constraint(
    "okuma_suresi",
    cumleCikis.start.after(cumleGiris.end, ms(1700)),
    "Cümle okuma uyarı eşiğinin üstünde kalır; girişin bitişinden çıkışa en az 1700 ms, tasarım kararı",
  );
  f.constraint(
    "kesme_en_hizli_karede",
    cumleCikis.end.offset(sahne.end, ms(0)),
    "Çıkış sahnenin sonunda biter; kesme çıkışın en hızlı karesine düşer",
  );

  f.lock("cumle_metni", cumle.propPath("text"), "Ürünün kanıtlı sözü; ajanlar değiştiremez");
});
