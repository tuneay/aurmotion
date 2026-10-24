# 0032. PNG çıktı: 16 bit RGB, sRGB; kodlama GPU'da, niceleme CPU'da; render kaydı

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0 (kural 2, 6, 7), §3, §12 ("Determinizm"); [`cekirdek-mimari.md`](../cekirdek-mimari.md) §7 ("Dürüst not"), §8.1 (determinizm sabitleri); [`spec/05`](../../spec/05-hash-ve-surumleme.md) §2

## Bağlam

A2.1'in çıktısı tek bir PNG karedir. Bit derinliği ve niceleme bir karardır; dither ve gren A3.1'in işi. Aynı belge ve kare, aynı arka uçta bit bit aynı çıkmalıdır. Determinizm sabitleri (GPU arka ucu, adaptör, sürücü, motor sürümü) render kaydına yazılır.

Kare hash'inin tanımı `spec/05` §2'ye göre A2.4'ündür.

## Değerlendirilen seçenekler

- **8 bit PNG:** Teslim biçimine yakın. Ama dither olmadan gradyanlar bantlaşır (§0, kural 6); altın karelerde karşılaştırma hassasiyeti kaybolur.
- **16 bit PNG:** Dither'sız bile bant görünmez. A2.4'ün CPU referansına karşı ölçümleri için yeterli hassasiyet. Tarayıcılar ve araçlar açar.
- **Kodlama eğrisi CPU'da:** `powf` platform libm'ine bağlıdır.
- **Kodlama eğrisi GPU'da, niceleme CPU'da:** Eğri, determinizmin zaten "aynı arka uç" sözüyle bağlı olduğu yerde çalışır. Niceleme yalnızca IEEE'nin her platformda kesin işlemleriyle yapılır.

## Karar

**1. PNG:** RGB, kanal başına 16 bit, `sRGB` parçası (algısal niyet).
- Kanvasın zemini zorunludur; kare her zaman opaktır, alfa yazılmaz.
- Sıkıştırma `Balanced`, filtre `Paeth`, sabit: aynı kare aynı baytları verir.

**2. Çıktı dönüşümü (GPU):** premultiplied değerden düz değere (alfa > 0 ise bölme), sonra IEC 61966-2-1 sRGB eğrisi, [0, 1]'e kırpılmış.

**3. Niceleme (CPU):** `⌊v · 65535 + ½⌋`, v ∈ [0, 1]. Yalnızca kırpma, çarpma, toplama ve kesme; dither yok (A3.1).

**4. Determinizm ölçümü:**
- Üç bağımsız render, her biri yeni bir örnek, adaptör ve cihazla.
- Karşılaştırılanlar: doğrusal f32 kare (bit), kodlanmış f32 kare (bit) ve PNG'nin düz BLAKE3'ü.
- Kare hash'inin alanı ve bağlam dizgesi A2.4'ündür; bu adım yeni bir hash türü tanımlamaz.

**5. Render kaydı** (`RenderRecord`), karenin yanına JSON olarak yazılır:
- motor, wgpu ve Vello sürümleri
- GPU arka ucu, adaptör, satıcı ve cihaz kimliği, cihaz türü
- sürücü ve sürücü bilgisi
- işletim sistemi ve mimari
- çalışma uzayı ve çıktı biçimi

Metal sürücü adı ve sürümü vermez; orada sürücü, işletim sisteminin derlemesidir. Onun kaydı hash raporuyla birlikte A2.4'te gelir.

**6. Bağımlılık:** `png` 0.18.1 (MIT OR Apache-2.0). Vello zaten bu sürüme bağlıdır.

## Sonuçlar

- **Kazanç:**
  - CPU tarafı platformdan bağımsızdır; fark ancak GPU arka ucundan gelebilir ve o kayıttadır.
  - 16 bit, A2.4'ün ölçümlerine ve marka rengi testine yeterli hassasiyet verir: `round(v/257)` token'ın 8 bitlik kodudur (test).
  - Ölçüldü (Apple M5 Pro, Metal, 2026-10-24): üç bağımsız render bit bit aynı.
- **Bedel:**
  - 16 bit PNG, 8 bitin iki katı yer kaplar.
  - Metal'de sürücü sürümü kayıtta boş; A2.4'e kadar işletim sistemi derlemesi elle bilinir.
- **Yeniden açma koşulu:** A3.1 dither'ı getirince 8 bit teslim biçimleri; A2.4 kare hash'ini tanımlayınca kaydın biçimi.
