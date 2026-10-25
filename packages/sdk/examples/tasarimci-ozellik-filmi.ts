// A feature film written by hand the way a motion designer works (docs/beyin-motion-designer-
// incelemesi.md §2): the shot list, the beat grid, the frame and the type scale came first, then
// this script. Not one of `spec/ornekler`'s documents; the examples test does not build it.
//
// The data is real: a 10 s, 24 fps film of 240 frames whose one spring changes from
// `spring.bouncy` to `spring.snappy`; frames 121–142 change, 218 stay bit for bit
// (`apps/site/src/content/proof.ts`, pinned by `apps/site/test/proof.test.ts`). The colours and
// faces are the product's and the brand's: ground `#020202` and the simge from ADR 0023, the
// change band's colour from the product's `ai-start` token (`packages/tokens/tokens.json`), bar
// and label greys from `text-tertiary` and `text-secondary`; Hanken Grotesk (the wordmark's face)
// and IBM Plex Mono for the token names. The bars and the simge's parts are vector assets drawn
// from that data and that geometry (`docs/beyin-incelemesi/varliklar/`).
import { beats, fill, fixed, hug, mark, ms, permille, px, script, text } from "@atelier/sdk";

// The strip: 240 bars, pitch 6 px, bar 4 px, 160 px tall at scale 1, with a tick every 24
// frames (one second) 10 px above and below (`varliklar/uret.py`).
const STRIP_W = 239 * 6 + 4; // 1438: the strip's extent, its longest side
const STRIP_MID = STRIP_W / 2; // 719: the strip's anchor, in strip px
const SEG_MID = (121 * 6 + (142 * 6 + 4)) / 2; // 791: the 22 changed bars' anchor, in strip px
const BAR_H = 160; // the segment's extent: taller than it is wide (130 px)
// The simge at 1.25 px per ADR 0023 unit: 120 px tall, the height of the strip at 0.75, so the
// 22 bars and the stem are the same height at the cut into the lock-up.
const U = 1.25;

