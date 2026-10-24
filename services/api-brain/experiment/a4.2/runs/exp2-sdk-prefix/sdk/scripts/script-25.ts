import { beats, fill, fixed, hug, ms, permille, px, script, text, grainGradient, iris } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f1ece2");
  const ink = f.color("color.ink", "#17150f");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const correction = f.color("color.correction", "#a02e1a");
  const palPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const palClose = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const [smooth, glide, exit, layout] = f.lib("spring.smooth", "ease.glide", "ease.exit", "ease.layout");
  const font = f.asset("font_display", {
    kind: "font",
    note: "Fraunces, değişken font (wght 100–900, opsz 9–144, SOFT, WONK); SIL Open Font License 1.1; lisans kaydı fonts/manifest.json, aile fraunces, commit 7ccdec3. Marka kitinin tek fontu; ilk kareden önce yüklenir, yedek aileye düşmez.",
  });
  const card = f.type("type.card", { font, size_px: 120, weight: 600, tracking_milli_em: -12, line_height_milli: 1040 });
  const code = f.type("type.code", { font, size_px: 44, weight: 440, tracking_milli_em: 15, line_height_milli: 1200 });
  const sig = f.type("type.signature", { font, size_px: 200, weight: 600, tracking_milli_em: -15, line_height_milli: 1000 });

  const STRIP = "045     046     047     048     049";
  const CODES = "3f9a    7c21    b04e    51d8    e6a3";

  const film = f.film({
    genre: "brand",
    narrative_contract:
      "Hareket tasarımcısı şeritteki tek bir kareyi işaret eder, aurmotion yalnızca o kareyi yeniden yazar, kapsam dışındaki her karenin kodu aynı kalır ve bu yan yana gösterilir.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 100000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // ── sh01: dünya ─────────────────────────────────────────────
  const s1 = film.shot("sh01_serit", {
    intent:
      "Dünyayı kurar: yatay akan film şeridi zamanın kendisidir, her karenin altında kısa bir mürekkep kodu durur; göz şeridin akışını izler, kodları o karenin parmak izi olarak okur.",
    product_truth:
      "aurmotion her kareyi ölçer ve her kareye içerik adresli bir parmak izi verir: karenin altındaki kod, o karenin render hash'idir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s1.layer("zemin_1", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const serit1 = s1.layer("serit", text({ text: STRIP, style: code, color: inkSoft, align: "center", x: px(1040), y: px(480) }), { text_role: "texture", timing: fill });
  const kodlar1 = s1.layer("kodlar", text({ text: CODES, style: code, color: inkSoft, align: "center", x: px(1040), y: px(560) }), { text_role: "texture", timing: fill });
  const seritIn = serit1.enter({ style: "reveal", curve: glide, duration: ms(780), because: "Şerit, zamanın kendisi, uzun yumuşak bir kuyrukla kâğıda yerleşir; dünyanın ilk öğesi" });
  const kodlarIn = kodlar1.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Her karenin parmak izi şeridin altına biner; şerit yerleşirken kod da aynı anda oturur" });
  serit1.keyframe("serit_akis_bas", { property: "x", value: px(1040), at: seritIn.end.plus(ms(0)) });
  serit1.keyframe("serit_akis_son", { property: "x", value: px(1000), at: s1.end.plus(ms(0)) });
  kodlar1.keyframe("kodlar_akis_bas", { property: "x", value: px(1040), at: kodlarIn.end.plus(ms(0)) });
  kodlar1.keyframe("kodlar_akis_son", { property: "x", value: px(1000), at: s1.end.plus(ms(0)) });
  f.constraint("kodlar_seritten_sonra", kodlarIn.start.after(seritIn.start, ms(300)), "Önce zaman görünür, sonra karelerin parmak izi; kod şeridin 300 ms ardından gelir");
  f.constraint("kodlar_seritle_oturur", kodlarIn.end.offset(seritIn.end, ms(0)), "Kod ve şerit aynı karede yerleşir; parmak izi karesinden ayrı durmaz");

  // ── sh02: işaret ────────────────────────────────────────────
  const s2 = film.shot("sh02_isaret", {
    intent:
      "Kullanıcının eylemi: tasarımcı şeritteki tek bir kareyi işaret eder; mürekkep bir halka yalnızca o kareyi çevreler, komşular dokunulmadan kalır.",
    product_truth:
      "aurmotion'da düzeltmenin kapsamı tek bir kareye kadar daraltılabilir: kullanıcı neyi değiştireceğini bir noktayı işaret ederek söyler.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s2.layer("zemin_2", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const serit2 = s2.layer("serit_2", text({ text: STRIP, style: code, color: inkSoft, align: "center", x: px(1000), y: px(480) }), { text_role: "texture", timing: fill });
  const kodlar2 = s2.layer("kodlar_2", text({ text: CODES, style: code, color: inkSoft, align: "center", x: px(1000), y: px(560) }), { text_role: "texture", timing: fill });
  s2.transition({ bond: "persistent_element", via: serit2, overlap: ms(0), because: "Şerit aynı konumda kesmeden geçer ve akışı yavaşlayarak durur; göz yeniden başlamaz" });
  serit2.keyframe("serit_yavaslar", { property: "x", value: px(1000), at: s2.start.plus(ms(0)) });
  serit2.keyframe("serit_durur", { property: "x", value: px(960), at: s2.start.plus(ms(1200)) });
  serit2.keyframe("serit_durgun", { property: "x", value: px(960), at: s2.end.plus(ms(0)) });
  kodlar2.keyframe("kodlar_yavaslar", { property: "x", value: px(1000), at: s2.start.plus(ms(0)) });
  kodlar2.keyframe("kodlar_durur", { property: "x", value: px(960), at: s2.start.plus(ms(1200)) });
  const isaret = s2.layer("isaret", iris({ x: px(960), y: px(500), end_size: px(260) }), { text_role: "none", timing: hug });
  isaret.motion("close", "exit", { curve: smooth, because: "Tasarımcı tek bir kareyi işaret eder; halka yalnızca 047'yi çevreler, gözü o tek noktaya verir" });
  f.constraint("isaret_durunca", isaret.start.after(s2.start, ms(900)), "Halka şerit durmak üzereyken gelir; akan bir şeyi değil duran bir kareyi işaret eder");
  f.constraint("isaret_kesmeden_once", isaret.end.before(s2.end, ms(600)), "Halka kesmeden en az 600 ms önce kapanır; göz kareyi kesmeden önce bulur");

  // ── sh03: düzeltme ──────────────────────────────────────────
  const s3 = film.shot("sh03_duzeltme", {
    intent:
      "Ürünün değişikliği: tek bir fırça darbesi yalnızca hedef kareyi yeniden yazar; fırça bittiğinde o karenin kodu, ve yalnızca o kod, yeni bir koda döner.",
    product_truth:
      "aurmotion bir düzeltmede yalnızca kapsamdaki kareyi yeniden render eder; hash'i değişen tek kare odur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s3.layer("zemin_3", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const kare3 = s3.layer("hedef_kare_3", text({ text: "047", style: code, color: ink, align: "center", x: px(960), y: px(380) }), { text_role: "texture", timing: fill });
  s3.transition({ bond: "camera_move", via: kare3, overlap: ms(0), because: "İşaretlenen kareye yavaş itiş; halkanın içindeki kare kesmede yerinde kalır" });
  const firca = s3.layer("firca", text({ text: "———", style: card, color: correction, align: "center", x: px(960), y: px(470) }), { text_role: "texture", timing: hug });
  const hedefKod = s3.layer("hedef_kod", text({ text: "c81f", style: code, color: correction, align: "center", x: px(960), y: px(560) }), { text_role: "texture", timing: fill });
  const kartDuzelir = s3.layer("kart_duzelir", text({ text: "Tek kare düzelir.", style: card, color: ink, align: "center", x: px(960), y: px(800) }), { text_role: "read", timing: fill });
  const fircaIn = firca.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Tek bir fırça darbesi yalnızca hedef karenin üstünden geçer; düzeltmenin kaynağı bir el" });
  const fircaOut = firca.exit({ style: "collapse_edges", into: hedefKod, curve: exit, duration: ms(270), because: "Fırça izi kenarlarından yeni koda toplanır; kırmızı tek noktada kalır" });
  const kodIn = hedefKod.enter({ style: "reveal", curve: layout, duration: ms(600), because: "Değişen tek yazı: hedef karenin kodu fırça bitince yeni koda döner" });
  const kartIn = kartDuzelir.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Kart eylemi söze çevirir; yeni kod yerleşirken altına oturur" });
  kartDuzelir.exit({ style: "accelerate_out", curve: exit, duration: ms(270), because: "Kart hızlanarak çıkar; kesme en hızlı karesine düşer" });
  f.constraint("firca_toplanir", fircaOut.start.offset(fircaIn.end, ms(0)), "Fırça biter bitmez izi koda toplanır; bekleme yok");
  f.constraint("kod_fircadan_sonra", kodIn.start.after(fircaOut.end, ms(0)), "Kod ancak fırça bittikten sonra değişir; neden önce gelir");
  f.constraint("kart_fircadan_sonra", kartIn.start.after(fircaIn.start, ms(700)), "Kart fırçadan 700 ms sonra gelir; hem plandaki 600 ms aralığı hem kartın okuma süresini korur");

  // ── sh04: kanıt ─────────────────────────────────────────────
  const s4 = film.shot("sh04_kanit", {
    intent:
      "Kanıt ve doruk: komşu karelerin önceki ve sonraki kodları yan yana durur; eşitlik işaretleri düzeltilen kareden dışarı doğru, uzaklığa göre birer birer yanar, harf bile oynamaz.",
    product_truth:
      "aurmotion kapsam dışındaki her karenin hash'inin bit bit aynı kaldığını kullanıcıya yan yana gösterir: değişmeyen kodlar, hash raporunun kendisidir.",
    timing: fixed(beats(6)),
    arrange: "parallel",
  });
  s4.layer("zemin_4", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const once = s4.layer("kodlar_once", text({ text: CODES, style: code, color: inkSoft, align: "center", x: px(960), y: px(420) }), { text_role: "read", timing: fill });
  const sonra = s4.layer("kodlar_sonra", text({ text: "3f9a    7c21    c81f    51d8    e6a3", style: code, color: inkSoft, align: "center", x: px(960), y: px(580) }), { text_role: "read", timing: fill });
  s4.transition({ bond: "camera_move", via: sonra, overlap: ms(0), because: "Hedef kare merkezde kalarak kamera geri çekilir ve şeridin bütününü açar" });
  const esitlik = s4.layer("esitlik", text({ text: "=       =               =       =", style: code, color: ink, align: "center", x: px(960), y: px(500) }), { text_role: "read", timing: fill });
  const kartAyni = s4.layer("kart_ayni", text({ text: "Gerisi bit bit aynı.", style: card, color: ink, align: "center", x: px(960), y: px(820) }), { text_role: "read", timing: fill });
  const onceIn = once.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Düzeltmeden önceki kodlar: karşılaştırmanın ilk sırası" });
  const sonraIn = sonra.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Düzeltmeden sonraki kodlar öncekilerin altına gelir; yalnızca ortadaki farklıdır" });
  const esitIn = esitlik.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Eşitlik işaretleri iki sıra arasında yanar; değişmeyen kodlar hash raporunun kendisidir" });
  const kartAyniIn = kartAyni.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Kart kanıtı söze çevirir; doruk anının tek sözü" });
  kartAyni.exit({ style: "accelerate_out", curve: exit, duration: ms(270), because: "Kart hızlanarak çıkar; imzaya yer açar, kesme en hızlı karede" });
  f.constraint("sonra_onceden_sonra", sonraIn.start.after(onceIn.start, ms(300)), "Önce eski kodlar, 300 ms sonra yenileri; karşılaştırma sırayla okunur");
  f.constraint("esitlik_sonradan_sonra", esitIn.start.after(sonraIn.start, ms(300)), "Eşitlik ancak iki sıra göründükten sonra yanar");
  f.constraint("kart_ayni_esitlikten_sonra", kartAyniIn.start.after(esitIn.start, ms(1300)), "Kart eşitlikten bir vuruş (600 ms) daha geç gelir; kanıt önce kendi başına okunur, sonra söz");

  // ── sh05: imza ──────────────────────────────────────────────
  const s5 = film.shot("sh05_imza", {
    intent:
      "Kapanış: düzeltilen tek kare imzaya dönüşür; vaadin sahibi, değişen tek noktadan doğan ad olarak en az üç saniye ekranda kalır.",
    product_truth:
      "aurmotion'ın imzası, kapsamı tek kareye daralan düzeltmenin kendisinden doğar: ad, hash'i değişen tek kareden büyür.",
    timing: fixed(beats(10)),
    arrange: "parallel",
  });
  s5.layer("zemin_5", grainGradient({ palette: palClose, grain: permille(300), flow: permille(30) }), { text_role: "none", timing: fill });
  const kodlarSon = s5.layer("kodlar_son", text({ text: "3f9a    7c21            51d8    e6a3", style: code, color: inkSoft, align: "center", x: px(960), y: px(580) }), { text_role: "texture", timing: hug });
  const hedefKare = s5.layer("hedef_kare", text({ text: "c81f", style: code, color: correction, align: "center", x: px(960), y: px(580) }), { text_role: "texture", timing: hug });
  s5.transition({ bond: "persistent_element", via: hedefKare, overlap: ms(0), because: "Düzeltilen kare merkezde kalır, şerit onun etrafında söner ve imza o karenin biçiminden büyür" });
  const imza = s5.layer("imza", text({ text: "aurmotion", style: sig, color: ink, align: "center", x: px(960), y: px(560) }), { text_role: "read", timing: fill });
  const sonOut = kodlarSon.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Kapsam dışı kodlar düzeltilen karenin etrafında söner; odak tek noktada kalır" });
  const kareOut = hedefKare.exit({ style: "collapse_edges", into: imza, curve: exit, duration: ms(400), because: "Düzeltilen kare kenarlarından imzaya toplanır; ad değişen noktadan doğar" });
  const imzaIn = imza.enter({ style: "bridge_from", source: hedefKare, curve: glide, duration: ms(700), because: "İmza düzeltilen karenin dikdörtgen biçiminden büyür; markanın imza geçişi" });
  const altSatir = s5.layer("alt_satir", text({ text: "Kanıtı gör", style: code, color: ink, align: "center", x: px(960), y: px(720) }), { text_role: "read", timing: fill });
  const altSatirIn = altSatir.enter({ style: "reveal", curve: glide, duration: ms(480), because: "İmzanın altındaki küçük satır, ad yerine oturduktan sonra gelir; önce ad, sonra davet" });
  f.constraint("alt_satir_imzadan_sonra", altSatirIn.start.after(imzaIn.end, ms(0)), "Kullanıcının isteği: satır, imza oturduktan sonra girer");
  imza.keyframe("imza_suzul_bas", { property: "y", value: px(560), at: imzaIn.end.plus(ms(0)) });
  imza.keyframe("imza_suzul_son", { property: "y", value: px(552), at: s5.end.plus(ms(0)) });
  f.constraint("kodlar_once_soner", sonOut.start.offset(s5.start, ms(0)), "Şerit kesmede sönmeye başlar; kamera ve iz kesmede durmaz");
  f.constraint("imza_kareden_sonra", imzaIn.start.after(kareOut.start, ms(300)), "İmza, kare toplanmaya başladıktan 300 ms sonra ondan büyür");
});
