# 0063. Her yol rasterleştiriciye birleşmiş gider: kirişlerin birleşimi `i_overlay` ile CPU'da, metinde ayrı glif başına; fontun örtüşme bayrağı okunmaz; bir katmanın glifleri tek yol; vektör düğümü kaynağı ve çizileni ayrı taşır

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı; bağımlılık `i_overlay` 9.1.0 aynı gün onaylı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §4, §5, §12; [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md), [0061](0061-ortusen-konturlar-cpu-da-birlesir.md); `crates/atelier-render/src/{overlap,graph}.rs`, `crates/atelier-engine/tests/frames/golden.rs`, `crates/atelier-text/tests/text/overlap.rs`, `crates/atelier-engine/examples/flatten_gate.rs`

## Bağlam

[0061](0061-ortusen-konturlar-cpu-da-birlesir.md) kararı verdi: Vello aynı yolun örtüşen alt yollarını çift sayar, birleşim CPU'da ve ayrı glif başına alınır; bağımlılık kurucu kararıydı. Kurucu `i_overlay` 9.1.0'ı seçti (seçenek A). 0061'in ve A2.5b promptunun aday ölçütü şuydu: yalnızca skrifa'nın `has_overlaps` bayrağı `Some(true)` ya da `None` olan ve konturlarının sınır kutuları kesişen glifler. Bu adım ölçütü ölçtü ve tutmadığını buldu; karar ölçüme göre verildi.

Ölçüm düzeneği A2.5'inkidir: yedi altın kare, CPU referansı ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md)), kılcal titreme, kayan ve örtüşen kareler; `flatten_gate` ve yeni `glyph-union.txt`. Apple M5 Pro, Metal, macOS 27.0.1.

## Değerlendirilen seçenekler

**Kim birleşir:**