export default script((f) => {
  const ground = f.color("color.ground", "#020202");
  const bright = f.color("color.bright", "#fafafa");
  const quiet = f.color("color.quiet", "#ababab");
  const bar = f.color("color.bar", "#868686");
  const change = f.color("color.change", "#54fc93");
  const [snappy, glide, exit, layout] = f.lib(
    "spring.snappy",
    "ease.glide",
    "ease.exit",
    "ease.layout",
  );
  const sans = f.asset("font_sans", {
    kind: "font",
    note: "Hanken Grotesk (wght 100–900), SIL OFL 1.1; fonts/manifest.json, aile hanken-grotesk, commit eff37d1. Kelime işaretinin yüzü (ADR 0023).",
  });
  const mono = f.asset("font_mono", {
    kind: "font",
    note: "IBM Plex Mono Var, SIL OFL 1.1; fonts/manifest.json, aile ibm-plex-mono, commit 71f5589. Token adları için.",
  });
  const stripShape = f.asset("strip", {
    kind: "vector",
    note: "Kanıt filminin 240 karesi, kare başına bir çubuk (docs/beyin-incelemesi/varliklar/strip.svg); kendi eserimiz, veriden çizildi.",
  });
  const segmentShape = f.asset("segment", {
    kind: "vector",
    note: "Düzenlemenin değiştirdiği 22 kare, 121–142 (varliklar/segment.svg); kendi eserimiz.",
  });
  const circleShape = f.asset("simge_circle", {
    kind: "vector",
    note: "Simgenin dairesi, ADR 0023 ölçüleriyle (varliklar/simge-daire.svg).",
  });
  const stemShape = f.asset("simge_stem", {
    kind: "vector",
    note: "Simgenin gövdesi, ADR 0023 ölçüleriyle (varliklar/simge-govde.svg).",
  });
  const sparkleShape = f.asset("simge_sparkle", {
    kind: "vector",
    note: "Simgenin parıltısı, ADR 0023 ölçüleriyle (varliklar/simge-parilti.svg).",
  });
  // The type scale: hero numeral 280, wordmark 158 (the simge is 0.76 em, ADR 0023), token line
  // 60, labels 44 and 48. Ratio hero to label 5.8 (TYP-13 asks for at least 2).
  const tHero = f.type("type.hero", {
    font: sans,
    size_px: 280,
    weight: 700,
    tracking_milli_em: -30,
    line_height_milli: 1000,
  });
  const tWordmark = f.type("type.wordmark", {
    font: sans,
    size_px: 158,
    weight: 700,
    tracking_milli_em: -35,
    line_height_milli: 1000,
  });
  const tLabel = f.type("type.label", {
    font: sans,
    size_px: 44,
    weight: 500,
    tracking_milli_em: -5,
    line_height_milli: 1200,
  });
  const tCode = f.type("type.code", {
    font: mono,
    size_px: 60,
    weight: 450,
    tracking_milli_em: 0,
    line_height_milli: 1200,
  });

  const film = f.film({
    genre: "feature",
    narrative_contract:
      "Tasarımcı 240 karelik bir filmde tek bir yayı sakinleştirir, aurmotion yalnızca o yayın değdiği 22 kareyi yeniden çizer, kalan 218 karenin bit bit aynı kaldığı kanıtlanır.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: ground,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // ── s1 · the film as an object (0.0–2.0 s) ──
  const s1 = film.shot("s1_serit", {
    intent:
      "Nesneyi kur: 10 saniyelik bir film, kare başına bir çubuk; göz şeridin tamamını bir bakışta okur.",
    product_truth:
      "aurmotion bir filmi kare kare ölçer: 240 karenin her biri kendi hash'iyle tutulur.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const strip1 = s1.layer(
    "serit",
    mark({
      shape: stripShape,
      color: bar,
      size: px(STRIP_W),
      scale: permille(1000),
      x: px(960),
      y: px(500),
    }),
    { text_role: "none", timing: fill },
  );
  const settleFrom = strip1.keyframe("oturma_basi", {
    property: "scale",
    at: s1.start.plus(ms(0)),
    value: permille(960),
  });
  strip1.keyframe("oturma_sonu", {
    property: "scale",
    at: s1.start.plus(ms(780)),
    value: permille(1000),
    from: settleFrom,
    curve: glide,
  });
  const label1 = s1.layer(
    "etiket_film",
    text({
      text: "240 kare, 10 saniye.",
      style: tLabel,
      color: quiet,
      align: "start",
      x: px(960 - STRIP_MID),
      y: px(347),
    }),
    { text_role: "read", timing: fill },
  );
  const label1In = label1.enter({
    style: "reveal",
    curve: glide,
    duration: ms(480),
    because: "Şerit oturunca adı yazılır: bu çubuklar bir filmin kareleri",
  });
  f.constraint(
    "s1_etiket",
    label1In.start.offset(s1.start, ms(250)),
    "Şerit ilk çeyrek saniyede yerleşir, ad ondan sonra gelir",
  );

  // ── s2 · the change, close (2.0–4.5 s) ──
  const s2 = film.shot("s2_degisiklik", {
    intent:
      "Kullanıcının eylemi: yayın indiği karelere yaklaş, zıplayan yay sakin olanla değişir, değdiği kareler yanar.",
    product_truth:
      "aurmotion'da düzeltme bir hareket token'ıdır: spring.bouncy spring.snappy olur ve yalnızca o yayın sürdüğü kareler etkilenir.",
    timing: fixed(beats(5)),
    arrange: "parallel",
  });
  const CLOSE = 4; // the strip at 4×: 50 bars across the frame, the 22 in the middle
  const stripClose = s2.layer(
    "serit_yakin",
    mark({
      shape: stripShape,
      color: bar,
      size: px(STRIP_W),
      scale: permille(CLOSE * 1000),
      x: px(960 - (SEG_MID - STRIP_MID) * CLOSE),
      y: px(420),
    }),
    { text_role: "none", timing: fill },
  );
  const segClose = s2.layer(
    "degisen_yakin",
    mark({
      shape: segmentShape,
      color: change,
      size: px(BAR_H),
      scale: permille(CLOSE * 1000),
      x: px(960),
      y: px(420),
    }),
    { text_role: "none", timing: fill },
  );
  // The token line: monospace so the two names have the same width and the line never moves;
  // 60 px gives a whole-pixel advance (0.6 em = 36 px): "spring." 252 px, the name 216 px.
  const lineStart = 960 - (13 * 36) / 2;
  s2.layer(
    "token_on",
    text({
      text: "spring.",
      style: tCode,
      color: quiet,
      align: "start",
      x: px(lineStart),
      y: px(870),
    }),
    { text_role: "read", timing: fill },
  );
  const oldName = s2.layer(
    "token_eski",
    text({
      text: "bouncy",
      style: tCode,
      color: bright,
      align: "start",
      x: px(lineStart + 7 * 36),
      y: px(870),
    }),
    { text_role: "read", timing: hug },
  );
  const oldOut = oldName.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(270),
    because: "Zıplayan yay hızlanarak çıkar; yenisi en hızlı karede yerine geçer (T69, T71)",
  });
  const newName = s2.layer(
    "token_yeni",
    text({
      text: "snappy",
      style: tCode,
      color: bright,
      align: "start",
      x: px(lineStart + 7 * 36),
      y: px(870),
    }),
    { text_role: "read", timing: fill },
  );
  f.constraint(
    "s2_takas_vurusta",
    oldOut.end.offset(s2.start, beats(3)),
    "Takas çekimin üçüncü vuruşunda: okunacak kadar beklenir, sonra vuruşta değişir",
  );
  f.constraint(
    "s2_yeni_kesmede",
    newName.start.offset(oldOut.end, ms(0)),
    "Yeni ad eskinin en hızlı karesinde gelir; göz değişimi değil hareketi görür",
  );
  f.constraint(
    "s2_kareler_yanar",
    segClose.start.offset(newName.start, beats(1)),
    "Neden önce, sonuç bir vuruş sonra: yay değişir, değdiği kareler yanar",
  );
  s2.transition({
    bond: "persistent_element",
    via: stripClose,
    overlap: ms(0),
    because: "Aynı şerit, dört kat yakından: kesme ölçekte, nesne aynı",
  });

  // ── s3 · the scope and the proof, wide, one continuous shot (4.5–10.0 s) ──
  const s3 = film.shot("s3_kanit", {
    intent:
      "Kapsamı ve kanıtı göster: 240 karenin yalnızca 22'si yandı; kamera geri çekilir, 218 kare aynı kalır.",
    product_truth:
      "aurmotion bir düzenlemeden sonra yalnızca değişen kareleri yeniden render eder ve kapsam dışındaki 218 karenin hash'inin aynı olduğunu raporlar.",
    timing: fixed(beats(11)),
    arrange: "parallel",
  });
  const strip3 = s3.layer(
    "serit_genis",
    mark({
      shape: stripShape,
      color: bar,
      size: px(STRIP_W),
      scale: permille(1000),
      x: px(960),
      y: px(500),
    }),
    { text_role: "none", timing: fill },
  );
  const seg3 = s3.layer(
    "degisen",
    mark({
      shape: segmentShape,
      color: change,
      size: px(BAR_H),
      scale: permille(1000),
      x: px(960 + SEG_MID - STRIP_MID),
      y: px(500),
    }),
    { text_role: "none", timing: fill },
  );
  const only = s3.layer(
    "etiket_yalnizca",
    text({
      text: "Yalnızca 22 kare.",
      style: tLabel,
      color: change,
      align: "center",
      x: px(960 + SEG_MID - STRIP_MID),
      y: px(653),
    }),
    { text_role: "read", timing: hug },
  );
  const onlyIn = only.enter({
    style: "reveal",
    curve: glide,
    duration: ms(480),
    because: "Yanan bandın sayısı, bandın hemen altında: ölçek bir bakışta okunur",
  });
  const onlyOut = only.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(270),
    because: "Etiket hızlanarak çıkar; kamera geri çekilmeden kadraj boşalır",
  });
  f.constraint(
    "s3_etiket_vurusta",
    onlyIn.start.offset(s3.start, beats(1)),
    "Kesmeden bir vuruş sonra: önce göz bandı bulur, sonra sayıyı okur",
  );
  f.constraint(
    "s3_etiket_cikar",
    onlyOut.start.offset(s3.start, ms(2250)),
    "Etiket kamera hareketinden hemen önce çıkar",
  );
  // The pull-back: a camera move made of the same keyframes on the two layers. Both scale about
  // their own anchors, so the segment's x travels with the strip's scale and stays on its bars.
  const PULL = 0.75;
  const moveStart = s3.start.plus(ms(2500));
  const moveEnd = s3.start.plus(ms(2500 + 630));
  for (const [layer, x0, x1] of [
    [strip3, 960, 960],
    [seg3, 960 + SEG_MID - STRIP_MID, 960 + (SEG_MID - STRIP_MID) * PULL],
  ] as const) {
    const s0 = layer.keyframe("cekil_olcek_0", {
      property: "scale",
      at: moveStart,
      value: permille(1000),
    });
    layer.keyframe("cekil_olcek_1", {
      property: "scale",
      at: moveEnd,
      value: permille(PULL * 1000),
      from: s0,
      curve: layout,
    });
    const y0 = layer.keyframe("cekil_y_0", { property: "y", at: moveStart, value: px(500) });
    layer.keyframe("cekil_y_1", {
      property: "y",
      at: moveEnd,
      value: px(300),
      from: y0,
      curve: layout,
    });
    if (x0 !== x1) {
      const xk = layer.keyframe("cekil_x_0", { property: "x", at: moveStart, value: px(x0) });
      layer.keyframe("cekil_x_1", {
        property: "x",
        at: moveEnd,
        value: px(x1),
        from: xk,
        curve: layout,
      });
    }
  }
  const hero = s3.layer(
    "sayi_218",
    text({
      text: "218",
      style: tHero,
      color: bright,
      align: "start",
      x: px(Math.round(960 - STRIP_MID * PULL)),
      y: px(558),
    }),
    { text_role: "read", timing: fill },
  );
  const heroIn = hero.enter({
    style: "bridge_from",
    source: strip3,
    curve: glide,
    duration: ms(600),
    because: "Aynı kalan 218 kare şeridin içinden sayı olarak açılır (T01)",
  });
  const same = s3.layer(
    "etiket_ayni",
    text({
      text: "kare bit bit aynı.",
      style: tLabel,
      color: quiet,
      align: "start",
      x: px(Math.round(960 - STRIP_MID * PULL)),
      y: px(720),
    }),
    { text_role: "read", timing: fill },
  );
  const sameIn = same.enter({
    style: "reveal",
    curve: glide,
    duration: ms(480),
    because: "Sayının ne saydığı, sayı oturur oturmaz yazılır",
  });
  f.constraint(
    "s3_sayi",
    heroIn.start.offset(s3.start, ms(3250)),
    "Kamera durduktan sonra, vuruşun yarısında",
  );
  f.constraint("s3_ayni", sameIn.start.offset(heroIn.end, ms(0)), "Sayı oturduğu anda adı gelir");
  s3.transition({
    bond: "persistent_element",
    via: seg3,
    overlap: ms(0),
    because: "Yanan 22 kare yakından uzağa kesmeden geçer: aynı band, 240 karenin içinde",
  });

  // ── s4 · the lock-up: the 22 frames become the simge's stem (10.0–14.5 s) ──
  const s4 = film.shot("s4_imza", {
    intent:
      "İmza: değişen kareler simgenin gövdesine iner, daire soldan gelir, parıltı en son oturur; ad gövdeden açılır.",
    product_truth:
      "aurmotion'ın simgesi, düzeltilen karelerin kendisinden kurulur: değişen tek band markanın gövdesi olur.",
    timing: fixed(beats(9)),
    arrange: "parallel",
  });
  // ADR 0023's lock-up at U px per unit: circle centre (47.4, 48), stem centre (87, 48), sparkle
  // centre (43, 48); the wordmark one stem width (30 units) after the stem, baseline on the simge's.
  const circleX = 591;
  const stemX = Math.round(circleX + (87 - 47.4) * U);
  const sparkleX = Math.round(circleX + (43 - 47.4) * U);
  const simgeY = 540;
  const stem = s4.layer(
    "govde",
    mark({
      shape: stemShape,
      color: bright,
      size: px(96 * U),
      scale: permille(1000),
      x: px(960 + (SEG_MID - STRIP_MID) * PULL),
      y: px(300),
    }),
    { text_role: "none", timing: fill },
  );
  const stemX0 = stem.keyframe("govde_x_0", {
    property: "x",
    at: s4.start.plus(ms(0)),
    value: px(960 + (SEG_MID - STRIP_MID) * PULL),
  });
  stem.keyframe("govde_x_1", {
    property: "x",
    at: s4.start.plus(ms(450)),
    value: px(stemX),
    from: stemX0,
    curve: glide,
  });
  const stemY0 = stem.keyframe("govde_y_0", {
    property: "y",
    at: s4.start.plus(ms(0)),
    value: px(300),
  });
  stem.keyframe("govde_y_1", {
    property: "y",
    at: s4.start.plus(ms(450)),
    value: px(simgeY),
    from: stemY0,
    curve: glide,
  });
  const circle = s4.layer(
    "daire",
    mark({
      shape: circleShape,
      color: bright,
      size: px(1),
      scale: permille(1000),
      x: px(circleX - 160),
      y: px(simgeY),
    }),
    { text_role: "none", timing: fill },
  );
  const circleGrow = circle.motion("cover", "standard", {
    to_size: px(Math.round(97.2 * U)),
    curve: snappy,
    because: "Daire noktadan büyüyerek gelir; markanın yayı (ADR 0023)",
  });
  const circleX0 = circle.keyframe("daire_x_0", {
    property: "x",
    at: circleGrow.start.plus(ms(0)),
    value: px(circleX - 160),
  });
  circle.keyframe("daire_x_1", {
    property: "x",
    at: circleGrow.start.plus(ms(600)),
    value: px(circleX),
    from: circleX0,
    curve: glide,
  });
  const sparkle = s4.layer(
    "parilti",
    mark({
      shape: sparkleShape,
      color: ground,
      size: px(1),
      scale: permille(1000),
      x: px(sparkleX),
      y: px(simgeY),
    }),
    { text_role: "none", timing: fill },
  );
  const sparkleGrow = sparkle.motion("cover", "standard", {
    to_size: px(Math.round(43 * U)),
    curve: snappy,
    because: "Parıltı en son oturur (ADR 0023)",
  });
  const wordmark = s4.layer(
    "ad",
    text({
      text: "aurmotion",
      style: tWordmark,
      color: bright,
      align: "start",
      x: px(Math.round(stemX + 15 * U + 30 * U)),
      y: px(Math.round(simgeY + 48 * U - (697 * 158) / 2000)),
    }),
    { text_role: "read", timing: fill },
  );
  const wordmarkIn = wordmark.enter({
    style: "bridge_from",
    source: stem,
    curve: glide,
    duration: ms(600),
    because: "Ad gövdeden açılır: simge ile ad tek kilit olur",
  });
  f.constraint("s4_daire", circle.start.offset(s4.start, ms(200)), "Gövde inerken daire gelir");
  f.constraint(
    "s4_daire_buyur",
    circleGrow.start.offset(circle.start, ms(0)),
    "Daire belirdiği anda büyümeye başlar",
  );
  f.constraint(
    "s4_parilti",
    sparkle.start.offset(s4.start, ms(650)),
    "Parıltı daire oturduktan sonra",
  );
  f.constraint(
    "s4_parilti_buyur",
    sparkleGrow.start.offset(sparkle.start, ms(0)),
    "Parıltı belirdiği anda oturmaya başlar",
  );
  f.constraint(
    "s4_ad",
    wordmarkIn.start.offset(s4.start, ms(800)),
    "Ad, simge kurulunca gövdeden açılır; kilit 3 saniyeden uzun tutulur",
  );
  s4.transition({
    bond: "persistent_element",
    via: stem,
    overlap: ms(0),
    because: "Yanan 22 kare aynı yerde, aynı boyda gövdeye döner",
  });
});
