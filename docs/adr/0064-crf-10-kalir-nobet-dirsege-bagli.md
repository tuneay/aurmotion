# 0064. CRF 10 kalır: nöbet ölçümle yeniden tanımlandı; H.264'ün kenar hatası bir 8 bit kodun altında ve dirseğin plato tarafında kalır; ProRes 4444 ölçüldü, teslim formatı kurucu kararı

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı); teslim formatı 422 HQ kalır, 4444 kararı açık · nöbet [0078](0078-kenarli-gradyan-x264-qpmax.md)'in ayarıyla 0,42 / 3
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §10.1, §12; [0040](0040-video-kodlama-ffmpeg-sureci.md) (CRF 10, öneri), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md) (nöbet), [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md), [0063](0063-her-yol-birlesmis-gider.md); `crates/atelier-engine/examples/crf_sweep.rs`, `crates/atelier-engine/tests/frames/golden.rs` (`encoded_edges_are_measured_against_the_reference`)

## Bağlam

[0040](0040-video-kodlama-ffmpeg-sureci.md) CRF 10'u öneri olarak seçti: serif kenarındaki en kötü piksel 10 ile 12 arasında onlarca kod kaybetmeye başlıyordu. [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md) kalibre etti ve bir nöbet kurdu: kodlayıcının kenar hatası rasterleştiricininkini geçerse CRF yeniden ölçülür. [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md) rasterleştiriciyi 7,26'dan 0,61 luma koduna indirdi, H.264 (0,58) kıl payı tuttu. [0063](0063-her-yol-birlesmis-gider.md) örtüşmeleri kapattı: rasterleştirici **0,22** luma kodu (en büyük 3); nöbet tetiklendi.

