# 0049. Görünüm token'ları önerisi: gren, vurgu, beyaz ve arka plan bulanıklığı, emsallerden ölçülmüş

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** `references/product-explainer/0001-elevenlabs-agents-architect/look-measurements.json`, `references/launch-film/0007-openai-introducing-gpt5/look-measurements.json`, B emsal `references/feature-launch/0006-elevenlabs-image-video/look-measurements.json` (yöntem [0048](0048-gorunum-olcumu-yontemi.md)); [`render-mimarisi.md`](../render-mimarisi.md) §8, §8.1; `crates/atelier-motion/primitives/grain_gradient@1.json`

## Bağlam

P7 ışığı, ton eşlemeyi ve greni yazacak. "Varsayılana güvenme" kuralı gereği her değerin ölçülmüş bir kaynağı olmalı. `grain_gradient@1` taslağının `grain` parametresinin birimi yok. render-mimarisi §8 greni "parlaklığa bağlı yoğunlukta" diye tarif ediyor ama bir sayı vermiyor.

## Değerlendirilen seçenekler

- **Ham ölçümü token yapmak:** Codec'in sildiği greni hedef alır ve motor emsalden daha düz çıkar.
- **Kaynak aralığı ve teslim sonrası hedef birlikte:** Token kaynak tarafında bir aralık taşır. Test, render'ı aynı codec yolundan geçirip emsalin ölçümüyle karşılaştırır. Codec belirsizliği gizlenmez.

## Karar

`atelier.look@1` adında bir aile önerilir. Değerler 1080p ve BT.1886 kodlu 8 bit luma cinsindendir. Dosyanın yerini ve biçimini P7 belirler; `atelier.motion@1` gibi veri olması önerilir. Her token kaynağını taşır.

