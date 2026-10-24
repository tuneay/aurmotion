# 0036. Metin: HarfRust ile şekillendirme, skrifa ile hinting'siz kontur; `text@1`'in en küçük anlamı; testlerde font

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §2, §5; [`tipografi-stratejisi.md`](../tipografi-stratejisi.md) §5, §7; [0011](0011-serif-odakli-ofl-font-stratejisi.md), [0020](0020-font-dosyalari-depo-disinda.md), [0030](0030-degerlendirici-ve-cozulmus-sahne.md), [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0035](0035-film-dili-sema-1e.md); `crates/atelier-text`

## Bağlam

A2.2 metni motora getirir: şekillendirme, yerleşim ve glif render'ı, P2'de doğrulanmış fontlarla.

Kısıtlar:
- Glifler hinting'siz ve alt piksel konumda çizilir. Hareket halindeki metinde hinting titreme yaratır (render-mimarisi §5).
- Vello yalnızca kapsama çizer; renk ve karıştırma kompozitördedir ([0031](0031-render-grafigi-ve-dogrusal-kompozitor.md)).
- Yedek font yoktur (`TYP-08`). Sahte kalın ve sahte italik yasaktır (tipografi §5.10).
- Vello 0.11 zaten skrifa 0.44'e, o da read-fonts 0.41'e bağlıdır.
- `text@1` sözleşmesinin değerlendirmede bir anlamı yoktu. [0030](0030-degerlendirici-ve-cozulmus-sahne.md) onu `unsupported_primitive` ile bekletiyordu.

## Değerlendirilen seçenekler

**Şekillendirme ve yerleşim:**
- **parley 0.12:** Tam yerleşim: satır kırma, bidi, font seçimi. Ama:
  - Sistem fontlarını tarar (fontique). Bu, yedek font kapısını açar.
  - ICU verisi getirir.
  - Yeni harfrust sürümüyle read-fonts 0.46'ya bağlıdır; ağaçta iki read-fonts olur.
  - `text@1`'in genişliği yok, satır kırmaya ihtiyacı da yok.
- **rustybuzz 0.20:** Ayrı bir font ayrıştırıcı (ttf-parser) getirir. 2024'ten beri güncellenmiyor.
- **swash:** Ayrı bir yığın; hinting odaklı.
- **harfrust 0.12 + skrifa 0.44:**
  - harfrust, HarfBuzz'ın resmi Rust portudur.
  - İkisi de Vello'nun zaten kullandığı read-fonts 0.41'in üstünde.
  - Yerleşim bizim kodumuzdur; `text@1`'in ihtiyacı küçük.

**Glif render'ı:**
- **Vello'nun glif API'si (`draw_glyphs`):** Rengi Vello'ya taşır ve kendi önbelleğiyle gelir.
- **Konturlar bizim yol tipimize:** skrifa'nın kalemiyle hinting'siz okunur. Bir vektör düğümünde dolgu olur. `VectorBackend` değişmez; Skia yedeği metni de bedavaya çizer.

## Karar

**1. Crate'ler.** Şekillendirme `harfrust` ile, konturlar ve metrikler `skrifa` ile yapılır. Yerleşim `atelier-text`'te bizim kodumuzdur.

**2. Değişken eksenler: her biri açıkça ayarlanır.**
- `wght` ← `type` token'ının `weight` değeri. Fontun aralığı dışındaysa kodlu hata (`weight`). Sahte kalın yok.
- `opsz` ← çıktıdaki gerçek piksel boyu: boyut × katman ölçeği × çıktı ölçeği. Eksenin aralığına kırpılır. Tipografi §5.1'deki otomatik optik boyut budur.
- Öbürleri (`wdth`, `GRAD`, `SOFT`, `WONK`…) ← fontun kendi `fvar` varsayılanı. Fraunces'te bu SOFT 0, WONK 1 demek.
- Statik bir fontta (`wght` ekseni yok) ağırlık OS/2'deki ağırlık sınıfına eşit olmalıdır.
- Normalleştirme tek yerden, skrifa'dan yapılır. HarfRust aynı koordinatlarla şekillendirir.

