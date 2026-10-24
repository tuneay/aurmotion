# 0046. Mantık modülü API'si ve TypeScript'in yazım anında derlenmesi; sözleşmede `compiled`, `content` kanalında vektör çizim

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §4 (`behavior` yuvası), [0029](0029-kodlu-primitifler-birinci-sinif.md), [0030](0030-degerlendirici-ve-cozulmus-sahne.md), [0016](0016-rust-tiplerinden-typescript-ve-json-schema.md); [`spec/02`](../../spec/02-belge-modeli.md) §10; `crates/atelier-code`, `crates/atelier-motion/primitives/burst@1/`

## Bağlam

0028, kodlu primitife sözleşmede bir yer ayırdı: modüller, dil, yol, BLAKE3 ve giriş noktası. Üç şey açık kalmıştı:
- Mantık modülünün girdisi ve çıktısı.
- TypeScript'in nerede JS'e döneceği.
- Bir kodlu primitifin, shader düğümü (A3.1) gelmeden neyi çizeceği.

Kısıtlar:
- Kare-saflık.
- Tipler Rust'ta tek kaynaktır (0001, 0016).
- Motorun geri kalanı veri ve kod primitiflerini ayırt etmez (0029).

## Değerlendirilen seçenekler

**TypeScript nerede derlenir:**
- **Çalışma anında, motorda tip silerek** (oxc ya da swc): Sözleşme biçimi değişmez. Ama onlarca crate'lik bir ayrıştırıcı ağacı motora girer.
- **Yazım anında, depoda zaten sabit olan TypeScript 7.0.2 ile:** Motor yalnızca JS çalıştırır. Bedeli: sözleşme derlenmiş dosyayı da sabitlemelidir.

**Çizim:**
- **Küçük bir shader düğümü şimdi:** 0028'deki mantık/shader ayrımının birebiri. Ama render'a yaklaşık 250 satırlık bir düğüm girer ve A3.1'in alanına taşar.
- **Mantık, `content` kanalında vektör yolları döndürür:** Motorun mevcut vektör ve kompozit düğümleri çizer. Render değişikliği küçük kalır. P9'un şekil morfu doğrudan bunun üstüne kurulur.

## Karar

**1. Yazım anında derleme** (kullanıcı kararı).
- `logic.ts`, depodaki TypeScript 7.0.2 ile `strict` ve `erasableSyntaxOnly` altında, üretilen API tiplerine karşı denetlenir. Sonra `logic.js`'e derlenir.
- Motor içinde TypeScript derleyicisi yoktur; yalnızca derlenmiş JS'i çalıştırır.
- Denetim ve derleme `crates/atelier-motion/primitives/tsconfig.json` ve `tsconfig.emit.json` ile yapılır. Derleme `noCheck` ve `noResolve` ile yalnızca primitif dosyalarını üretir.
- `scripts/check.sh types` (CI işi `types`) iki adımı da koşturur. Derlenmiş JS commit edilenden farklıysa hata verir.
- Derlenmiş `.js` dosyaları Biome dışındadır; biçimlerini `tsc` belirler.

