# 0037. Gama-doğru kapsama: doğrusal ışıkta karışım, hile yok; kılcal çizgi ölçümü

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0, §4, §5; [`tipografi-stratejisi.md`](../tipografi-stratejisi.md) §5.2, §7; [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0036](0036-metin-sekillendirme-ve-text-1.md); `crates/atelier-text/src/hairline.rs`, `crates/atelier-engine/tests/frames/text.rs`

## Bağlam

render-mimarisi §5 metin için iki şey ister:
- **Gama-doğru kapsama.** Ama kompozitörümüz zaten doğrusal ışıkta karıştırıyor ([0031](0031-render-grafigi-ve-dogrusal-kompozitor.md)). Bu durumda terimin ne demek olduğunu ölçmek gerekiyor.
- **Kılcal çizgi koruması.** Yüksek kontrastlı serifte en ince çizginin çıktıdaki kalınlığı hesaplanır. Bir eşiğin altındaysa (öneri 1,2 px) linter uyarır.

Metin render'ı geleneksel olarak kapsamayı sRGB kod değerlerinde karıştırır. Tarayıcılar ve Figma da öyle yapar. Doğrusal karışıma geçen motorlar metni "ince" bulup kapsamaya düzeltmeler ekler:
- gama ya da kontrast artırımı
- FreeType'ın gövde kalınlaştırması (stem darkening)

## Değerlendirilen seçenekler

**Gama:**
- **Doğrusal ışıkta karışım, düzeltmesiz:** Kapsama, pikselin örtülen alanıdır; ışık o oranda karışır. Fiziksel olarak doğru: göz pikseli çözemediği uzaklıkta ışığı doğrusal toplar.
- **Kapsamaya gama ya da kontrast eğrisi:** Koyu metni sRGB karışımındaki ağırlığına yaklaştırır. Ama kutuptan kutba farklı davranır; sayısı ölçüme değil alışkanlığa bağlıdır.
- **Gövde kalınlaştırma:** Glifin çizimini değiştirir. Bu, sahte kalındır (tipografi §5.10).

**Kılcal çizgi:**
- **Fontun metriklerinden:** OpenType gövde ya da kılcal kalınlığı taşımaz.
- **Render edilmiş pikselden:** Çözünürlüğe ve kenar yumuşatmaya bağlı; ölçtüğü şey hatayla karışır.
- **Konturdan, geometrik:** Çözünürlükten bağımsız, em cinsinden. Piksel karşılığı çarpmadır.

## Karar

**1. Gama-doğru kapsama.**
- Kapsama doğrusal ışıkta karışır: `src = renk × kapsama`, `dst = src + dst · (1 − src.a)`. Renk doğrusal ve premultiplied, f32.
- Kapsamaya hiçbir eğri, kontrast artırımı ya da gövde kalınlaştırması uygulanmaz.
- Alt piksel (LCD) kenar yumuşatması yoktur; video için anlamı yok.
- Bir metin fazla ince görünürse çözüm token'dadır: ağırlık, optik boyut, punto. Kapsamada değildir.

**2. Ölçüm** (`coverage_conserves_light_in_both_polarities`). Aynı kare iki kutupta render edilir: kâğıt üstüne mürekkep ve tersi.
- Pikselin mürekkebi `(L − zemin) / (mürekkep − zemin)` ile doğrusal kareden okunur.
- İki kutupta toplam aynıdır, 10⁻⁴ göreli içinde. Kapsama, ışığı korur.
- Aynı kapsama sRGB kod değerlerinde karıştırılsaydı ne olurdu, o da hesaplanır.

