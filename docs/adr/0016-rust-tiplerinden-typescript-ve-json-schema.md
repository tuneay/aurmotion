# 0016. Rust tiplerinden JSON Schema ve TypeScript: schemars + json-schema-to-typescript

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-23
- **Kaynak:** [0001](0001-motor-cekirdegi-rust.md) (tipler Rust'ta tek kaynak), [`spec/`](../../spec/README.md), [`teknoloji-yigini.md`](../teknoloji-yigini.md) §5, [`mimari.md`](../mimari.md) §4

## Bağlam

Belge ve komut tipleri Rust'ta tanımlanır (0001). Bu tiplerin iki tüketicisi var:

- **TypeScript:** yapay zekâ beyni ve paneller (`packages/types`).
- **JSON Schema:** ajanların yapılandırılmış çıktısı, `strict` araçlar ve beyin tarafındaki biçim doğrulaması.

İkisi aynı Rust tipinden, **aynı yorumla** üretilmelidir. serde öznitelikleri (`tag`, `rename_all`, `deny_unknown_fields`, etiketsiz birlikler) iki ayrı araçta farklı yorumlanırsa, ajanın uyduğu şema ile TypeScript tipleri sessizce ayrışır.

Şartnamenin değer modeli bu çeviriden sağlam geçmelidir:
- tam sayılar
- üç biçimde birlikler: `kind` etiketli, tek anahtarlı, anahtarın varlığıyla ayrılan
- yoklukla gösterilen isteğe bağlı alanlar

## Değerlendirilen seçenekler

- **ts-rs:** Olgun bir TypeScript üreticisi. JSON Schema üretmez; şema için ikinci bir türetme (schemars) gerekir. İki araç, iki serde yorumu demektir; ayrışma riski taşır.
- **specta:** Tauri ekosisteminde kullanılır. JSON Schema üretmez; ts-rs'in ikinci araç sorununu taşır.
- **typeshare:** TypeScript'in yanında Swift ve Kotlin üretir. Swift, A6.3'teki token üretimi ve P1'in SwiftUI yedeği için ilgi çekici. Ama JSON Schema üretmez.
- **schemars → JSON Schema → json-schema-to-typescript:**
  - Tek türetme, tek serde yorumu.
  - TypeScript tipleri, ajanların uyduğu şemanın birebir izdüşümüdür.
  - Bedeli: üretim iki adımdır ve iki araç zinciri (cargo ve pnpm) kullanır.
- **Elle yazmak:** 0001 ve `CLAUDE.md` yasaklıyor.

## Karar

- **Araçlar:** **schemars** (Rust, `JsonSchema` türetmesi), belge ve komut tiplerinden JSON Schema üretir. **json-schema-to-typescript** (npm), bu şemadan `packages/types`'ın TypeScript tiplerini üretir.
- **Tek kaynak, tek ara temsil:** Kaynak Rust'tır; ara temsil JSON Schema'dır.
- **Üretilen dosyalar elle düzenlenmez.** CI üretimi yeniden çalıştırır ve depodakiyle bayt bayt karşılaştırır; referans kataloğu denetimi gibi (`scripts/check.sh`).
- **Sürüm ve lisans:** Sürümler A1.2'de, bağımlılık eklenirken tam sabitlenir. Lisans kontrolü de o adımda yapılır.
- **Kabul testi** (A1.2, bağımlılık eklenmeden önce):
  - Üretilen JSON Schema ve TypeScript, şartnamenin zor durumlarını doğru çevirmelidir: `Token`, `Constraint` ve `Timing` (`kind`/`mode` etiketli), `Time` (anahtarın varlığıyla ayrılan), `PropValue` (tek anahtarlı), isteğe bağlı alanlar (`exactOptionalPropertyTypes` ile `?:`), `deny_unknown_fields` ve i64 → `number`.
  - TypeScript çıktısı `tsc` ve Biome'dan geçmelidir.
  - `spec/ornekler/` belgeleri üretilen şemayla doğrulanmalıdır.
- **Ajan şeması:** Model sağlayıcının yapılandırılmış çıktısının desteklediği JSON Schema alt kümesi ile schemars çıktısı arasındaki fark (ör. `oneOf` ile `anyOf`) A4.1'de ölçülür. Gerekirse schemars'ın dönüştürme kancasıyla tek bir yerde çevrilir.

## Sonuçlar

- **Kazanç:**
  - Ajanın uyduğu şema ile kodun tipleri aynı kaynaktan, aynı yorumla gelir.
  - JSON Schema zaten bir ihtiyaç; TypeScript onun izdüşümüdür.
- **Bedel:**
  - Üretim iki adımdır.
  - json-schema-to-typescript'in tip adları ve birlik çevirisi denetlenmelidir.
  - **JSON Schema şartnamenin tamamını ifade edemez:** NFC, rasyonel sadelik, çapa başvuruları, çözülebilirlik. Beyindeki doğrulama yalnızca biçimseldir; asıl doğrulama `atelier-doc`'tadır. Şemaya uyan ama kurala uymayan bir yama, yapılandırılmış ret raporuyla döner (`spec/03-kisit-dili.md` §7.4).
- **Yeniden açma koşulu:**
  - Kabul testi başarısız olursa: birlikler okunamaz ya da yanlış TypeScript üretilir.
  - A6.3, aynı kaynaktan Swift üretimi isterse.
  
  İki durumda da ts-rs ya da typeshare yeniden değerlendirilir.
