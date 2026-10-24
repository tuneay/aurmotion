// The five briefs of the directive CI: one per example document of `spec/ornekler/`, each with
// the outcome the accept pipeline must give. The texts are the examples' own intents and
// product truths, as `spec/ornekler/README.md` and the scripts state them; the expected hashes
// are the golden ones of A1.2 and the expected rejection is 04's committed report (ADR 0059).

import type { Envelope } from "@atelier/sdk/node";

/** What the accept pipeline must say about the author's script. */
export type Expectation =
  | { readonly accepted: { readonly hash: string } }
  | { readonly rejected: { readonly code: "infeasible"; readonly excess_ms: number } };

/** One brief. */
export interface Brief {
  /** The example's name; `packages/sdk/examples/<example>.ts` is the fixture author's answer. */
  readonly example: string;
  /** The film's language; the brief is written in it. */
  readonly language: "tr";
  /** The brief, as the director reads it. */
  readonly brief: string;
  readonly expect: Expectation;
}

/** The envelope the examples' birth records travel in (ADR 0059 §5), the same constants the
 * SDK's examples and `crates/atelier-engine/tests/sdk` use. */
export const EXAMPLE_ENVELOPE: Envelope = {
  op_id: "0192e4c8-0000-7000-8000-000000000001",
  document_id: "0192e4c8-0000-7000-8000-00000000d0c0",
  branch_id: "0192e4c8-0000-7000-8000-0000000b0001",
  parent_seq: 0,
  actor: { kind: "user", id: "user_1" },
  hlc: { ms: 1761264000000, counter: 0 },
  schema_ver: 1,
};

export const BRIEFS: readonly Brief[] = [
  {
    example: "01-tek-baslik",
    language: "tr",
    brief:
      'Marka filmi, 1920×1080, 60 fps, kâğıt zemin. Bir sahne, bir cümle: "Dokunulmayan piksel değişmez". ' +
      "Anlatı sözleşmesi: kullanıcı bir noktayı düzeltir, aurmotion yalnızca o noktayı değiştirir, gerisi bit bit aynı kalır. " +
      "Cümle sahneye yerleşir (kütüphanenin düz yayı), okuma süresinin uyarı eşiğinin üstünde kalır (girişin bitişinden çıkışa en az 1700 ms; bu bir tasarım kararıdır, yazılır) " +
      "ve 300 ms'de hızlanarak çıkar; kesme en hızlı karede.",
    expect: {
      accepted: { hash: "46c3adfa046a1903aa735b28e1d897f3a761bd4f80a83e8f3871765692c6e60d" },
    },
  },
  {
    example: "02-kart-basliktan-sonra",
    language: "tr",
    brief:
      "Marka filmi, 120 BPM 4/4 tempo. İki sahne. Sahne 1: bir başlık ve ondan sonra gelen bir kart; kart, başlığın girişi bitmeden 120 ms önce başlar, " +
      "göz yeniden başlamaz. Başlık ve kart kesmeye kadar uzar. Sahne 1'in kesmesi ölçü başına yapışır. Sahne 2 sekiz vuruş sürer ve kapanış cümlesini taşır; " +
      "iki sahne eşleşme kesmesiyle bağlanır.",
    expect: {
      accepted: { hash: "fc959ba571e97c0a77898e3b50e62a99e599db060f25d559229a22dd53e54a9e" },
    },
  },
  {
    example: "03-m2-0001-54-67",
    language: "tr",
    brief:
      "Özellik filmi, 1920×1080, 60 fps, 90 BPM, 13 saniye (M2: 0001'in 54–67 sn bölümünün zanaatı, kendi markamızla; kimlik alınmaz). " +
      "Anlatı sözleşmesi: kullanıcı tek bir belge yazar, aurmotion onu her biçime çıkarır ve her kareyi ölçer, dokunulmayan piksel değişmez. " +
      'Dört çekim: (17) "Export to" etiketinin yanında beş biçim adı vuruşta değişir, zemin paleti kelimeyle değişir, sonuncusundan sonra iris bir noktaya kapanır; ' +
      '(18) nokta işarete dönüşür, işaret "Measure each frame" cümlesinin ortasında büyüyüp kelimeleri iter, sonra kadrajı örter; ' +
      '(19) ölçü başında, koyu alanda "Prove every untouched pixel" vaadi, beş vuruş; cümle kenarlarından işarete çöker; ' +
      '(20) işaret ve "aurmotion" kilidi, nefes, vuruşta mürekkebe kararma; film kararmayla biter. Ürünün adı kilitli, ajanlar değiştiremez.',
    expect: {
      accepted: { hash: "6fb370bd07261235938e931cd2124d6c823c1031900b241a2895fdbbd1038b67" },
    },
  },
  {
    example: "04-celiski",
    language: "tr",
    brief:
      "02'nin tek satırlık değişikliği: sahne 2 sekiz değil dört vuruş (2000 ms). Kapanış cümlesi 600 ms giriş, 26 karakter için 1300 ms okuma ve 300 ms çıkış ister: 2200 ms. " +
      "Beklenen sonuç ret: kabul hattı 200 ms eksikli, sekiz kenarlı döngüyü ve üç öneriyi betik satırlarına bağlı raporlar; yazar bunu okuyup düzeltir.",
    expect: { rejected: { code: "infeasible", excess_ms: 200 } },
  },
  {
    example: "05-elle-sabitleme",
    language: "tr",
    brief:
      "Marka filmi, 60 fps. Tek sahne, 1500 ms sabit süreli bir işaret inişiyle: bir cümle (11 karakter) önce okunur, işaretin inişi 2000 ms'ye elle sabitlenir, " +
      "cümlenin çıkışı o ana bağlanır. İşaretin ölçeği 2000–2400 ms arasında 900‰'den 1000‰'e elle anahtar karelerle çıkar (kütüphanenin süzülme eğrisi, 400 ms) ve tutulur.",
    expect: {
      accepted: { hash: "54294d4ef9b580d68408227c8768dedc41b43462b58b02795e7f34610813bfcf" },
    },
  },
];
