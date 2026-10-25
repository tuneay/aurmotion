import { beats, fill, fixed, grainGradient, hug, ms, permille, px, script, text } from "@atelier/sdk";

export default script((f) => {
  // Tokens: sıcak, tonlu kağıt ve mürekkep; zemin paleti markanın kendi tonlarından.
  const paper = f.color("color.paper", "#f1ede4");
  const ink = f.color("color.ink", "#17150f");
  const ochre = f.color("color.ochre", "#e4d6bb");
  const groundPalette = f.palette("palette.zemin", [paper, ochre]);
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
      "Kullanıcı tek bir kelimeyi değiştirir, aurmotion yalnızca o kelimenin karelerini yeniden çizer, dokunulmayan her kare bit bit aynı kalır ve bunun kanıtı gösterilir.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // Sahne 1: sekiz vuruş.
  const s1 = film.shot("sahne_1", {
    intent:
      "İzleyici değişikliğin tek bir noktaya dokunduğunu görür; cümle tek odak olarak girer, okunur ve hızlanarak çıkar.",
    product_truth:
      "aurmotion'da bir kelime değişince yalnızca o kelimenin kare aralığı yeniden çizilir; geri kalan kareler içerik adresli önbellekten aynı hash ile gelir.",
    timing: fixed(beats(8)),
    arrange: "parallel",
  });

  const zemin = s1.layer(
    "zemin",
    grainGradient({ palette: groundPalette, grain: permille(320), flow: permille(80) }),
    { text_role: "none", timing: fill },
  );

  const baslik = s1.layer(
    "baslik",
    text({
      text: "Bir kelimeyi değiştir.",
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
    because: "Cümle ilk karede kıpırdar ve uzun yumuşak kuyrukla yerine oturur; sahnenin tek odağı",
  });
  const baslikOut = baslik.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Okunan cümle hızlanarak çıkar, hiç yavaşlamaz; kesme en hızlı karesine düşer (T69)",
  });

  f.constraint(
    "baslik_sahneyi_acar",
    baslikIn.start.offset(s1.start, ms(0)),
    "Cümle sahnenin ilk karesinde başlar; bekleme yok, odak hemen kurulur",
  );
  f.constraint(
    "kesme_olcu_basinda",
    s1.end.snap("bar", ms(0)),
    "Kesme ölçü başına düşer; ikinci sahne vuruşun üstünde açılır",
  );

  // Sahne 2: bilerek dört vuruş (2000 ms).
  const s2 = film.shot("sahne_2", {
    intent:
      "Kapanış cümlesi sözü tek cümlede verir; sahne bilerek dört vuruşa (2000 ms) indirildi, cümle ise 600 ms giriş, 1300 ms okuma ve 300 ms çıkışla 2200 ms ister.",
    product_truth:
      "aurmotion, kapsam dışındaki her karenin hash eşitliğini kullanıcıya raporla kanıtlar: değişen kare aralıkları ve değişmeyenlerin aynı hash'i yan yana gösterilir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });

  s2.transition({
    bond: zemin,
    via: "cut",
    overlap: ms(0),
    because:
      "Kalıcı öğe: markanın tanecikli zemini kesmenin iki yanında akmaya devam eder; kapanış cümlesi kesmenin üstünde girer, göz baştan başlamaz",
  });

  const kapanis = s2.layer(
    "kapanis",
    text({
      text: "Dokunmadığın kare değişmez",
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
    because: "Söz kesmenin üstünde, başlığın bıraktığı yerde oturur; göz aynı noktada kalır",
  });
  const kapanisOut = kapanis.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Söz okunduktan sonra hızlanarak çıkar; girişten kısa, filmin son kesmesi en hızlı karede",
  });

  f.constraint(
    "kapanis_kesmede_girer",
    kapanisIn.start.offset(s2.start, ms(0)),
    "Kapanış cümlesi kesmenin ilk karesinde girer; bağ kesintisiz kalır",
  );
  f.constraint(
    "film_olcu_basinda_biter",
    s2.end.snap("bar", ms(0)),
    "Film ölçü başında biter; müzikal bir son",
  );

  // Kilitler: ürünün sözü.
  f.lock("baslik_text", baslik.propPath("text"), "Yönetmenin metni; ajanlar değiştiremez");
  f.lock("kapanis_text", kapanis.propPath("text"), "Ürünün vaadi; ajanlar değiştiremez");
});
