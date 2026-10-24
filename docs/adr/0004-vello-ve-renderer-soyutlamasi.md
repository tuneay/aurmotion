# 0004. 2D vektör: Vello, renderer soyutlamasının arkasında

- **Durum:** Kabul edildi · kalite kapısı A2.5'te ölçüldü: Vello kalır ([0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md)); metnin örtüşen konturları [0061](0061-ortusen-konturlar-cpu-da-birlesir.md)
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §12.1, [`render-mimarisi.md`](../render-mimarisi.md) §0, §4 ve §12

## Bağlam

Video kalitesini asıl belirleyen şey boru hattıdır:
- doğrusal ışıkta float kompozit
- süper örnekleme
- gerçek hareket bulanıklığı
- gren ve dither

Bunların hepsi, hangi rasterleştirici seçilirse seçilsin, bizim wgpu kompozitörümüzde yaşar. Seçilmesi gereken şey, 2D vektörlerin rasterleştiricisidir.

## Değerlendirilen seçenekler

- **Vello (wgpu üzerinde):** Aynı GPU API'si içinde kalır, kopya yok. Analitik kenar yumuşatma, f32 hassasiyet, Rust yerli. Metin için aynı ekosistemin font ve yerleşim kütüphaneleriyle bütünleşik. Genç bir proje.
- **Skia (Graphite):** Olgun ve kanıtlanmış. C++ bağımlılığı getirir, ayrı bir GPU bağlamı gerekir.

## Karar

- **Vello birincildir** ve bir renderer soyutlamasının (`atelier-render`) arkasında durur.
- **Kalite kapısı:** Vello, altın kare setinde yüksek örneklemli bir CPU referans render'ına karşı ölçülür:
  - kenar hatası
  - ince serif çizgilerinde titreme
  - gradyan bantlaşması
  - 4K akıcılığı
- **Yedek:** Kapıyı geçemezse aynı soyutlamanın arkasında Skia (Graphite) devreye girer.

## Sonuçlar

- **Kazanç:**
  - Tek GPU API'si ve tek dil.
  - Yedeğe geçişin maliyeti soyutlamayla sınırlıdır.
- **Bedel:** Soyutlamanın bakımı ve A2.5'e kadar açık kalan bir kapı.
- **Yeniden açma koşulu:** A2.5'teki ölçümler. Sonuç, bu kaydı güncelleyen yeni bir ADR'dir.
