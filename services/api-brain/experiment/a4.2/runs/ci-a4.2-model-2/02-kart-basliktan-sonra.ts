import { beats, fill, fixed, hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  // Tokens
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [glide, smooth, calm] = f.lib("ease.glide", "spring.smooth", "spring.calm");
  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 96,
    weight: 600,
    tracking_milli_em: -15,
    line_height_milli: 1050,
  });
  const line = f.type("type.line", {
    font: fontDisplay,
    size_px: 48,
    weight: 400,
    tracking_milli_em: 0,
    line_height_milli: 1200,
  });

  // Film
  const film = f.film({
    genre: "brand",
    narrative_contract:
      "Kullanıcı bir kelimeyi değiştirir, aurmotion yalnız o kareyi yeniden çizer, dokunulmayan her kare bit bit aynı kalır.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // Sahne 1
  const s1 = film.shot("sahne_1", {
    intent:
      "Değişiklik tek bir noktaya iner: başlık eylemi söyler, kart başlık yerine oturmadan önce gelip sonucu söyler, göz yeniden başlamaz. İkisi de kesmeye kadar ekranda kalır, kesme üçüncü ölçünün başına yapışır.",
    product_truth:
      "aurmotion içeriğe göre adreslenen render önbelleğiyle bir kelimelik düzeltmede yalnız o kelimenin değdiği kare aralığını yeniden çizer.",
    timing: fixed(beats(8)),
    arrange: "parallel",
  });

  const baslik = s1.layer(
    "baslik",
    text({
      text: "Bir kelimeyi değiştir.",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(480),
    }),
    { text_role: "read", timing: fill },
  );
  const kart = s1.layer(
    "kart",
    text({
      text: "Yalnız o kare yeniden çizilir.",
      style: line,
      color: ink,
      align: "center",
      x: px(960),
      y: px(620),
    }),
    { text_role: "read", timing: fill },
  );

  const baslikIn = baslik.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Eylem cümlesi ilk karede kıpırdamaya başlar ve uzun yumuşak kuyrukla yerleşir; sahnenin tek odağı",
  });
  const kartIn = kart.enter({
    style: "reveal",
    curve: smooth,
    because: "Sonuç, başlık oturmadan biner; neden ile sonuç tek hareket gibi okunur",
  });

  f.constraint(
    "kart_baslige_biner",
    kartIn.start.offset(baslikIn.end, ms(-120)),
    "Kart, başlığın girişi bitmeden 120 ms önce başlar; göz yeniden başlamaz",
  );
  f.constraint(
    "sahne_1_olcu_basinda_keser",
    s1.end.snap("bar", ms(0)),
    "Kesme üçüncü ölçünün başına yapışır",
  );

  // Sahne 2
  const s2 = film.shot("sahne_2", {
    intent:
      "Kapanış sözü verir ve kanıtlar: kesmeyle aynı yerde kapanış cümlesi okunur, cümle yerine oturup okunduktan sonra ad tek başına gelir ve filmi kapatır.",
    product_truth:
      "aurmotion her düzenlemede değişen kare aralığını ve dışındaki karelerin hash eşitliğini kullanıcıya rapor olarak gösterir.",
    timing: fixed(beats(8)),
    arrange: "parallel",
  });

  s2.transition({
    bond: "match_cut",
    via: kart,
    overlap: ms(0),
    because:
      "Eşleşme kesmesi: sahne 1'in kartındaki satır ile kapanış cümlesi aynı taban çizgisinde ve aynı yazı boyutunda durur; kesmede yalnız sözcükler değişir, göz yerinden kıpırdamaz.",
  });

  const kapanis = s2.layer(
    "kapanis",
    text({
      text: "Dokunmadığın kare değişmez.",
      style: line,
      color: ink,
      align: "center",
      x: px(960),
      y: px(620),
    }),
    { text_role: "read", timing: fill },
  );
  const imza = s2.layer(
    "imza",
    text({
      text: "aurmotion",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(460),
    }),
    { text_role: "read", timing: fill },
  );

  const kapanisIn = kapanis.enter({
    style: "reveal",
    curve: glide,
    duration: ms(480),
    because: "Kesmede kartın satırı kapanış cümlesine döner; aynı taban çizgisinde yalnız sözcükler yerleşir",
  });
  const imzaIn = imza.enter({
    style: "reveal",
    curve: calm,
    because: "Ad tek başına, sakin gelir ve filmi kapatır; sahnenin son vurgusu",
  });

  f.constraint(
    "kapanis_okunur",
    imzaIn.start.after(kapanisIn.end, ms(1600)),
    "Kapanış cümlesi okunmadan ad gelmez; 27 karakter ÷ 17 ≈ 1,6 s",
  );
  f.constraint(
    "imza_vurusta",
    imzaIn.start.snap("beat", ms(0)),
    "Ad vuruşun üstünde gelir",
  );
  f.constraint(
    "film_olcu_basinda_biter",
    s2.end.snap("bar", ms(0)),
    "Film ölçü başında, müzikal bir sonla biter",
  );

  // Kilitler
  f.lock("kapanis_metni", kapanis.propPath("text"), "Ürünün sözü; ajanlar değiştiremez");
  f.lock("imza_metni", imza.propPath("text"), "Ürünün adı; ajanlar değiştiremez");
});
