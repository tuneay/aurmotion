# 0031. Render grafiği ve kompozitör: Vello yalnızca kapsama çizer; R0'ın çalışma uzayı doğrusal Rec.709, f32; vektör varlık SVG silueti

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0, §1, §2, §3, §9; [0004](0004-vello-ve-renderer-soyutlamasi.md); `crates/atelier-render`

## Bağlam

A2.1, render grafiğinin iskeletini, Vello'yu bir soyutlamanın arkasına ve doğrusal float kompozitörü kurar. Üç kısıt kararı belirledi:
- **Vello 0.11 yalnızca `Rgba8Unorm`'a çizer** (`render_to_texture`, docs.rs'te doğrulandı). Renkler Vello'ya verilirse karıştırma 8 bitte ve sRGB kodlu uzayda yapılır. Bu, render-mimarisi §0'ın 1. kuralını (doğrusal ışıkta hesapla) ve 2. kuralını (float tut, en sonda nicele) çiğner.
- **Çalışma uzayının son kararı** renk testlerine bırakılmıştı (§3: ACEScg ya da doğrusal Rec.2020). R0'da bütün girdiler sRGB token'ı, çıktı da sRGB'dir.
- **Belirlenimcilik:** CPU'da platforma bağlı kayan nokta yolu çıktıyı etkileyemez (`CLAUDE.md` §5). `powf` platformun libm'ine bağlıdır.

## Değerlendirilen seçenekler

**Vello'nun rolü:**
- **Renkli çizim, kompozit Vello'da:** En az kod. Ama 8 bit ve sRGB uzayında karıştırma.
- **Vello yalnızca kapsama çizer:** Şekil beyaz, zemin saydam; alfa analitik kenar kapsamasıdır. Renk, opaklık ve Porter-Duff bizim kompozitörümüzde, f32 ve doğrusal ışıkta. Kapsama 8 bittir (256 kenar düzeyi); kenar hatası A2.5'in kapısında ölçülür.

**Çalışma uzayı (R0):**
- **ACEScg ya da doğrusal Rec.2020:** §3'ün hedefi. Ama R0'da geniş gamlı tek bir girdi yok; dönüşüm matrisleri marka rengi sadakati testine yalnızca hata payı ekler.
- **Doğrusal sRGB/Rec.709 primerleri:** Girdi ve çıktıyla aynı primerler. Marka rengi gidiş-dönüşü matris içermez.

**Kompozitör tamponu:**
- **`Rgba32Float` doku ve karıştırma donanımı:** `float32-blendable` her adaptörde yok.
- **Depolama tamponu, hesaplama gölgelendiricisi:** Her piksel bağımsız, atomik yok; her arka uçta çalışır.

## Karar

**1. Render grafiği** (`graph` modülü), çözülmüş sahneden derlenir:
- **Düğümler:** Bu adımda iki tür var.
  - `Vector`: kanvas pikselinde dolgular → kapsama.
  - `Composite`: doğrusal, premultiplied renk × kapsama (ya da bütün kare); kareye source-over.
  
  Öbür düğümler kendi adımlarında gelir; yer tutucu yok.
- **Yalnızca karenin gerektirdiği düğümler:** Opaklığı 0 olan katman düğüm üretmez. src = 0 iken source-over hedefi bit bit değiştirmez; atlamak sonucu değiştirmez.
- **Kararlı kimlik:** `background`, `<katman>/vector`, `<katman>/composite`. Değerleri değil, katmanı ve işi adlandırır.
- **Önbellek anahtarı:** Her düğümün bir anahtarı vardır:
  - BLAKE3 `derive_key`, bağlam dizgesi `atelier 2026-10-24 render node key v1` (`spec/05` §2: her hash türü kendi alanında).
  - Girdi: motor sürümü, düğüm türü, kare boyutu, çözülmüş değerlerin bitleri, girdi düğümlerinin anahtarları.
  - Kompozit, altındaki kompozitin anahtarını da okur; çünkü sonucu ona bağlıdır.
  - Arka uç (adaptör, sürücü) anahtarda değildir: önbellek arka uç başınadır. Önbelleğin kendisi sonraki bir adım.

**2. Renderer soyutlaması** ([0004](0004-vello-ve-renderer-soyutlamasi.md)):
- `VectorBackend` trait'i yalnızca kapsama ister: dolgular (kendi yol tipimiz, `f64`) → `Rgba8Unorm` doku, alfası birleşim kapsaması.
- Trait'te Vello tipi yoktur. Skia (Graphite) yedeği aynı trait'in arkasına geçebilir.
- `Vello`: yalnızca alan kenar yumuşatması (`AaConfig::Area`), gölgelendiriciler tek iş parçacığında derlenir.