**3. Şekillendirme.**
- Dil `film.language`'den gelir ([0035](0035-film-dili-sema-1e.md)). Fontun varsayılan özellikleri açıktır: kerning ve ligatür.
- Glif konumları alt pikseldir; ızgaraya yuvarlanmaz.
- Adıyla reddedilenler:
  - fontta glifi olmayan karakter (`missing_glyph`; yedek font yok)
  - sağdan sola ya da dikey satır (`direction`; bidi, onu isteyen yazılarla gelir)
  - cap height'ı olmayan font (`cap_height`)
  - okunamayan font dosyası (`font`)
- Büyük/küçük harf dönüşümü yoktur; metin yazıldığı gibi çizilir. Dönüşüm isteyen bir primitif geldiğinde dile göre yapılır.

**4. `text@1`'in en küçük anlamı** (kullanıcı onayı, 2026-10-24):
- **x:** `align`'a göre her satırın başı (`start`), ortası (`center`) ya da sonu (`end`).
- **y:** İlk satırın cap height'ı ile son satırın taban çizgisi arasındaki kutunun ortası.
  - Kutu fontun metriklerinden gelir, gliflerden gelmez. Kelimeler değişse de blok yerinde durur.
  - Kutu fontlar arasında optik olarak ortalanır.
- **Satırlar:** Yalnızca U+000A'da kırılır; `text@1`'in ölçüsü yok. Taban çizgileri `size_px × line_height_milli / 1000` aralıklıdır.
- **Tracking:** Kümeler arasına `tracking_milli_em / 1000` em eklenir. Satırın son kümesinden sonra eklenmez, böylece ortalama kaymaz.
- **Renk:** `color` token'ı, kompozitörde.
- **Konum:** x ve y anahtar kareyle canlanır. Ölçek kanalı yoktur (`text@1`'in `scale` parametresi yok).
- **Hareket yuvaları:** `reveal` opaklık, bulanıklık ve öteleme ister; `accelerate_out` öteleme ve ölçek; `bridge_from` ve `collapse_edges` maske ister. Bu kanalların anlamı A3.3'te gelir. O zamana kadar metin katmanındaki bir hareket `unsupported_channel` verir; yarım bir `reveal` başka bir hareket olurdu.
- **`word_swap@1`** ayrı bir adımdır. Takas kanallarını ve `grain_gradient@1`'i bekler; `unsupported_primitive` verir.

**5. Render grafiği.**
- Bir metin katmanı `<katman>/vector` düğümüdür: glif başına bir dolgu, sıfır olmayan kuralla.
- Kapsama Vello'da, renk ve opaklık kompozitörde çizilir; gama anlamı [0037](0037-gama-dogru-kapsama-ve-kilcal-cizgi.md)'dedir.
- Önbellek anahtarı konturların kendisini okur. Böylece metin, font, eksen ve konumdaki her değişiklik anahtara girer.

**6. Render kaydı** (`cekirdek-mimari.md` §8.1, `TYP-08`):
- `text`: şekillendiricinin ve kontur okuyucunun sürümleri.
- `fonts`: karenin metin dizdiği her font dosyası. Her biri için:
  - düz BLAKE3, belgedeki varlık hash'iyle aynı
  - kullanılan bütün eksen değerleri
- `atelier_engine::render_frame` kareyi kaydıyla birlikte döner.

**7. Testlerde ve CI'da font** ([0020](0020-font-dosyalari-depo-disinda.md)):
- Testler fontu `fonts/<aile>/` altından okur. Dosya yoksa test başarısız olur ve `fetch.py` komutunu söyler; atlanmaz.
- `scripts/check.sh rust` testlerden önce testlerin kullandığı aileleri `fetch.py` ile getirir: Fraunces, Bodoni Moda, Newsreader, JetBrains Mono.
  - Dosya zaten varsa indirme yapılmaz.
  - Her dosyanın SHA-256'sı manifestle doğrulanır.
  - CI aynı betiği çalıştırır.
- Önbellek yok:
  - Dört ailenin dosyaları 2,7 MB.
  - Önbellek için yeni bir üçüncü taraf action gerekirdi.
  - Bulut aynası A8'de gelir ([0020](0020-font-dosyalari-depo-disinda.md)'nin yeniden açma koşulu).

