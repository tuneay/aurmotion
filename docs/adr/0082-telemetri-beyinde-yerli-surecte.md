# 0082. `atelier-eval` beyne yerli bir süreçle girer: telemetri render'ın derlemesiyle, WASM çekirdek değerlendiricisiz kalır

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [ADR 0074](0074-wasm-koprusu-ve-beyin-ici-kabul-hatti.md) "Açık konu" (üç seçenek, ölçüt bit eşitliği); [ADR 0051](0051-film-yazim-sdk.md) §8; [ADR 0075](0075-arac-yuzeyi-ve-onbellek-duzeni.md) §6; [`a4.2-duzeltme-dongusu-raporu.md`](../a4.2-duzeltme-dongusu-raporu.md) §9; ölçüm düzenekleri paylaşılan not klasöründe (`a3.2-olcumler/`: `libm-probe`, `latency.py`)

## Bağlam

ADR 0074 değerlendiricinin (`atelier-eval`) beyne girişini A3.2'ye bıraktı. Değerlendirici kodlu primitifleri QuickJS'te koşar; QuickJS'in C kaynağı bu araç zincirinde wasm32'ye derlenmez. Üç seçenek yazıldı ve ölçüt konuldu: beynin ölçtüğü değer render edilen değerle bit bit aynı olmalı. Birinci seçenek (Node ev sahibi) bunu ilkesel olarak karşılayamaz.

Kalan iki seçenek için bir şey ölçülmemişti: veri primitiflerinin değerleri wasm32'de yerel derlemeyle aynı biti verir mi? Yay ve `exp_in` eğrisi `exp`, `cos`, `sin` çağırır (`atelier-solver`'ın `curve`'ü). wasm32-unknown-unknown'da Rust bunları kendi `libm` taşımasından alır, macOS'ta sistemin libm'inden.

## Ölçüm

