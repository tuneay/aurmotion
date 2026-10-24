// The example of `directives/roles/motion-designer.md`; the directive's code block is this file,
// byte for byte (test/set.test.ts), so the example always compiles.
import { beats, fill, hug, ms, px, script, text } from "@atelier/sdk";

export default script((f) => {
  // Tokens: the art director's list, by the document's names.
  const paper = f.color("color.paper", "#f2efe8");
  const ink = f.color("color.ink", "#141311");
  const [smooth, snappy, exit] = f.lib("spring.smooth", "spring.snappy", "ease.exit");
  const fontDisplay = f.asset("font_display", { kind: "font", note: "Fraunces, OFL" });
  const display = f.type("type.display", {
    font: fontDisplay,
    size_px: 96,
    weight: 600,
    tracking_milli_em: -15,
    line_height_milli: 1050,
  });

  // The film: the director's contract and genre, verbatim.
  const film = f.film({
    genre: "feature",
    narrative_contract:
      "Kullanıcı bir noktayı düzeltir, aurmotion yalnızca o noktayı değiştirir, gerisi aynı kalır.",
    language: "tr",
    canvas: { width_px: 1920, height_px: 1080 },
    fps: { num: 60, den: 1 },
    background: paper,
    tempo: { bpm_milli: 120000, origin_ms: 0, beats_per_bar: 4 },
    timing: hug,
    arrange: "sequence",
  });

  // A shot: the director's intent and product truth, verbatim.
  const s1 = film.shot("s1", {
    intent: "Vaadi tek cümleyle söyle",
    product_truth: "aurmotion kapsam dışı karelerin hash eşitliğini raporlar",
    timing: hug,
    arrange: "parallel",
  });

  // Layers: a primitive with every parameter, a text role, a timing mode.
  const title = s1.layer(
    "title",
    text({
      text: "Dokunulmayan piksel değişmez",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(540),
    }),
    { text_role: "read", timing: fill },
  );
  const card = s1.layer(
    "card",
    text({
      text: "Kanıtı gör",
      style: display,
      color: ink,
      align: "center",
      x: px(960),
      y: px(700),
    }),
    { text_role: "read", timing: fill },
  );

  // Motions: a slot and a role from the primitive's contract; a curve that is a token; a because.
  const titleIn = title.enter({
    style: "reveal",
    curve: smooth,
    because: "Cümle sahneye yerleşir; tek odak",
  });
  const cardIn = card.enter({
    style: "reveal",
    curve: snappy,
    because: "Kart, cümlenin son 120 ms'sine biner; göz yeniden başlamaz",
  });
  const titleOut = title.exit({
    style: "accelerate_out",
    curve: exit,
    duration: ms(300),
    because: "Cümle hızlanarak çıkar; kesme en hızlı karede",
  });

  // Constraints: anchor arithmetic, each with its reason. The solver places everything.
  f.constraint(
    "card_rides_title",
    cardIn.start.offset(titleIn.end, ms(-120)),
    "Kart, başlığın girişi bitmeden 120 ms önce başlar",
  );
  f.constraint("cut_on_downbeat", s1.end.snap("bar", ms(0)), "Sahne ölçü başında biter");
  f.constraint(
    "hold_to_read",
    titleOut.start.after(titleIn.end, beats(2)),
    "Cümle okunacak kadar kalır; tasarım kararı, yazılır",
  );

  // A lock: what no agent may change.
  f.lock("title_text", title.propPath("text"), "Ürünün vaadi; ajanlar değiştiremez");
});
