// `spec/ornekler/04-celiski.json`: 02 with one change, the second scene is four beats, not eight; the
// closing line needs 2200 ms and the record is rejected with an 8-edge cycle (`spec/03` §7).
import { beats, fill, fixed, hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, snappy, glide, exit] = f.lib(
    "spring.smooth",
    "spring.snappy",
    "ease.glide",
    "ease.exit",
  );
  const fontDisplay = f.asset("font_display", {
    kind: "font",
    note: "Görüntü yazısı; P2'de doğrulanan çekirdek aileden atanacak",
  });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 72,
    weight: 600,
    tracking_milli_em: 0,
    line_height_milli: 1070,
  });

  const film = f.film({
    genre: "feature",
    narrative_contract:
      "Kullanıcı bir kural yazar, aurmotion anahtar kareleri çözer, film her değişiklikte kendini yeniden kurar.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  const s1 = film.shot("s1", {
    intent: "Zamanlamanın kurallardan geldiğini göster",
    product_truth: "aurmotion belgesi anahtar kare değil kısıt saklar",
    timing: hug,
    arrange: "parallel",
  });
  const title = s1.layer(
    "title",
    text({
      text: "Zamanı kurallar belirler",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(480),
    }),
    { text_role: "read", timing: fill },
  );
  const titleIn = title.enter({
    style: "reveal",
    curve: smooth,
    because: "Sahnenin ana cümlesi önce yerleşir",
  });
  title.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Kesmeye hızlanarak gider; kesme en hızlı karede olur",
  });
  const card = s1.layer(
    "card",
    text({
      text: "Anahtar kareler çözücüden gelir",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(620),
    }),
    { text_role: "read", timing: fill },
  );
  const cardIn = card.enter({
    style: "reveal",
    curve: snappy,
    because: "Başlığın sonucunu taşır; başlığa bağlı olduğunu örtüşerek gösterir",
  });
  card.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Başlıkla birlikte kesmeye gider",
  });

  const s2 = film.shot("s2", {
    intent: "Değişikliğin dalga etkisinin elle değil çözücüyle geldiğini söyle",
    product_truth: "aurmotion bir kısıt değişince filmi yeniden çözer",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });
  const closing = s2.layer(
    "closing",
    text({
      text: "Film kendini yeniden çözer",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(620),
    }),
    { text_role: "read", timing: fill },
  );
  closing.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Kartın konumundan süzülerek yerleşir; eşleşme kesmesini tamamlar",
  });
  closing.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Film biter; cümle hızlanarak çıkar",
  });
  s2.transition({
    bond: "match_cut",
    via: closing,
    overlap: ms(0),
    because: "Kartın satırı kapanış cümlesine aynı yerde dönüşür",
  });

  f.constraint(
    "card_overlaps_title",
    cardIn.start.offset(titleIn.end, ms(-120)),
    "Kart, başlık oturmadan 120 ms önce girer; iki hareket tek cümle gibi okunur",
  );
  f.constraint("cut_on_downbeat", s2.start.snap("bar", ms(0)), "İkinci sahne ölçü başında açılır");
});