- **(a) Bayrak kapılı** (promptun ölçütü): Fraunces'in 698 glifinin **hepsi** `has_overlaps == Some(false)` der; 581 çok konturlu glifin 413'ünün kontur kutuları kesişir. Bayrak fontun iddiasıdır, ölçüm değil; (a) Fraunces'te hiçbir glifi birleştirmez, kapı kapanmaz. Test bu sayıları sabitler (`fraunces_says_nothing_overlaps_while_its_pieces_do`); bayrak hiçbir yerde okunmaz.
- **(b) Geometrik aday ölçütü:** aynı yönde sarılmış ve kutuları kesişen iki konturu olan glifler. Kapıdaki piksel `text-frame 0`'da 181'den 22'ye, `text-sheet`'te 661'den 105'e indi; kalanların hepsi **tek konturlu** gliflerde: kontur kendisiyle kesişiyor (parçanın gövdeye bağlandığı yerde; zorla birleşim `line/vector#31`'in alanını 276,35'ten 275,68 px²'ye indirdi). `text-frame`'in 51 tek konturlu glifinin 18'i böyle. Kesişimi ucuz yakalayan bir test yok; yazmak kendi boolean işlemimizi yazmaktır (0061'in B'si).
- **(c) Her yol, önce test yok:** her yolun kirişleri birleşimden geçer. Bedeli ölçüldü: glif başına 38 µs (release, ortalama; testte 98–103 µs), 4K işaret 0,11 ms, 1280'de 0,06 ms. Birleştirecek şeyi olmayan yol kendi kirişleri olarak döner. **Seçildi:** sezgisel ölçütün güvenilecek bir hâli bu bedelden pahalı.

**Nerede:**

- **Grafikte, glif başına** (0061'in kararı): her ayrı glif (font, eksenler, boy) orijininde bir kez düzleşir ve birleşir, her geçişi ötelemeyle taşınır; düzleştirme ve birleşim ötelemeye bağlı değildir. Föyde ~700 glif geçişi, ~80 ayrı glif.
- **Arka uçta:** tuval koordinatlarında, kare başına; metinde glif yapısı görünmez, föyün 141 307 kirişi her karede tek birleşimden geçer. Pahalı ve gereksiz.

**Hangi ızgara:** `i_overlay` kayan noktayı tam sayı ızgarasına oturtur. `i32` motoru, muhafazakâr 29 bitlik bütçe (`FloatPointAdapter::CONSERVATIVE_COORDINATE_BITS`): adım `2^(⌈log₂ r⌉ − 29)` px, `r` yolun yarı genişliği; 256 px'e kadar bir glif için 2⁻²² ≈ 2,4 × 10⁻⁷ px, 4K'da tuval boyu bir yol için 3,8 × 10⁻⁶ px. `i64` motoru i128 aritmetiğiyle daha yavaş ve gerekçesiz: ızgara düzleştirme toleransının (10⁻³ px) binde birinin altında kalıyor.

## Karar

1. **Rasterleştiriciye giden her yol birleşmiştir** (`atelier_render::overlap::united`). Yol [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md)'ın kirişlerine düzleşir; kirişlerin birleşimi `i_overlay` ile, yolun kendi dolgu kuralında (sıfır olmayan ya da çift-tek) alınır. Çıktı: hiçbiri örtüşmeyen alt yollar, delikler dış konturun tersine sarılı, yalnızca çizgi; sıfır olmayan ve çift-tek bunda aynı sonucu verir, sıfır olmayanla çizilir. Doğrusal (collinear) noktalar atılmaz, "yakın" noktalar birleştirilmez (`preserve_input_collinear`, `preserve_output_collinear`, `clean_result: false`): geometri kirişlerin kendisidir, yalnızca kesişimler köşe ekler ve her köşe ızgaraya oturur.
2. **Metinde birleşim ayrı glif başına,** glifin kendi orijininde, tuval ölçeğinde; her geçiş bu geometrinin ötelemesidir. `atelier-text`'in sözleşmesi değişmedi.
3. **Bir katmanın glifleri tek yoldur.** Vello aynı yolun alt yollarının işaretli alanını piksel başına toplar: iki glif bir pikseli mürekkep paylaşmadan paylaşıyorsa toplam tamdır. Ayrı dolgular source-over ile birleşirdi (`a + b − ab`), iki glifin kenarındaki piksel açık kalırdı. Kodlu primitifin ([0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md)) ve SVG şeklinin sıfır olmayan yolları da tek yola birleşir; çift-tek yollar ayrı kalır (birleşseler örtüştükleri yerde birbirini silerdi). Bu, 0061'in kodlu primitifler için açık bıraktığı kararı kapatır: aynı birleşim, sözleşmeden örtüşmesiz yol istenmez. `burst@1`'in üç karesi kenar kapısını geçer (`burst-edges.txt`).
4. **Vektör düğümü iki geometri taşır:** `fills` kaynak (eğriler, glifin kendi konturları) ve `drawn` çizilen (düzleşmiş ve birleşmiş). Referans ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md)) `fills`'i rasterleştirir, önbellek anahtarı `fills`'i hash'ler; arka uç `drawn`'ı çizer. Böylece kenar kapısı düzleştirmeyi ve birleşimi de ölçer; referansa çizilen geometri verilirse `TOLERANCE` 0,25'e çıksa bile kapı geçer. Ölçüldü: referansa kirişler verildiğinde işaretin yakınsama ölçüsü 8,86 × 10⁻⁵'ten 1,17 × 10⁻⁵'e "iyileşti", yani ölçüm kayboldu.
5. **Fontun örtüşme bayrağı okunmaz** (yukarıdaki (a)). Ölçüm testle sabit: bayrak değişirse test söyler, karar değişmez.
6. **Render kaydı** `overlaps` alanı taşır: `"every path's subpaths united on the CPU before the rasterizer, under its fill rule, i_overlay 9.1.0, 29-bit grid of the path's bounds"`. Sürüm iki yerde (`I_OVERLAY_VERSION`, kök `Cargo.toml`), test karşılaştırır.
7. **Bağımlılık** (kurucu onayı, 2026-10-24; yerinde doğrulandı: `cargo tree`, registry'deki `Cargo.toml`'lar):

   | Crate | Sürüm | Lisans | Ne için |
   |---|---|---|---|
   | `i_overlay` | 9.1.0 | MIT OR Apache-2.0 | 2D çokgen boolean işlemleri; kendi kesişimleri çözer |
   | `i_float` | 5.0.0 | MIT | sabit nokta ve kayan nokta → ızgara adaptörü |
   | `i_shape` | 5.0.0 | MIT | kontur ve şekil tipleri |
   | `i_tree` | 0.20.0 | MIT | tarama ağacı |
   | `i_key_sort` | 0.12.0 | MIT | sıralama |
   | `libm` | 0.2.16 | MIT | `i_float`'ın matematiği; ağaçta zaten vardı |

   Özellik yok: `allow_multithreading` (rayon), `serde`, `glam` kapalı. Birleşim tek iş parçacığında ve tam sayıda koşar; kayan noktadan ızgaraya geçiş `round`, dönüş çarpma ve toplama; ölçek seçimi `libm`'in `log2` ve `exp2`'siyle, saf Rust, her platformda aynı bit. Determinizm kuralı ([`CLAUDE.md`](../../CLAUDE.md) §5) tutar: föy beş render'da bit bit aynı (test).