Nöbetin öncülü artık karşılanamaz: kayıplı bir kodlayıcı çeyrek kodun altına inmez (CRF 6'da 0,31). Soru değişti: kodlayıcı kenarların büyük hatası **olacak**; hangi CRF'de, hangi ölçüyle kabul edilebilir?

## Değerlendirilen seçenekler

**Tarama** (`cargo run --release -p atelier-engine --example crf_sweep`): `text-frame.json`'ın ilk saniyesi, bizim Y'CbCr düzlemlerimiz ([0041](0041-video-renk-hatti.md)) ham olarak FFmpeg 9.0.2'ye, [0040](0040-video-kodlama-ffmpeg-sureci.md)'ın argümanlarıyla, yalnızca kalite ayarı değişerek. İlk karenin kenar piksellerinde (15 622) luma, 8 bit kod; "bizim kare"ye karşı kodlayıcının hatası, referansa karşı hepsinin:

| Ayar | kbit/sn | Kodlayıcı ort. / en kötü | Referansa ort. / en kötü |
|---|---|---|---|
| H.264 CRF 6 | 630 | 0,31 / 4 | 0,47 / 4 |
| CRF 7 | 591 | 0,38 / 5 | 0,52 / 5 |
| CRF 8 | 556 | 0,43 / 4 | 0,55 / 4 |
| CRF 9 | 525 | 0,51 / 5 | 0,62 / 6 |
| **CRF 10** | **493** | **0,57 / 5** | **0,68 / 6** |
| CRF 11 | 464 | 0,68 / 6 | 0,77 / 6 |
| CRF 12 | 440 | 0,77 / **48** | 0,87 / 47 |
| CRF 13 | 417 | 0,91 / 47 | 1,00 / 47 |
| CRF 14 | 390 | 1,02 / 44 | 1,10 / 43 |
| ProRes 422 HQ | 25 204 | 1,64 / 24,75 | 1,70 / 24,75 |
| ProRes 4444 | 32 046 | 0,57 / 9,75 | 0,66 / 10,00 |
| Rasterleştirici (bizim kare, referansa) | | | 0,22 / 3 |

- **Dirsek 11 ile 12 arasında:** en kötü piksel 6'dan 48 koda sıçrıyor; ortalama düzgün yükseliyor ve 14'te bir kodu geçiyor. [0040](0040-video-kodlama-ffmpeg-sureci.md) ve [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md) dirseği "10 ile 12 arasında" bulmuştu; bu ölçüm 11'i plato tarafına koyuyor.
- **ProRes 4444** (prores_ks, `-profile:v 4444`, `yuv444p10le`; bizim 4:2:2 kroma FFmpeg'ce yukarı örneklendi, luma dokunulmadı): luma hatası 422 HQ'nun 2,9'da biri (ortalama) ve 2,5'te biri (en kötü), %27 fazla bit. Kromanın kendisi burada ölçülmedi.

**Seçenekler:**

- **CRF 10 kalır.** Platoda, dirsekten bir adım payla: ortalama 0,57 < 1 kod, en kötü 5.
- **CRF 11.** %6 az bit; dirseğin kıyısında: içerik değişince (başka font, başka kontrast) uçurumun yerinin oynaması tek adımla hissedilir.
- **CRF 6–8.** Ortalama 0,31–0,43, en kötü aynı plato; %13–28 fazla bit, kazanç ölçüsünün yarım kodu altında.
- **Nöbeti eski hâlinde tutmak** (kodlayıcı < rasterleştirici): hiçbir CRF geçmez; CRF'yi kalibre etmek yerine formatı dayatır. Hayır.

## Karar

1. **CRF 10 kalır.** Dirseğin plato tarafında, uçurumdan bir adım payla; 0040'ın önerisi bu ölçümle kalibre edilmiş sayılır.
2. **Nöbet yeniden tanımlandı** (`encoded_edges_are_measured_against_the_reference`): H.264'ün kenar piksellerindeki **ortalama luma hatası < 1 kod** (8 bit kapsamanın bir düzeyi, kenar kapısının birimi) ve **en kötü kenar pikseli ≤ 12 kod** (uçurumun iki yakası 6 ve 44; platonun iki katı). Rasterleştiricinin hatası raporda yazılır, artık karşılaştırma ölçüsü değil. x264 sürümü ya da içerik dirseği oynatırsa nöbet düşer ve CRF yeniden taranır.
3. **ProRes:** 422 HQ kalır; satırı ölçülür ve yazılır, testte istenmez. 4444'e geçiş kurucu kararıdır; sayılar yukarıda. Bu kayıt formatı değiştirmez.
4. **Tarama düzeneği depoda** (`examples/crf_sweep`): nöbet her rasterleştirici iyileştirmesinde yeniden açılabilir, tablo aynı düzenekle çıkar.

## Sonuçlar

- **Kazanç:** CRF ölçümle duruyor, sezgiyle değil; nöbet gerçekleşebilir bir öncüle bağlı; 4444 sorusu sayıyla kurucunun önünde.
- **Bedel:** nöbet artık rasterleştiriciyi değil kodlayıcıyı sınar; rasterleştiricinin kendi hatası kenar kapısında ölçülüyor ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md)). 12 kodluk sınır ölçülen bir boşluğun ortasıdır, bir standardın değil.
- **Yeniden açma koşulu:**
  - Kurucu 4444'ü seçerse: `Codec::ProRes4444`, 4:4:4 düzlemler bizim dönüşümümüzle ([0041](0041-video-renk-hatti.md)), marka rengi ve bantlaşma yeniden ölçülür.
  - A3.1'in dither'ı gelince: 8 bit H.264'ün kenar ve bant ölçümü yeniden; dither kenar hatasını da oynatabilir.
  - Platform ön ayarları (bit hızı tavanı, [`render-mimarisi.md`](../render-mimarisi.md) §10.1) geldiğinde CRF yerine iki geçişli bit hızı gerekebilir; o gün bu tablo taban olur.
  - Başka içerik (ince kılcal çizgiler, kontrastlı gradyan) dirseği 10'un altına çekerse.
