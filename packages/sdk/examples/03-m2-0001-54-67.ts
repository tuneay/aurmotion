// `spec/ornekler/03-m2-0001-54-67.json`: M2, the 54–67 s section of 0001 with our own brand.
// Word swaps on the beat, an iris into the mark, the mark pushes a sentence and covers the frame,
// the promise collapses into the mark, the lock-up, the blackout.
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
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const w1 = f.palette("palette.w1", ["#c9b8a6", "#8f6f5a"]);
  const w2 = f.palette("palette.w2", ["#9fb3a8", "#5d7a6e"]);
  const w3 = f.palette("palette.w3", ["#c7a0a0", "#8a5a5e"]);
  const w4 = f.palette("palette.w4", ["#a9b4c2", "#6a7889"]);
  const w5 = f.palette("palette.w5", ["#d4c08e", "#9a7f3f"]);
  const field = f.palette("palette.field", ["#2b2925", "#141311"]);
  const [smooth, glide, exit] = f.lib("spring.smooth", "ease.glide", "ease.exit");
  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Görüntü yazısı; P2'de doğrulanan çekirdek aileden atanacak",
  });
  const logo = f.asset("logo_mark", {
    kind: "vector",
    note: "aurmotion işareti; A6.1'de logo yönü belirlenince çizilecek, o zamana kadar boş",
  });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 96,
    weight: 600,
    tracking_milli_em: -15,
    line_height_milli: 1050,
  });

  const film = f.film({
    genre: "feature",
    narrative_contract:
      "Kullanıcı tek bir belge yazar, aurmotion onu her biçime çıkarır ve her kareyi ölçer, dokunulmayan piksel değişmez.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 90000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // 17: export to … ProRes, H.264, WebM, GIF, Lottie; the iris closes onto the next mark.
  const s17 = film.shot("s17", {
    intent: "Dışa aktarım genişliğini vuruşla göster",
    product_truth: "aurmotion aynı belgeden ProRes, H.264, WebM, GIF ve Lottie çıktısı üretir",
    timing: hug,
    arrange: "parallel",
  });
  const bg = s17.layer(
    "s17_bg",
    grainGradient({ palette: w1, grain: permille(60), flow: permille(300) }),
    {
      text_role: "none",
      timing: fill,
    },
  );
  s17.layer(
    "s17_label",
    text({ text: "Export to", style: display, color: ink, align: "end", x: px(930), y: px(540) }),
    { text_role: "read", timing: fill },
  );
  const words = s17.layer(
    "s17_words",
    wordSwap({
      words: ["ProRes", "H.264", "WebM", "GIF", "Lottie"],
      every: beats(1),
      palettes: [w1, w2, w3, w4, w5],
      bg_sync: bg,
      style: display,
      color: ink,
      align: "start",
      x: px(990),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  words.motion("swap_out", "standard", {
    curve: exit,
    duration: ms(270),
    because: "Eski kelime hızlanarak çıkar; takas vuruşta, en hızlı karede olur",
  });
  words.motion("swap_in", "standard", {
    curve: glide,
    duration: ms(360),
    because: "Yeni kelime vuruşla aynı yönden süzülerek oturur",
  });
  const irisLayer = s17.layer("s17_iris", iris({ x: px(960), y: px(540), end_size: px(48) }), {
    text_role: "none",
    timing: fill,
  });
  const close = irisLayer.motion("close", "exit", {
    curve: exit,
    duration: ms(270),
    because: "Sahne bir noktaya kapanır; nokta bir sonraki sahnenin işaretine dönüşür",
  });

  // 18: the mark grows inside the sentence and pushes its words apart, then covers the frame.
  const s18 = film.shot("s18", {
    intent: "Ölçmenin ürünün içinde olduğunu göster",
    product_truth: "aurmotion her render'ı linter'lar ve hareket telemetrisiyle ölçer",
    timing: hug,
    arrange: "parallel",
  });
  const s18Mark = s18.layer(
    "s18_mark",
    mark({ shape: logo, color: ink, size: px(48), scale: permille(1000), x: px(960), y: px(540) }),
    { text_role: "none", timing: fill },
  );
  const line18 = s18.layer(
    "s18_line",
    text({
      text: "Measure each frame",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  const push = s18Mark.motion("push", "standard", {
    target: line18,
    split_after_word: 1,
    to_size: px(220),
    curve: smooth,
    because:
      "İşaret kelimelerin arasında büyür ve onları iter; ölçümün cümlenin ortasında olduğunu gösterir",
  });
  const cover = s18Mark.motion("cover", "standard", {
    to_size: px(2300),
    curve: exit,
    duration: ms(300),
    because: "İşaret kadrajı örter; bir sonraki sahnenin zemini olur",
  });
  const line18In = line18.enter({
    style: "reveal",
    curve: glide,
    duration: ms(360),
    because: "Cümle işaretin iki yanında yerleşir",
  });
  const line18Out = line18.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Büyüyen işaret cümleyi örter",
  });
  s18.transition({
    bond: "persistent_element",
    via: s18Mark,
    overlap: ms(0),
    because: "İrisin kapandığı nokta işarete dönüşür; göz aynı nesneyi izler",
  });

  // 19: the promise, on the downbeat; it collapses from its edges into the lock-up's mark.
  const s19 = film.shot("s19", {
    intent: "Kanıtın ürünün vaadi olduğunu söyle",
    product_truth: "aurmotion cerrahi düzenlemede kapsam dışı karelerin hash eşitliğini raporlar",
    timing: fixed(beats(5)),
    arrange: "parallel",
  });
  const fieldLayer = s19.layer(
    "s19_field",
    grainGradient({ palette: field, grain: permille(60), flow: permille(200) }),
    { text_role: "none", timing: fill },
  );
  const line19 = s19.layer(
    "s19_line",
    text({
      text: "Prove every untouched pixel",
      style: display,
      color: paper,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  line19.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Vaat cümlesi vuruşla yerleşir",
  });
  s19.transition({
    bond: "persistent_element",
    via: fieldLayer,
    overlap: ms(0),
    because: "Kadrajı örten işaret, bu sahnenin zemin alanına dönüşür",
  });

  // 20: the lock-up and the blackout.
  const s20 = film.shot("s20", {
    intent: "Markayı kilitle ve filmi kapat",
    product_truth: "Ürünün adı aurmotion",
    timing: fixed(beats(13, 2)),
    arrange: "parallel",
  });
  const s20Mark = s20.layer(
    "s20_mark",
    mark({ shape: logo, color: ink, size: px(48), scale: permille(1000), x: px(960), y: px(540) }),
    { text_role: "none", timing: fill },
  );
  const wordmark = s20.layer(
    "s20_wordmark",
    text({
      text: "aurmotion",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(640),
    }),
    { text_role: "read", timing: fill },
  );
  const wordmarkIn = wordmark.enter({
    style: "bridge_from",
    source: s20Mark,
    curve: glide,
    duration: ms(600),
    because: "Ad, işaretin altından açılır; işaret ve ad tek kilit olur",
  });
  const blackout = s20.layer("s20_blackout", solid({ color: ink }), {
    text_role: "none",
    timing: hug,
  });
  blackout.enter({
    curve: glide,
    duration: ms(780),
    because: "Film mürekkep rengine kararır; kapanış nefesi",
  });
  s20.transition({
    bond: "persistent_element",
    via: s20Mark,
    overlap: ms(0),
    because: "Çöken cümle işarete dönüşür; açılıştaki iris noktasıyla kitap ayracı kurar",
  });
  line19.exit({
    style: "collapse_edges",
    into: s20Mark,
    curve: exit,
    duration: ms(450),
    because: "Cümle kenarlarından içe çöker ve bir sonraki sahnenin işaretine dönüşür",
  });

  f.constraint(
    "words_on_beat",
    words.start.snap("beat", ms(0)),
    "İlk kelime vuruşta görünür; takaslar vuruş ızgarasına oturur",
  );
  f.constraint(
    "iris_after_last_word",
    close.start.after(words.start, beats(5)),
    "Beş kelimenin her biri bir vuruş ekranda kalır; iris sonuncusundan sonra kapanır",
  );
  f.constraint("iris_on_beat", close.start.snap("beat", ms(0)), "İris vuruşta kapanmaya başlar");
  f.constraint(
    "push_with_text",
    push.start.offset(line18In.end, ms(0)),
    "İşaret, cümle oturduğu anda kelimeleri itmeye başlar",
  );
  f.constraint(
    "cover_with_exit",
    cover.start.offset(line18Out.start, ms(0)),
    "Cümlenin çıkışı, işaretin kadrajı örtmesidir; ikisi aynı hareket",
  );
  f.constraint(
    "prove_on_downbeat",
    s19.start.snap("bar", ms(0)),
    "Vaat sahnesi ölçü başında açılır (nefes → vuruş)",
  );
  f.constraint(
    "blackout_after_lockup",
    blackout.start.after(wordmarkIn.end, ms(600)),
    "Kilit, kararmadan önce nefes alır",
  );
  f.constraint("blackout_on_beat", blackout.start.snap("beat", ms(0)), "Kararma vuruşta başlar");
  f.constraint(
    "blackout_to_end",
    s20.end.offset(blackout.end, ms(0)),
    "Kararma filmin sonuna kadar sürer",
  );

  f.lock("wordmark_text", wordmark.propPath("text"), "Ürünün adı; ajanlar değiştiremez");
});