**2. Sözleşmede `compiled`** (0028 §4'e ek). Bir TypeScript modülü `compiled: {path, hash}` taşır: çalışan JavaScript ve onun BLAKE3'ü.
- `path` ve `hash` kaynağı (`.ts`), `compiled` çalışanı (`.js`) sabitler; ikisi de primitifin klasöründedir.
- WGSL modülünde `compiled` yasaktır.
- Tutarlılık denetimi uzantıları (`.ts`, `.js`, `.wgsl`) ve yolları denetler.
- Bir özellik nerede bildirilirse bildirilsin tek bir kanalda hareket eder: `ambient`, yuvanın `animates`'i ya da enum sembolünün `animates`'i. Bu kural bütün sözleşmelere uygulanır; çıktı denetimi bu tek eşlemeye dayanır.

**3. Mantık API'si** (`atelier_code::LogicInput`, `LogicOutput`; TypeScript'i `packages/types/src/code.ts`'te, ADR 0016 hattıyla üretilir):
- **Girdi:**
  - Kare, fps, katmanın ilk ve son karesi, kanvas.
  - Tohum (sözleşmede rastgelelik yoksa yok).
  - Parametreler, belgenin kendini tanımlayan değeri gibi adlanır (`{"px": 12.5}`). Anahtar karelenmiş bir uzunluk, oran ya da açı bu karedeki ara değerini taşır.
  - Her yuva için rol, ilerleme (yay taşabilir), başlangıç ve bitiş karesi, hareketin kendi parametreleri.
- **Çıktı:** Sözleşmenin bildirdiği özelliklerden bazılarına değer, her biri kendi kanalının biçiminde. Dışarıda kalan özellik hareket etmez.
  - `opacity`: 0–1, çarpılır.
  - `scale`: ≥ 0, çarpılır.
  - `translate`: `[x, y]` px, toplanır.
  - `content`: `{ink, paths}`. `ink`, katmanın renk token'ı parametresinin adıdır; renk her zaman bir token'dan gelir. `paths` dolgulu yollardır: `move`, `line`, `quad`, `cubic`, `close`; `non_zero` ya da `even_odd`.
  - Öbür kanallar (`rotate`, `blur`, `color`, `mask`, `depth`) `unsupported_channel` verir; değerlendiricinin veri primitiflerindeki kuralıyla aynı.
- **Retler:** Bildirilmemiş özellik `undeclared_property`. Yanlış biçim ya da sonlu olmayan değer `bad_output`. Aralık dışı değer `output_range`. Katman başına birden çok çizim ya da 65 536'dan fazla segment de reddedilir.
- **Taşıma:** Girdi ve çıktı kum havuzunu JSON metni olarak, tek serde yorumuyla geçer: serde_json =1.0.154, `float_roundtrip` ile. Bu crate kilit dosyasında zaten vardı; yeni indirme yok. f64 bitleri korunur (test: `0.1 + 0.2`).

**4. Değerlendirici** (`atelier-eval`, en küçük açık değişiklik):
- `Content::Vector { paths, color }` ve `Content::Nothing` (mantık çizim döndürmediyse).
- Hata kodu `code_rejected`.
- Kodlu katmanda yuva ilerlemesi her zamanki gibi hesaplanır, ama kanal anlamı uygulanmaz: değerleri mantık verir.
- `atelier-render`'da `Content::Vector` mevcut vektör ve kompozit düğümüne girer. Render kaydına `code` alanı eklenir.

**5. İlk kodlu primitif: `burst@1`** (T43).
- (x, y) çevresinde 3–64 ışınlık radyal patlama.
- Tohum, her ışının açısını ve boyunu `jitter` kadar oynatır.
- `enter` yuvasında ışınlar merkezden büyür (`rays`: `content`), `exit` yuvasında katman söner (`opacity`).
- Uçtan uca: sözleşme, kabul hattı, değerlendirici, render, 16 bit PNG.

## Sonuçlar

- **Kazanç:**
  - Kodlu primitif, veri primitifiyle aynı kabul hattından ve aynı sahne yapısından geçer.
  - Renk her zaman bir token'dan gelir; kod renk uyduramaz.
  - TypeScript tipleri Rust'tan üretilir; modülün derlenmiş hali hash'le sabittir ve CI tazeliğini denetler.
  - Ölçüldü (Apple M5 Pro, Metal): burst@1'in üç karesinde (giriş ortası, bekleme, çıkış ortası) üç bağımsız render bit bit aynı. Doğrusal kare, kodlanmış kare, PNG ve kayıt eşit. Mantık çağrısı 12 ışında 160 µs, 64 ışında 361 µs.
- **Bedel:**
  - Sözleşme biçimi büyüdü (`compiled`).
  - Mantık modülü hem değer hem çizim üretebiliyor; 0028'deki "mantık değer, shader çizim" ayrımı vektör içerik için gevşedi. Piksel içerik (gradyan, gürültü) yine shader'ın işidir.
  - Katman başına tek mürekkep: tek kompozit.
- **Yeniden açma koşulu:**
  - A3.1'in shader düğümü gelince: mantığın değerleri shader'a nasıl geçer?
  - Bir primitif birden çok mürekkep isterse.
  - Yapay zekânın film başına kod yazması (A4.3) sözleşmeleri derlemeye gömülü olmaktan çıkarınca: modül dosyaları belgeyle ya da projeyle taşınır.
