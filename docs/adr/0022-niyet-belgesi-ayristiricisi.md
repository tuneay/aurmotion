# 0022. Niyet belgesi ayrıştırıcısı: kendi katı JSON okuyucumuz, serde yalnızca tipleme

- **Durum:** Önerildi (A1.2; bağımlılıklar kullanıcı onayıyla eklendi, kararın kendisi onay bekliyor)
- **Tarih:** 2026-10-24
- **Kaynak:** [`spec/01-kanonik-kodlama.md`](../../spec/01-kanonik-kodlama.md) §2, §3, §7, §8; [0016](0016-rust-tiplerinden-typescript-ve-json-schema.md), [0017](0017-kanonik-kodlama-ve-zaman.md); `crates/atelier-doc/CLAUDE.md`

## Bağlam

Şartname ayrıştırıcıdan çok şey ister:
- Sayılar hiçbir aşamada kayan noktadan geçmez.
- `-0`, `null` ve yinelenen anahtar reddedilir.
- Her ret, şartnamedeki koduyla ve yoluyla döner (`spec/01` §8).
- Bulanık girdi ayrıştırıcıyı çökertemez.

Tipler ise serde ile tanımlanır. JSON Schema da aynı serde yorumundan üretilir (0016). A1.2 promptu `serde_json`'u "sayıları metinden okuyan bir yolla" önerdi.

## Değerlendirilen seçenekler

- **`serde_json` + `arbitrary_precision`:**
  - Haritalarda yinelenen anahtarı sessizce ezer.
  - `-0`'ı ayırt etmez.
  - Hatası kodsuz bir metindir; ret kodu metin eşleştirmeyle çıkarılırdı.
  - Etiketli birlikleri serde'nin ara tamponundan geçirir. Bu tampon iki şey yapar: `["film", …]` gibi dizi biçimli bir kaydı da kabul eder ve hata yolunu kaybeder.
- **Kendi katı JSON okuyucumuz + serde tipleme:**
  - Okuyucu bayt → `Value` ağacı üretir. Sayıyı metinden doğrudan `i64`'e çevirir. Derinlik, NFC, yasak ve atanmamış karakter, yinelenen anahtar burada denetlenir.
  - `Value` üstünde çalışan bir serde `Deserializer`, serde'nin yapılandırılmış hatalarını (`missing_field`, `unknown_field`, `invalid_type`) koda çevirir.
  - Etiketli birlikler (`kind`, `mode`, `type`/`payload`) `Value` üzerinden elle okunur. Serileştirme ve JSON Schema yine derive'dan gelir, yani tek serde yorumu korunur.
  - Bedel: yaklaşık 400 satırlık okuyucu ve deserializer bizim kodumuzdur. Bu yüzden testleri ve bulanık girdisi de bizimdir.

## Karar

**Kendi katı okuyucumuz ve serde tipleme.** Kanonik yazıcı aynı `Value` ağacını yazar. Durum da bellekte bu ağaç olarak tutulur:
- `set` ve `unset`, şemayı tanıyan bir yol tablosuyla ağaca uygulanır.
- Kabul hattının 4. adımı sonucu baytlara yazar, yeniden okur ve tipler. Böylece Rust kodunda kurulan bir değer de ayrıştırma kurallarından geçer.

Unicode tabloları şema 1'e sabitlenir:
- `unicode-normalization =0.1.24`: NFC.
- `unicode-properties =0.1.3`: genel kategori; Cn atanmamış demektir.

İkisinin de tabloları Unicode 16.0.0'dır; bir test bunu ölçer. Bu crate'lerin yeni sürümleri yeni Unicode demektir. Yükseltme yeni bir şema sürümü olur (`spec/05` §3.2).

## Sonuçlar

- **Kazanç:**
  - Her ret kodlu ve yolludur. Yeniden üretilebilir ve sıralıdır; aynı kayıt her ev sahibinde aynı reddi alır.
  - `serde_json` kütüphanenin kendi kodunda kullanılmaz. Yalnızca schemars'ın içinde geçişli olarak durur.
- **Bedel:**
  - Okuyucu ve deserializer bakım ister.
  - Yol tablosu (`path.rs`) tiplerin ikinci bir tarifidir. Örnek belgelerin her alanını kendi değeriyle yazan bir test, ikisini aynı tutar.
- **Yeniden açma koşulu:**
  - Bulanık girdi okuyucuda bir çökme ya da kodsuz bir ret bulursa.
  - ADR 0017'nin gecikme bütçesi okuyucu yüzünden aşılırsa.
