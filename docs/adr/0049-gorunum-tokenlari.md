# 0049. Görünüm token'ları önerisi: gren, vurgu, beyaz ve arka plan bulanıklığı, emsallerden ölçülmüş

- **Durum:** Önerildi
- **Tarih:** 2026-10-24
- **Kaynak:** `references/product-explainer/0001-elevenlabs-agents-architect/look-measurements.json`, `references/launch-film/0007-openai-introducing-gpt5/look-measurements.json` (yöntem [0048](0048-gorunum-olcumu-yontemi.md)); [`render-mimarisi.md`](../render-mimarisi.md) §8, §8.1; `crates/atelier-motion/primitives/grain_gradient@1.json`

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
| `grain.fine.sigma` | Teslim sonrası hedef 0,77 kod (p10–p90: 0,49–1,17); kaynak aralığı 0,70–3,8 kod; göreli doğrusal %1,7 | 0001, gradyanlı gren yamaları, n = 46 (ölçüm, alt sınır; aralık çıkarım) |
| `grain.fine.size` | Çıktı çözünürlüğünde piksel başına beyaz gren | Ölçülen yarı genişlik 2,1 px bir üst sınır. Kalibrasyonda 1 piksellik beyaz gren codec'ten ACF¹ 0,62–0,77 ile çıkıyor, ölçülen 0,72 / 0,68 (çıkarım) |
| `grain.fine.temporal` | Her kare yeni tohum | I kareye geçişte ρ = 0,21 (n = 5; 11,7 · 29,27 · 40,97 sn). P/B çiftlerinde 0,94–0,98 codec kaynaklı (ölçüm) |
| `grain.fine.response` | Kodlu uzayda sabit σ: doğrusalda σ_L ∝ L^0,58; L > 0,5'te σ yarıya iner | Uydurulan üs k = 0,55. Son durakta σ 0,48 (n = 31), bir altında 1,09 (n = 14) (ölçüm) |
| `grain.fine.chroma` | Renk greninin luma grenine oranı ≥ 0,46 | 0001, medyan 0,46. 4:2:0 ve codec rengi daha çok sildiği için alt sınır |
| `highlight.light_peak` | Yüzeye düşen ışık beyaza çarpmaz: tepe medyanı 0,91 doğrusal, p90 0,98 | 0001: 19 ışık rampasının hiçbiri kırpmaya ulaşmıyor (ölçüm, n küçük) |
| `highlight.desaturate` | Doygunluk beyaza yaklaşırken düşer: V' 0,80–0,85'te 0,31, 0,95–0,998'de 0,10 | 0001, renkli pikseller (ölçüm). Kırpılmış piksellerin %0,4'ü doygun (kanal kırpması yok) |
| `white.warm` | D65'ten −153 K, Duv −0,0003 (6354 K) | 0001'in zemini, piksellerin %24'ü (ölçüm). Rengin kendisi değil sıcaklık farkı alınır (kimlik kopyalama yok) |
| `white.neutral` | D65, 6507 K | 0001'de öbür bütün nötrler ve 0007'nin tamamı (ölçüm) |
| `blur.background` | Gauss, σ ≈ 4,5–5,3 px (yüksekliğin %0,42–0,49'u) | Bulanık kenarların %10–90 genişliği: 0001'de 11,5 px (n = 3354), 0007'de 13,7 px (n = 2576). Şekil oranı 2,05 / 1,85; Gauss 1,90, disk 1,70 (çıkarım). Bokeh diski görülmedi, token yok |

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
   - Bant koşu indeksi medyanı < 0,5 olmalı. 0001'de gren yamalarının %20'si bantlı, grensiz yumuşak gradyanların %82'si.
4. Ham σ'nın aralıktaki son değeri kör testle seçilir. Bu değer aynı zamanda `grain_gradient`'in `grain` birimi olur, yeni sözleşme sürümüyle.

## Sonuçlar

- **Kazanç:**
  - Gren, vurgu ve beyaz için ilk ölçülmüş değerler var.
  - T04 bir eşik değil, testli bir sözleşmeyle tanımlı.
  - Grenin bantlaşmaya karşı koruması ölçüldü (%20'ye karşı %82). §8'deki "gren bantlaşmaya karşı korumadır" iddiası artık sayıyla destekli.
- **Bedel:**
  - `grain.fine.sigma`'nın kaynak aralığı geniş (0,70–3,8). Tek değer kör testle seçilecek.
  - Vurgu token'ları küçük n'ye dayanıyor (19 rampa). 0006 ölçülünce güncellenmeli.
  - `grain_gradient@1` yanlış tekniği gösteriyor: T04 yerine T13. Bu, motor crate'inde ayrı bir düzeltme gerektiriyor.
- **Yeniden açma koşulu:** Bir B emsal (öneri 0006, 4K, 0,026 bit/piksel, grenli küre) farklı değerler verirse aileye yeni bir token eklenir; mevcut değer değişmez. Ayrıca kör test aralık dışı bir değer seçerse bu ADR yeniden açılır.
