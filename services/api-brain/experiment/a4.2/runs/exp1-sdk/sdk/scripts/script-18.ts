import { beats, fill, fixed, hug, ms, px, permille, script, text, mark, grainGradient } from "@atelier/sdk";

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
  const seritSekil = f.asset("serit_sekil", { kind: "vector", note: "Film şeridi vektörü, marka kitinden istenir; çizilmez." });
  const kareSekil = f.asset("kare_sekil", { kind: "vector", note: "Şeridin tek karesi, marka kitinden istenir; çizilmez." });
  const halkaSekil = f.asset("halka_sekil", { kind: "vector", note: "Mürekkep halka, marka kitinden istenir; çizilmez." });
  const fircaSekil = f.asset("firca_sekil", { kind: "vector", note: "Tek fırça darbesi, marka kitinden istenir; çizilmez." });

  const tCard = f.type("type.card", { font: fontDisplay, size_px: 120, weight: 600, tracking_milli_em: -12, line_height_milli: 1040 });
  const tCode = f.type("type.code", { font: fontDisplay, size_px: 44, weight: 440, tracking_milli_em: 15, line_height_milli: 1200 });
  const tSig = f.type("type.signature", { font: fontDisplay, size_px: 200, weight: 600, tracking_milli_em: -15, line_height_milli: 1000 });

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

  // ---------- sh01 ----------
  const s1 = film.shot("sh01_serit", {
    intent:
      "Dünyayı kurar: yatay akan film şeridi zamanın kendisidir, her karenin altında kısa bir mürekkep kodu durur; göz şeridin akışını izler, kodları o karenin parmak izi olarak okur.",
    product_truth:
      "aurmotion her kareyi ölçer ve her kareye içerik adresli bir parmak izi verir: karenin altındaki kod, o karenin render hash'idir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s1.layer("zemin1", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(60) }), { text_role: "none", timing: fill });
  const serit1 = s1.layer("serit", mark({ shape: seritSekil, color: ink, size: px(2400), scale: permille(1000), x: px(1080), y: px(470) }), { text_role: "none", timing: fill });
  const kodlar1 = s1.layer(
    "kodlar",
    text({ text: "2d47   7f3a   c91e   04bd   e6d2   5a80   93cf", style: tCode, color: inkSoft, align: "center", x: px(1050), y: px(700) }),
    { text_role: "texture", timing: fill },
  );
  serit1.keyframe("serit_akis_bas", { property: "x", value: px(1080), at: s1.start.plus(ms(0)) });
  serit1.keyframe("serit_akis_son", { property: "x", value: px(840), at: s1.end.plus(ms(0)) });
  const kodlarIn = kodlar1.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Kodlar karelerin altında belirir; şeridin parmak izi olarak sessiz doku" });
  f.constraint("kodlar_seritten_sonra", kodlarIn.start.offset(s1.start, ms(300)), "Önce zaman akar, 300 ms sonra parmak izleri belirir");
  kodlar1.keyframe("kodlar_akis_bas", { property: "x", value: px(1050), at: kodlarIn.start.plus(ms(0)) });
  kodlar1.keyframe("kodlar_akis_son", { property: "x", value: px(840), at: s1.end.plus(ms(0)) });

  // ---------- sh02 ----------
  const s2 = film.shot("sh02_isaret", {
    intent:
      "Kullanıcının eylemi: tasarımcı şeritteki tek bir kareyi işaret eder; mürekkep bir halka yalnızca o kareyi çevreler, komşular dokunulmadan kalır.",
    product_truth:
      "aurmotion'da düzeltmenin kapsamı tek bir kareye kadar daraltılabilir: kullanıcı neyi değiştireceğini bir noktayı işaret ederek söyler.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s2.layer("zemin2", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(60) }), { text_role: "none", timing: fill });
  const serit2 = s2.layer("serit_durus", mark({ shape: seritSekil, color: ink, size: px(2400), scale: permille(1000), x: px(840), y: px(470) }), { text_role: "none", timing: fill });
  const kodlar2 = s2.layer(
    "kodlar_durus",
    text({ text: "2d47   7f3a   c91e   04bd   e6d2   5a80   93cf", style: tCode, color: inkSoft, align: "center", x: px(840), y: px(700) }),
    { text_role: "texture", timing: fill },
  );
  serit2.keyframe("serit_yavas_bas", { property: "x", value: px(840), at: s2.start.plus(ms(0)) });
  serit2.keyframe("serit_durur", { property: "x", value: px(720), at: s2.start.plus(ms(1200)) });
  serit2.keyframe("serit_bekler", { property: "x", value: px(720), at: s2.end.plus(ms(0)) });
  kodlar2.keyframe("kodlar_yavas_bas", { property: "x", value: px(840), at: s2.start.plus(ms(0)) });
  kodlar2.keyframe("kodlar_durur", { property: "x", value: px(720), at: s2.start.plus(ms(1200)) });
  const isaret = s2.layer("isaret", mark({ shape: halkaSekil, color: correction, size: px(300), scale: permille(1), x: px(960), y: px(470) }), { text_role: "none", timing: fixed(ms(600)) });
  f.constraint("isaret_durunca", isaret.start.offset(s2.start, ms(1200)), "Halka şerit durduğu anda başlar; kesmeden 600 ms önce tamamlanır");
  isaret.keyframe("halka_bas", { property: "scale", value: permille(1), at: isaret.start.plus(ms(0)) });
  isaret.keyframe("halka_kapanir", { property: "scale", value: permille(1000), at: isaret.start.plus(ms(500)) });
  s2.transition({
    bond: "persistent_element",
    via: serit2,
    overlap: ms(0),
    because: "Kalıcı öğe: serit aynı konumda kesmeden geçer, akışı yavaşlayarak durur; kamera kesmede durmaz.",
  });

  // ---------- sh03 ----------
  const s3 = film.shot("sh03_duzeltme", {
    intent:
      "Ürünün değişikliği: tek bir fırça darbesi yalnızca hedef kareyi yeniden yazar; fırça bittiğinde o karenin kodu, ve yalnızca o kod, yeni bir koda döner.",
    product_truth:
      "aurmotion bir düzeltmede yalnızca kapsamdaki kareyi yeniden render eder; hash'i değişen tek kare odur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s3.layer("zemin3", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(40) }), { text_role: "none", timing: fill });
  const hedef3 = s3.layer("hedef_kare_itis", mark({ shape: kareSekil, color: ink, size: px(280), scale: permille(1000), x: px(960), y: px(440) }), { text_role: "none", timing: fill });
  hedef3.keyframe("itis_bas", { property: "scale", value: permille(1000), at: s3.start.plus(ms(0)) });
  hedef3.keyframe("itis_son", { property: "scale", value: permille(1040), at: s3.end.plus(ms(0)) });
  const firca = s3.layer("firca", mark({ shape: fircaSekil, color: correction, size: px(240), scale: permille(1), x: px(960), y: px(440) }), { text_role: "none", timing: fixed(ms(450)) });
  f.constraint("firca_bas", firca.start.offset(s3.start, ms(0)), "Fırça çekimin ilk karesinde başlar; düzeltme itişin içinde olur");
  firca.keyframe("firca_bas", { property: "scale", value: permille(1), at: firca.start.plus(ms(0)) });
  firca.keyframe("firca_son", { property: "scale", value: permille(1000), at: firca.end.plus(ms(0)) });
  const hedefKod = s3.layer("hedef_kod", text({ text: "b8e1", style: tCode, color: correction, align: "center", x: px(960), y: px(640) }), { text_role: "texture", timing: fill });
  const hedefKodIn = hedefKod.enter({ style: "reveal", curve: layout, duration: ms(630), because: "Fırça biter bitmez yalnızca bu karenin kodu yenisine döner; değişen tek yazı" });
  f.constraint("kod_fircadan_sonra", hedefKodIn.start.offset(firca.end, ms(0)), "Yeni kod fırçanın bittiği karede başlar: neden, sonra sonuç");
  const kart1 = s3.layer("kart_duzelir", text({ text: "Tek kare düzelir.", style: tCard, color: ink, align: "center", x: px(960), y: px(880) }), { text_role: "read", timing: fill });
  const kart1In = kart1.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kart fırçanın arkasından yerleşir ve olanı adlandırır" });
  kart1.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Kart hızlanarak çıkar; kesme en hızlı karesine düşer" });
  f.constraint("kart_fircadan_sonra", kart1In.start.offset(firca.start, ms(600)), "Kart fırçanın başlangıcından 600 ms sonra gelir; göz önce fırçayı görür");
  s3.transition({
    bond: "camera_move",
    via: hedef3,
    overlap: ms(0),
    because: "Kamera hareketi: işaretlenen kareye yavaş itiş; isaret halkası hedef_kare ile birlikte taşınır.",
  });

  // ---------- sh04 ----------
  const s4 = film.shot("sh04_kanit", {
    intent:
      "Kanıt ve doruk: komşu karelerin önceki ve sonraki kodları yan yana durur; eşitlik işaretleri düzeltilen kareden dışarı doğru, uzaklığa göre birer birer yanar, harf bile oynamaz.",
    product_truth:
      "aurmotion kapsam dışındaki her karenin hash'inin bit bit aynı kaldığını kullanıcıya yan yana gösterir: değişmeyen kodlar, hash raporunun kendisidir.",
    timing: fixed(beats(6)),
    arrange: "parallel",
  });
  s4.layer("zemin4", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(40) }), { text_role: "none", timing: fill });
  const once = s4.layer("kodlar_once", text({ text: "7f3a   c91e   04bd   e6d2   5a80", style: tCode, color: inkSoft, align: "center", x: px(960), y: px(360) }), { text_role: "read", timing: fill });
  const sonra = s4.layer("kodlar_sonra", text({ text: "7f3a   c91e   b8e1   e6d2   5a80", style: tCode, color: ink, align: "center", x: px(960), y: px(600) }), { text_role: "read", timing: fill });
  const onceIn = once.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Düzeltmeden önceki kodlar: karşılaştırmanın ilk sırası" });
  const sonraIn = sonra.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Düzeltmeden sonraki kodlar ilk sıranın altına oturur; yan yana okunur" });
  f.constraint("sonra_onceden_sonra", sonraIn.start.offset(onceIn.start, ms(300)), "İkinci sıra ilkinin 300 ms arkasından gelir");
  const eq1l = s4.layer("esitlik", text({ text: "=", style: tCode, color: ink, align: "center", x: px(745), y: px(480) }), { text_role: "read", timing: fill });
  const eq1r = s4.layer("esitlik_sag1", text({ text: "=", style: tCode, color: ink, align: "center", x: px(1175), y: px(480) }), { text_role: "read", timing: fill });
  const eq2l = s4.layer("esitlik_sol2", text({ text: "=", style: tCode, color: ink, align: "center", x: px(530), y: px(480) }), { text_role: "read", timing: fill });
  const eq2r = s4.layer("esitlik_sag2", text({ text: "=", style: tCode, color: ink, align: "center", x: px(1390), y: px(480) }), { text_role: "read", timing: fill });
  const eq1lIn = eq1l.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Düzeltilen kareye en yakın komşunun kodu aynı: eşitlik önce burada yanar" });
  const eq1rIn = eq1r.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Öbür yandaki en yakın komşu, aynı uzaklık, aynı an" });
  const eq2lIn = eq2l.enter({ style: "reveal", curve: glide, duration: ms(400), because: "İki kare uzaktaki komşu: eşitlik dışarı doğru yayılır" });
  const eq2rIn = eq2r.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Öbür yandaki iki kare uzaklık; dalga simetrik ilerler" });
  f.constraint("esitlik_sonradan_sonra", eq1lIn.start.offset(sonraIn.start, ms(300)), "Eşitlik iki sıra da görününce yanar");
  f.constraint("esitlik_simetrik", eq1rIn.start.offset(eq1lIn.start, ms(0)), "Aynı uzaklık aynı anda yanar");
  f.constraint("esitlik_uzaklik2", eq2lIn.start.offset(eq1lIn.start, ms(130)), "Adım uzaklıktan türer: 130·log2(uzaklık) ms");
  f.constraint("esitlik_uzaklik2_simetrik", eq2rIn.start.offset(eq2lIn.start, ms(0)), "Aynı uzaklık aynı anda yanar");
  const kart2 = s4.layer("kart_ayni", text({ text: "Gerisi bit bit aynı.", style: tCard, color: ink, align: "center", x: px(960), y: px(860) }), { text_role: "read", timing: fill });
  const kart2In = kart2.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kart kanıttan sonra vaadi söyler; göz önce eşitliği görür" });
  kart2.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Kart hızlanarak çıkar; imzaya yer açar, kesme en hızlı karede" });
  f.constraint("kart_ayni_sonra", kart2In.start.offset(eq1lIn.start, ms(1200)), "Kart eşitlikten bir vuruş daha geç, 1200 ms sonra gelir: kullanıcı kartın bir vuruş (600 ms) daha geç girmesini istedi");
  s4.transition({
    bond: "camera_move",
    via: once,
    overlap: ms(0),
    because: "Kamera hareketi: hedef_kare merkezde kalarak kamera geri çekilir ve şeridin bütününü açar.",
  });

  // ---------- sh05 ----------
  const s5 = film.shot("sh05_imza", {
    intent:
      "Kapanış: düzeltilen tek kare imzaya dönüşür; vaadin sahibi, değişen tek noktadan doğan ad olarak en az üç saniye ekranda kalır.",
    product_truth:
      "aurmotion'ın imzası, kapsamı tek kareye daralan düzeltmenin kendisinden doğar: ad, hash'i değişen tek kareden büyür.",
    timing: fixed(beats(10)),
    arrange: "parallel",
  });
  s5.layer("zemin5", grainGradient({ palette: palClose, grain: permille(350), flow: permille(30) }), { text_role: "none", timing: fill });
  const hedef5 = s5.layer("hedef_kare", mark({ shape: kareSekil, color: ink, size: px(280), scale: permille(1040), x: px(960), y: px(540) }), { text_role: "none", timing: fill });
  hedef5.keyframe("kare_yerinde", { property: "scale", value: permille(1040), at: s5.start.plus(ms(0)) });
  const imza = s5.layer("imza", text({ text: "aurmotion", style: tSig, color: ink, align: "center", x: px(960), y: px(540) }), { text_role: "read", timing: fill });
  const imzaIn = imza.enter({ style: "bridge_from", source: hedef5, curve: glide, duration: ms(700), because: "Ad düzeltilen karenin dikdörtgen biçiminden büyür: imza değişen tek noktadan doğar" });
  f.constraint("imza_kareden_sonra", imzaIn.start.offset(s5.start, ms(300)), "Kare önce yerini alır, 300 ms nefesten sonra ad büyür");
  imza.keyframe("imza_dinlenir", { property: "y", value: px(540), at: s5.end.plus(ms(0)) });
  const altSatir = s5.layer("alt_satir", text({ text: "Kanıtı gör", style: tCode, color: ink, align: "center", x: px(960), y: px(700) }), { text_role: "read", timing: fill });
  const altSatirIn = altSatir.enter({ style: "reveal", curve: glide, duration: ms(600), because: "İmzanın altındaki küçük satır, ad yerine oturduktan sonra belirir; odak önce imzada kalır" });
  f.constraint("alt_satir_imzadan_sonra", altSatirIn.start.after(imzaIn.end, ms(0)), "Kullanıcı istedi: alt satır imza oturduktan sonra girer");
  s5.transition({
    bond: "match_cut",
    via: hedef5,
    overlap: ms(0),
    because: "Eşleşme kesmesi: kanıtta merkezdeki düzeltilen kare, kesmede aynı yerde ve aynı biçimde hedef_kare olarak eşlenir; imza o karenin biçiminden büyür. Kullanıcı bu geçişin bağının eşleşme kesmesi olmasını istedi.",
  });
});
