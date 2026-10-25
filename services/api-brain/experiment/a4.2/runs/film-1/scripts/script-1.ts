import { beats, fill, fixed, hug, ms, permille, px, script, text, wordSwap, grainGradient, iris } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f1ece2");
  const ink = f.color("color.ink", "#17150f");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const correction = f.color("color.correction", "#b8361f");
  const palPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const palClose = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const [calm, smooth, glide, exit, layout] = f.lib("spring.calm", "spring.smooth", "ease.glide", "ease.exit", "ease.layout");
  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Fraunces, değişken font (wght 100–900, opsz 9–144, SOFT, WONK); SIL Open Font License 1.1; lisans kaydı fonts/manifest.json, aile fraunces, commit 7ccdec3. Marka kitinin tek fontu; ilk kareden önce yüklenir, yedek aileye düşmez.",
  });
  const tCard = f.type("type.card", { font: fontDisplay, size_px: 132, weight: 600, tracking_milli_em: -12, line_height_milli: 1040 });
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

  const ROW = "a3f9     e04b     7c21     91d6     5b8e";
  const ROW_AFTER = "a3f9     e04b     b8e4     91d6     5b8e";

  // ── sh01 ──
  const s1 = film.shot("sh01_serit", {
    intent: "Dünyayı kurar: yatay akan film şeridi zamanın kendisidir, her karenin altında kısa bir mürekkep kodu durur; göz şeridin akışını izler, kodları o karenin parmak izi olarak okur.",
    product_truth: "aurmotion her kareyi ölçer ve her kareye içerik adresli bir parmak izi verir: karenin altındaki kod, o karenin render hash'idir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const serit1 = s1.layer("serit", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(180) }), { text_role: "none", timing: fill });
  const kodlar1 = s1.layer("kodlar", text({ text: ROW, style: tCode, color: inkSoft, align: "center", x: px(960), y: px(640) }), { text_role: "texture", timing: fill });
  const kodlar1In = kodlar1.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Kodlar şeridin altına yerleşir; her kare kendi parmak izini taşır" });
  f.constraint("sh01_kodlar_vurusta", kodlar1In.start.offset(s1.start, beats(1)), "Kodlar şerit kurulduktan bir vuruş sonra, vuruşun üstünde gelir");

  // ── sh02 ──
  const s2 = film.shot("sh02_isaret", {
    intent: "Kullanıcının eylemi: tasarımcı şeritteki tek bir kareyi işaret eder; mürekkep bir halka yalnızca o kareyi çevreler, komşular dokunulmadan kalır.",
    product_truth: "aurmotion'da düzeltmenin kapsamı tek bir kareye kadar daraltılabilir: kullanıcı neyi değiştireceğini bir noktayı işaret ederek söyler.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const serit2 = s2.layer("serit", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(60) }), { text_role: "none", timing: fill });
  const kodlar2 = s2.layer("kodlar", text({ text: ROW, style: tCode, color: inkSoft, align: "center", x: px(960), y: px(640) }), { text_role: "texture", timing: fill });
  const isaret = s2.layer("isaret", iris({ x: px(960), y: px(640), end_size: px(220) }), { text_role: "none", timing: hug });
  const isaretClose = isaret.motion("close", "exit", { curve: calm, because: "Halka yalnızca işaret edilen kareyi çevreler; kapsam tek kareye daralır" });
  f.constraint("sh02_isaret_vurusta", isaretClose.start.offset(s2.start, beats(1)), "Şerit durduktan bir vuruş sonra kullanıcı işaret eder");
  s2.transition({ bond: "persistent", via: serit2, overlap: ms(0), because: "Şerit aynı konumda kesmeden geçer, akışı yavaşlayarak durur" });

  // ── sh03 ──
  const s3 = film.shot("sh03_duzeltme", {
    intent: "Ürünün değişikliği: tek bir fırça darbesi yalnızca hedef kareyi yeniden yazar; fırça bittiğinde o karenin kodu, ve yalnızca o kod, yeni bir koda döner.",
    product_truth: "aurmotion bir düzeltmede yalnızca kapsamdaki kareyi yeniden render eder; hash'i değişen tek kare odur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const zemin3 = s3.layer("zemin", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(40) }), { text_role: "none", timing: fill });
  const hedefKod = s3.layer("hedef_kod", wordSwap({ words: ["7c21", "b8e4"], every: beats(2), palettes: [palPaper, palPaper], bg_sync: zemin3, style: tCode, color: ink, align: "center", x: px(960), y: px(640) }), { text_role: "texture", timing: fill });
  const firca = s3.layer("firca", text({ text: "/", style: tCard, color: correction, align: "center", x: px(960), y: px(640) }), { text_role: "texture", timing: fill });
  const kartDuzelir = s3.layer("kart_duzelir", text({ text: "Bir kare düzelir.", style: tCard, color: ink, align: "center", x: px(960), y: px(360) }), { text_role: "read", timing: fill });
  const fircaIn = firca.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Düzeltmenin tek fırça darbesi; kırmızı kalem yalnızca hedef kareye dokunur" });
  const swapOut = hedefKod.motion("swap_out", "standard", { curve: exit, duration: ms(300), because: "Eski kod hızlanarak çıkar; yeni kod en hızlı karede yerine geçer" });
  const swapIn = hedefKod.motion("swap_in", "standard", { curve: glide, duration: ms(600), because: "Yeni kod yerine yumuşakça oturur; değişen tek kod budur" });
  const kartIn = kartDuzelir.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Kart fırçanın ardından olanı adlandırır" });
  const kartOut = kartDuzelir.exit({ style: "accelerate_out", curve: exit, duration: ms(270), because: "Kart hızlanarak çıkar; kesme en hızlı karede" });
  f.constraint("sh03_firca_basta", fircaIn.start.offset(s3.start, ms(0)), "Fırça kesmeyle birlikte iner; itişin hedefi hemen düzelir");
  f.constraint("sh03_kod_fircadan_sonra", swapOut.start.after(fircaIn.end, ms(0)), "Kod yalnızca fırça bittikten sonra döner");
  f.constraint("sh03_kart_fircadan_sonra", kartIn.start.offset(fircaIn.start, beats(1)), "Kart fırçadan bir vuruş sonra, vuruşta gelir");
  f.constraint("sh03_kart_kesmede", kartOut.end.offset(s3.end, ms(0)), "Kartın çıkışı kesmede biter");
  s3.transition({ bond: "camera_move", via: hedefKod, overlap: ms(0), because: "İşaretlenen kareye yavaş itiş; halka hedef kareyle birlikte taşınır" });

  // ── sh04 ──
  const s4 = film.shot("sh04_kanit", {
    intent: "Kanıt ve doruk: komşu karelerin önceki ve sonraki kodları yan yana durur; eşitlik işaretleri düzeltilen kareden dışarı doğru, uzaklığa göre birer birer yanar, harf bile oynamaz.",
    product_truth: "aurmotion kapsam dışındaki her karenin hash'inin bit bit aynı kaldığını kullanıcıya yan yana gösterir: değişmeyen kodlar, hash raporunun kendisidir.",
    timing: fixed(beats(6)),
    arrange: "parallel",
  });
  s4.layer("zemin", grainGradient({ palette: palPaper, grain: permille(350), flow: permille(40) }), { text_role: "none", timing: fill });
  const once = s4.layer("kodlar_once", text({ text: ROW, style: tCode, color: inkSoft, align: "center", x: px(960), y: px(560) }), { text_role: "read", timing: fill });
  const sonra = s4.layer("kodlar_sonra", text({ text: ROW_AFTER, style: tCode, color: ink, align: "center", x: px(960), y: px(760) }), { text_role: "read", timing: fill });
  const esL = s4.layer("esitlik", text({ text: "=", style: tCode, color: ink, align: "center", x: px(805), y: px(660) }), { text_role: "read", timing: fill });
  const esR = s4.layer("esitlik_sag", text({ text: "=", style: tCode, color: ink, align: "center", x: px(1115), y: px(660) }), { text_role: "read", timing: fill });
  const esL2 = s4.layer("esitlik_dis_sol", text({ text: "=", style: tCode, color: ink, align: "center", x: px(650), y: px(660) }), { text_role: "read", timing: fill });
  const esR2 = s4.layer("esitlik_dis_sag", text({ text: "=", style: tCode, color: ink, align: "center", x: px(1270), y: px(660) }), { text_role: "read", timing: fill });
  const kartAyni = s4.layer("kart_ayni", text({ text: "Gerisi aynı kalır.", style: tCard, color: ink, align: "center", x: px(960), y: px(330) }), { text_role: "read", timing: fill });
  const onceIn = once.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kamera geri çekilir; önceki kodlar satır olarak görünür" });
  const sonraIn = sonra.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Sonraki kodlar öncekilerin altına gelir; karşılaştırma kurulur" });
  const esLIn = esL.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Düzeltilen kareye en yakın komşunun eşitliği önce yanar" });
  const esRIn = esR.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Öteki yakın komşu aynı uzaklıkta, aynı anda yanar" });
  const esL2In = esL2.enter({ style: "reveal", curve: glide, duration: ms(360), because: "İki kare uzaktaki komşu uzaklığa göre sonra yanar" });
  const esR2In = esR2.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Öteki uzak komşu aynı uzaklıkta, aynı anda yanar" });
  const aynIn = kartAyni.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kart kanıtın söylediğini adlandırır" });
  const aynOut = kartAyni.exit({ style: "accelerate_out", curve: exit, duration: ms(270), because: "Kart hızlanarak çıkar; kesme en hızlı karede, imzaya yer açar" });
  f.constraint("sh04_once_basta", onceIn.start.offset(s4.start, ms(0)), "Geri çekilişle önceki kodlar kesmede görünür");
  f.constraint("sh04_sonra_vurusta", sonraIn.start.offset(onceIn.start, beats(1)), "Sonraki kodlar bir vuruş sonra gelir; iki satır ayrı okunur");
  f.constraint("sh04_esitlik", esLIn.start.offset(sonraIn.start, ms(300)), "Eşitlik iki satır göründükten sonra yanar");
  f.constraint("sh04_esitlik_ayni_uzaklik", esRIn.start.offset(esLIn.start, ms(0)), "Aynı uzaklıktaki komşular aynı anda yanar");
  f.constraint("sh04_esitlik_uzak", esL2In.start.offset(esLIn.start, ms(120)), "Adım uzaklıktan türetilir: iki kare uzaktaki komşu 120 ms sonra");
  f.constraint("sh04_esitlik_uzak_ayni", esR2In.start.offset(esL2In.start, ms(0)), "Aynı uzaklıktaki uzak komşular aynı anda yanar");
  f.constraint("sh04_kart", aynIn.start.offset(esLIn.start, ms(600)), "Kart eşitlik yandıktan sonra gelir");
  f.constraint("sh04_kart_kesmede", aynOut.end.offset(s4.end, ms(0)), "Kartın çıkışı kesmede biter");
  s4.transition({ bond: "camera_move", via: sonra, overlap: ms(0), because: "Hedef kare merkezde kalarak kamera geri çekilir ve şeridin bütününü açar" });

  // ── sh05 ──
  const s5 = film.shot("sh05_imza", {
    intent: "Kapanış: düzeltilen tek kare imzaya dönüşür; vaadin sahibi, değişen tek noktadan doğan ad olarak en az üç saniye ekranda kalır.",
    product_truth: "aurmotion'ın imzası, kapsamı tek kareye daralan düzeltmenin kendisinden doğar: ad, hash'i değişen tek kareden büyür.",
    timing: fixed(beats(6)),
    arrange: "parallel",
  });
  s5.layer("zemin", grainGradient({ palette: palClose, grain: permille(350), flow: permille(30) }), { text_role: "none", timing: fill });
  const hedefKare = s5.layer("hedef_kare", text({ text: "b8e4", style: tCode, color: correction, align: "center", x: px(960), y: px(760) }), { text_role: "texture", timing: hug });
  const imza = s5.layer("imza", text({ text: "aurmotion", style: tSig, color: ink, align: "center", x: px(960), y: px(540) }), { text_role: "read", timing: fill });
  const kareOut = hedefKare.exit({ style: "collapse_edges", into: imza, curve: exit, duration: ms(300), because: "Düzeltilen kare kenarlarından imzaya toplanır" });
  const imzaIn = imza.enter({ style: "bridge_from", source: hedefKare, curve: glide, duration: ms(600), because: "Ad, değişen tek karenin biçiminden büyür" });
  const imzaOut = imza.exit({ style: "accelerate_out", curve: exit, duration: ms(400), because: "Film sakin biter; ad son anda geri çekilir" });
  f.constraint("sh05_nefes", kareOut.start.offset(s5.start, ms(300)), "İmzadan önce 300 ms nefes");
  f.constraint("sh05_imza_vurusta", imzaIn.start.offset(s5.start, beats(1)), "İmza vuruşta, kare söndüğü anda büyür");
  f.constraint("sh05_imza_sonda", imzaOut.end.offset(s5.end, ms(0)), "İmza filmin sonuna kadar kalır");
  s5.transition({ bond: "persistent", via: hedefKare, overlap: ms(0), because: "Düzeltilen kare merkezde kalır, şerit söner ve imza o kareden büyür" });
});
