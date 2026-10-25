import {
  beats,
  fill,
  fixed,
  grainGradient,
  hug,
  iris,
  mark,
  ms,
  permille,
  px,
  script,
  solid,
  text,
  wordSwap,
} from "@atelier/sdk";

export default script((f) => {
  // Tokens: toned paper and ink, five warm palettes for the format grounds (no 230–290° hue).
  const paper = f.color("color.paper", "#efe9dd");
  const ink = f.color("color.ink", "#16130f");
  const ochreLight = f.color("color.ochre_light", "#e9dcc4");
  const ochreDeep = f.color("color.ochre_deep", "#d9b98a");
  const clayLight = f.color("color.clay_light", "#e6d3c9");
  const clayDeep = f.color("color.clay_deep", "#c98a6e");
  const sageLight = f.color("color.sage_light", "#dfe2d4");
  const sageDeep = f.color("color.sage_deep", "#9fae8a");
  const roseLight = f.color("color.rose_light", "#e8d6d6");
  const roseDeep = f.color("color.rose_deep", "#b98585");
  const stoneLight = f.color("color.stone_light", "#e0dcd2");
  const stoneDeep = f.color("color.stone_deep", "#8f8a7c");
  const palMp4 = f.palette("palette.mp4", [ochreLight, ochreDeep]);
  const palMov = f.palette("palette.mov", [clayLight, clayDeep]);
  const palWebm = f.palette("palette.webm", [sageLight, sageDeep]);
  const palGif = f.palette("palette.gif", [roseLight, roseDeep]);
  const palPng = f.palette("palette.png", [stoneLight, stoneDeep]);

  const [smooth, snappy, glide, exit, standard] = f.lib(
    "spring.smooth",
    "spring.snappy",
    "ease.glide",
    "ease.exit",
    "ease.system_standard",
  );

  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL, stüdyo kütüphanesi" });
  const markShape = f.asset("mark_aurmotion", { kind: "vector", note: "aurmotion işareti, marka kitinden" });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 88,
    weight: 600,
    tracking_milli_em: -10,
    line_height_milli: 1050,
  });

  const film = f.film({
    genre: "feature",
    narrative_contract:
      "Kullanıcı tek bir belge yazar, aurmotion onu her biçime çıkarır ve her kareyi ölçer; dokunulmayan piksel değişmez.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 90000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // s17: Export to, five formats on the beat, iris to the mark's point.
  const s17 = film.shot("s17", {
    intent:
      "Tek belgenin kaç biçime çıktığını sayarak göstermek. «Export to» etiketi sabit kalır, biçim adı her vuruşta değişir ve zemin paleti kelimeyle aynı karede değişir. Beşinci kelimeden yarım vuruş sonra iris, işaretin konumundaki noktaya kapanır. Biçim listesi, render hattının gerçek çıktılarıyla yazılmadan önce doğrulanmalıdır (GRS-16). Bir vuruşluk kelime penceresi bilinçli bir seçimdir: TYP-01 uyarısı kabul edilir, sert eşik aşılmaz.",
    product_truth:
      "aurmotion yazılan tek belgeden her biçimi aynı deterministik render ile çıkarır. Biçim değişir, belge ve sahneler değişmez.",
    timing: fixed(beats(5)),
    arrange: "parallel",
  });
  const ground = s17.layer(
    "s17_ground",
    grainGradient({ palette: palMp4, grain: permille(220), flow: permille(60) }),
    { text_role: "none", timing: fill },
  );
  const label = s17.layer(
    "s17_label",
    text({ text: "Export to", style: display, color: ink, align: "end", x: px(930), y: px(540) }),
    { text_role: "read", timing: fill },
  );
  const format = s17.layer(
    "s17_format",
    wordSwap({
      words: ["MP4", "MOV", "WebM", "GIF", "PNG"],
      every: beats(1),
      palettes: [palMp4, palMov, palWebm, palGif, palPng],
      bg_sync: ground,
      style: display,
      color: ink,
      align: "start",
      x: px(970),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  const swapOut = format.motion("swap_out", "standard", {
    curve: exit,
    duration: ms(280),
    because: "Eski biçim adı hızlanarak çıkar; yenisi ve zemin paleti en hızlı karede gelir (T69, T71)",
  });
  const swapIn = format.motion("swap_in", "standard", {
    curve: glide,
    duration: ms(360),
    because: "Yeni biçim adı aynı yönden süzülüp yerine oturur; bir sonraki değişimden önce durulur",
  });
  const theIris = s17.layer(
    "s17_iris",
    iris({ x: px(960), y: px(540), end_size: px(24) }),
    { text_role: "none", timing: fill },
  );
  const irisClose = theIris.motion("close", "exit", {
    curve: exit,
    duration: beats(1, 2),
    because: "İris, işaretin doğacağı noktaya kapanır; göz s18'e o noktadan girer",
  });
  f.constraint("s17_label_format_together", format.start.offset(label.start, ms(0)), "Etiket ve biçim adı tek cümledir; aynı karede başlar");
  f.constraint("s17_iris_after_fifth", irisClose.start.offset(format.start, beats(9, 2)), "Beşinci kelimeden yarım vuruş sonra iris kapanmaya başlar");
  f.constraint("s17_iris_on_cut", irisClose.end.offset(s17.end, ms(0)), "İris kesmede kapanmış olur; nokta s18'in ilk karesine taşınır");

  // s18: the dot becomes the mark, pushes the sentence apart, then covers the frame.
  const s18 = film.shot("s18", {
    intent:
      "Ölçümü cümlenin içinde fiziksel bir eylem olarak göstermek. «Measure each frame» noktanın çevresinde belirir. İşaret, «Measure» ile «each frame» arasında büyür ve kelimeleri kendi genişliği kadar iter. Cümle okunduktan sonra işaret büyümeyi sürdürür ve kadrajı örter; örtüş, s19'un başladığı ölçü başı vuruşunda tamamlanır.",
    product_truth:
      "aurmotion her kareyi telemetriyle ölçer (süre, eğri, okuma süresi, aynı karedeki girişler) ve yönetmenin planını bu ölçümle karşılaştırır. Bu çekimdeki itiş de ölçülen o hareketlerden biridir.",
    timing: fixed(beats(3)),
    arrange: "parallel",
  });
  s18.transition({
    bond: "match_cut",
    via: theIris,
    overlap: ms(0),
    because: "Eşleşme kesmesi: irisin kapandığı nokta aynı yerde işarete dönüşür; göz yeniden başlamaz",
  });
  const line18 = s18.layer(
    "s18_line",
    text({ text: "Measure each frame", style: display, color: ink, align: "center", x: px(960), y: px(540) }),
    { text_role: "read", timing: fill },
  );
  const mark18 = s18.layer(
    "s18_mark",
    mark({ shape: markShape, color: ink, size: px(24), scale: permille(1000), x: px(960), y: px(540) }),
    { text_role: "none", timing: fill },
  );
  const line18In = line18.enter({
    style: "reveal",
    curve: glide,
    duration: ms(400),
    because: "Cümle noktanın çevresinde belirir; plan 400 ms'lik bir yerleşme ister",
  });
  const push = mark18.motion("push", "standard", {
    target: line18,
    split_after_word: 1,
    to_size: px(120),
    curve: snappy,
    because: "İşaret «Measure» ile «each frame» arasında büyür ve kelimeleri iter: ölçüm fiziksel bir eylemdir",
  });
  const cover = mark18.motion("cover", "standard", {
    to_size: px(2600),
    curve: smooth,
    because: "Cümle okunduktan sonra işaret kadrajı örter; rengi s19'un koyu alanı olur",
  });
  f.constraint("s18_push_at_cut", push.start.offset(s18.start, ms(0)), "Nokta kesmenin ilk karesinde işaret olarak büyümeye başlar");
  f.constraint("s18_line_with_push", line18In.start.offset(push.start, ms(0)), "Cümle ve itiş tek olaydır; aynı karede başlar");
  f.constraint("s18_read_before_cover", cover.start.after(line18In.end, ms(1059)), "Cümle 18 karakter ÷ 17 kadar okunur, sonra örtüş başlar (TYP-01)");
  f.constraint("s18_cover_on_cut", cover.end.offset(s18.end, ms(0)), "Örtüş kesmede tamamlanır; koyu alan s19'a taşınır");
  f.constraint("s18_end_on_bar", s18.end.snap("bar", ms(0)), "Kesme ölçü başına düşer");

  // s19: the promise on the dark field, then it collapses into the mark.
  const s19 = film.shot("s19", {
    intent:
      "Filmin vaadi. Ölçü başında, koyu alanda tek bir cümle beş vuruş boyunca okunacak kadar durur; başka hiçbir şey kıpırdamaz. Sonra cümle kenarlarından işarete çöker: kanıt, markanın içine girer.",
    product_truth:
      "aurmotion cerrahi bir düzeltmeden sonra değişen kare aralıklarını ve kapsam dışındaki her karenin hash eşitliğini kullanıcıya rapor olarak gösterir. Dokunulmayan pikselin değişmediğini vaat etmez, kanıtlar.",
    timing: fixed(beats(5)),
    arrange: "parallel",
  });
  s19.transition({
    bond: "persistent",
    via: mark18,
    overlap: ms(0),
    because: "Kalıcı renk alanı: kadrajı örten işaretin mürekkebi s19'un koyu alanı olarak sürer",
  });
  s19.layer("s19_field", solid({ color: ink }), { text_role: "none", timing: fill });
  const mark19 = s19.layer(
    "s19_mark",
    mark({ shape: markShape, color: paper, size: px(80), scale: permille(1000), x: px(760), y: px(600) }),
    { text_role: "none", timing: fill },
  );
  const line19 = s19.layer(
    "s19_line",
    text({ text: "Prove every untouched pixel", style: display, color: paper, align: "center", x: px(960), y: px(450) }),
    { text_role: "read", timing: fill },
  );
  const line19In = line19.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Vaat ölçü başında koyu alana yerleşir; tek odak",
  });
  const line19Out = line19.exit({
    style: "collapse_edges",
    into: mark19,
    curve: exit,
    duration: ms(400),
    because: "Cümle kenarlarından işarete çöker: kanıt markanın içine girer",
  });
  f.constraint("s19_line_on_cut", line19In.start.offset(s19.start, ms(0)), "Vaat kesmeyle, ölçü başında girer");
  f.constraint("s19_collapse_on_cut", line19Out.end.offset(s19.end, ms(0)), "Çöküş kesmede biter; işaret s20'ye taşınır");
  f.constraint("s19_start_on_bar", s19.start.snap("bar", ms(0)), "Vaat ölçü başında başlar");

  // s20: lock-up, breath, fade to ink on the beat.
  const s20 = film.shot("s20", {
    intent:
      "Kilit ve kapanış. İşaretin yanında «aurmotion» adı yerine oturur. Kilit en az üç saniye nefes alır; sonra mürekkebe kararma vuruşta tamamlanır ve film karanlıkta biter.",
    product_truth:
      "Biçimlere çıkan, ölçülen ve kanıtlanan her şey aurmotion'ın kendi işaretine çöker. Kilit, adı ajanların değiştiremediği ürünle kapanır.",
    timing: fixed(beats(13, 2)),
    arrange: "parallel",
  });
  s20.transition({
    bond: "persistent",
    via: mark19,
    overlap: ms(0),
    because: "Kalıcı öğe: cümlenin çöktüğü işaret kıpırdamadan kilidin parçası olur",
  });
  s20.layer("s20_field", solid({ color: ink }), { text_role: "none", timing: fill });
  s20.layer(
    "s20_mark",
    mark({ shape: markShape, color: paper, size: px(80), scale: permille(1000), x: px(760), y: px(600) }),
    { text_role: "none", timing: fill },
  );
  const name = s20.layer(
    "s20_name",
    text({ text: "aurmotion", style: display, color: paper, align: "start", x: px(830), y: px(600) }),
    { text_role: "read", timing: fill },
  );
  const inkLayer = s20.layer("s20_ink", solid({ color: ink }), { text_role: "none", timing: fill });
  const nameIn = name.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Ad işaretin yanında yerine oturur; kilit tamamlanır",
  });
  const inkIn = inkLayer.enter({
    curve: standard,
    duration: ms(400),
    because: "Kilit mürekkebe kararır; film karanlıkta, vuruşta biter",
  });
  f.constraint("s20_name_on_cut", nameIn.start.offset(s20.start, ms(0)), "Ad, kesmede duran işaretle aynı karede başlar");
  f.constraint("s20_breath", inkIn.start.after(nameIn.end, ms(3000)), "Kilit en az üç saniye nefes alır (MRK-02)");
  f.constraint("s20_ink_at_beat_six", inkIn.end.offset(s20.start, beats(6)), "Kararma çekimin altıncı vuruşunda tamamlanır");
  f.constraint("s20_ink_on_beat", inkIn.end.snap("beat", ms(0)), "Kararma vuruşa düşer");

  f.lock("product_name", name.propPath("text"), "Ürünün adı kilitli; ajanlar değiştiremez");
});
