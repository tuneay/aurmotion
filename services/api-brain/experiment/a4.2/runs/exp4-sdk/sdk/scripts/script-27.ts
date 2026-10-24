import { beats, fill, fixed, hug, ms, px, permille, script, text, wordSwap, grainGradient, iris, mark } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f1ece2");
  const ink = f.color("color.ink", "#17150f");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const red = f.color("color.correction", "#a02e1a");
  const pPaper = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const pClose = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const [calm, glide, exit, layout] = f.lib("spring.calm", "ease.glide", "ease.exit", "ease.layout");
  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Fraunces, değişken font (wght 100–900, opsz 9–144, SOFT, WONK); SIL Open Font License 1.1; lisans kaydı fonts/manifest.json, aile fraunces, commit 7ccdec3. Marka kitinin tek fontu; ilk kareden önce yüklenir, yedek aileye düşmez.",
  });
  const brush = f.asset("firca_izi", {
    kind: "vector",
    note: "Fırça darbesi vektörü; marka kitinden istenir, ajan çizmez (GRS-10).",
  });
  const typeCard = f.type("type.card", { font: fontDisplay, size_px: 120, weight: 600, tracking_milli_em: -12, line_height_milli: 1040 });
  const typeCode = f.type("type.code", { font: fontDisplay, size_px: 44, weight: 440, tracking_milli_em: 15, line_height_milli: 1200 });
  const typeSig = f.type("type.signature", { font: fontDisplay, size_px: 200, weight: 600, tracking_milli_em: -15, line_height_milli: 1000 });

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

  const ROW = "a3f9      e04b      7c21      91d6      5b8e";

  // sh01
  const s1 = film.shot("sh01_serit", {
    intent: "Dünyayı kurar: yatay akan film şeridi zamanın kendisidir, her karenin altında kısa bir mürekkep kodu durur; göz şeridin akışını izler, kodları o karenin parmak izi olarak okur.",
    product_truth: "aurmotion her kareyi ölçer ve her kareye içerik adresli bir parmak izi verir: karenin altındaki kod, o karenin render hash'idir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const serit1 = s1.layer("serit", grainGradient({ palette: pPaper, grain: permille(350), flow: permille(60) }), { text_role: "none", timing: fill });
  const kodlar1 = s1.layer("kodlar", text({ text: ROW, style: typeCode, color: inkSoft, align: "center", x: px(960), y: px(760) }), { text_role: "texture", timing: fill });
  kodlar1.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Kodlar şerit kurulduktan sonra karelerin altına yerleşir; parmak izi, karenin kendisinden sonra okunur" });
  f.constraint("sh01_kod_sonra", kodlar1.start.after(serit1.start, ms(300)), "Önce şerit, sonra kod: göz önce zamanı, sonra parmak izini görür");

  // sh02
  const s2 = film.shot("sh02_isaret", {
    intent: "Kullanıcının eylemi: tasarımcı şeritteki tek bir kareyi işaret eder; mürekkep bir halka yalnızca o kareyi çevreler, komşular dokunulmadan kalır.",
    product_truth: "aurmotion'da düzeltmenin kapsamı tek bir kareye kadar daraltılabilir: kullanıcı neyi değiştireceğini bir noktayı işaret ederek söyler.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const serit2 = s2.layer("serit_02", grainGradient({ palette: pPaper, grain: permille(350), flow: permille(20) }), { text_role: "none", timing: fill });
  s2.layer("kodlar_02", text({ text: ROW, style: typeCode, color: inkSoft, align: "center", x: px(960), y: px(760) }), { text_role: "texture", timing: fill });
  const isaret = s2.layer("isaret", iris({ x: px(960), y: px(600), end_size: px(320) }), { text_role: "none", timing: hug });
  isaret.motion("close", "exit", { curve: calm, because: "Halka yalnızca işaret edilen kareyi çevreler; göz tek noktaya devredilir" });
  f.constraint("sh02_isaret_gec", isaret.start.after(serit2.start, ms(600)), "Şerit yavaşlayıp durduktan sonra işaret gelir");
  f.constraint("sh02_isaret_erken_biter", isaret.end.before(serit2.end, ms(600)), "Halka kesmeden önce oturur; kesmeye bir nefes kalır");

  // sh03
  const s3 = film.shot("sh03_duzeltme", {
    intent: "Ürünün değişikliği: tek bir fırça darbesi yalnızca hedef kareyi yeniden yazar; fırça bittiğinde o karenin kodu, ve yalnızca o kod, yeni bir koda döner.",
    product_truth: "aurmotion bir düzeltmede yalnızca kapsamdaki kareyi yeniden render eder; hash'i değişen tek kare odur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const serit3 = s3.layer("serit_03", grainGradient({ palette: pPaper, grain: permille(350), flow: permille(0) }), { text_role: "none", timing: fill });
  s3.layer("kodlar_03", text({ text: "a3f9      e04b                  91d6      5b8e", style: typeCode, color: inkSoft, align: "center", x: px(960), y: px(760) }), { text_role: "texture", timing: fill });
  const firca = s3.layer("firca", mark({ shape: brush, color: red, size: px(240), scale: permille(1000), x: px(960), y: px(600) }), { text_role: "none", timing: fixed(ms(600)) });
  firca.keyframe("firca_bas", { property: "scale", value: permille(200), at: firca.start.plus(ms(0)) });
  firca.keyframe("firca_son", { property: "scale", value: permille(1000), at: firca.start.plus(ms(600)) });
  const hedefKod = s3.layer("hedef_kod", wordSwap({ words: ["7c21", "d40a"], every: ms(600), palettes: [pPaper, pPaper], bg_sync: serit3, style: typeCode, color: red, align: "center", x: px(960), y: px(760) }), { text_role: "read", timing: fill });
  hedefKod.motion("swap_out", "standard", { curve: layout, duration: ms(600), because: "Eski kod ease.layout ortasında yenisine döner; değişen tek yazı budur" });
  hedefKod.motion("swap_in", "standard", { curve: glide, duration: ms(420), because: "Yeni kod yerine yumuşakça oturur" });
  const kart3 = s3.layer("kart_duzelir", text({ text: "Tek kare düzelir.", style: typeCard, color: ink, align: "center", x: px(960), y: px(300) }), { text_role: "read", timing: fill });
  kart3.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Kart fırçanın ardından oturur; olanı söze döker" });
  kart3.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Kart hızlanarak çıkar; kesme en hızlı karede" });
  f.constraint("sh03_firca_bas", firca.start.after(s3.start, ms(0)), "Fırça itişin içinde, sahnenin başında iner");
  f.constraint("sh03_kod_firca_sonrasi", hedefKod.start.after(firca.end, ms(0)), "Kod, fırça bitince döner");
  f.constraint("sh03_kart_gec", kart3.start.after(firca.start, ms(600)), "Kart fırçadan en az 600 ms sonra gelir; tek odak");

  // sh04
  const s4 = film.shot("sh04_kanit", {
    intent: "Kanıt ve doruk: komşu karelerin önceki ve sonraki kodları yan yana durur; eşitlik işaretleri düzeltilen kareden dışarı doğru, uzaklığa göre birer birer yanar, harf bile oynamaz.",
    product_truth: "aurmotion kapsam dışındaki her karenin hash'inin bit bit aynı kaldığını kullanıcıya yan yana gösterir: değişmeyen kodlar, hash raporunun kendisidir.",
    timing: fixed(beats(7)),
    arrange: "parallel",
  });
  s4.layer("serit_04", grainGradient({ palette: pPaper, grain: permille(350), flow: permille(0) }), { text_role: "none", timing: fill });
  const once = s4.layer("kodlar_once", text({ text: ROW, style: typeCode, color: inkSoft, align: "center", x: px(960), y: px(700) }), { text_role: "read", timing: fill });
  once.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Önceki kodlar kanıtın ilk satırı olarak okunur" });
  const sonra = s4.layer("kodlar_sonra", text({ text: "a3f9      e04b      d40a      91d6      5b8e", style: typeCode, color: inkSoft, align: "center", x: px(960), y: px(860) }), { text_role: "read", timing: fill });
  sonra.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Sonraki kodlar altına yan yana gelir; karşılaştırma kurulur" });
  const eqStyle = { style: typeCode, color: ink, align: "center" as const, y: px(780) };
  const esit = s4.layer("esitlik", text({ ...eqStyle, text: "=", x: px(701) }), { text_role: "read", timing: fill });
  esit.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Düzeltilen kareye en yakın sol komşu önce eşitlenir" });
  const esitSag = s4.layer("esitlik_sag", text({ ...eqStyle, text: "=", x: px(1181) }), { text_role: "read", timing: fill });
  esitSag.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Sağdaki en yakın komşu, aynı uzaklıkta, solla birlikte eşitlenir" });
  const esitUzak = s4.layer("esitlik_uzak", text({ ...eqStyle, text: "=", x: px(461) }), { text_role: "read", timing: fill });
  esitUzak.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Soldaki uzak komşu ardından yanar; adım uzaklıktan türer" });
  const esitUzakSag = s4.layer("esitlik_uzak_sag", text({ ...eqStyle, text: "=", x: px(1421) }), { text_role: "read", timing: fill });
  esitUzakSag.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Sağdaki uzak komşu, aynı uzaklıkta, solla birlikte yanar" });
  const kart4 = s4.layer("kart_ayni", text({ text: "Gerisi bit bit aynı.", style: typeCard, color: ink, align: "center", x: px(960), y: px(300) }), { text_role: "read", timing: fill });
  kart4.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Kart kanıt kurulduktan sonra vaadi söyler" });
  kart4.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Kart hızlanarak çıkar; imzaya yer açar" });
  f.constraint("sh04_once_bas", once.start.after(s4.start, ms(0)), "Kanıt geri çekilişle açılır");
  f.constraint("sh04_sonra", sonra.start.after(once.start, ms(400)), "Sonraki kodlar öncekiler okunduktan sonra gelir");
  f.constraint("sh04_esitlik", esit.start.after(sonra.start, ms(400)), "Eşitlik iki satır görünür olunca yanar");
  f.constraint("sh04_esitlik_ikiz", esitSag.start.offset(esit.start, ms(0)), "Aynı uzaklıktaki iki komşu aynı anda eşitlenir");
  f.constraint("sh04_esitlik_uzak", esitUzak.start.after(esit.start, ms(120)), "Uzaklık arttıkça eşitlik daha geç yanar");
  f.constraint("sh04_esitlik_uzak_ikiz", esitUzakSag.start.offset(esitUzak.start, ms(0)), "Aynı uzaklıktaki iki uzak komşu aynı anda yanar");
  f.constraint("sh04_kart", kart4.start.after(esit.start, ms(1300)), "Kart eşitlikten bir vuruş (600 ms) daha geç gelir; kullanıcının isteği");

  // sh05
  const s5 = film.shot("sh05_imza", {
    intent: "Kapanış: düzeltilen tek kare imzaya dönüşür; vaadin sahibi, değişen tek noktadan doğan ad olarak en az üç saniye ekranda kalır.",
    product_truth: "aurmotion'ın imzası, kapsamı tek kareye daralan düzeltmenin kendisinden doğar: ad, hash'i değişen tek kareden büyür.",
    timing: fixed(beats(10)),
    arrange: "parallel",
  });
  s5.layer("zemin", grainGradient({ palette: pClose, grain: permille(350), flow: permille(10) }), { text_role: "none", timing: fill });
  const hedefKare = s5.layer("hedef_kare", text({ text: "d40a", style: typeCode, color: red, align: "center", x: px(960), y: px(540) }), { text_role: "texture", timing: fixed(ms(400)) });
  const imza = s5.layer("imza", text({ text: "aurmotion", style: typeSig, color: ink, align: "center", x: px(960), y: px(540) }), { text_role: "read", timing: fill });
  hedefKare.exit({ style: "collapse_edges", into: imza, curve: exit, duration: ms(300), because: "Düzeltilen kare kenarlarından imzaya toplanır" });
  const imzaIn = imza.enter({ style: "bridge_from", source: hedefKare, curve: glide, duration: ms(700), because: "Ad, değişen tek kareden büyür; imza düzeltmenin kendisidir" });
  f.constraint("sh05_imza", imza.start.after(hedefKare.start, ms(400)), "İmza kare toplandıktan sonra açılır");
  s5.transition({ bond: "match_cut", via: hedefKare, overlap: ms(0), because: "Kullanıcının isteği: kanıttan imzaya eşleşme kesmesi; kanıttaki düzeltilmiş d40a kodu kesmede hedef_kare olarak aynı kırmızıyla devam eder, göz yeniden başlamaz" });
  const kanitiGor = s5.layer("kaniti_gor", text({ text: "Kanıtı gör", style: typeCode, color: ink, align: "center", x: px(960), y: px(700) }), { text_role: "read", timing: fill });
  const kanitiGorIn = kanitiGor.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Küçük satır imzanın altına oturur; ad yerleştikten sonra davet okunur" });
  f.constraint("sh05_kaniti_gor_imzadan_sonra", kanitiGorIn.start.after(imzaIn.end, ms(0)), "Kullanıcının isteği: satır imza oturduktan sonra girer");
});