**3. Kompozitör** (wgpu, hesaplama gölgelendiricisi):
- Kare, depolama tamponunda premultiplied RGBA **f32**'dir; sıfırla başlar.
- Her kompozit düğümü bir gönderimdir: `dst = src + dst · (1 − src.a)`, `src = renk × kapsama`.
- Çıktı dönüşümü ayrı bir gönderimdir ([0032](0032-png-cikti-ve-render-kaydi.md)).
- f16 değil f32: `final` profilinin tamponu (§9). `draft` profili gelince f16 ayrı bir karardır.
- 4K bir kare 133 MB'tır; cihaz, adaptörün depolama sınırını ister.

**4. R0'ın çalışma uzayı:** sahne-doğrusal, **sRGB/Rec.709 primerleri**, f32, premultiplied alfa.
- sRGB kod değeri → doğrusal: 256 girişlik sabit bir tablo. Her giriş IEC 61966-2-1 formülünün f64 değeri, bir kez f32'ye yuvarlanmış; bit olarak yazılı. Bir test tabloyu formülle karşılaştırır.
- CPU'da kareye `powf` dokunmaz.

**5. Vektör varlık: SVG silueti.**
- `usvg` ile okunur. Dolgulu yollar, dönüşümleriyle alınır; renkleri bırakılır.
- Siluetin dürüstçe karşılayamadığı her şey **adıyla reddedilir**, sessizce düşürülmez: çizgi (stroke), maske, kırpma yolu, filtre, grup opaklığı, dolgu opaklığı, gizli ya da dolgusuz yol, görüntü, metin.
- Sınır kutusu geometrinin sıkı sınırıdır (`viewBox` değil).
- Varlık baytları hash'le adreslenir; içeri alınırken düz BLAKE3'leri hesaplanır (`spec/05` §2).
- Bu yüzden simgemizin tam hâli (maskeli) henüz çizilemez; test şekli yalnızca sparkle yoludur.

**6. Bağımlılıklar** (kullanıcı onayı, 2026-10-24):

| Crate | Sürüm | Lisans | Gerekçe |
|---|---|---|---|
| `vello` | 0.11.0 | Apache-2.0 OR MIT | 2D rasterleştirici ([0004](0004-vello-ve-renderer-soyutlamasi.md)) |
| `wgpu` | 30.0.1 | MIT OR Apache-2.0 | Kompozitör; Vello 0.11'in sürümü |
| `pollster` | 1.0.1 | Apache-2.0/MIT | Başsız render'da wgpu'nun async çağrılarını beklemek |
| `usvg` | 0.48.1, özelliksiz | Apache-2.0 OR MIT | SVG → yollar; metin, sistem fontu ve svgz kapalı |

Geçişli bağımlılıklarla 146 crate eklendi. Hepsi izin verici lisanslıdır (MIT, Apache-2.0, Zlib, BSD-2/3, ISC, Unicode-3.0); yeni copyleft lisans yok.

## Sonuçlar

- **Kazanç:**
  - Karıştırma, render-mimarisi §0'ın kurallarıyla f32'de ve doğrusal ışıkta yapılır. Vello'nun 8 bitliği yalnızca kenar kapsamasına iner.
  - Marka rengi sadakati ölçülüyor: `#RRGGBB` token'ı 16 bit çıktıda aynı kod değerine döner (test).
  - Yedeğe geçişin maliyeti trait'le sınırlı. Vello'ya renk ya da kompozit görevi verilmedi.
- **Bedel:**
  - Her vektör düğümü kendi kapsama dokusunu çizer. Çok katmanlı karelerde bellek ve geçiş sayısı artar; önbellek ve birleştirme sonraki adımların işidir.
  - Gradyanlar Vello'da değil, shader düğümünde (R1) doğrusal ışıkta yapılacak.
  - Simgenin maskeli tam hâli bu adımda çizilemez.
- **Yeniden açma koşulu:**
  - A2.5'te kapsamanın 8 bitliği kenar hatası kapısını geçemezse.
  - R1'in renk testleri geniş gamlı uzayı seçince: tablo ve dönüşüm matrisleri yeni bir ADR'dir.
  - Bir marka varlığı siluetin karşılayamadığı bir SVG özelliğine ihtiyaç duyarsa: maske ve kırpma, maske düğümüyle gelir.