| Token | Değer | Kaynak ve kanıt |
|---|---|---|
| `grain.none` | σ = 0; dither yine açık (§8) | 0007: 1068 yamanın %72'si temiz (σ < 0,15 kod), düz beyazda σ = 0. Gren sınıfına yalnızca 4 yama giriyor (ölçüm) |
| `grain.fine.sigma` | Teslim sonrası hedef 0,77 kod (p10–p90: 0,49–1,17); kaynak aralığı 0,70–3,8 kod; göreli doğrusal %1,7 | 0001, gradyanlı gren yamaları, n = 46 (ölçüm, alt sınır; aralık çıkarım). 0006'nın grenli küresi ve Venn daireleri (9,5–11,5 sn, n = 6) 0,74–1,76, medyan 1,00, daha yüksek bit hızında (0,026 bit/piksel). 0006'nın öbür gren yamaları fotoğraf dokusu (20–41 sn), T04'e sayılmaz |
| `grain.fine.size` | Çıktı çözünürlüğünde piksel başına beyaz gren | 0001'de yarı genişlik 2,1 px (1080p), bir üst sınır. Kalibrasyonda 1 piksellik beyaz gren codec'ten ACF¹ 0,62–0,77 ile çıkıyor, ölçülen 0,72 / 0,68 (çıkarım). 0006'da 4K'da 2,4 px, yani 1080p ölçeğinde 1,2 px: gren resmin yüksekliğine göre değil, çıktı pikseline göre ölçekleniyor (ölçüm) |
| `grain.fine.temporal` | Her kare yeni tohum | 0001'de I kareye geçişte ρ = 0,21 (n = 5; 11,7 · 29,27 · 40,97 sn). P/B çiftlerinde 0,94–0,98, codec kaynaklı (ölçüm). 0006'da tek sonda: ρ = 0,45 (n = 1) |
| `grain.fine.response` | Kodlu uzayda sabit σ: doğrusalda σ_L ∝ L^0,58; L > 0,5'te σ yarıya iner | Uydurulan üs: 0001'de k = 0,55, 0006'da 0,61. Son durakta σ 0001'de 0,48 (n = 31; bir altında 1,09, n = 14), 0006'da 0,18 (n = 5) (ölçüm) |
| `grain.fine.chroma` | Renk greninin luma grenine oranı ≥ 0,46 | Medyan 0001'de 0,46, 0006'da 0,40. 4:2:0 ve codec rengi daha çok sildiği için alt sınır |
| `highlight.light_peak` | Yüzeye düşen ışık beyaza çarpmaz: tepe medyanı 0,91 doğrusal, p90 0,98 | 0001'in 19 ve 0006'nın 195 ışık rampasının hiçbiri kırpmaya ulaşmıyor. 0006'da tepe medyanı 0,89, p90 0,99 (ölçüm) |
| `highlight.desaturate` | Doygunluk beyaza yaklaşırken düşer: V' 0,80–0,85'te 0,31, 0,95–0,998'de 0,10 | 0001, renkli pikseller (ölçüm). Kırpılmış piksellerin %0,4'ü doygun (kanal kırpması yok). 0006'da 0,58'den 0,13'e |
| `white.warm` | D65'ten −153 K, Duv −0,0003 (6354 K) | 0001'in zemini, piksellerin %24'ü (ölçüm). Rengin kendisi değil sıcaklık farkı alınır (kimlik kopyalama yok) |
| `white.neutral` | D65, 6507 K | 0001'de öbür bütün nötrler, 0007'nin tamamı ve 0006'nın gri zemini (#E7E7E7, piksellerin %44'ü) (ölçüm) |
| `blur.background` | Gauss, σ ≈ 4,5–5,3 px (yüksekliğin %0,42–0,49'u) | Bulanık kenarların %10–90 genişliği: 0001'de 11,5 px (n = 3354), 0007'de 13,7 px (n = 2576), 0006'da 12,1 px (σ 4,7; n = 4360). Şekil oranı 0001'de 2,05, 0007'de 1,85; Gauss 1,90, disk 1,70. 0006'nın oranı (4,2) gürültülü, tür ayrımına katılmaz (çıkarım). Bokeh diski görülmedi, token yok |

**Karşı örnek, A3.2 ölçütü için:** 0007'nin canlı çekiminde pencere ışığı (55,5–56,5 sn) kırpmaya kadar doğrusal gidiyor. 22 rampa kırpmaya ulaşıyor ve omuz oranı 1,19. "Kırpılmış vurgu" ölçütü şunu sayar: kırpmaya ulaşan ve omuz oranı ≥ 0,9 olan rampalar. P7'nin filmik ton eşlemesi bu sayıyı sıfırda tutmalı.

**T04 testi (P7 yazar, bu ADR tanımlar):**
1. `grain_gradient` sahnesi render edilir: 1080p60, 3 sn, luma ~160 civarında, eğim ~0,07 kod/piksel. Bunlar 0001'in kalibrasyon değerleri.
2. Ham render'da şu sağlanmalı:
   - σ kaynak aralığında olmalı.
   - Kareler arası ilinti < 0,1 olmalı.
   - Üs k 0,45–0,65 arasında olmalı.
   - Renk oranı ≥ 0,46 olmalı.
3. Aynı render, kalibrasyonun kodlayıcısıyla 0001'in bit/piksel değerinde ve GOP'unda kodlanır, sonra `measure_look.measure()` ile okunur. Şu sağlanmalı:
   - Gren σ medyanı 0,49–1,17 arasında olmalı.
   - Yarı genişlik 2,1 px ± %30 olmalı.
   - Bant koşu indeksi medyanı < 0,5 olmalı. Gren yamalarının 0001'de %20'si, 0006'da %22'si bantlı; grensiz yumuşak gradyanların 0001'de %82'si, 0006'da %72'si.
4. Ham σ'nın aralıktaki son değeri kör testle seçilir. Bu değer aynı zamanda `grain_gradient`'in `grain` birimi olur, yeni sözleşme sürümüyle.

## Sonuçlar

- **Kazanç:**
  - Gren, vurgu ve beyaz için ilk ölçülmüş değerler var.
  - T04 bir eşik değil, testli bir sözleşmeyle tanımlı.
  - Grenin bantlaşmaya karşı koruması iki filmde ölçüldü (%20–22'ye karşı %72–82). §8'deki "gren bantlaşmaya karşı korumadır" iddiası artık sayıyla destekli.
- **Bedel:**
  - `grain.fine.sigma`'nın kaynak aralığı geniş (0,70–3,8). Tek değer kör testle seçilecek.
  - 0001'in ve 0006'nın kodlayıcısı bilinmiyor. Kaynak aralıkları libx264 kalibrasyonuna dayanıyor (0006: 0,90–5,7, fotoğraflar dahil).
  - `grain_gradient@1` yanlış tekniği gösteriyor: T04 yerine T13. Bu, motor crate'inde ayrı bir düzeltme gerektiriyor.
- **Yeniden açma koşulu:** Yeni bir emsal farklı değerler verirse aileye yeni bir token eklenir; mevcut değer değişmez. Öneri 0008: 4K, 0,049 bit/piksel, kütüphanedeki en düşük codec tabanı. Ayrıca kör test aralık dışı bir değer seçerse bu ADR yeniden açılır.
