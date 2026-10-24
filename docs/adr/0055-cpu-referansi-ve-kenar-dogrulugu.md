# 0055. CPU referans render'ı kendi analitik kapsamamız, f64; kenar doğruluğu doğrusal ışıkta ölçülür; eşik 8 bit kapsamanın sınırı; Vello eğrilerde geçmiyor; CRF 10 kalır

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · CRF nöbeti [0064](0064-crf-10-kalir-nobet-dirsege-bagli.md) ile yeniden tanımlandı; eğri ve örtüşme bulguları [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md) ve [0063](0063-her-yol-birlesmis-gider.md) ile kapandı · süper örneklenmiş düğümün referansı [0069](0069-dither-ve-super-ornekleme.md), obtüratör anlarınınki [0070](0070-hareket-bulanikligi.md)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0, §4, §12 ("Kenar doğruluğu"); [`cekirdek-mimari.md`](../cekirdek-mimari.md) §7 ("Dürüst not"); [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0039](0039-vello-kapsama-toplami-sabit-noktada.md), [0040](0040-video-kodlama-ffmpeg-sureci.md); `crates/atelier-engine/src/reference.rs`, `crates/atelier-engine/src/gate/edge.rs`, `crates/atelier-engine/tests/frames/golden.rs`

## Bağlam

render-mimarisi §12'nin ilk kapısı kenar doğruluğu: altın karelerde, yüksek örneklemli bir CPU referansına karşı ortalama ve en büyük hata; eşik kalibre edilecek. [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md) Vello'yu yalnızca kapsama çizmekle sınırladı ve kapsamanın 8 bitliğini A2.5'in kapı kararına bıraktı. A2.5'in o kararı verebilmesi için bir ölçüt ve ilk ölçüm gerekiyor. Ayrıca [0040](0040-video-kodlama-ffmpeg-sureci.md)'ın CRF 10'u bu kapıyla kalibre edilecekti.

## Değerlendirilen seçenekler

**Referansın rasterleştiricisi:**
- **tiny-skia ya da başka bir CPU rasterleştirici:** Yeni bağımlılık. Kenar yumuşatmaları kendi yaklaşıklarıdır (dikeyde birkaç alt satır); referans, ölçtüğünden daha kaba olur.
- **Nokta örneklemeli süper örnekleme (N × N):** Basit. Ama kenar ızgaraya hizalıyken hata 1/N mertebesinde; 8 bitin yarım düzeyini (1/510) geçmek için çok büyük N gerekir.
- **Kendi analitik kapsamamız:** Her örnek satırında içerisi x'te tam aralıklar olarak bulunur, birleşim aralık aralık alınır, her piksel aralıkların üstündeki tam uzunluğunu alır. Dikeyde orta nokta kuralı. Bağımlılık yok, hata ölçülebilir.

**Neyin farkı:**
- **Çıktının sRGB kodları:** İzleyicinin gördüğü. Ama karanlıkta eğrinin eğimi büyük; aynı kapsama hatası koyu zeminde onlarca kod, açıkta birkaç kod.
- **Doğrusal ışık:** İki renk arasında kapsama hatası çarpı kontrast. Rasterleştiriciyi renkten bağımsız yargılar.

## Karar

**1. CPU referansı** (`atelier_engine::reference`):
- Girdi GPU'nunkiyle aynı render grafiğidir: aynı dolgular, aynı kompozit düğümleri. Rasterleştirme ve karıştırma CPU'da, f64'tedir; GPU'ya, Vello'ya ve kompozitöre bağlı değildir.
- **Eğriler** çizgilere düzleştirilir, eğriden en çok 10⁻⁴ px uzakta kalarak. Adım sayısı ikinci türevin sınırından: `|B''| / (8n²) ≤ 10⁻⁴`.
- **Satırlar** piksel satırı başına 256 örnek satırıyla tümlenir (orta nokta kuralı). Her örnek satırında içerisi (sıfır olmayan ya da tek-çift kuralıyla) x'te tam aralıklardır; bir düğümün dolgularının birleşimi aralıklarla alınır; her piksel aralıkların kendi üstündeki tam uzunluğunu alır.
- Orta nokta kuralı, pikselin örtülen genişliği bir alt satır içinde doğrusal değiştikçe tamdır. Yalnızca köşelerde ve kenarın pikselin yanını kestiği yerde hata bırakır.
- Kompozit source-over, doğrusal ve premultiplied; çıktı eğrisi IEC 61966-2-1, f64 ve `powf`.
- **Referans kapı değil ölçüttür.** `powf` platformun libm'ine bağlıdır; referansın bitleri platformdan platforma bir ulp oynayabilir. Hiçbir zaman bir karenin pikselini belirlemez; yalnızca karşılaştırılır.
- Seçenek: kapsama 8 bit düzeylere yuvarlanarak da çizilebilir (`reference_at(…, Some(255))`). Bu, "8 bit kapsama hedefinin arkasında kusursuz bir rasterleştirici"dir: eşiklerin ulaşılabilir olduğunun kanıtı.