- **Eğri değerleri wasm32'de farklı bit veriyor.** Aynı kaynak (`atelier_solver::spring` ve `Curve::ExpIn`), 24 484 değer: altı yay (T 350–700 ms, b 0–0,5) 0,25 ms adımla 1 sn boyunca ve dört `exp_in` oranı 121 karede. Yerel (aarch64-apple-darwin) ile wasm32 (Node 24'ün V8'inde) **655 değerde (%2,7) farklı**; en büyük mutlak fark ilerlemede 3,3·10⁻¹⁶, sıfıra yakın değerlerde en çok 1024 ulp **[ölçüm, `libm-probe`]**. Fark ölçüm eşikleri için önemsizdir (1000 px'lik harekette 3·10⁻¹³ px), ama bit eşitliği değildir.
- **Yerli süreç hızlı.** `atelier-telemetry` (bu ADR'nin ikilisi), M5 Pro, süreç açılışı dahil, 15 koşunun ortancası **[ölçüm, `latency.py`]**:

  | Film | Ortanca |
  |---|---|
  | Boş film (sürecin kendi açılışı, çözülemez belge) | 3,5 ms |
  | Beynin filmi (`film-1`, 5 çekim, 864 kare, 20 katman; bugün hepsi ölçülemez) | 9,7 ms |
  | Aynı boyda ölçülebilir film (864 kare, 20 veri katmanı, 45 olay) | 11,3 ms |
  | Aynısı ve 5 kodlu katman (`burst@1`) | 147 ms (mantık çağrısı başına ≈ 157 µs; P5: 71–361 µs) |

  Beynin "düzenleme → telemetri < 1 sn" bütçesinden kalan ≈ 920 ms (A4.2 raporu §9) bunu rahatça taşır.

## Değerlendirilen seçenekler

1. **WASM'da Node ev sahibi.** Kum havuzu yok (0051 §2, 0074 §6'ya aykırı) ve V8'in `Math`'i QuickJS'inkiyle aynı biti vermez. Reddedildi (ADR 0074).
2. **QuickJS'in wasm derlemesi** (wasi-sdk, wasm32-wasip1). Yeni araç ve kurucu onayı ister; ve ölçüm gösteriyor ki wasi-libc'nin libm'i de yerel libm ile aynı biti vermek zorunda değil: veri primitiflerinde bile eşitlik kuruluştan gelmez.
3. **Değerlendiricinin kodsuz kısmı WASM'da, kodlu katmanlar süreçte.** Kurulum yok, kum havuzu korunur. Ama (a) veri primitiflerinin yay eğrileri wasm32'de %2,7 oranında başka bit veriyor; (b) iki aşamalı bir protokol gerekir (kodlu katmanın girdileri WASM'dan sürece, sonuçları geri); (c) fontun baytları metin sınırı için ABI'den geçmeli.
4. **Telemetrinin tamamı yerli süreçte.** Değerlendirici, `atelier-text` ve analizör render'ın derlemesiyle aynı kodla, aynı platformda koşar: beyin ile render işçisi aynı işletim sisteminde ve mimaride oldukça ölçülen değer render edilen değerle **kuruluştan** bit bit aynıdır. Kum havuzu aynı QuickJS'tir. Fontlar dosyadan, BLAKE3 ile okunur. Bedel: bir süreç açılışı (3,5 ms) ve beynin varlık dosyalarını adlandırması.

## Karar

**4. seçenek.** Telemetri beyinde yerli bir süreçte koşar; ADR 0051 §8'in "değerlendirici ve algı beyinde WASM" maddesi değerlendirici ve telemetri için böyle değişir. Bit eşitliği ölçütünü kuruluştan karşılayan tek seçenek budur.

1. **`atelier-perception`'ın `eval` özelliği.** Örnekleyici (`sample`), JSON çağrısı (`report`) ve ikili (`atelier-telemetry`) bu özelliğin arkasındadır; özellik `atelier-eval`, `atelier-text`, `skrifa`, `usvg` ve `blake3`'ü getirir (hepsi ağaçta; yeni bağımlılık yok). Kök `Cargo.toml` algıyı varsayılan özelliksiz verir; `atelier-engine` `eval`'i ister. Crate kendi testlerinde özelliği varsayılan açar.
2. **WASM çekirdek değişmez.** `atelier-core` algıyı özelliksiz alır: belge linter'ları (ADR 0083), ajan çıktılarının kapıları, `diff` ve `claim` beyinde WASM'da kalır. wasm32 derlemesi ve clippy'si geçer; QuickJS ve değerlendirici modüle girmez (`cargo tree` ile denetlendi).
3. **Süreç sözleşmesi:**
   ```text
   atelier-telemetry < {"document": <belge>, "assets": {"<blake3>": "<dosya>"…}, "shots": ["s1"…]}
   → {"measured": [{"shot", "spec": {"motion_spec": …}, "text"}…], "frames": [ilk, son]}
   ```
   Okunamayan istek `{"invalid": [Issue…]}`, çözülemeyen belge `{"unsolvable": [Issue…]}`, hash'i tutmayan dosya ya da sahne olmayan çekim `{"error": …}`; çıkış kodu her cevapta 0. Hiçbir girdi paniğe yol açmaz (test).
4. **Ölçüt kalır, kapsamı yazılır.** Bit eşitliği aynı arka uçtadır (render-mimarisi §0, kural 7): beyin bulutta, masaüstü macOS'ta render ederse ikisi `exp`/`cos`/`sin`'de ulp düzeyinde ayrılabilir (wasm32–macOS farkı ölçüldü; Linux–macOS farkı ölçülmedi).

## Sonuçlar

- **Kazanç:**
  - Telemetri render'ın kendisiyle aynı değerlendiriciyi, aynı derlemeyi, aynı QuickJS'i koşar; kodlu primitif de ölçülür (A4.3'te yapay zekânın yazacağı primitifler dahil).
  - Yeni araç yok, WASM modülü büyümez, iki aşamalı protokol yok.
  - Metin sınırı için fontun baytları ABI'den geçmez; süreç dosyayı okur ve hash'ini doğrular.
- **Bedel:**
  - Beyin her telemetri dönüşünde bir süreç açar (3,5 ms) ve kabul edilmiş belgeyle birlikte varlıkların dosya yollarını verir.
  - ADR 0051 §8'den sapma: değerlendirici beynin WASM'ında değil. Belgelerde "algı beyinde WASM" diyen yerler bu ADR'ye bağlanır.
  - Beynin bulut ev sahibi ile masaüstü arasında bit eşitliği yoktur; ölçüm eşikleri bundan etkilenmez.
- **Beynin ihtiyacı** (`services/api-brain`, bu adımda dokunulmadı):
  - `telemetry` aracı `measuredFromTimeline` yerine süreci çağırır: kabul edilmiş belge, varlıkların BLAKE3 → dosya haritası, planların çekimleri; dönen `spec`'i WASM'daki `diff` ve `claim`'e verir, `text`'i modele.
  - Olay adları değişir: yuvanın adı (`enter`) yerine belgenin özelliği (`x`, `y`, `scale`, `opacity`) ve `visible`. Planın eleman kenarları (özelliksiz ilişki) aynı kalır.
  - Ölçülemeyen eleman `unmeasured` eleştirisiyle gelir; beyin o elemanın zamanını A3.3'e kadar çözülmüş zaman çizelgesinden okumayı sürdürebilir.
  - İkili `pnpm --filter @atelier/api-brain build:engine`'e eklenmeli: `cargo build --release --locked -p atelier-perception --bin atelier-telemetry`.
- **Yeniden açma koşulu:**
  - wasi-sdk onaylanırsa ve wasi-libc'nin eğri değerleri render'ın platformuyla bit bit aynı ölçülürse telemetri WASM'a girebilir.
  - `atelier-solver`'ın eğrisi platformdan bağımsız bir libm'e (ör. `libm` crate'i her yerde) geçerse WASM ile yerel aynı biti verir; o zaman 3. seçenek yeniden tartılır.
  - Kodlu katmanlı bir filmde telemetri bütçeyi aşarsa (ölçülen: beş kodlu katman 147 ms) çekime göre örnekleme ya da süreç havuzu ölçülür.