8. **Kapı eşikleri ve tolerans değişmedi** ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0057](0057-kalite-kapilari-ilk-set.md), [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md)). Testler cırcırdır: yedi altın kare kenar kapısını geçer ve test bunu ister; örtüşen kareler testi tersine döndü ve adı değişti (`overlapping_subpaths_are_united_before_the_rasterizer`); ızgara ölçülür ve köşe kendi sınırını aşamaz; `burst@1` kapıyı geçer.
9. **Altın kareler yenilendi** (`ATELIER_BLESS=1`): üç metin hash'i değişti, çünkü gliflerin örtüşen parçaları artık bir kez sayılıyor. İşaret ve çokgen bit bit aynı kaldı: ızgaranın 10⁻⁷ px'i 16 bit kodu oynatmadı. Lavapipe'ınki ilk push'ta ([0056](0056-altin-kareler.md)). A2.6'nın bit eşitliği testi aynı `main`'de yeniden ölçülecek: metin karelerinin bitleri değişti.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, macOS 27.0.1 (26A434), 2026-10-24; `target/tmp/{edge-accuracy,glyph-union,burst-edges,hairline-flicker,sliding-squares}.txt`):

  | Altın kare | Önce ort. / en büyük (0060) | Sonra ort. / en büyük | Kapıdaki piksel | Kapı |
  |---|---|---|---|---|
  | `first-frame 0` | 0,0009 / 0,0020 | 0,0009 / 0,0020 | 0 | geçiyor, bitleri aynı |
  | `first-frame 51` | 0,0001 / 0,0002 | 0,0001 / 0,0002 | 0 | geçiyor, bitleri aynı |
  | `first-frame 59` | 0,0000 / 0,0000 | 0,0000 / 0,0000 | 0 | geçiyor, bitleri aynı |
  | `polygon-frame 0` | 0,0010 / 0,0017 | 0,0010 / 0,0017 | 0 | geçiyor, bitleri aynı |
  | `text-frame 0` | 0,0018 / 0,3183 (181 px) | **0,0009 / 0,0028** | **0** | **geçiyor** |
  | `text-frame 30` | 0,0018 / 0,3981 (178 px) | **0,0009 / 0,0026** | **0** | **geçiyor** |
  | `text-sheet 0` | 0,0019 / 0,3678 (661 px) | **0,0009 / 0,0035** | **0** | **geçiyor** |
  | Kusursuz 8 bit kapsama | 0,0009 / 0,0017 | 0,0009 / 0,0017 | | |
  | Kılcal titreme, `text-frame` | 0,0774 | 0,0774 | | geçiyor (eşik 0,1) |
  | Kayan ayrık kareler, 121 kare | 0,0017; titreme 0,0034 | aynı | 0 | geçiyor |
  | Örtüşen kareler | 0,2202, 2 px | 0,0017 | 0 | **geçiyor** |
  | `burst-frame 9 / 25 / 39` | ölçülmemişti | 0,0009 / 0,0018; 0,0009 / 0,0018; 0,0006 / 0,0012 | 0 | geçiyor |

  Metnin ortalaması kusursuz 8 bit kapsamanınkine indi; en büyüğü eşiğin (0,0039) altında ve kusursuzunkinin (0,0017) üstünde: Vello'nun kalan kendi hatası, parçaların birleştiği yerde değil, her yerde aynı düzeyde.

