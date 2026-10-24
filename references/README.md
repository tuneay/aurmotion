# references/: Referans Kütüphanesi

aurmotion'ın **zevk hafızası**. Buradaki her video, ajanlar için öğrenilecek bir zanaat ve eleştirmenler için bir kalibrasyon noktasıdır.

> **Neden `references`?** Kod, pipeline ve direktifler bu klasöre yol olarak başvuracak. Bu yüzden ad kısa, ASCII, evrensel ve kalıcı olmalı. Klasörün adı bir daha değişmez; büyüyen şey içeriği.

---

## Yapı

```
references/
  README.md              ← bu dosya (kurallar)
  INDEX.md               ← üretilir, elle düzenlenmez (okunabilir tablo)
  catalog.json           ← üretilir, elle düzenlenmez (makine indeksi)
  techniques.md          ← global teknik kataloğu (T-ID'ler)
  _inbox/                ← yeni videoları buraya bırak
  _tools/                ← katalog üretici vb.
  <format>/
    <id>-<slug>/
      source.mp4         ← orijinal video (ad standart)
      breakdown.md       ← insan okunur kırılım
      meta.json          ← makine okunur künye
      contact-sheet.jpg  ← 20 karelik genel bakış (ajanlar hızlı "görsün" diye)
      motion-measurements.json ← (opsiyonel) kare kare ölçülmüş hareket parametreleri
      look-measurements.json   ← (opsiyonel) ölçülmüş ışık ve doku: ton, vurgu, gren, nötrler, kenar, bantlaşma
```

## Sınıflandırma

Bir referans tek bir klasörde durur (**birincil eksen: format**). Diğer eksenler `meta.json` içinde etiket olarak tutulur ve `catalog.json` üzerinden sorgulanır.

### Eksen 1: Format (klasör)

| Format | Tanım | Tipik süre |
|---|---|---|
| `product-explainer` | Ürünün nasıl çalıştığını arayüz üzerinden anlatır. Problem → çözüm → kanıt. | 45–120 sn |
| `launch-film` | Lansman/duyuru filmi. Duygu, insan ve değer önermesi öndedir; arayüz destekleyicidir; canlı çekim içerebilir. | 60–150 sn |
| `feature-launch` | Büyük bir ürünün **tek bir özelliğinin** duyurusu; özelliği çalışırken gösterir. | 20–60 sn |
| `promo-short` | Kısa tanıtım/reklam. Yüksek tempo, tek mesaj, CTA. | ≤ 40 sn |

İlk örneği geldiğinde açılacak formatlar: `brand-ident` (logo/marka animasyonu), `kinetic-type` (tipografi odaklı), `data-story` (veri/infografik), `tutorial` (nasıl yapılır). **Boş klasör açılmaz.**

### Eksen 2: Çıta (`quality_tier`)

| Çıta | Anlamı | Nasıl kullanılır |
|---|---|---|
| **A** | Emsal, altın standart | Eleştirmen çapası; "yenmemiz gereken" seviye; primitifler buradan çıkar |
| **B** | Güçlü ama seçici | Belirli teknikler öğrenilir; kırılımda "neyi almayız" açıkça yazılı |
| **C** | Anti-örnek | Slop müzesi: eleştirmenlere ve linter'a neyin yanlış olduğunu öğretir |

Çıta, kırılımın "Dürüst değerlendirme" bölümünde gerekçelendirilir. Çıta **dar kapsamlı** da olabilir: bir video yalnızca belirli bir alanda emsal olabilir (ör. 0007 yalnızca tipografi hareketinde A). Bu durumda `meta.json` içindeki `tier_scope` alanı, videonun hangi alanda çapa olduğunu ve hangi alanda olmadığını yazar. Bir videonun B veya C olması, kütüphaneye değer katmadığı anlamına gelmez; yalnızca **nasıl** kullanılacağını belirler.

### Diğer eksenler (`meta.json`)

- `style.theme`: light / dark / mixed
- `style.imagery`: ui-rebuild, live-action, photography, 3d, illustration…
- `style.texture`, `style.mood`, `style.palette`, `style.typography`
- `techniques`: `techniques.md`'deki T-ID'ler
- `tech`: süre, çözünürlük, fps, en-boy oranı
- `audio`: müzik, seslendirme, SFX, kesme senkronu
- `tags`: serbest anahtar kelimeler
- `use_when` / `avoid`: ajanların bu referansı ne zaman seçeceği ve neyi almayacağı

## Kimlik kuralları

- ID'ler 4 haneli ve global (`0001`, `0002`…). **Asla yeniden kullanılmaz, asla yeniden numaralandırılmaz.**
- Format değişirse klasör taşınır, ID aynı kalır. Kod ve direktifler referanslara yol ile değil **ID** ile başvurur.
- Slug: `marka-video-adı`, küçük harf, tire ile.

## Yeni referans ekleme

1. Videoyu `_inbox/` klasörüne bırak (adı önemli değil).
2. Şimdilik: Claude'a "inbox'ı işle" de. İleride bu adım otomatik pipeline olacak (bkz. `docs/mimari.md` §3.8).
3. İşleme sırasında: ID verilir, format belirlenir, klasöre taşınır, `breakdown.md`, `meta.json` ve `contact-sheet.jpg` üretilir, yeni teknikler `techniques.md`'ye eklenir, videonun SHA-256 özeti `sources.sha256`'ya eklenir, katalog yeniden üretilir.

## Kataloğu üretmek

```bash
python3 references/_tools/build_catalog.py
```

Tüm `meta.json` dosyalarını doğrular ve `catalog.json` ile `INDEX.md`'yi yeniden yazar.

## Görünüm ölçümü

`look-measurements.json` betikle üretilir, elle düzenlenmez. Yöntem ve kanıt düzeyleri [ADR 0048](../docs/adr/0048-gorunum-olcumu-yontemi.md)'de, ölçümlerden türeyen token önerisi [ADR 0049](../docs/adr/0049-gorunum-tokenlari.md)'da.

```bash
python3 -I references/_tools/measure_look.py references/<format>/<id>-<slug> --source <source.mp4>
python3 -I references/_tools/measure_look.py references/<format>/<id>-<slug> --source <source.mp4> --check
```

Video depo dışında olduğundan `--source` ile verilir (çalışma kopyasında yoksa ana klasördeki dosya). Betik videonun SHA-256'sını `sources.sha256` ile doğrular. `--check` taze bir ölçümü kayıtla bayt bayt karşılaştırır. Yalnızca standart kütüphane ve ffmpeg gerekir; bir film 1080p'de ~45 sn, 4K'da ~60 sn sürer.

## Etik

Referanslar **zanaat** öğrenmek içindir. Bir markanın kimliği (logo, özgün motifler, imza renkleri, metin) müşteri işlerine kopyalanmaz.

## Büyük dosyalar: videolar depoda değil

`source.mp4` dosyaları ve `_inbox/` içeriği git'e girmez (`.gitignore`). Karar ve gerekçe: [`docs/adr/0014-referans-videolari-depo-disinda.md`](../docs/adr/0014-referans-videolari-depo-disinda.md).

Depoda her videonun SHA-256 özeti tutulur: [`sources.sha256`](sources.sha256). Yerel kopyanın doğru dosya olduğunu doğrulamak için:

```bash
cd references && shasum -a 256 -c sources.sha256
```

Videoların yedeği depo dışında alınır.
