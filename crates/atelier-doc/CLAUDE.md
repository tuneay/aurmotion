# atelier-doc

Niyet belgesi: tipler, ayrıştırma, kanonik kodlama, operasyonlar, kabul hattı, durum hash'i (A1.2); şema 2, göç ve tablo varlığı (A1.5, ADR 0087–0089); şema 3, filmin kamerası ve katmanın derinliği (3.3c, ADR 0096). Bağlayıcı tanım [`spec/`](../../spec/README.md); kod ile şartname ayrışırsa hata koddadır. Ayrıştırıcı kararı: [ADR 0022](../../docs/adr/0022-niyet-belgesi-ayristiricisi.md).

## Yapı

| Modül | İş | Şartname |
|---|---|---|
| `json` | Katı JSON okuyucu → `Value`; kanonik yazıcı | 01 §1, §2, §7, §8 |
| `text` | NFC, yasak ve atanmamış karakter (Unicode 16.0.0), kimlik dilbilgileri | 01 §3 |
| `de`, `ser` | `Value` ile serde arasında; serde hataları → ret kodu | 01 §8 |
| `scalar` | `Id`, `TokenId`, `Anchor`, `Path`, `Text`, `Description`…: dilbilgisini taşıyan tipler | 01 §3, 04 §3 |
| `model` | Belge tipleri | 02, 03 §3 |
| `validate` | Yapısal kurallar | 02 §11 |
| `path` | Yazılabilir yollar ve `set`/`unset` | 04 §3 |
| `op` | Operasyonlar, öneri ve kayıt zarfı | 04 §1, §2 |
| `accept` | Kabul hattı, dal (`Branch`), anlık görüntü, yeniden oynatma | 04 §4–§6 |
| `hash` | Durum hash'i | 05 §1 |
| `time` | Tam sayı tikler | 01 §6.3 |
| `conflict` | Çelişki raporlarının tipleri: zaman (`Conflict`) ve uzay (`SpaceConflict`); `Rejection` taşır, `atelier-solver` doldurur (ADR 0027) | 03 §7.4–§7.5, §10.6 |
| `table` | Tablo varlığı `atelier.table@1`: kanonik bayt, tipleme, kurallar, yuvaya karşı hash | 02 §8.1 |
| `schema` | JSON Schema; `packages/types` bundan üretilir | ADR 0016 |

## Kurallar

- **Durum bir `Value` ağacıdır.** `set`/`unset` ağaca uygulanır. 4. adım sonucu baytlara yazıp yeniden okur, sonra tipler. Böylece kodda kurulan değer de ayrıştırma kurallarından geçer.
- **Etiketli birlikler `de::tagged` ile okunur, serde derive ile değil.** serde'nin ara tamponu dizi biçimli kaydı kabul eder ve hata yolunu kaybeder. Serileştirme ve şema derive'dan gelir.
- **Yeni alan, `model`'e ve `path`'teki tabloya birlikte eklenir.** `ops::every_writable_path_round_trips` ikisini aynı tutar.
- **Üç şema sürümü okunur, yalnızca güncel olan yazılır** (`SCHEMA` = 3, `SCHEMAS` = [1, 2, 3]; spec/05 §3.5). Her sürüm yalnızca ekler, tipler hepsinde ortaktır. Bir belge sonraki bir sürümün yapısını taşıyamaz: `accept::decode`'un kapısı (`later_constructs`) onu yapının yolunda `schema_version` ile reddeder; şema 2'ninkiler `schema_2_constructs`'ta, şema 3'ünkiler (`film.camera`, `depth_milli`) `schema_3_constructs`'ta. Yeni bir yapı eklenirse kapıya da eklenir.
- **Göç iki saf işlevdir** (spec/05 §3.4): durum göçü `migrate_schema` operasyonundadır (`accept::apply`), kayıt göçü `migrate_proposal`'dadır. 1 → 2'de ve 2 → 3'te değişen tek bayt sürümdür; göç bir sürüm atlar.
- **Kameranın anahtar kareleri** bir katmanınkilerin alanlarıdır (`CameraKeyframe`), özelliği kapalı bir küme (`CameraProperty`: `x`, `y`, `zoom`); değerin türü özelliğe göre doğrulanır (`wrong_type`). Anlarının denetimi (filmin aralığı, çarpışma, sıra) çözücünündür.
- **Ret sırası:** Ayrıştırma ilk hatada durur. Yapısal hatalar toplanır ve yol, sonra kod sırasıyla sıralanır; ret kodu ilk hatanınkidir (spec/04 §4).
- **Unicode sürümü sabittir.** `unicode-normalization` ve `unicode-properties` güncellenirse `text::tests::unicode_tables_are_16_0_0` kırılır. Yükseltme yeni şema sürümüdür.
- **Hattın iki adımı bu crate'te değil:**
  - Primitif sözleşmesi (`PrimitiveContracts`): `atelier_motion::Contracts` (ADR 0028). `unknown_primitive`, `unknown_slot`, `prop_schema` ve `reading_window` orada. Sözleşme dosyaları `from_value` ile, belgeyle aynı tipleme kurallarıyla okunur.
  - Çözülebilirlik (`Solvability`): `atelier_solver::Solver`. `Unsolvable` döner: ret kodları ve, döngüde, çelişki raporu.
  
  Bu crate'in testleri ikisini de "her şeyi kabul et" diye bağlar (`tests/spec/common.rs`). Çözücüyle uçtan uca testler `atelier-solver`'dadır.

## Yorumlar

Şartnamenin açık bıraktığı, kullanıcı onayıyla kapatılan yerler `spec/`'e yazıldı (`spec/README.md`, Durum satırı). Koda özgü bir yorum kaldı; kullanıcı onayladı (2026-10-24):
- **`nodes` alanı bütün olarak yazılamaz.** Düğümler yalnızca `insert_node`, `remove_node` ve `move_node` ile değişir. Şartname `nodes/<Id>`'yi yasaklar; `nodes`'u bütün olarak yazmak o kuralı dolanmak olurdu.

## Testler

- **Birim:** her modülün kendi testleri. JSON okuyucu, metin kuralları, BLAKE3 `derive_key` resmî test vektörleri, tikler.
- **Entegrasyon:** tek bir test ikilisi, `tests/spec/`:
  - `golden`: sekiz örneğin kanonik baytları (`tests/golden/`, Biome dışında) ve hash'leri; tek doğuş batch'i; şema 1 → 2 ve 2 → 3 göçü ve kayıt göçü; örnek 06'nın tablosu yuvasına karşı.
  - `rules`: her ayrıştırma ve yapısal ret kodu.
  - `ops`: operasyon kodları, kilitler, atomiklik, idempotency, son yazan kazanır, anlık görüntü.
  - `props`: özellik tabanlı testler.
  - `fuzz`: kararlı araç zincirinde proptest ile bulanık girdi; belgeler, kayıtlar ve tablolar.
- **Altın değerler** `spec/05` §1'de de yazılı. Değişmeleri biçim değişikliğidir: yeni şema sürümü ya da yeni hash yapısı gerekir. Testi gevşetme.
  - Şema 1'in beş örneği `tests/golden/`, şema 2'nin iki örneği (06, 07) ve şema 3'ün örneği (08) de orada; beşinin göçten sonraki baytları `tests/golden/sema-2/`, yedi şema 2 belgesininki `tests/golden/sema-3/`.
  - Örnek 06'nın tablo dosyası `spec/ornekler/tablolar/` altında, kanonik baytlarıyla; Biome o klasörü biçimlendirmez.
