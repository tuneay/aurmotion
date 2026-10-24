import { beats, fill, fixed, hug, ms, px, permille, script, text, wordSwap, grainGradient, mark } from "@atelier/sdk";

export default script((f) => {
  // Sanat yönetmeninin token listesi, belgedeki adlarla.
  const paper = f.color("color.paper", "#f1ece2");
  const ink = f.color("color.ink", "#17150f");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const red = f.color("color.correction", "#a02e1a");
  const palPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const palClose = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const [smooth, calm, glide, exit] = f.lib("spring.smooth", "spring.calm", "ease.glide", "ease.exit");
  const font = f.asset("font_display", {
    kind: "font",
    note: "Fraunces, değişken font (wght 100–900, opsz 9–144, SOFT, WONK); SIL Open Font License 1.1; lisans kaydı fonts/manifest.json, aile fraunces, commit 7ccdec3. Marka kitinin tek fontu; ilk kareden önce yüklenir, yedek aileye düşmez.",
  });
  const card = f.type("type.card", { font, size_px: 120, weight: 600, tracking_milli_em: -12, line_height_milli: 1040 });
  const code = f.type("type.code", { font, size_px: 44, weight: 440, tracking_milli_em: 15, line_height_milli: 1200 });
  const sig = f.type("type.signature", { font, size_px: 200, weight: 600, tracking_milli_em: -15, line_height_milli: 1000 });

  // Markanın kendi motifleri; çizilmez, sanat yönetmeninden vektör olarak istenir (GRS-10).
  const stripShape = f.asset("serit_sekli", { kind: "vector", note: "Film şeridi motifi: yatay, delikli kenarlı, 240 px aralıklı yedi kare; mürekkep çizgi. Sanat yönetmeninden istenir." });
  const frameShape = f.asset("kare_sekli", { kind: "vector", note: "Tek kare motifi: şeridin bir karesiyle aynı oranda dikdörtgen çerçeve. Sanat yönetmeninden istenir." });
  const ringShape = f.asset("halka_sekli", { kind: "vector", note: "Mürekkep halka motifi: elle çizilmiş tek halka. Sanat yönetmeninden istenir." });
  const brushShape = f.asset("firca_sekli", { kind: "vector", note: "Fırça darbesi motifi: tek kare içine sığan tek darbe. Sanat yönetmeninden istenir." });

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

  const E = "\u2003";
  const sp = E + E + E;
  const rowBefore = ["4f2a", "9c1e", "d83b", "b07d", "e5a3", "21fc", "7d90"].join(sp);
  const rowAfter = ["4f2a", "9c1e", "d83b", "3e6a", "e5a3", "21fc", "7d90"].join(sp);
  const rowGap = ["4f2a", "9c1e", "d83b"].join(sp) + sp + E + E + E + E + sp + ["e5a3", "21fc", "7d90"].join(sp);

  // ── sh01: dünya ──
  const s1 = film.shot("sh01_serit", {
    intent: "Dünyayı kurar: yatay akan film şeridi zamanın kendisidir, her karenin altında kısa bir mürekkep kodu durur; göz şeridin akışını izler, kodları o karenin parmak izi olarak okur.",
    product_truth: "aurmotion her kareyi ölçer ve her kareye içerik adresli bir parmak izi verir: karenin altındaki kod, o karenin render hash'idir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s1.layer("zemin_1", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const serit = s1.layer("serit", mark({ shape: stripShape, color: ink, size: px(1800), scale: permille(1000), x: px(1080), y: px(400) }), { text_role: "none", timing: fill });
  serit.keyframe("serit_akis_bas", { property: "x", value: px(1080), at: serit.start.plus(ms(0)) });
  serit.keyframe("serit_akis_son", { property: "x", value: px(990), at: serit.end.plus(ms(0)) });
  const kodlar = s1.layer("kodlar", text({ text: rowBefore, style: code, color: inkSoft, align: "center", x: px(1069), y: px(600) }), { text_role: "texture", timing: fill });
  const kodlarIn = kodlar.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kodlar şeridin altına sessiz doku olarak yerleşir; her kare parmak izini taşır" });
  kodlar.keyframe("kodlar_akis_bas", { property: "x", value: px(1069), at: kodlar.start.plus(ms(0)) });
  kodlar.keyframe("kodlar_akis_son", { property: "x", value: px(990), at: kodlar.end.plus(ms(0)) });
  f.constraint("kodlar_gecikir", kodlarIn.start.offset(s1.start, ms(300)), "Göz önce şeridi, 300 ms sonra kodları görür");

  // ── sh02: işaret ──
  const s2 = film.shot("sh02_isaret", {
    intent: "Kullanıcının eylemi: tasarımcı şeritteki tek bir kareyi işaret eder; mürekkep bir halka yalnızca o kareyi çevreler, komşular dokunulmadan kalır.",
    product_truth: "aurmotion'da düzeltmenin kapsamı tek bir kareye kadar daraltılabilir: kullanıcı neyi değiştireceğini bir noktayı işaret ederek söyler.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s2.layer("zemin_2", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const serit2 = s2.layer("serit_2", mark({ shape: stripShape, color: ink, size: px(1800), scale: permille(1000), x: px(990), y: px(400) }), { text_role: "none", timing: fill });
  s2.transition({ bond: "persistent_element", via: serit2, overlap: ms(0), because: "Şerit aynı konumda kesmeden geçer ve yavaşlayarak durur; göz yeniden başlamaz" });
  serit2.keyframe("serit_yavas_1", { property: "x", value: px(990), at: serit2.start.plus(ms(0)) });
  serit2.keyframe("serit_yavas_2", { property: "x", value: px(975), at: serit2.start.plus(ms(500)) });
  serit2.keyframe("serit_yavas_3", { property: "x", value: px(965), at: serit2.start.plus(ms(1100)) });
  serit2.keyframe("serit_durur", { property: "x", value: px(960), at: serit2.start.plus(ms(1800)) });
  const kodlar2 = s2.layer("kodlar_2", text({ text: rowBefore, style: code, color: inkSoft, align: "center", x: px(990), y: px(600) }), { text_role: "texture", timing: fill });
  kodlar2.keyframe("kodlar_yavas_1", { property: "x", value: px(990), at: kodlar2.start.plus(ms(0)) });
  kodlar2.keyframe("kodlar_yavas_2", { property: "x", value: px(975), at: kodlar2.start.plus(ms(500)) });
  kodlar2.keyframe("kodlar_yavas_3", { property: "x", value: px(965), at: kodlar2.start.plus(ms(1100)) });
  kodlar2.keyframe("kodlar_durur", { property: "x", value: px(960), at: kodlar2.start.plus(ms(1800)) });
  const isaret = s2.layer("isaret", mark({ shape: ringShape, color: red, size: px(1), scale: permille(1000), x: px(960), y: px(400) }), { text_role: "none", timing: fixed(beats(2)) });
  isaret.motion("cover", "standard", { to_size: px(300), curve: calm, because: "Kullanıcının işareti: mürekkep halka yalnızca hedef kareyi çevreleyecek kadar açılır, komşulara değmez" });
  f.constraint("isaret_vurusta", isaret.start.offset(s2.start, beats(1)), "Halka ikinci vuruşta, şerit yavaşlarken gelir; planın 600 ms'si");

  // ── sh03: düzeltme ──
  const s3 = film.shot("sh03_duzeltme", {
    intent: "Ürünün değişikliği: tek bir fırça darbesi yalnızca hedef kareyi yeniden yazar; fırça bittiğinde o karenin kodu, ve yalnızca o kod, yeni bir koda döner.",
    product_truth: "aurmotion bir düzeltmede yalnızca kapsamdaki kareyi yeniden render eder; hash'i değişen tek kare odur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const z3 = s3.layer("zemin_3", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  s3.layer("serit_3", mark({ shape: stripShape, color: ink, size: px(1800), scale: permille(1000), x: px(960), y: px(400) }), { text_role: "none", timing: fill });
  const hedef3 = s3.layer("hedef_kare_3", mark({ shape: frameShape, color: ink, size: px(220), scale: permille(1000), x: px(960), y: px(400) }), { text_role: "none", timing: fill });
  s3.transition({ bond: "persistent_element", via: hedef3, overlap: ms(0), because: "İşaretlenen kare aynı yerde kalır; göz aynı noktada kalır" });
  s3.layer("kodlar_komsu", text({ text: rowGap, style: code, color: inkSoft, align: "center", x: px(960), y: px(600) }), { text_role: "texture", timing: fill });
  const firca = s3.layer("firca", mark({ shape: brushShape, color: red, size: px(1), scale: permille(1000), x: px(960), y: px(400) }), { text_role: "none", timing: hug });
  const fircaIn = firca.motion("cover", "standard", { to_size: px(200), curve: smooth, because: "Tek fırça darbesi yalnızca hedef karenin içinde yayılır; düzeltmenin kaynağı" });
  const eskiKod = s3.layer("eski_kod", text({ text: "b07d", style: code, color: inkSoft, align: "center", x: px(960), y: px(600) }), { text_role: "texture", timing: hug });
  const hedefKod = s3.layer("hedef_kod", wordSwap({ words: ["b07d", "3e6a"], every: ms(700), palettes: [palPaper, palPaper], bg_sync: z3, style: code, color: ink, align: "center", x: px(960), y: px(600) }), { text_role: "texture", timing: fill });
  hedefKod.motion("swap_out", "standard", { curve: exit, duration: ms(300), because: "Eski kod hızlanarak çıkar; yeni kod en hızlı karede, vuruşta yerine geçer" });
  hedefKod.motion("swap_in", "standard", { curve: glide, duration: ms(480), because: "Yeni kod yerine yumuşakça oturur; değişen tek yazı budur" });
  const kart1 = s3.layer("kart_duzelir", text({ text: "Tek kare düzelir.", style: card, color: ink, align: "center", x: px(960), y: px(860) }), { text_role: "read", timing: fill });
  const kart1In = kart1.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kart düzeltmeyi adlandırır; fırçadan bir vuruş sonra oturur" });
  kart1.exit({ style: "accelerate_out", curve: exit, duration: ms(270), because: "Okunan kart hızlanarak çıkar; kesme en hızlı karede" });
  f.constraint("firca_kesmede", firca.start.offset(s3.start, ms(0)), "Fırça kesmeyle başlar; düzeltme sahnenin ilk olayıdır");
  f.constraint("eski_kod_kesmede", eskiKod.start.offset(s3.start, ms(0)), "Eski kod kesmede yerinde durur; kod sahneler arasında kopmaz");
  f.constraint("eski_kod_fircaya_kadar", eskiKod.end.offset(fircaIn.end, ms(0)), "Eski kod fırça bitene kadar durur, sonra takas katmanına devreder");
  f.constraint("kod_fircadan_sonra", hedefKod.start.offset(fircaIn.end, ms(0)), "Kod ancak fırça bitince değişmeye başlar; takas 700 ms sonra vuruşta");
  f.constraint("kart_bir_vurus_sonra", kart1In.start.offset(fircaIn.start, beats(1)), "Kart fırçadan bir vuruş sonra gelir");

  // ── sh04: kanıt ──
  const s4 = film.shot("sh04_kanit", {
    intent: "Kanıt ve doruk: komşu karelerin önceki ve sonraki kodları yan yana durur; eşitlik işaretleri düzeltilen kareden dışarı doğru, uzaklığa göre birer birer yanar, harf bile oynamaz.",
    product_truth: "aurmotion kapsam dışındaki her karenin hash'inin bit bit aynı kaldığını kullanıcıya yan yana gösterir: değişmeyen kodlar, hash raporunun kendisidir.",
    timing: fixed(beats(6)),
    arrange: "parallel",
  });
  s4.layer("zemin_4", grainGradient({ palette: palPaper, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  s4.layer("serit_4", mark({ shape: stripShape, color: ink, size: px(1800), scale: permille(1000), x: px(960), y: px(400) }), { text_role: "none", timing: fill });
  const hedef4 = s4.layer("hedef_kare_4", mark({ shape: frameShape, color: ink, size: px(220), scale: permille(1000), x: px(960), y: px(400) }), { text_role: "none", timing: fill });
  s4.transition({ bond: "persistent_element", via: hedef4, overlap: ms(0), because: "Düzeltilen kare merkezde kalır; şeridin bütünü onun etrafında açılır" });
  const once = s4.layer("kodlar_once", text({ text: rowBefore, style: code, color: inkSoft, align: "center", x: px(960), y: px(560) }), { text_role: "read", timing: fill });
  const onceIn = once.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Önceki kodlar ilk satır olarak yerleşir; karşılaştırmanın bir yanı" });
  const sonra = s4.layer("kodlar_sonra", text({ text: rowAfter, style: code, color: ink, align: "center", x: px(960), y: px(680) }), { text_role: "read", timing: fill });
  const sonraIn = sonra.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Sonraki kodlar öncekilerin altına gelir; göz satırları üst üste okur" });
  const eq1 = s4.layer("esitlik", text({ text: "=" + E.repeat(10) + "=", style: code, color: ink, align: "center", x: px(960), y: px(620) }), { text_role: "read", timing: fill });
  const eq1In = eq1.enter({ style: "reveal", curve: glide, duration: ms(400), because: "En yakın komşuların eşitliği önce yanar; kanıt düzeltilen kareden başlar" });
  const eq2 = s4.layer("esitlik_2", text({ text: "=" + E.repeat(21) + "=", style: code, color: ink, align: "center", x: px(960), y: px(620) }), { text_role: "read", timing: fill });
  const eq2In = eq2.enter({ style: "reveal", curve: glide, duration: ms(400), because: "İkinci uzaklıktaki eşitlik, adımı uzaklığın kökünden türeyerek yanar" });
  const eq3 = s4.layer("esitlik_3", text({ text: "=" + E.repeat(32) + "=", style: code, color: ink, align: "center", x: px(960), y: px(620) }), { text_role: "read", timing: fill });
  const eq3In = eq3.enter({ style: "reveal", curve: glide, duration: ms(400), because: "En uzak eşitlik son yanar; dalga kenara ulaşır" });
  const kart2 = s4.layer("kart_ayni", text({ text: "Gerisi bit bit aynı.", style: card, color: ink, align: "center", x: px(960), y: px(880) }), { text_role: "read", timing: fill });
  const kart2In = kart2.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kanıt yandıktan sonra kart onu adlandırır" });
  kart2.exit({ style: "accelerate_out", curve: exit, duration: ms(270), because: "Okunan kart hızlanarak çıkar; imzaya yer açar" });
  f.constraint("once_kesmede", onceIn.start.offset(s4.start, ms(0)), "Önceki kodlar kesmeyle görünür");
  f.constraint("sonra_bekler", sonraIn.start.offset(onceIn.start, ms(300)), "Sonraki satır 300 ms sonra gelir");
  f.constraint("esitlik_bekler", eq1In.start.offset(sonraIn.start, ms(300)), "Eşitlik iki satır da görününce yanar");
  f.constraint("esitlik_adim_2", eq2In.start.offset(eq1In.start, ms(50)), "Adım uzaklıktan türer: 120·(√2−1) ≈ 50 ms");
  f.constraint("esitlik_adim_3", eq3In.start.offset(eq2In.start, ms(38)), "Adım uzaklıktan türer: 120·(√3−√2) ≈ 38 ms");
  f.constraint("kart_ayni_vurusta", kart2In.start.offset(s4.start, beats(3)), "Kart bir vuruş daha geç, dördüncü vuruşta gelir; kullanıcı kanıtı kart gelmeden okur");

  // ── sh05: imza ──
  const s5 = film.shot("sh05_imza", {
    intent: "Kapanış: düzeltilen tek kare imzaya dönüşür; vaadin sahibi, değişen tek noktadan doğan ad olarak en az üç saniye ekranda kalır.",
    product_truth: "aurmotion'ın imzası, kapsamı tek kareye daralan düzeltmenin kendisinden doğar: ad, hash'i değişen tek kareden büyür.",
    timing: fixed(beats(10)),
    arrange: "parallel",
  });
  s5.layer("zemin_5", grainGradient({ palette: palClose, grain: permille(300), flow: permille(40) }), { text_role: "none", timing: fill });
  const hedef5 = s5.layer("hedef_kare", mark({ shape: frameShape, color: ink, size: px(220), scale: permille(1000), x: px(960), y: px(400) }), { text_role: "none", timing: fill });
  s5.transition({ bond: "match_cut", via: hedef5, overlap: ms(0), because: "Kullanıcının isteği: kanıttan imzaya eşleşme kesmesi; düzeltilen kare kesmenin iki yanında aynı biçim ve konumda eşleşir, imza o kareden büyür" });
  const kareBuyur = hedef5.motion("cover", "standard", { to_size: px(1120), curve: calm, because: "Tek kare imzayı çevreleyecek kadar büyür; imzanın biçimi bu karedir" });
  const imza = s5.layer("imza", text({ text: "aurmotion", style: sig, color: ink, align: "center", x: px(960), y: px(400) }), { text_role: "read", timing: fill });
  const imzaIn = imza.enter({ style: "bridge_from", source: hedef5, curve: glide, duration: ms(700), because: "Ad, değişen tek kareden doğar; süzülme eğrisiyle 700 ms'de oturur" });
  f.constraint("kare_kesmede", kareBuyur.start.offset(s5.start, ms(0)), "Kare kesmeyle büyümeye başlar; iz kesintisiz sürer");
  f.constraint("imza_kareden_sonra", imzaIn.start.offset(kareBuyur.start, ms(300)), "Ad, kare büyümeye başladıktan 300 ms sonra açılır");
  const altSatir = s5.layer("alt_satir", text({ text: "Kanıtı gör", style: code, color: ink, align: "center", x: px(960), y: px(580) }), { text_role: "read", timing: fill });
  const altSatirIn = altSatir.enter({ style: "reveal", curve: glide, duration: ms(480), because: "İmzanın altındaki küçük satır, ad oturduktan sonra yerleşir; göz önce adı okur" });
  f.constraint("alt_satir_imzadan_sonra", altSatirIn.start.offset(imzaIn.end, ms(0)), "Kullanıcının isteği: satır imza oturduktan sonra girer");

  f.constraint("kesme_1", s1.end.snap("bar", ms(0)), "Kesme ölçü başında");
  f.constraint("kesme_2", s2.end.snap("bar", ms(0)), "Kesme ölçü başında");
  f.constraint("kesme_3", s3.end.snap("bar", ms(0)), "Kesme ölçü başında");
});