**3. Kılcal çizgi ölçümü** (`atelier_text::thinnest`, `Block::hairline`):
- **Çizgi:** İki kenarı yaklaşık paralel olan ve kalınlığı süren kontur parçası.
- **Örnekleme:** Her kontur em/1000 adımla örneklenir. Her örnekten içe bir ışın atılır.
- **Çıkış:** Işının dolgu bölgesinden çıktığı yer sıfır olmayan kuralla bulunur. Değişken fontların örtüşen konturları böylece tek şekil sayılır.
- **Paralellik:** Çıkış kenarı örneğin kenarına 15°'ten yakınsa mesafe bir kalınlıktır.
- **Süreklilik:** Kalınlık, kendisinin iki katı uzunluğundaki bir koşu boyunca 1,25 kattan fazla değişmemelidir. Koşu en az iki örnek adımına uzanır.
  - Bu, yaklaşık 6°'den dik incelmeleri dışarıda bırakır.
  - Köşeler, sivri uçlar ve damla uçlar çizgi sayılmaz.
- **Sonuç:** Bloğun bütün gliflerindeki en küçük kalınlık. Em cinsinden, glif ve ölçüldüğü iki nokta ile birlikte.
- **Piksel:** `em × boyut × katman ölçeği × çıktı ölçeği`.
- **Belirlenimcilik:** Yalnızca `+ − × ÷` ve `sqrt` kullanılır. Sonuç her platformda aynıdır.
- **Eşik:** 1,2 px, öneri. Uyarı kuralı A3.2'de linter'a girer (`atelier-perception`); ölçüm `atelier-text`'tedir. Föy, eşiğin altını işaretler.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, 2026-10-24; Fraunces, 56 ve 72 px, 1280 × 720):
  - Kâğıt üstüne mürekkep: 31 936,918 px². Tersi: 31 936,918 px² (ADR 0039 yamasıyla; yamadan önce ikisi de 31 936,914).
  - sRGB karışımı koyu metni %6,85 daha ağır, açık metni %6,80 daha hafif gösterirdi.
  - Bizim metnimiz bu yüzden tarayıcıda dizilmiş aynı metinden yaklaşık %7 daha az mürekkepli görünür. Doğru olan budur; iki kutup aynı ağırlıktadır.
- **Kılcal çizgi** (test föyleri, 1920 × 1080, wght 400, opsz otomatik):
  - Bodoni Moda (opsz 96): 0,002 em. 140 px'lik başlıkta 0,18 px, her satırda eşiğin altında.
  - 140 px'lik başlıkta eşiğin altında kalan öbür aile Fraunces (0,67 px).
  - 30 px'lik metinde sekiz serifin sekizi de eşiğin altında: Bodoni Moda 0,10, Cormorant 0,32, EB Garamond 0,57, Newsreader 0,77, Fraunces 0,78, Young Serif 0,81, Source Serif 4 0,89, Roboto Serif 1,14 px.
  - Sans ve mono ailelerin hepsi her satırda eşiğin üstünde.
  - Opsz 6'da Bodoni Moda'nın kılcalı opsz 96'dakinin iki katından kalın (test). Optik boy eksenleri tam bunun için var.
- **Kazanç:**
  - Kutuptan bağımsız ağırlık: aynı token, koyu ve açık zeminde aynı mürekkep.
  - Kılcal çizgi her kare için render'sız ölçülebilir. Linter ve hareket testi (P2'nin 6. adımı) aynı ölçümü okur.
- **Bedel:**
  - Tasarımcının tarayıcıdaki alışkanlığına göre koyu metin daha hafif görünür. Föyler onaya bu gözle sunulur.
  - Ölçüm parametreleri (15°, 1,25, em/1000) ev kuralıdır; panelle kalibre edilir.
  - 1,2 px eşiğiyle serif ailelerin çoğu 30 px'lik metinde uyarı alır. Eşik hareket halindeki metin içindir; durağan metinde ne anlama geldiği A3.2'nin kararı.
- **Yeniden açma koşulu:**
  - Kör panel, doğrusal karışımla dizilmiş metni sistematik olarak hafif bulur.
  - A3.2'nin linter'ı ölçümün bir aileyi yanlış işaretlediğini gösterir (yanlış pozitif ya da negatif).
