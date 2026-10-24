import { beats, fill, fixed, hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  // Tokens
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, glide] = f.lib("spring.smooth", "ease.glide");
  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 88,
    weight: 600,
    tracking_milli_em: -12,
    line_height_milli: 1050,
  });
  const lead = f.type("type.lead", {
    font: fontDisplay,
    size_px: 44,
    weight: 600,
    tracking_milli_em: 0,
    line_height_milli: 1200,
  });

  // Film: the director's contract and genre, verbatim.
  const film = f.film({
    genre: "brand",
    narrative_contract:
      "Kullanıcı filmde tek bir kelimeyi değiştirir, aurmotion yalnız o kelimenin karelerini yeniden işler, kapsam dışındaki her kare bit bit aynı kalır ve bunun kanıtı kullanıcıya gösterilir.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // Shot 1
  const s1 = film.shot("s1", {
    intent:
      "Değişikliği ve sınırını tek nefeste söylemek: başlık değişen kelimeyi duyurur, kart hemen ardından geri kalanın yerinde durduğunu söyler; kart başlığın girişi bitmeden başladığı için göz yeniden başlamaz, ikisi de ölçü başındaki kesmeye kadar ekranda kalır.",
    product_truth:
      "aurmotion'da bir kelime değişince yalnız o kelimenin dokunduğu kareler yeniden işlenir; içerik adresli render önbelleği kapsam dışındaki her kareyi bit bit aynı bırakır.",
    timing: fixed(beats(4)),
    arrange: "parallel",
  });

  const title = s1.layer(
    "s1_title",
    text({
      text: "Bir kelime değişti.",
      style: lead,
      color: ink,
      align: "center",
      x: px(960),
      y: px(470),
    }),
    { text_role: "read", timing: fill },
  );
  const card = s1.layer(
    "s1_card",
    text({
      text: "Gerisi aynı.",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(580),
    }),
    { text_role: "read", timing: fill },
  );

  const titleIn = title.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Başlık ilk karede kayarak yerine oturur; değişen kelimeyi duyurur, uzun yumuşak kuyrukla durulur",
  });
  const cardIn = card.enter({
    style: "reveal",
    curve: smooth,
    because: "Kart başlığın son 120 ms'sine biner; geri kalanın yerinde durduğunu söyler, sahnenin odağı olur",
  });

  f.constraint(
    "title_opens_s1",
    titleIn.start.offset(s1.start, ms(0)),
    "Başlık sahneyle birlikte açılır; ilk karede tek odak",
  );
  f.constraint(
    "card_rides_title",
    cardIn.start.offset(titleIn.end, ms(-120)),
    "Kart, başlığın girişi bitmeden 120 ms önce başlar; göz yeniden başlamaz",
  );
  f.constraint(
    "title_hold",
    s1.end.after(titleIn.end, ms(1118)),
    "Başlığın 19 karakteri saniyede 17 karakterle okunacak kadar kalır",
  );
  f.constraint(
    "card_hold",
    s1.end.after(cardIn.end, ms(833)),
    "Kart kesmeden önce en az 833 ms okunur",
  );
  f.constraint("s1_cut_on_downbeat", s1.end.snap("bar", ms(0)), "1. sahnenin kesmesi ölçü başına yapışır");

  // Shot 2
  const s2 = film.shot("s2", {
    intent:
      "Sözü kapatmak: değişmeyen karelerin bir iddia değil kanıtlanan bir sonuç olduğunu söyleyen kapanış cümlesi, filmin en uzun sahnesinde rahatça okunur ve son vuruşa kadar yerinde durur.",
    product_truth:
      "aurmotion bu sözü kanıtla verir: değişen kare aralıklarını ve kapsam dışındaki karelerin hash eşitliğini gösteren raporu kullanıcıya açar.",
    timing: fixed(beats(8)),
    arrange: "parallel",
  });

  const closing = s2.layer(
    "s2_closing",
    text({
      text: "Dokunmadığın piksel değişmez.",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(580),
    }),
    { text_role: "read", timing: fill },
  );

  const closingIn = closing.enter({
    style: "reveal",
    curve: glide,
    duration: ms(600),
    because: "Kapanış cümlesi kesmenin karesinde kartın satırında belirir ve durulur; göz aynı noktada kalır",
  });

  s2.transition({
    bond: "match_cut",
    via: card,
    overlap: ms(0),
    because:
      "Eşleşme kesmesi: 1. sahnenin kartı \"Gerisi aynı.\" ölçü başında kesilir ve kapanış cümlesi aynı satır konumunda, aynı yazı stiliyle onun yerine geçer; göz aynı noktada kalır.",
  });

  f.constraint(
    "closing_on_cut",
    closingIn.start.offset(s2.start, ms(0)),
    "Kapanış cümlesi kesmenin karesinde başlar; eşleşme kesmesi boşluk bırakmaz",
  );
  f.constraint(
    "closing_hold",
    s2.end.after(closingIn.end, ms(1706)),
    "Kapanışın 29 karakteri saniyede 17 karakterle rahatça okunur",
  );
  f.constraint("s2_end_on_downbeat", s2.end.snap("bar", ms(0)), "Film ölçü başında, son vuruşla biter");

  // Locks: the director's copy.
  f.lock("title_text", title.propPath("text"), "Yönetmenin metni; ajanlar değiştiremez");
  f.lock("card_text", card.propPath("text"), "Yönetmenin metni; ajanlar değiştiremez");
  f.lock("closing_text", closing.propPath("text"), "Ürünün vaadi; ajanlar değiştiremez");
});
