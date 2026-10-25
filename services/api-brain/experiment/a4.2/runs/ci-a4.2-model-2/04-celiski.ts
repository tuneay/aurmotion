import { beats, fill, fixed, ms, permille, px, script, text, grainGradient } from "@atelier/sdk";

export default script((f) => {
  // Tokens: sanat yönetmeninin listesi.
  const paper = f.color("color.paper", "#f2efe8");
  const paperShade = f.color("color.paper_shade", "#e4ded2");
  const ink = f.color("color.ink", "#141311");
  const zeminPalette = f.palette("palette.zemin", [paper, paperShade]);
  const [glide, exit] = f.lib("ease.glide", "ease.exit");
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
      "Yazar tek bir kelimeyi değiştirir, aurmotion yalnız o kelimenin kare aralığını yeniden çizer, dokunulmayan her kare bit bit aynı kalır ve kanıtı kullanıcıya gösterilir.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // Sahne 1: yazarın eylemi, sekiz vuruş.
  const s1 = film.shot("sahne1", {
    intent:
      "Sözleşmenin ilk yarısı: yazarın eylemi. Tek cümle sahneye girer, okunur, hızlanarak çıkar; kesme en hızlı karesine düşer.",
    product_truth:
      "aurmotion'da düzenleme bir kelimedir: yazar betikte tek kelimeyi değiştirir ve derleyici yalnız o kelimenin kare aralığını yeniden çizer.",
    timing: fixed(beats(8)),
    arrange: "parallel",
  });

  const zemin = s1.layer(
    "zemin",
    grainGradient({ palette: zeminPalette, grain: permille(180), flow: permille(40) }),
    { text_role: "none", timing: fill },
  );

  const baslik = s1.layer(
    "baslik",
    text({
      text: "Tek kelimeyi değiştir",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );

  const baslikIn = baslik.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Cümle ilk karede süzülerek yerine oturur; sahnenin tek odağı",
  });
  const baslikOut = baslik.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Cümle okundu, hızlanarak çıkar; kesme en hızlı karesine düşer",
  });

  // Sahne 2: sonuç, dört vuruş (2000 ms).
  const s2 = film.shot("sahne2", {
    intent:
      "Sözleşmenin sonucu: dokunulmayan kareler aynı kalır. Sahne dört vuruşa (2000 ms) kısaldı; kapanış cümlesi 600 ms giriş, 26 karakter için 1300 ms okuma ve 300 ms çıkış, yani 2200 ms ister. Bu plan bilerek 200 ms eksik kalır: beklenen sonuç ret ve yazarın düzelttiği rapordur.",
    product_truth:
      "aurmotion kapsam dışındaki her karenin hash eşitliğini kullanıcıya raporla gösterir; değişmeyen kare bit bit aynı kalır.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });

  const kapanis = s2.layer(
    "kapanis",
    text({
      text: "Dokunulmayan kare değişmez",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );

  const kapanisIn = kapanis.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Kapanış cümlesi başlığın en hızlı karesinde girer ve yavaşlayarak oturur; hız eşleşmesi",
  });
  const kapanisOut = kapanis.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Sonuç okundu; cümle hızlanarak çıkar, film en hızlı karede biter",
  });

  s2.transition({
    bond: "persistent",
    via: zemin,
    overlap: ms(0),
    because:
      "Kalıcı öğe ve hız eşleşmesi: tanecikli zemin iki sahnede kesintisiz akar; başlık hızlanarak çıkarken kesme en hızlı karesine düşer ve kapanış cümlesi aynı karede girişine başlar.",
  });

  // Kısıtlar: ilişkiler, her biri gerekçesiyle.
  f.constraint("zemin_basta", zemin.start.offset(s1.start, ms(0)), "Zemin filmin ilk karesinde vardır");
  f.constraint("zemin_sonda", zemin.end.offset(s2.end, ms(0)), "Zemin iki sahnede kesintisiz akar; kalıcı bağ");
  f.constraint("baslik_cikista_kesme", baslikOut.end.offset(s1.end, ms(0)), "Kesme başlığın en hızlı çıkış karesine düşer");
  f.constraint("kapanis_ayni_karede", kapanisIn.start.offset(baslikOut.end, ms(0)), "Kapanış cümlesi kesmeyle aynı karede girişine başlar; hız eşleşmesi");
  f.constraint("kesme_olcu_basinda", s1.end.snap("bar", ms(0)), "Kesme ölçü başına düşer");
  f.constraint("kapanis_cikista_son", kapanisOut.end.offset(s2.end, ms(0)), "Film kapanış cümlesinin en hızlı karesinde biter");

  // Kilitler: ürünün sözleri.
  f.lock("baslik_metni", baslik.propPath("text"), "Yazarın eylemi; ajanlar değiştiremez");
  f.lock("kapanis_metni", kapanis.propPath("text"), "Ürünün vaadi; ajanlar değiştiremez");
});
