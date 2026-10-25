import { beats, fill, fixed, grainGradient, hug, iris, mark, ms, permille, px, script, solid, text, wordSwap } from "@atelier/sdk";

export default script((f) => {
  // Tokens: aurmotion's own toned paper and ink, warm grounds; no default purple-blue (GRS-02).
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const night = f.color("color.night", "#201e1a");
  const sand = f.color("color.sand", "#e6d9c3");
  const straw = f.color("color.straw", "#e3c98f");
  const clay = f.color("color.clay", "#ddbfa8");
  const sage = f.color("color.sage", "#c9cdb2");
  const stone = f.color("color.stone", "#d8d2c6");
  const palMp4 = f.palette("palette.mp4", [paper, sand]);
  const palWebm = f.palette("palette.webm", [sand, straw]);
  const palProres = f.palette("palette.prores", [paper, clay]);
  const palGif = f.palette("palette.gif", [sand, sage]);
  const palPng = f.palette("palette.png", [paper, stone]);
  const palNight = f.palette("palette.night", [ink, night]);

  const [glide, exit, layout, sysEnter] = f.lib("ease.glide", "ease.exit", "ease.layout", "ease.system_enter");

  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
  const markShape = f.asset("mark_aurmotion", { kind: "vector", note: "aurmotion işareti, marka kitinden" });
  const display = f.type("type.display", { font: fontDisplay, size_px: 96, weight: 600, tracking_milli_em: -15, line_height_milli: 1050 });
  const statement = f.type("type.statement", { font: fontDisplay, size_px: 84, weight: 600, tracking_milli_em: -10, line_height_milli: 1050 });

  const film = f.film({
    genre: "feature",
    narrative_contract: "Kullanıcı tek bir belge yazar; aurmotion onu her biçime çıkarır ve her kareyi ölçer; dokunulmayan piksel değişmez.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 90000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // ── shot_17: one document, five outputs ──
  const s17 = film.shot("shot_17", {
    intent: "Tek belge, beş çıkış: 'Export to' etiketi sabit kalır, yalnızca biçim adı ve zemin paleti her vuruşta birlikte değişir. Son addan yarım vuruş sonra iris, işaretin doğacağı noktaya kapanır. Biçim adları ürünün gerçek dışa aktarım listesiyle doğrulanmadan yazılmaz; uymayan ad listeden çıkar.",
    product_truth: "aurmotion'da biçimler ayrı projeler değil, aynı belgenin render çıktılarıdır: etiket ve belge yerinde durur, yalnızca çıkış biçiminin adı değişir.",
    timing: fixed(beats(11, 2)),
    arrange: "parallel",
  });
  const ground = s17.layer("ground", grainGradient({ palette: palMp4, grain: permille(300), flow: permille(60) }), { text_role: "none", timing: fill });
  const label = s17.layer("export_label", text({ text: "Export to", style: display, color: ink, align: "end", x: px(930), y: px(540) }), { text_role: "read", timing: fill });
  // The five names are the director's copy; they must be checked against aurmotion's real export list before release, and a name that is not there leaves the list.
  const swap = s17.layer(
    "format_swap",
    wordSwap({
      words: ["MP4", "WebM", "ProRes", "GIF", "PNG"],
      every: beats(1),
      palettes: [palMp4, palWebm, palProres, palGif, palPng],
      bg_sync: ground,
      style: display,
      color: ink,
      align: "start",
      x: px(970),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  swap.motion("swap_out", "standard", { curve: exit, duration: ms(300), because: "Eski biçim adı hızlanarak çıkar; yeni ad ve zemin paleti en hızlı karede birlikte gelir (T69, T71)" });
  swap.motion("swap_in", "standard", { curve: glide, duration: ms(360), because: "Yeni biçim adı aynı yönden süzülüp yerine oturur; göz etiketin yanında kalır" });
  const irisLayer = s17.layer("iris", iris({ x: px(960), y: px(540), end_size: px(24) }), { text_role: "none", timing: fill });
  const irisClose = irisLayer.motion("close", "exit", { curve: exit, duration: beats(1, 2), because: "Beş çıkışın ardından bakış tek noktaya toplanır; o nokta bir sonraki çekimin işaretidir" });
  f.constraint("swap_with_label", swap.start.offset(label.start, ms(0)), "Etiket ve ilk biçim adı aynı karede durur; cümle tek parça okunur");
  f.constraint("iris_after_last_word", irisClose.start.offset(swap.start, beats(5)), "Son ad tam vuruşunu okutur, iris ondan sonra kapanır");
  f.constraint("iris_on_cut", irisClose.end.offset(s17.end, ms(0)), "İris kesmede noktaya varır; kesme en hızlı karede");

  // ── shot_18: the dot becomes the mark, measures, covers ──
  const s18 = film.shot("shot_18", {
    intent: "Nokta işarete dönüşür; cümle hızla oturur, bir vuruş sonra işaret cümlenin ortasında büyüyüp kelimeleri iki yana iter, son yarım vuruşta kadrajı örter. Cümle itilirken okunmaya devam eder; örtü kelimelere en son ulaşır.",
    product_truth: "aurmotion her kareyi belgenin planına karşı ölçer: hareket telemetrisi her karede süreyi, eğriyi ve okuma süresini okur; işaret bu ölçünün kendisi olarak cümleye girer.",
    timing: fixed(beats(5, 2)),
    arrange: "parallel",
  });
  const measureLine = s18.layer("measure_line", text({ text: "Measure each frame", style: display, color: ink, align: "center", x: px(960), y: px(540) }), { text_role: "read", timing: fill });
  const mark18 = s18.layer("mark", mark({ shape: markShape, color: ink, size: px(24), scale: permille(1000), x: px(960), y: px(540) }), { text_role: "none", timing: fill });
  s18.transition({ bond: "match_cut", via: mark18, overlap: ms(0), because: "İrisin kapandığı nokta aynı konum ve boyutta işarettir; göz yeniden başlamaz" });
  const measureIn = measureLine.enter({ style: "reveal", curve: glide, duration: ms(360), because: "Cümle hızla oturur ki işaret girmeden okunmaya başlasın" });
  const push = mark18.motion("push", "standard", { target: measureLine, split_after_word: 1, to_size: px(96), curve: layout, duration: beats(1), because: "İşaret ölçünün kendisi olarak cümleye girer, kelimeleri iki yana iter; cümle okunmaya devam eder" });
  const cover = mark18.motion("cover", "standard", { to_size: px(2400), curve: exit, duration: beats(1, 2), because: "İşaret kadrajı örter; rengi kesmeden geçip sonraki çekimin koyu alanı olur" });
  f.constraint("line_on_cut", measureIn.start.offset(s18.start, ms(0)), "Cümle kesmeyle girer; nokta zaten yerinde");
  f.constraint("push_one_beat_later", push.start.offset(measureIn.start, beats(1)), "Cümle bir vuruş okunduktan sonra işaret büyür");
  f.constraint("cover_follows_push", cover.start.offset(push.end, ms(0)), "İtme biter bitmez örtü başlar; hareket kesintisiz");
  f.constraint("cover_on_cut", cover.end.offset(s18.end, ms(0)), "Örtü kesmede kadrajı tamamen kapatır");

  // ── shot_19: the promise on the dark field ──
  const s19 = film.shot("shot_19", {
    intent: "Ölçü başında, işaretin koyu alanında vaat tek başına durur ve beş vuruş boyunca okunur; dördüncü vuruşun sonunda cümle kenarlarından içe, doğmakta olan işarete çöker ve son kenarı kesmeyle kaybolur.",
    product_truth: "aurmotion bir düzenlemede kapsam dışındaki her karenin hash eşitliğini kullanıcıya gösterir: dokunulmayan pikselin değişmediği söylenmez, kanıtlanır.",
    timing: fixed(beats(5)),
    arrange: "parallel",
  });
  const field19 = s19.layer("field", grainGradient({ palette: palNight, grain: permille(250), flow: permille(40) }), { text_role: "none", timing: fill });
  const promise = s19.layer("promise", text({ text: "Prove every untouched pixel", style: statement, color: paper, align: "center", x: px(960), y: px(540) }), { text_role: "read", timing: fill });
  const mark19 = s19.layer("mark", mark({ shape: markShape, color: paper, size: px(96), scale: permille(1000), x: px(960), y: px(540) }), { text_role: "none", timing: fill });
  s19.transition({ bond: "persistent", via: field19, overlap: ms(0), because: "Örten işaretin koyu rengi kesmeden geçip vaadin zemini olur" });
  const promiseIn = promise.enter({ style: "reveal", curve: glide, duration: ms(780), because: "Vaat koyu alanda tek odak olarak yerleşir" });
  const promiseOut = promise.exit({ style: "collapse_edges", into: mark19, curve: exit, duration: beats(1), because: "Vaat kenarlarından doğan işarete çöker; söz işarete dönüşür, son kenar kesmede kaybolur" });
  mark19.keyframe("mark19_born", { property: "scale", value: permille(40), at: promiseOut.start.plus(ms(0)) });
  mark19.keyframe("mark19_full", { property: "scale", value: permille(1000), at: promiseOut.end.plus(ms(0)) });
  f.constraint("promise_on_bar", s19.start.snap("bar", ms(0)), "Vaat ölçü başında gelir");
  f.constraint("promise_on_cut", promiseIn.start.offset(s19.start, ms(0)), "Vaat kesmeyle girer; alan zaten koyu");
  f.constraint("promise_hold", promiseOut.start.offset(promiseIn.start, beats(4)), "Vaat dört vuruş okunur; tasarım kararı, yazılır");
  f.constraint("collapse_on_cut", promiseOut.end.offset(s19.end, ms(0)), "Son kenar kesmeyle kaybolur");

  // ── shot_20: lock-up, breath, ink ──
  const s20 = film.shot("shot_20", {
    intent: "İşaret kilit konumuna kayarken 'aurmotion' yanına oturur; kilit en az üç saniye kımıldamadan durur, bu nefestir; ardından vuruşta yarım vuruşluk bir kararma ile film mürekkebe biter.",
    product_truth: "Kilit, filmin bütün sözleşmesini taşıyan işaretin vardığı yerdir: nokta, ölçü, örtü ve vaadin çöktüğü hedef aurmotion'ın kendi işaretiydi.",
    timing: fixed(beats(13, 2)),
    arrange: "parallel",
  });
  s20.layer("field", grainGradient({ palette: palNight, grain: permille(250), flow: permille(40) }), { text_role: "none", timing: fill });
  const mark20 = s20.layer("mark", mark({ shape: markShape, color: paper, size: px(96), scale: permille(1000), x: px(960), y: px(540) }), { text_role: "none", timing: fill });
  const wordmark = s20.layer("wordmark", text({ text: "aurmotion", style: display, color: paper, align: "start", x: px(790), y: px(540) }), { text_role: "read", timing: fill });
  const inkLayer = s20.layer("ink", solid({ color: ink }), { text_role: "none", timing: fill });
  s20.transition({ bond: "persistent", via: mark20, overlap: ms(0), because: "Vaadin çöktüğü işaret aynı konumda kalır ve kilide yerleşir" });
  const wordmarkIn = wordmark.enter({ style: "reveal", curve: glide, duration: ms(600), because: "Ad, kayan işaretin yanına oturur; kilit tek hareketle kurulur" });
  mark20.keyframe("mark20_from", { property: "x", value: px(960), at: s20.start.plus(ms(0)) });
  mark20.keyframe("mark20_lockup", { property: "x", value: px(710), at: wordmarkIn.end.plus(ms(0)) });
  const inkIn = inkLayer.enter({ curve: sysEnter, duration: beats(1, 2), because: "Film vuruşta mürekkebe kararır; kilit nefesten sonra karanlığa bırakılır" });
  f.constraint("wordmark_with_mark", wordmarkIn.start.offset(s20.start, ms(0)), "Ad, işaret kaymaya başladığı karede girer");
  f.constraint("lockup_breath", inkIn.start.after(wordmarkIn.end, ms(3000)), "Kilit en az üç saniye kımıldamadan durur; nefes");
  f.constraint("ink_at_six_beats", inkIn.start.offset(wordmarkIn.start, ms(4000)), "Kararma çekimin altıncı vuruşunda başlar");
  f.constraint("ink_on_beat", inkIn.start.snap("beat", ms(0)), "Kararma vuruşa düşer");
  f.constraint("ink_ends_film", inkIn.end.offset(s20.end, ms(0)), "Film kararmayla biter");

  f.lock("product_name", wordmark.propPath("text"), "Ürünün adı kilitli; ajanlar değiştiremez");
});