- **Ara adımlar** (kararın kanıtı): yalnızca parça birleşimi (b) ile `text-frame 0` 181 → 22 px, en büyük 0,318 → 0,237; glifleri tek yola koymak `text-frame`'in hash'ini değiştirmedi (kapıdaki 22 piksel glifler arası değildi), föyde bir piksel oynattı; her yol birleşince 0.
- **Izgara** (`glyph-union.txt`, test): `type.line` 56 px'te 30 ayrı glif, 13'ünde parçalar birleşti, 30'unda birleşim alanı değiştirdi (hepsinde örtüşen mürekkep var); `type.caps` 72 px'te 24 glif, 6 / 24. Bir köşe kirişinden en çok 4,1 × 10⁻⁸ (56 px) ve 8,1 × 10⁻⁸ px (72 px) oynadı: ızgarasının izin verdiğinin (`√2 · adım`) 0,49'u ve 0,48'i; toleransın 10⁻⁵'i. Test ikisini de ister.
- **Süre** (release, `flatten_gate cpu=0.001 4k`, 5 render'ın ortancası): birleşim glif başına 38 µs; grafiğin derlenmesi (şekillendirme, düzleştirme, birleşim) ve render'ı kare başına:

  | Kare | Derleme | Render | Önce (0060, render) |
  |---|---|---|---|
  | `first-frame 0` 1280 × 720 | 0,04 ms | 5,8 ms | 4,6–6,7 ms |
  | `text-frame 0` 1280 × 720 | 3,2 ms | 6,8 ms | |
  | `text-sheet 0` 1920 × 1080 | 9,2 ms | 15,7 ms | 14–16 ms |
  | `first-frame-4k 0` 3840 × 2160 | 0,09 ms | 43,9 ms | 41–49 ms |
  | `text-sheet-4k 0` 3840 × 2160 | 11,4 ms | 50,1 ms | 46–53 ms |

  Derleme föyde render'ın yarısından azı; her karede yeniden yapılır (kareler arası önbellek [0036](0036-metin-sekillendirme-ve-text-1.md)'nın sonraki adımı). Kılcal titreme ölçümü 11,3 ms/kare.
- **M1, 4K ProRes 422 HQ** (`atelier-render-worker <belge> film <çıktı>.mov`, `/usr/bin/time -l`; belgeler [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md)'ın türetmesiyle, `px` değerleri ×3 ve ×2): `first-frame` 60 kare, üç render ve dokuz kapıyla **20,9 sn**, en yüksek RSS 1,38 GB, 8,2 MB, dokuz kapı geçiyor (0060'ta 20,7 sn, 1,36 GB). `text-sheet` 900 kare (30 sn): üç render ve dokuz kapıyla **373,6 sn** (kare başına 415 ms: üç render, ProRes kodlama, iki çözücüyle çözme ve kapılar), en yüksek RSS 1,32 GB, 688 MB (223 Mbit/sn), dokuz kapı geçiyor; 900 kare üç render'da bit bit aynı. **M1'in tanımı (4K ProRes, deterministik, hash raporu) iki belgede de karşılanıyor**; metnin kenar kapısı kapandı.
- **Kodlu primitif:** `burst@1`'in on iki ışını ayrı yollardı, tek yola birleşti; kenar hatası kusursuz 8 bit kapsamanınki.
- **CRF nöbeti açıldı:** rasterleştiricinin kenar hatası 0,61'den **0,22** luma koduna indi (en büyük 115'ten 3'e); H.264 CRF 10'un 0,57'si artık büyük hata. Karar [0064](0064-crf-10-kalir-nobet-dirsege-bagli.md)'te.
- **Kazanç:** metin kareleri kenar kapısını geçiyor, [0004](0004-vello-ve-renderer-soyutlamasi.md)'ün kapısı metin için de kapandı; referans bağımsızlığını koruyor; kodlu primitiflerin yolları için kural açık; fontun bayrağına ya da bir sezgiye bağlı dal yok.
- **Bedel:** altı yeni crate (hepsi MIT uyumlu); her yol kare başına bir kez daha düzleşir (arka uç düzleşmiş yolu olduğu gibi geçirir); grafik her vektör düğümü için iki geometri taşır; `i_overlay` yükseltmesi birleşimin çıktısını değiştirebilir ve altın kareleri yeniden ölçtürür. Komşu glifler **mürekkep** paylaşıyorsa (eksi tracking'de birbirine giren harfler) o pikseller yine çift sayılır: glifler arası birleşim yok, altın sette ölçülmedi.
- **Yeniden açma koşulu:**
  - Bir fontta ya da tracking'de komşu gliflerin mürekkebi örtüşür ve kenar kapısı o pikselleri gösterirse: glifler arası birleşim (kutuları kesişen glif çiftleri, blok başına).
  - Vello yukarıda sarım tabanlı, örtüşmeyi bir kez sayan bir kapsama sunarsa birleşim kalkar (0061).
  - `i_overlay` yükseltmesi: çıktı değişirse altın kareler ve ızgara ölçümü yenilenir.
  - Yolun yarı genişliği 2²⁹ adımda toleransa yaklaşırsa (`r > 2²⁹ · 10⁻³ / √2 ≈ 3,8 × 10⁵ px`): `i64` motoru. 8K'nın çok ötesinde.
  - A3.1'in süper örneklemesi gelince ızgara da örnekleme çözünürlüğünde okunur (adım tuval pikseli cinsindendir; 4× örneklemede 4 × 10⁻⁷ px, yine toleransın binde biri).
