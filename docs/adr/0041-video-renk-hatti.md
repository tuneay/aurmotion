# 0041. Video renk hattı: kodlar sRGB, matris BT.709, sınırlı aralık, etiketler 1-13-1; dönüşüm tamsayıyla; H.264'te marka rengi 8 bitin ölçülmüş sınırında

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · 8 bit dither [0069](0069-dither-ve-super-ornekleme.md) ile geldi (matris, aralık, süzgeç ve etiketler aynı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0 (kural 2, 5, 6), §3 ("Marka rengi sadakati", "Çıktı dönüşümleri", "Dosya etiketleri"), §12 ("Marka rengi", "Renk etiketleri"); [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md); [0032](0032-png-cikti-ve-render-kaydi.md); [0040](0040-video-kodlama-ffmpeg-sureci.md); `crates/atelier-media/src/ycbcr.rs`

## Bağlam

Motorun karesi 16 bit sRGB kodlarıdır ([0032](0032-png-cikti-ve-render-kaydi.md)). Video Y'CbCr ister: H.264 8 bit 4:2:0, ProRes 422 HQ 10 bit 4:2:2. Beş soru:
- **Aktarım fonksiyonu:** Hangisi kodlanacak, hangisi etiketlenecek?
- **Matris ve aralık:** Hangileri?
- **Dönüşüm:** Nerede ve hangi aritmetikle?
- **Kroma:** Nasıl indirgenecek?
- **Marka rengi:** Videoda hangi koda dönüyor?

render-mimarisi §3, web ve sosyal medya için Rec.709/BT.1886'yı varsayılan çıktı dönüşümü olarak listeliyor. Aynı bölüm, `#RRGGBB` marka renginin SDR çıktıda aynı koda dönmesini istiyor. İkisi videoda çatışıyor; karar ölçümle verildi.

## Değerlendirilen seçenekler

**Aktarım.** Apple'ın renk yönetimli yolunda ölçüldü: AVFoundation çözer, Core Image etiketlere göre sRGB ekrana çizer.

| Seçenek | #808080 | #3366CC | Sonuç |
|---|---|---|---|
| Kodlar sRGB, etiket `bt709` (1-1-1, sektör alışkanlığı) | #8B8B8B | #3A72D3 | Etiket kodları yanlış tanımlıyor; Mac'te renkler açılıyor ("QuickTime gama kayması") |
| Kodlar sRGB, etiket `iec61966-2-1` (1-13-1) | #808080 | #3367CD | Etiket doğru; kod ±1 içinde dönüyor |
| Doğrusal ışık BT.709 OETF ya da BT.1886 tersiyle yeniden kodlanır, etiket `bt709` | | | Etiket doğru, ama marka renginin kodu videoda değişir |

**Aralık:**
- **Sınırlı (video):** H.264 teslimin ve ProRes'in tek aralığı.
- **Tam:** Oynatıcılar bayrağı sık yok sayar.

**Dönüşüm yeri:**
- **FFmpeg'in swscale'i:** Sabit noktalı yaklaşımlar ve varsayılan bayraklar slop kaynağı.
- **Bizim tamsayı dönüşümümüz:** Kesin, platformdan bağımsız, FFmpeg'siz test edilebilir.

**Kroma:**
- **Nokta örnekleme:** Örtüşme yapar.
- **Kutu ortalaması:** Örneğin yerine yarım piksel kayar.
- **Örneğin oturduğu yere ortalanmış süzgeç.**

**H.264'te marka rengi.** 8 bit sınırlı aralık BT.709 Y'CbCr, sıkıştırmadan önce bile her sRGB kodunu taşıyamaz. 16 777 216 renk tarandı: en yakın yuvarlama, etiketlerin anlamıyla çözülünce:
- en kötü ΔE2000 **1,5532** (#14171c)
- 398 724 renk (%2,38) ≥ 0,5
- örnek renklerin yalnızca ~%16'sı kodu birebir geri veriyor

Seçenekler:
- **Token'a duyarlı niceleme (±1 komşu arama):** En kötüyü yaklaşık 0,75'e indirir, ama 0,5'in altına inmez. Kroma paylaşıldığı için yalnızca düz alanda çalışır.
- **H.264 High 10:** 0,5'i tutar. Ama Safari ve iOS'ta donanım çözümü yok; teslim biçimi olarak zayıf.
- **Ölçülmüş sınır:** Eşik 8 bitin kendi sınırıdır.

## Karar

**1. Kodlar karenin sRGB kodlarıdır; aktarım fonksiyonu uygulanmaz.** Etiketler, H.273 numaralarıyla:

| | Değer | FFmpeg adı |
|---|---|---|
| Birincil renkler | 1 (BT.709) | `bt709` |
| Aktarım | 13 (IEC 61966-2-1, sRGB) | `iec61966-2-1` |
| Matris | 1 (BT.709) | `bt709` |
| Aralık | sınırlı | `tv` |
| H.264 kroma yeri | sol | `left` |

- Etiketler hem akışa (H.264 VUI, ProRes kare başlığı) hem kapsayıcıya (`colr`) yazılır.
- Böylece render-mimarisi §3'teki "Rec.709/BT.1886 varsayılanı" R0'ın videosunda şöyle okunur: birincil renkler ve matris Rec.709, aktarım sRGB. Belgedeki satır buna göre güncellendi.

**2. Dönüşüm tamsayıyla, tek yuvarlamayla.** `Kr = 2126/10000`, `Kb = 722/10000` kesirleri tam sayıdır. R, G, B 0–65535 kodlardır, `s = 2^(bit − 8)`:
- `Y' = 16s + 219s · (2126R + 7152G + 722B) / (10000 · 65535)`
- `Cb = 128s + 224s · (10000B − Yₙ) / (18556 · 65535)`
- `Cr = 128s + 224s · (10000R − Yₙ) / (15748 · 65535)`

Her biri bir kez, yarım yukarı yuvarlanır. Kayan nokta yok; sonuç platforma bağlı olamaz. Test, f64 referansına karşı ±0,5 içinde olduğunu doğrular.

**3. Kroma, örneğin oturduğu yere ortalanmış süzgeçle indirgenir.**
- Yatayda `[1 2 1]/4`, `2k − 1, 2k, 2k + 1` sütunlarında: kroma çift sütunla aynı yerde oturur (H.264 "left", ProRes 4:2:2).
- 4:2:0'da dikeyde `[1 1]/2`, `2j, 2j + 1` satırlarında: örnek iki satırın arasında oturur.
- Kenarlarda son piksel tekrarlanır.
- Ağırlıklar paya girer; yuvarlama yine tektir. Düz alan değerini birebir korur.

**4. Bit derinliği:** H.264 8 bit, ProRes 10 bit. **Dither yok** (A3.1). Kayıt bunu söyler: `dither: none (A3.1)`.
- 8 bitte dithersiz iniş, gradyanda bantlaşma riskidir (render-mimarisi §0, kural 6).
- R0'da gradyan üreten düğüm yok; gradyan R1'de shader düğümüyle gelir. Bugünkü risk solmalarda ve kenarlarda.
- ProRes'in 10 biti bu riski taşımaz. Dither A3.1'de gelince 8 bit yeniden ölçülür.

**5. Marka rengi eşikleri** (ΔE2000, token ile etiketlerin anlamıyla çözülmüş renk arasında):

| | Eşik | Gerekçe |
|---|---|---|
| PNG (16 bit) | kod birebir | [0032](0032-png-cikti-ve-render-kaydi.md) |
| ProRes 422 HQ (10 bit) | < 0,5 (render-mimarisi §3 önerisi); 8 bit kod birebir | 10 bit sınırlı aralıkta en kötü 0,28 (4 000 rastgele renk); test token'larında kodlar birebir |
| H.264 (8 bit) | ≤ 1,56 | 8 bit sınırlı aralığın ölçülmüş üst sınırı (1,5532, tam küp) |

- Kodlayıcılar düz alana hiçbir şey eklemiyor: çözülen örnekler, bütün karelerde, bizim düzlemlerimizle birebir aynı. H.264'teki fark tamamen 8 bit nicelemedendir.
- Ölçüldü (`first-frame.json`'un token'ları ve bir kırmızı):

  | Token | H.264 (ΔE2000) | ProRes (ΔE2000) |
  |---|---|---|
  | #f2efe8 | #f2eee8 (0,85) | #f2efe8 (0,24) |
  | #141311 | #141211 (0,76) | #141311 (0,07) |
  | #2f4bd8 | #2f4bd8 (0,07) | #2f4bd8 (0,01) |
  | #d8322f | #d8322f (0,03) | #d8322f (0,03) |

  Apple'ın renk yönetimli gösterimi aynı kodları veriyor (test).
- 0,5'i 8 bit H.264'te aşan bir token'ı kullanıcıya söylemek linter'ın işidir; A3.2'ye adım olarak yazıldı.
- Not: Kullanıcıya önce 4 000 rastgele renkten çıkan 1,11 gösterildi; tam küp 1,5532'yi verdi. Onaylanan ilke "8 bitin ölçülmüş sınırı" olduğu için eşik tam küpün değeridir. Test bir kafes üzerinde (her 5. kod) bu sınırı sınar.

## Sonuçlar

- **Kazanç:**
  - Etiket doğru: AVFoundation `IEC_sRGB` okuyor; Mac'te video, PNG'yle aynı rengi gösteriyor.
  - Marka rengi ProRes'te birebir; H.264'te 8 bitin izin verdiği kadar.
  - Dönüşüm FFmpeg'den bağımsız, kesin ve birim testli.
- **Bedel:**
  - 13 numaralı aktarım etiketi 1'den az yaygın. Eski TV'ler ve bazı yeniden kodlayan platformlar onu tanımayabilir ya da 709 sayabilir. Bu ölçülmedi; o durumda gösterilen, 1-1-1 seçeneğinin davranışıdır.
  - H.264'te açık token'lar (#f2efe8 gibi) bir kod kayabilir.
  - Dither yok; 8 bitte gradyanlar A3.1'e kadar bantlaşabilir.
- **Yeniden açma koşulu:**
  - Bir hedef platformda (YouTube, Instagram, Windows'ta Chrome, TV) 13 numaralı etiketin yanlış gösterildiği ölçülürse.
  - R1'in renk testleri geniş gamlı çalışma uzayını seçerse.
  - A3.1'in dither'ı 8 bit nicelemeyi değiştirirse.
  - HDR (S2): PQ ve HLG etiketleri ayrı bir karar.
