# 0089. Tablo varlığı: `atelier.table@1`, kanonik JSON, tipli sütunlar ve tam sayılı ondalık; içerik hash'li varlık; mantık modülü tabloyu çözülmüş hâliyle alır

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`spec/02`](../../spec/02-belge-modeli.md) §8.1; [`spec/05`](../../spec/05-hash-ve-surumleme.md) §2; [0052](0052-kodlu-primitif-ciktilari.md) §2, [0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md) §3, [0017](0017-kanonik-kodlama-ve-zaman.md), [0087](0087-sema-2-icerik-ve-goc.md); `crates/atelier-doc/src/table.rs`

## Bağlam

0052 §2 veri varlığını şema 2'ye koydu: `assets/<id>` içinde tablo, içerik hash'li, mantık modülünün girdisine çözülmüş tablo olarak gelir. Veriden geometri üreten primitifte linter sayıyı geometriden geri okuyup kaynakla karşılaştırır (GRS-16).

Sabit olanlar:
- Varlık içerik hash'lidir.
- Biçim CSV ya da JSON'dan biridir.
- `atelier-code`'a bu adımda dokunulmaz; arabirim burada yazılır.

## Değerlendirilen seçenekler

- **CSV** (RFC 4180):
  - Elektronik tablonun dili.
  - Ama tip sistemi yok (sayı mı metin mi).
  - Ondalık ayırıcı yerele bağlı: Türkçede `1.234,5`.
  - Tırnak, satır sonu ve BOM yazımları çok. Aynı tablo birçok bayta ve hash'e karşılık gelir; okuyucu her ayrımda bir varsayım yapar.
- **Kanonik JSON** (seçildi):
  - Belgenin katı okuyucusu ve kanonik yazıcısı zaten var (0022).
  - Aynı tablo tek bir bayt dizisi, tek bir hash.
  - Tip sütunda.
  - Kesir 0017'nin kuralıyla tam sayı.
- **Tabloyu belgenin içinde taşımak:** Kendi kendine yeterli. Ama binlerce satır her anlık görüntüye ve günlüğe girer. Diziler atomik olduğu için tek hücre düzeltmesi bütün satırları yeniden yazar. 0052 içerik hash'li varlık dedi.
- **İkili biçim (Arrow, Parquet):** Yeni bağımlılık; insan ve model okuyamaz; ihtiyaç ölçülmedi.

## Karar

1. **Biçim `atelier.table@1`** (spec/02 §8.1):
   - Kök `{columns, format, rows}`.
   - Sütun `{id, kind}`: `kind` = `text` ya da `number`; `number` ise `scale` (0–9 ondalık basamak) zorunlu.
   - Hücre: metin sütununda kullanıcı metni (NFC, 1–500), sayı sütununda tam sayı. Değeri `n · 10^−scale`.
   - Boş hücre ve `null` yok.
   - Sınırlar: 1–64 sütun, 1–65 536 satır. Ev kuralı; mantık modülünün yakıt bütçesiyle birlikte ölçülüp büyür.
2. **Bayt sayılır.** Dosya belgenin kanonik kodlamasıyla yazılır; değilse `not_canonical`. Ayrıştırma kuralları belgeninkilerdir.
3. **Hash:** baytların düz BLAKE3'ü, öbür varlıklarla aynı alan (spec/05 §2). Belgede varlık yuvası `{"kind": "table", "hash": …, "note": …}`. Hash'siz tablo istenmiş ama sağlanmamıştır; render kapısı kapalı kalır.
4. **Denetimi sağlayan ve okuyan yapar.** Kabul hattı baytları görmez, yalnızca türü bilir.
   - `atelier_doc::parse_table` baytları okur.
   - `verify_table(yuva, baytlar)` hash'i ve türü denetler, sonra okur. Kodlar spec/02 §8.1'de.
   - Tipler `Table`, `Column`, `Cell` `atelier-doc`'tadır ve `packages/types`'a üretilir.
5. **Primitife geliş:** parametre türü `{"asset": {"kinds": ["table"]}}`; belgedeki değer `{"asset": "<id>"}`. Sözleşme biçimi değişmez; `AssetKind` bir tür kazanır.
6. **Mantık modülü arabirimi** (0046 §3'e ek; uygulayan `atelier-code`'a dokunan ilk adım):
   - `LogicInput` bir `tables` haritası taşır: tablo türünde her varlık parametresinin adı → `{hash, table}`.
   - `table` bu biçimin kendisidir (`Table`).
   - `props`'taki değer kendini tanımlayan `{"asset": …}` olarak kalır.
   - Değerlendirici tabloyu varlık deposundan `verify_table` ile çözer. Doğrulanmayan tablo, sağlanmamış bir varlık gibi değerlendiricinin kodlu hatasıdır; mantık modülü onu hiç görmez.
   - Mantık sayıları tam sayı ve `scale` olarak alır; kayan noktaya kendisi çevirir.
7. **CSV girişte çevrilir.** Editör ya da beyin, belirsiz ondalık ayırıcıyı kullanıcıya sorarak çevirir; NFC normalleştirmesi gibi.

**Kim okur:**

| Ne | Okuyan | Adım |
|---|---|---|
| `LogicInput.tables` ve değerlendiricinin çözmesi | `atelier-code`, `atelier-eval` | Tabloyu okuyan ilk primitifi getiren adım: P9 ya da A4.3 (veri primitifi A3.3'te gelirse A3.3) |
| GRS-16 | `atelier-perception` aynı `Table`'ı okur; grafikteki sayıyı tabloyla kesin karşılaştırır | A3.2 ya da sonraki linter adımı |
| Varlık deposu | `verify_table` içe alma anında | A7.2 (proje paketi), A8 (sunucu) |
| Tablo yazan araç | SDK `asset` kurucusunun `table` türü ve tablo dosyası yazımı | A4.3 |

## Sonuçlar

- **Ölçüldü (test):**
  - `ornekler/06`'nın tablosu ADR 0069'un kendi ölçümüdür (üç yöntem, görünür bant ve ΔE), 263 bayt; hash'i yuvayla doğrulanıyor.
  - Her kuralın kodu birim testte.
  - Rastgele tablolar kanonik baytlarından gidiş-dönüş yapıyor; gevşek yazımları reddediliyor.
  - Bozulmuş baytlar çökertmiyor.
- **Kazanç:**
  - Grafiğin sayısı tek bir hash'e bağlı.
  - Ondalık kesin: GRS-16 yuvarlama payına değil sayıya bakar.
  - CSV'nin yerel belirsizliği girişte bir kez çözülür.
- **Bedel:**
  - Kullanıcının CSV'si olduğu gibi kullanılamaz, çevrilir.
  - Boş hücre yazılamaz.
  - Tabloyu okuyan primitif henüz yok; örnek 06 tabloyu bağlıyor ama satırlar bugün metin katmanı.
- **Yeniden açma koşulu:**
  - Gerçek bir brief'in verisi boş hücre, tarih ya da 65 536'dan fazla satır isterse: `atelier.table@2`.
  - Mantık modülünün yakıt bütçesi sınırları değiştirirse.