**2. Kenar hatası** (`gate::edge_error`), piksel başına kanalların büyüğü:
- **Doğrusal ışıkta**, `|kare − referans|`. Ortalama kenar piksellerinde (referansta bir vektör düğümünün kısmen örttüğü pikseller). En büyük, bütün piksellerde: referansın düz bulduğu bir pikselde çizilen kenar da hatadır.
- **Çıktının sRGB kodlarında** (8 bit birimi), aynı ikisi; raporda bilgi için.

**3. Eşik (öneri):** 8 bit kapsamanın kendi sınırından.
- En büyük doğrusal hata ≤ **1/255**: bir kapsama düzeyi. Kusursuz 8 bit kapsama, kontrast 1'de en çok yarım düzey yanılır.
- Ortalama ≤ **0,5/255**. Kusursuz 8 bit kapsamanın ortalaması çeyrek düzeydir.
- Kapı altın karelerde ölçülür ([0056](0056-altin-kareler.md)); her filmde değil, çünkü filmi değil render'ı yargılar.

**4. CRF 10 kalır** ([0040](0040-video-kodlama-ffmpeg-sureci.md)'ın kalibrasyonu). Kodlayıcı, kenarların büyük hatası değil; rasterleştirici öyle. Bir test bunu nöbet olarak tutar: kodlayıcının kenar hatası rasterleştiricininkini geçerse CRF yeniden ölçülür.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, 2026-10-24; `target/tmp/edge-accuracy.txt`):

  | Altın kare | Doğrusal ortalama | Doğrusal en büyük | sRGB kodu ort. / en büyük | Kapı |
  |---|---|---|---|---|
  | `first-frame 0` (eğri işaret) | 0,0552 | 0,1851 | 13,17 / 42,95 | geçmiyor |
  | `first-frame 51` (yarı kapanmış) | 0,0058 | 0,0193 | 3,18 / 10,91 | geçmiyor |
  | `first-frame 59` | 0,0002 | 0,0007 | 0,17 / 0,57 | geçiyor |
  | `polygon-frame 0` (düz kenarlı yıldız) | 0,00097 | 0,00174 | 0,29 / 3,05 | geçiyor |
  | `text-frame 0` (Fraunces) | 0,0345 | 0,3631 | 8,53 / 134,48 | geçmiyor |
  | `text-frame 30` | 0,0346 | 0,4672 | 8,65 / 163,11 | geçmiyor |
  | `text-sheet 0` (~700 glif) | 0,0402 | 0,4855 | 9,94 / 154,80 | geçmiyor |
  | Kusursuz 8 bit kapsama, her karede | ≤ 0,00097 | ≤ 0,00173 | ≤ 0,31 / 3,36 | geçiyor |

- **Bulgu: Vello düz kenarda kusursuz, eğride değil.**
  - Düz kenarlı yıldızda Vello'nun hatası kusursuz 8 bit kapsamanınkiyle aynı: ortalama 0,00097, en büyük 0,00174. Kapsamanın 8 bitliği ([0031](0031-render-grafigi-ve-dogrusal-kompozitor.md)'in yeniden açma koşulu) kapıyı geçiyor.
  - Eğrilerde hata yüzlerce kat büyük. Kaynak Vello'nun düzleştirmesi: `vendor/vello_shaders/shader/flatten.wgsl`'de tolerans sabit `0.25` px. Eğri en çok çeyrek piksel kayıyor.
  - Kayma yönlü: işaretin GPU'daki mürekkebi referanstan 52 px² fazla (16 966,8'e karşı 16 914,8; referans aynı şeklin poligon alanıyla 0,02 px² içinde aynı). Kenar ortalama ~0,05 px dışarı taşıyor.
  - Kayma metinde hareketle de değişiyor: kılcal titreme Vello'da 0,178, kusursuz 8 bit kapsamada 0,084 ([0057](0057-kalite-kapilari-ilk-set.md)).
