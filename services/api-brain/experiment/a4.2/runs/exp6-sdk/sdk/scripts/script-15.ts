import { beats, fill, fixed, grainGradient, hug, iris, ms, permille, px, script, text, wordSwap } from "@atelier/sdk";

export default script((f) => {
  const ink = f.color("color.ink", "#17150f");
  const inkSoft = f.color("color.ink_soft", "#5c564b");
  const correction = f.color("color.correction", "#a02e1a");
  const paperPal = f.palette("palette.paper", ["#f1ece2", "#ece5d7", "#e6ddcb"]);
  const closePal = f.palette("palette.paper_close", ["#ece5d7", "#e6ddcb", "#ddd2bc"]);
  const paper = f.color("color.paper", "#f1ece2");
  const [calm, glide, exit, layout] = f.lib("spring.calm", "ease.glide", "ease.exit", "ease.layout");
  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Fraunces, değişken font (wght 100–900, opsz 9–144, SOFT, WONK); SIL Open Font License 1.1; lisans kaydı fonts/manifest.json, aile fraunces, commit 7ccdec3. Marka kitinin tek fontu; ilk kareden önce yüklenir, yedek aileye düşmez.",
  });
  const card = f.type("type.card", { font: fontDisplay, size_px: 120, weight: 600, tracking_milli_em: -12, line_height_milli: 1040 });
  const code = f.type("type.code", { font: fontDisplay, size_px: 44, weight: 440, tracking_milli_em: 15, line_height_milli: 1200 });
  const signature = f.type("type.signature", { font: fontDisplay, size_px: 200, weight: 600, tracking_milli_em: -15, line_height_milli: 1000 });

  const film = f.film({
    genre: "brand",
    narrative_contract:
      "Hareket tasarımcısı şeritteki tek bir kareyi işaret eder, aurmotion yalnızca o kareyi yeniden yazar, kapsam dışındaki her karenin kodu aynı kalır ve bu yan yana gösterilir.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 100000, origin_ms: 0, beats_per_bar: 4 },
    timing: fixed(beats(29)),
    arrange: "sequence",
  });

  const FRAMES = "0141   0142   0143   0144   0145   0146   0147";
  const CODES_BEFORE = "7c2e   a3f9   0be4   5d1a   e872   19cf   b640";
  const CODES_AFTER = "7c2e   a3f9   0be4   c03b   e872   19cf   b640";
  const EQUALS = "  =      =      =             =      =      =  ";

  // ---------- sh01 ----------
  const s1 = film.shot("sh01_serit", {
    intent:
      "Dünyayı kurar: yatay akan film şeridi zamanın kendisidir, her karenin altında kısa bir mürekkep kodu durur; göz şeridin akışını izler, kodları o karenin parmak izi olarak okur.",
    product_truth:
      "aurmotion her kareyi ölçer ve her kareye içerik adresli bir parmak izi verir: karenin altındaki kod, o karenin render hash'idir.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s1.layer("zemin_1", grainGradient({ palette: paperPal, grain: permille(350), flow: permille(60) }), { text_role: "none", timing: fill });
  const serit1 = s1.layer("serit", text({ text: FRAMES, style: code, color: ink, align: "center", x: px(1040), y: px(470) }), { text_role: "texture", timing: fill });
  const kodlar = s1.layer("kodlar", text({ text: CODES_BEFORE, style: code, color: inkSoft, align: "center", x: px(1035), y: px(560) }), { text_role: "texture", timing: fill });

  const seritIn = serit1.enter({ style: "reveal", curve: glide, duration: ms(780), because: "Şerit kâğıda yerleşir; zamanın kendisi olarak dünyayı ilk o kurar" });
  const kodlarIn = kodlar.enter({ style: "reveal", curve: glide, duration: ms(480), because: "Kodlar şeridin ardından gelir; her kareye ait parmak izi olarak onun altına oturur" });
  serit1.keyframe("serit_akis_bas", { property: "x", value: px(1040), at: s1.start.plus(ms(0)) });
  serit1.keyframe("serit_akis_son", { property: "x", value: px(1000), at: s1.end.plus(ms(0)) });
  kodlar.keyframe("kodlar_akis_bas", { property: "x", value: px(1035), at: kodlarIn.start.plus(ms(0)) });
  kodlar.keyframe("kodlar_akis_son", { property: "x", value: px(1000), at: s1.end.plus(ms(0)) });

  f.constraint("serit_ilk", seritIn.start.offset(s1.start, ms(0)), "Şerit ilk karede başlar; dünyanın zemini odur");
  f.constraint("kodlar_seritten_sonra", kodlarIn.start.offset(seritIn.start, ms(300)), "Kodlar şeritten 300 ms sonra gelir; göz önce şeridi, sonra parmak izini okur");
  f.constraint("kodlar_seritle_oturur", kodlarIn.end.offset(seritIn.end, ms(0)), "Kodlar ve şerit aynı anda yerine oturur; ikisi tek bir nesnedir");

  // ---------- sh02 ----------
  const s2 = film.shot("sh02_isaret", {
    intent:
      "Kullanıcının eylemi: tasarımcı şeritteki tek bir kareyi işaret eder; mürekkep bir halka yalnızca o kareyi çevreler, komşular dokunulmadan kalır.",
    product_truth:
      "aurmotion'da düzeltmenin kapsamı tek bir kareye kadar daraltılabilir: kullanıcı neyi değiştireceğini bir noktayı işaret ederek söyler.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  s2.layer("zemin_2", grainGradient({ palette: paperPal, grain: permille(350), flow: permille(40) }), { text_role: "none", timing: fill });
  const serit2 = s2.layer("serit_isaret", text({ text: FRAMES, style: code, color: ink, align: "center", x: px(1000), y: px(470) }), { text_role: "texture", timing: fill });
  const isaret = s2.layer("isaret", iris({ x: px(960), y: px(470), end_size: px(260) }), { text_role: "none", timing: hug });
  serit2.keyframe("serit_yavas_bas", { property: "x", value: px(1000), at: s2.start.plus(ms(0)) });
  serit2.keyframe("serit_yavas_son", { property: "x", value: px(960), at: s2.end.plus(ms(0)) });
  const isaretClose = isaret.motion("close", "exit", {
    curve: calm,
    because: "Halka yalnızca işaret edilen kareyi çevreler; göz tek noktaya teslim edilir, komşular değişmez",
  });
  s2.transition({ bond: "persistent_element", via: serit2, overlap: ms(0), because: "Şerit aynı konumda kesmeden geçer; göz yeniden başlamaz" });
  f.constraint("isaret_halkayla_baslar", isaret.start.offset(isaretClose.start, ms(0)), "Halka katmanı işaret anında doğar; önceden ekranda beklemez");
  f.constraint("isaret_serit_yavaslarken", isaretClose.start.after(s2.start, ms(600)), "İşaret şerit yavaşlamaya başladıktan en az 600 ms sonra gelir");
  f.constraint("isaret_vurusta", isaretClose.start.snap("beat", ms(0)), "İşaret vuruşa oturur; kullanıcının eylemi tek ve kesin");
  f.constraint("isaret_serit_durmadan", isaretClose.end.before(s2.end, ms(600)), "Halka şerit durmadan en az 600 ms önce kapanır; sonra sahne nefes alır");

  // ---------- sh03 ----------
  const s3 = film.shot("sh03_duzeltme", {
    intent:
      "Ürünün değişikliği: tek bir fırça darbesi yalnızca hedef kareyi yeniden yazar; fırça bittiğinde o karenin kodu, ve yalnızca o kod, yeni bir koda döner.",
    product_truth:
      "aurmotion bir düzeltmede yalnızca kapsamdaki kareyi yeniden render eder; hash'i değişen tek kare odur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const zemin3 = s3.layer("zemin_3", grainGradient({ palette: paperPal, grain: permille(350), flow: permille(40) }), { text_role: "none", timing: fill });
  const hedefKare3 = s3.layer("hedef_kare_duzeltme", text({ text: "0144", style: card, color: ink, align: "center", x: px(960), y: px(420) }), { text_role: "texture", timing: fill });
  const firca = s3.layer("firca", text({ text: "0144", style: card, color: correction, align: "center", x: px(960), y: px(420) }), { text_role: "texture", timing: hug });
  const hedefKod = s3.layer(
    "hedef_kod",
    wordSwap({ words: ["5d1a", "c03b"], every: ms(900), palettes: [paperPal, paperPal], bg_sync: zemin3, style: code, color: ink, align: "center", x: px(960), y: px(560) }),
    { text_role: "texture", timing: fill },
  );
  const kartDuzelir = s3.layer("kart_duzelir", text({ text: "Tek kare düzelir.", style: card, color: ink, align: "center", x: px(960), y: px(820) }), { text_role: "read", timing: fill });

  const fircaIn = firca.enter({ style: "bridge_from", source: hedefKare3, curve: glide, duration: ms(600), because: "Tek fırça darbesi hedef karenin biçiminden çıkar ve onu kırmızı mürekkeple yeniden yazar" });
  const swapOut = hedefKod.motion("swap_out", "standard", { curve: exit, duration: ms(300), because: "Eski kod hızlanarak çıkar; yeni kod en hızlı karede yerini alır, değişen tek kod budur" });
  hedefKod.motion("swap_in", "standard", { curve: layout, duration: ms(630), because: "Yeni kod yerine yerleşir; içeriği değişen tek yazı düzeltilen karenin kodudur" });
  const kartIn = kartDuzelir.enter({ style: "reveal", curve: glide, duration: ms(400), because: "Kart fırçadan bir vuruş sonra oturur; olanı tek cümleyle adlandırır" });
  const kartOut = kartDuzelir.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Kart okunduktan sonra hızlanarak çıkar; kesme en hızlı karede" });
  s3.transition({ bond: "match_cut", via: hedefKare3, overlap: ms(0), because: "Halkanın kapandığı kare, sonraki sahnede merkezdeki hedef kare olur" });

  f.constraint("firca_ilk", fircaIn.start.offset(s3.start, ms(0)), "Fırça kesmeyle başlar; düzeltme halkanın teslim ettiği yerde sürer");
  f.constraint("kod_fircadan_sonra", hedefKod.start.after(fircaIn.end, ms(0)), "Kod ancak fırça bittikten sonra değişir; neden önce, sonuç sonra");
  f.constraint("kod_degisimi_fircadan_sonra", swapOut.start.after(fircaIn.end, ms(0)), "Eski kodun çıkışı fırçanın bitişinden önce başlamaz");
  f.constraint("kart_fircadan_sonra", kartIn.start.offset(fircaIn.start, ms(600)), "Kart fırçadan bir vuruş sonra gelir; göz önce düzeltmeyi görür");
  f.constraint("kart_kesmede_cikar", kartOut.end.offset(s3.end, ms(0)), "Kartın çıkışı kesmede biter; kesme en hızlı karede");

  // ---------- sh04 ----------
  const s4 = film.shot("sh04_kanit", {
    intent:
      "Kanıt ve doruk: komşu karelerin önceki ve sonraki kodları yan yana durur; eşitlik işaretleri düzeltilen kareden dışarı doğru, uzaklığa göre birer birer yanar, harf bile oynamaz.",
    product_truth:
      "aurmotion kapsam dışındaki her karenin hash'inin bit bit aynı kaldığını kullanıcıya yan yana gösterir: değişmeyen kodlar, hash raporunun kendisidir.",
    timing: fixed(beats(7)),
    arrange: "parallel",
  });
  s4.layer("zemin_4", grainGradient({ palette: paperPal, grain: permille(350), flow: permille(40) }), { text_role: "none", timing: fill });
  const once = s4.layer("kodlar_once", text({ text: CODES_BEFORE, style: code, color: inkSoft, align: "center", x: px(960), y: px(440) }), { text_role: "texture", timing: fill });
  const esitlik = s4.layer("esitlik", text({ text: EQUALS, style: code, color: ink, align: "center", x: px(960), y: px(500) }), { text_role: "texture", timing: fill });
  const sonra = s4.layer("kodlar_sonra", text({ text: CODES_AFTER, style: code, color: ink, align: "center", x: px(960), y: px(560) }), { text_role: "texture", timing: fill });
  const kartAyni = s4.layer("kart_ayni", text({ text: "Gerisi bit bit aynı.", style: card, color: ink, align: "center", x: px(960), y: px(820) }), { text_role: "read", timing: fill });

  const onceIn = once.enter({ style: "reveal", curve: glide, duration: ms(500), because: "Önceki kodlar açılır; karşılaştırmanın ilk yarısı" });
  const sonraIn = sonra.enter({ style: "reveal", curve: glide, duration: ms(500), because: "Sonraki kodlar öncekilerin altına gelir; iki satır yan yana karşılaştırılır" });
  const esitlikIn = esitlik.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Eşitlik işaretleri satırlar arasında yanar; değişmeyen her kod kanıtlanır" });
  const ayniIn = kartAyni.enter({ style: "reveal", curve: glide, duration: ms(500), because: "Kart kanıt görüldükten sonra oturur; vaadi adlandırır" });
  const ayniOut = kartAyni.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Kart okunduktan sonra hızlanarak çıkar; kesme en hızlı karede" });
  s4.transition({ bond: "persistent_element", via: sonra, overlap: ms(0), because: "Yeni kod c03b aynı yerde kalır; kodlar satırı onun etrafında açılır" });

  f.constraint("once_ilk", onceIn.start.offset(s4.start, ms(0)), "Önceki kodlar kesmeyle gelir; yeni kodun yanında bağlam kurulur");
  f.constraint("sonra_onceden_sonra", sonraIn.start.offset(onceIn.start, ms(300)), "Sonraki kodlar 300 ms sonra gelir; göz önceyi okur, sonra karşılaştırır");
  f.constraint("esitlik_sonradan_sonra", esitlikIn.start.offset(sonraIn.start, ms(600)), "Eşitlik iki satır da görünür olunca yanar; vuruşa oturur");
  f.constraint("ayni_esitlikten_sonra", ayniIn.start.offset(esitlikIn.start, ms(1200)), "Kart eşitlikten iki vuruş sonra gelir; kullanıcı kartın bir vuruş daha geç girmesini istedi, kanıt önce, söz sonra");
  f.constraint("ayni_kesmede_cikar", ayniOut.end.offset(s4.end, ms(0)), "Kartın çıkışı kesmede biter; kesme en hızlı karede");

  // ---------- sh05 ----------
  const s5 = film.shot("sh05_imza", {
    intent:
      "Kapanış: düzeltilen tek kare imzaya dönüşür; vaadin sahibi, değişen tek noktadan doğan ad olarak en az üç saniye ekranda kalır.",
    product_truth:
      "aurmotion'ın imzası, kapsamı tek kareye daralan düzeltmenin kendisinden doğar: ad, hash'i değişen tek kareden büyür.",
    timing: fixed(beats(10)),
    arrange: "parallel",
  });
  s5.layer("zemin_5", grainGradient({ palette: closePal, grain: permille(350), flow: permille(30) }), { text_role: "none", timing: fill });
  const hedefKare5 = s5.layer("hedef_kare", text({ text: "c03b", style: code, color: ink, align: "center", x: px(960), y: px(560) }), { text_role: "texture", timing: hug });
  const imza = s5.layer("imza", text({ text: "aurmotion", style: signature, color: ink, align: "center", x: px(960), y: px(540) }), { text_role: "read", timing: fill });

  const kanitGor = s5.layer("kanit_gor", text({ text: "Kanıtı gör", style: code, color: ink, align: "center", x: px(960), y: px(690) }), { text_role: "read", timing: fill });

  const hedefOut = hedefKare5.exit({ style: "collapse_edges", into: imza, curve: exit, duration: ms(300), because: "Düzeltilen kare kenarlarından toplanır; nefes, imzadan önce" });
  const imzaIn = imza.enter({ style: "bridge_from", source: hedefKare5, curve: glide, duration: ms(700), because: "Ad, düzeltilen tek karenin biçiminden büyür; imza değişen noktadan doğar" });
  const imzaOut = imza.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Film biterken ad sakin bir çıkışla kâğıda bırakılır" });
  const kanitIn = kanitGor.enter({ style: "reveal", curve: glide, duration: ms(500), because: "Küçük satır imza oturduktan sonra altına yerleşir; ad önce, davet sonra" });
  const kanitOut = kanitGor.exit({ style: "accelerate_out", curve: exit, duration: ms(300), because: "Satır imzayla birlikte kâğıda bırakılır; film sükûnetle biter" });
  s5.transition({ bond: "match_cut", via: hedefKare5, overlap: ms(0), because: "Kullanıcı istedi: kanıttan imzaya eşleşme kesmesi; kanıttaki yeni kod c03b, imza çekiminde aynı yerde düzeltilen kare olarak sürer ve imza ondan büyür" });

  f.constraint("nefes", hedefOut.start.offset(s5.start, ms(300)), "Kesmeden sonra kısa bir nefes; kare önce durur");
  f.constraint("imza_vurusta", imzaIn.start.offset(hedefOut.end, ms(0)), "İmza karenin toplandığı anda, vuruşta büyür: nefes → vuruş");
  f.constraint("kanit_imzadan_sonra", kanitIn.start.after(imzaIn.end, ms(0)), "Kullanıcı istedi: satır imza oturduktan sonra girer");
  f.constraint("kanit_film_sonunda", kanitOut.end.offset(s5.end, ms(0)), "Satır imzayla aynı anda, son karede çıkar");
  f.constraint("imza_film_sonunda", imzaOut.end.offset(s5.end, ms(0)), "İmza filmin son karesine kadar kalır; ad üç saniye ekranda");
});