**8. Bağımlılıklar** (kullanıcı onayı, 2026-10-24):

| Crate | Sürüm | Lisans | Gerekçe |
|---|---|---|---|
| `harfrust` | 0.12.0 | MIT | Şekillendirme. read-fonts 0.41, Vello'nunkiyle aynı |
| `skrifa` | 0.44.0 | MIT OR Apache-2.0 | Hinting'siz konturlar, eksenler ve metrikler. Zaten ağaçtaydı; doğrudan bağımlılık oldu |

Ağaca yeni giren tek crate `harfrust`'tır. `core_maths` isteğe bağlıdır ve gelmez. harfrust'ın kendi Unicode tabloları 17.0.0'dır. Belgenin metin kuralları 16.0.0'da kalır ([0022](0022-niyet-belgesi-ayristiricisi.md)); şekillendirme yalnızca yazı ve yön özelliklerini okur.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, 2026-10-24):
  - **Türkçe `locl`:** `locl` TRK taşıyan 14 ailede Türkçe "fi" ligatürü kapanır, İngilizcede açık kalır. Newsreader ile IBM Plex Sans'ta `locl` TRK yok, ligatür Türkçede de kalır (`fonts/INDEX.md`'deki f+i riski). Test föyleri bunu notuyla gösterir.
  - **Belirlenimcilik:** Metinli kare üç bağımsız render'da bit bit aynı: doğrusal f32 kare, kodlanmış kare ve PNG.
  - **Alt piksel:** x 1/20 px adımlarla kaydırıldığında her glifin mürekkep merkezi olması gereken yerin en çok 0,035 px yakınında; glifler üzerinden ortalama sapma en çok 0,0031 px. Tam 1 px kayma kesin. ADR 0039'un yamasından önce ve sonra aynı.
    - Kalan hata Vello'nun örtüşen konturlardaki kapsamasından gelir: kapsama ötelemeye tam değişmez değildir. Kenar kapısı A2.5'te.
  - **Glif kapsamı:** On altı ailenin föyü Türkçe pangramı her iki harf büyüklüğünde eksiksiz dizer. Bodoni Moda, Geist, Geist Mono, Hanken Grotesk ve JetBrains Mono'da ₺ yok (`fonts/INDEX.md` ile aynı).
- **Kazanç:**
  - Vello'ya yeni bir görev verilmedi. Metin, şekil gibi kapsamadır; Skia yedeği aynı trait'ten metni de çizer.
  - Her sayı bir kaynağa bağlı: eksenler token'dan, opsz çıktı boyundan, öbürleri fontun kendisinden.
  - Font dosyası ve eksen değerleri render kaydında.
- **Bedel:**
  - Satır kırma, bidi, büyük/küçük harf dönüşümü ve karma dil yok. Onları isteyen ilk primitifle gelirler.
  - Testler ve CI ağ ister; ilk koşu 2,7 MB indirir.
  - Konturlar her karede yeniden okunur; önbellek sonraki bir adım.
- **Yeniden açma koşulu:**
  - Bir primitif ölçü (genişlik) ister, karma dil gerekir ya da sağdan sola bir yazı gelir. O zaman satır kırma ve bidi için parley yeniden değerlendirilir.
  - A2.5'in kenar kapısı Vello'nun glif kapsamasını geçirmez.
