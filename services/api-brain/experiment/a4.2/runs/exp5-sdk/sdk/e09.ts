import { beats, fill, fixed, grainGradient, hug, mark, ms, permille, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f1ece2");
  const ink = f.color("color.ink", "#17150f");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const correction = f.color("color.correction", "#a02e1a");
  const palPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const palClose = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const [glide, exit, layout] = f.lib("ease.glide", "ease.exit", "ease.layout");

  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Fraunces, değişken font (wght 100–900, opsz 9–144, SOFT, WONK); SIL Open Font License 1.1; lisans kaydı fonts/manifest.json, aile fraunces, commit 7ccdec3. Marka kitinin tek fontu; ilk kareden önce yüklenir, yedek aileye düşmez.",
  });
  const seritShape = f.asset("serit_sekli", {
    kind: "vector",
    note: "Film şeridi motifi (yatay kare dizisi, mürekkep çizgi); sanat yönetmeninden istenir, ajan çizmez.",
  });
  const halkaShape = f.asset("halka_sekli", {
    kind: "vector",
    note: "Mürekkep halka motifi, tek kareyi çevreler; sanat yönetmeninden istenir, ajan çizmez.",
  });
  const kareShape = f.asset("kare_sekli", {
    kind: "vector",
    note: "Tek kare motifi (düzeltilen kare, dikdörtgen çerçeve); sanat yönetmeninden istenir, ajan çizmez.",
  });
  const fircaShape = f.asset("firca_sekli", {
    kind: "vector",
    note: "Fırça darbesi motifi, tek kare içinde; sanat yönetmeninden istenir, ajan çizmez.",
  });

  const card = f.type("type.card", {
    font: fontDisplay,
    size_px: 120,
    weight: 600,
    tracking_milli_em: -12,
    line_height_milli: 1040,
  });
  const code = f.type("type.code", {
    font: fontDisplay,
    size_px: 44,
    weight: 440,
    tracking_milli_em: 15,
    line_height_milli: 1200,
  });
  const signature = f.type("type.signature", {
    font: fontDisplay,
    size_px: 200,
    weight: 600,
    tracking_milli_em: -15,
    line_height_milli: 1000,
  });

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

  const kodSatiri = "a3f9   7c21   e04b   91d2   5bb8";

  // ── sh01 ──
  const s1 = film.shot("sh01_serit", {
    intent:
      "Dünyayı kurar: yatay akan film şeridi zamanın kendisidir, her karenin altında kısa bir mürekkep kodu durur; göz şeridin akışını izler, kodları o karenin parmak izi olarak okur.",
    product_truth:
      "aurmotion her kareyi ölçer ve her kareye içerik adresli bir parmak izi verir: karenin altındaki kod, o karenin render hash'idir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s1.layer("zemin_sh01", grainGradient({ palette: palPaper, grain: permille(180), flow: permille(30) }), {
    text_role: "none",
    timing: fill,
  });
  const serit1 = s1.layer(
    "serit",
    mark({ shape: seritShape, color: ink, size: px(1800), scale: permille(1000), x: px(960), y: px(440) }),
    { text_role: "none", timing: fill },
  );
  const kodlar = s1.layer(
    "kodlar",
    text({ text: kodSatiri, style: code, color: inkSoft, align: "center", x: px(935), y: px(600) }),
    { text_role: "texture", timing: fill },
  );
  serit1.keyframe("serit_x_a", { property: "x", value: px(960), at: s1.start.plus(ms(0)) });
  serit1.keyframe("serit_x_b", { property: "x", value: px(760), at: s1.end.plus(ms(0)) });
  const kodlarIn = kodlar.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Kodlar şerit akmaya başladıktan sonra belirir: önce zaman, sonra her karenin parmak izi",
  });
  kodlar.keyframe("kodlar_x_a", { property: "x", value: px(935), at: kodlarIn.start.plus(ms(0)) });
  kodlar.keyframe("kodlar_x_b", { property: "x", value: px(760), at: s1.end.plus(ms(0)) });
  f.constraint(
    "kodlar_seritten_sonra",
    kodlarIn.start.offset(s1.start, ms(300)),
    "Kodlar şeridin akışından 300 ms sonra gelir; göz önce şeridi, sonra kodu okur",
  );

  // ── sh02 ──
  const s2 = film.shot("sh02_isaret", {
    intent:
      "Kullanıcının eylemi: tasarımcı şeritteki tek bir kareyi işaret eder; mürekkep bir halka yalnızca o kareyi çevreler, komşular dokunulmadan kalır.",
    product_truth:
      "aurmotion'da düzeltmenin kapsamı tek bir kareye kadar daraltılabilir: kullanıcı neyi değiştireceğini bir noktayı işaret ederek söyler.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s2.layer("zemin_sh02", grainGradient({ palette: palPaper, grain: permille(180), flow: permille(30) }), {
    text_role: "none",
    timing: fill,
  });
  const serit2 = s2.layer(
    "serit_sh02",
    mark({ shape: seritShape, color: ink, size: px(1800), scale: permille(1000), x: px(760), y: px(440) }),
    { text_role: "none", timing: fill },
  );
  const kodlarDuran = s2.layer(
    "kodlar_duran",
    text({ text: kodSatiri, style: code, color: inkSoft, align: "center", x: px(760), y: px(600) }),
    { text_role: "texture", timing: fill },
  );
  const isaret = s2.layer(
    "isaret",
    mark({ shape: halkaShape, color: correction, size: px(260), scale: permille(1), x: px(960), y: px(440) }),
    { text_role: "none", timing: fill },
  );
  serit2.keyframe("serit2_x_a", { property: "x", value: px(760), at: s2.start.plus(ms(0)) });
  serit2.keyframe("serit2_x_b", { property: "x", value: px(720), at: s2.start.plus(ms(600)) });
  serit2.keyframe("serit2_x_c", { property: "x", value: px(710), at: s2.start.plus(ms(900)) });
  serit2.keyframe("serit2_x_d", { property: "x", value: px(710), at: s2.end.plus(ms(0)) });
  kodlarDuran.keyframe("kodlar2_x_a", { property: "x", value: px(760), at: s2.start.plus(ms(0)) });
  kodlarDuran.keyframe("kodlar2_x_b", { property: "x", value: px(720), at: s2.start.plus(ms(600)) });
  kodlarDuran.keyframe("kodlar2_x_c", { property: "x", value: px(710), at: s2.start.plus(ms(900)) });
  isaret.keyframe("isaret_a", { property: "scale", value: permille(1), at: s2.start.plus(ms(900)) });
  isaret.keyframe("isaret_b", { property: "scale", value: permille(1000), at: s2.start.plus(ms(1500)) });
  s2.transition({
    bond: "persistent_element",
    via: serit2,
    overlap: ms(0),
    because: "Şerit aynı konumda kesmeden geçer ve yavaşlayarak durur; göz yeniden başlamaz",
  });

  // ── sh03 ──
  const s3 = film.shot("sh03_duzeltme", {
    intent:
      "Ürünün değişikliği: tek bir fırça darbesi yalnızca hedef kareyi yeniden yazar; fırça bittiğinde o karenin kodu, ve yalnızca o kod, yeni bir koda döner.",
    product_truth:
      "aurmotion bir düzeltmede yalnızca kapsamdaki kareyi yeniden render eder; hash'i değişen tek kare odur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s3.layer("zemin_sh03", grainGradient({ palette: palPaper, grain: permille(180), flow: permille(30) }), {
    text_role: "none",
    timing: fill,
  });
  const hedefKare3 = s3.layer(
    "hedef_kare_sh03",
    mark({ shape: kareShape, color: ink, size: px(360), scale: permille(1000), x: px(960), y: px(440) }),
    { text_role: "none", timing: fill },
  );
  const firca = s3.layer(
    "firca",
    mark({ shape: fircaShape, color: correction, size: px(300), scale: permille(1), x: px(960), y: px(440) }),
    { text_role: "none", timing: fill },
  );
  const hedefKod = s3.layer(
    "hedef_kod",
    text({ text: "c7a2", style: code, color: correction, align: "center", x: px(960), y: px(680) }),
    { text_role: "texture", timing: fill },
  );
  const kartDuzelir = s3.layer(
    "kart_duzelir",
    text({ text: "Tek kare düzelir.", style: card, color: ink, align: "center", x: px(960), y: px(900) }),
    { text_role: "read", timing: fill },
  );
  hedefKare3.keyframe("itis_a", { property: "scale", value: permille(1000), at: s3.start.plus(ms(0)) });
  hedefKare3.keyframe("itis_b", { property: "scale", value: permille(1040), at: s3.end.plus(ms(0)) });
  firca.keyframe("firca_a", { property: "scale", value: permille(1), at: s3.start.plus(ms(0)) });
  firca.keyframe("firca_b", { property: "scale", value: permille(1000), at: s3.start.plus(ms(400)) });
  const hedefKodIn = hedefKod.enter({
    style: "reveal",
    curve: layout,
    duration: ms(600),
    because: "Fırça bitince yalnızca bu karenin kodu yenisine döner; değişen tek yazı, ease.layout ortasında yer değiştirir",
  });
  const kartIn = kartDuzelir.enter({
    style: "reveal",
    curve: glide,
    duration: ms(420),
    because: "Kart, fırçanın yaptığını tek cümleyle adlandırır; yeni kod yerleşirken oturur",
  });
  kartDuzelir.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(270),
    because: "Kart okunduktan sonra hızlanarak çıkar; kesme en hızlı karede, geri çekiliş başlar",
  });
  f.constraint(
    "kod_fircadan_sonra",
    hedefKodIn.start.offset(s3.start, ms(400)),
    "Kod ancak fırça bittiğinde (sahnenin 400. ms'si) değişir: sebep önce, sonuç sonra",
  );
  f.constraint(
    "kart_fircadan_sonra",
    kartIn.start.offset(s3.start, ms(600)),
    "Kart fırçanın başlangıcından 600 ms sonra gelir; göz önce düzeltmeyi görür, sonra okur",
  );
  f.constraint(
    "duzeltme_olcu_basinda",
    s3.start.snap("bar", ms(0)),
    "Düzeltme anı tek ve kesin bir vuruştur; fırça ölçü başında başlar",
  );
  s3.transition({
    bond: "camera_move",
    via: hedefKare3,
    overlap: ms(0),
    because: "İşaretlenen kareye yavaş itiş; göz aynı kareye kilitli kalır",
  });

  // ── sh04 ──
  const s4 = film.shot("sh04_kanit", {
    intent:
      "Kanıt ve doruk: komşu karelerin önceki ve sonraki kodları yan yana durur; eşitlik işaretleri düzeltilen kareden dışarı doğru, uzaklığa göre birer birer yanar, harf bile oynamaz.",
    product_truth:
      "aurmotion kapsam dışındaki her karenin hash'inin bit bit aynı kaldığını kullanıcıya yan yana gösterir: değişmeyen kodlar, hash raporunun kendisidir.",
    timing: fixed(beats(6)),
    arrange: "parallel",
  });
  s4.layer("zemin_sh04", grainGradient({ palette: palPaper, grain: permille(180), flow: permille(30) }), {
    text_role: "none",
    timing: fill,
  });
  const kodlarOnce = s4.layer(
    "kodlar_once",
    text({ text: kodSatiri, style: code, color: ink, align: "center", x: px(960), y: px(480) }),
    { text_role: "read", timing: fill },
  );
  const esitlik = s4.layer(
    "esitlik",
    text({ text: "=      =               =      =", style: code, color: ink, align: "center", x: px(960), y: px(570) }),
    { text_role: "read", timing: fill },
  );
  const kodlarSonra = s4.layer(
    "kodlar_sonra",
    text({ text: "a3f9   7c21   c7a2   91d2   5bb8", style: code, color: ink, align: "center", x: px(960), y: px(660) }),
    { text_role: "read", timing: fill },
  );
  const kartAyni = s4.layer(
    "kart_ayni",
    text({ text: "Gerisi bit bit aynı.", style: card, color: ink, align: "center", x: px(960), y: px(900) }),
    { text_role: "read", timing: fill },
  );
  const onceIn = kodlarOnce.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Geri çekilişle önceki kodlar açılır: düzeltmeden önceki parmak izleri",
  });
  const sonraIn = kodlarSonra.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Sonraki kodlar öncekilerin yanına oturur; yan yana okunur",
  });
  const esitlikIn = esitlik.enter({
    style: "reveal",
    curve: glide,
    duration: ms(480),
    because: "Eşitlik işaretleri iki satırı bağlar: kapsam dışındaki kodlar aynıdır",
  });
  const kartAyniIn = kartAyni.enter({
    style: "reveal",
    curve: glide,
    duration: ms(500),
    because: "Kart kanıtın sonucunu söyler; eşitlikler göründükten sonra oturur; daha uzun cümleye okuma süresi kalsın diye 500 ms'de yerleşir",
  });
  kartAyni.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Kart hızlanarak çıkar; kesme en hızlı karede, imza tek kareden açılır",
  });
  f.constraint("sonra_onceden_sonra", sonraIn.start.offset(onceIn.start, ms(300)), "Önce eski kod, sonra yeni kod: karşılaştırmanın sırası");
  f.constraint("esitlik_sonradan_sonra", esitlikIn.start.offset(sonraIn.start, ms(300)), "Eşitlik ancak iki satır da göründüğünde yanar");
  f.constraint("kart_esitlikten_sonra", kartAyniIn.start.offset(esitlikIn.start, ms(1200)), "Kart, eşitliklerden bir vuruş (600 ms) daha geç girer; kullanıcı istedi: kanıt önce, söz sonra");
  s4.transition({
    bond: "camera_move",
    via: kodlarOnce,
    overlap: ms(0),
    because: "Hedef kare merkezde kalarak kamera geri çekilir ve şeridin bütününü açar",
  });

  // ── sh05 ──
  const s5 = film.shot("sh05_imza", {
    intent:
      "Kapanış: düzeltilen tek kare imzaya dönüşür; vaadin sahibi, değişen tek noktadan doğan ad olarak en az üç saniye ekranda kalır.",
    product_truth:
      "aurmotion'ın imzası, kapsamı tek kareye daralan düzeltmenin kendisinden doğar: ad, hash'i değişen tek kareden büyür.",
    timing: fixed(beats(10)),
    arrange: "parallel",
  });
  s5.layer("zemin_sh05", grainGradient({ palette: palClose, grain: permille(180), flow: permille(20) }), {
    text_role: "none",
    timing: fill,
  });
  const hedefKare5 = s5.layer(
    "hedef_kare",
    mark({ shape: kareShape, color: ink, size: px(360), scale: permille(1000), x: px(960), y: px(540) }),
    { text_role: "none", timing: fill },
  );
  const imza = s5.layer(
    "imza",
    text({ text: "aurmotion", style: signature, color: ink, align: "center", x: px(960), y: px(540) }),
    { text_role: "read", timing: fill },
  );
  hedefKare5.keyframe("kare_a", { property: "scale", value: permille(1000), at: s5.start.plus(ms(0)) });
  const imzaIn = imza.enter({
    style: "bridge_from",
    source: hedefKare5,
    curve: glide,
    duration: ms(700),
    because: "İmza düzeltilen karenin dikdörtgen biçiminden büyür: ad, değişen tek noktadan doğar; kullanıcı istedi: süzülme eğrisiyle 700 ms'de oturur",
  });
  hedefKare5.keyframe("kare_b", { property: "scale", value: permille(1), at: imzaIn.end.plus(ms(0)) });
  imza.keyframe("imza_y", { property: "y", value: px(534), at: s5.end.plus(ms(0)) });
  const kanitSatiri = s5.layer(
    "kanit_satiri",
    text({ text: "Kanıtı gör", style: code, color: ink, align: "center", x: px(960), y: px(690) }),
    { text_role: "read", timing: fill },
  );
  const kanitSatiriIn = kanitSatiri.enter({
    style: "reveal",
    curve: glide,
    duration: ms(480),
    because: "Küçük satır imzanın altına, imza oturduktan sonra yerleşir; kullanıcı istedi: önce ad, sonra davet",
  });
  f.constraint(
    "kanit_satiri_imzadan_sonra",
    kanitSatiriIn.start.offset(imzaIn.end, ms(300)),
    "Kullanıcı istedi: satır imza oturduktan sonra girer; arada 300 ms nefes",
  );
  f.constraint(
    "imza_nefesten_sonra",
    imzaIn.start.offset(s5.start, ms(300)),
    "İmzadan önce 300 ms nefes: kare bir an yalnız kalır, sonra ad açılır",
  );
  s5.transition({
    bond: "match_cut",
    via: hedefKare5,
    overlap: ms(0),
    because: "Kullanıcı istedi: kanıttan imzaya eşleşme kesmesi; düzeltilen kare aynı biçim ve konumda kesmenin iki yanını eşler, imza o karenin biçiminden büyür",

  });
});