- **Referansın kendi hatası:** 256'ya karşı 1024 örnek satırı, `first-frame 0`'da doğrusal en çok 8,9 × 10⁻⁵ (test, eşik 2 × 10⁻⁴). Eşiğin (1/255 = 3,9 × 10⁻³) kırkta biri. Birim testleri: dikdörtgenin ve üçgenin alanı tam, iç içe karelerde iki kural, örtüşen dolgular bir kez, kübik dairenin alanı. İşaretin referans alanı poligon alanıyla 0,02 px² içinde.
- **CRF ölçümü** (`text-frame.json`, 150 kare, kareler 0, 30 ve 120'nin kenar pikselleri, 8 bit sRGB kodu; tek seferlik ölçüm):

  | CRF | kbit/sn | Bizim karemize göre ort. / en büyük | Referansa göre ort. / en büyük |
  |---|---|---|---|
  | 6 | 551 | 1,88 / 10,58 | 9,82 / 155,70 |
  | 8 | 487 | 2,01 / 17,89 | 9,90 / 155,70 |
  | **10** | **432** | **2,17 / 17,89** | **10,00 / 154,54** |
  | 12 | 383 | 2,36 / 51,15 | 10,10 / 155,10 |
  | 14 | 339 | 2,63 / 51,66 | 10,27 / 157,18 |
  | 18 | 267 | 3,24 / 55,78 | 10,50 / 148,72 |
  | 23 | 189 | 4,73 / 56,94 | 11,27 / 157,43 |

  - 10'dan 12'ye en kötü piksel 18'den 51 koda sıçrıyor; dirsek [0040](0040-video-kodlama-ffmpeg-sureci.md)'taki gibi 10 ile 12 arasında.
  - Referansa göre toplam hata her CRF'de Vello'nun hatası (ortalama 8,5) etrafında. CRF'yi düşürmek onu azaltmaz.
  - Nöbet testi (`encoded_edges_are_measured_against_the_reference`, luma, ilk kare): H.264 kodlayıcının kenar hatası ortalama 0,56 / en büyük 7 luma kodu; rasterleştiricininki 7,26 / 115. ProRes 422 HQ'nunki 1,69 / 23,25: sabit profilli ProRes, keskin kenarda CRF 10'lu H.264'ten fazla kaybediyor.
- **Kazanç:**
  - A2.5'in kararı ölçüme dayanıyor: Vello'nun 8 bit kapsaması yeterli, düzleştirme toleransı değil.
  - Eşik teoriden: kusursuz bir 8 bit rasterleştirici geçer, test bunu her altın karede doğrular.
- **Bedel:**
  - Referans yavaş: `text-sheet` optimize derlemede 0,15 sn, debug'da 3,6 sn. `atelier-engine` test profilinde optimize derlenir ([0057](0057-kalite-kapilari-ilk-set.md)).
  - Kenar kapısı bugün eğri içeren her altın karede geçmiyor. Bu bir hata değil, A2.5'in girdisidir; testler kapının sonucunu değil, ölçümün doğruluğunu sınar.
- **Yeniden açma koşulu:**
  - A2.5'in kararı rasterleştiriciyi değiştirince eşik ve ölçüm yeniden okunur; nöbet testi CRF'yi yeniden açabilir.
  - Süper örnekleme (A3.1) gelince referans aynı filtreyle indirgenmiş bir hedefe karşı da ölçülmeli.
  - Panel, 1/255'in görünür bir farkı kaçırdığını ya da görünmeyen bir farkı reddettiğini gösterirse.
