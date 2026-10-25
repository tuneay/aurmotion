# 0078. Kenarlı gradyan: x264'ün AQ'su kenar bloklarında dither'ı siliyor; H.264'te hiçbir blok QP 13'ün üstüne çıkmaz, psy-trellis 0,25; her çubuklu rampada 0 bant, bedeli bit hızı; bantlaşma kapısının testi çubuklu rampayı ister

- **Durum:** Kabul edildi (2026-10-25, kurucu onayı; kurucu kararı önce oturuma devretmişti: "kararları kendileri alsınlar")
- **Tarih:** 2026-10-25
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §8, §10.1, §12; [0040](0040-video-kodlama-ffmpeg-sureci.md) (ayarlar), [0041](0041-video-renk-hatti.md) (marka rengi), [0057](0057-kalite-kapilari-ilk-set.md) (bantlaşma), [0064](0064-crf-10-kalir-nobet-dirsege-bagli.md) (CRF nöbeti), [0069](0069-dither-ve-super-ornekleme.md) (dither); `crates/atelier-engine/examples/dither_sweep.rs` (`x264=` kipi), `crates/atelier-media/src/encode.rs` (`Encoder::start_tuned`)

## Bağlam

[0069](0069-dither-ve-super-ornekleme.md)'un dither'ı ADR 0057'nin sentetik rampasında ve ölçülen her düz rampada 8 bit H.264'ü 0 banda indirdi. Açık kalan: koyu rampayı bir yatay ve bir dikey açık çubuk kestiğinde (çubuklu rampa) 3 karede 621, 60 karede 4 889 görünür bant. Kapı bugün yalnızca düz rampayı ister. Bu, hareketli grafiğin olağan düzenidir: gradyan zeminin üstünde bir alt yazı bandı ya da kutu.

Ölçüm düzeneği `dither_sweep`'in `x264=` kipi: ürünün argümanlarına `-x264-params` eklenir (`Encoder::start_tuned`, kayıt hepsini yazar), dither ürününki. Her ayar için: çubuklu rampanın beş türevi (koyu ×3, ×60; çubuklar 11 ve 5 px kaydırılmış; gri; mavi), düz rampalar (ADR 0057'ninki 640×64×3 dahil), marka kafesi (4 096 renk, codec'ten sonra), ilk film, metin filmi ve gren filminin (`grain_gradient@2`, σ 0,77 kod) bit hızı, CRF nöbeti (metin filminin ilk karesi, kenar piksellerinde luma, gönderilen düzlemlere karşı). FFmpeg 9.0.2, libx264 core 165, Apple M5 Pro.

## Ölçüm: neden

- **Yer:** 3 karelik koyu çubuklu rampada her karede 207 bant, hepsi 352–359. satırlarda: yatay çubuğun üst kenarını (360) içeren makro blok satırının (352–367) rampa tarafı. Her satırda rampanın bütün genişliği.
- **QP** (`ffmpeg -debug qp`): düz rampa blokları QP 3, kenarın geçtiği bloklar QP 10. AQ (mod 1) bloğun varyansına göre QP verir; çubuğun açık kenarı varyansı yükseltir, QP yükselir, 3 kod genişliğindeki dither nicelemede silinir.
- **60 karede daha az:** mbtree, sonraki karelerin başvurduğu I karesi bloklarının QP'sini indiriyor; 3 karede bu yayılım yok.

## Değerlendirilen seçenekler

Görünür bant (3 karelik koyu çubuklu / 60 karelik / kaydırılmış / gri / mavi) ve bit hızı:

| Ayar | Çubuklu rampalar, bant | Düz rampalar | Metin filmi kbit/sn | İlk film kbit/sn | Gren filmi Mbit/sn | CRF nöbeti ort. / en kötü |
|---|---|---|---|---|---|---|
| **Ürün** (preset slow, `aq=1:1.00`, `psy_rd=1.00:0.00`, trellis 2) | 621 / 4 889 / 1 509 / 99 / 591 | 0 | 570 | 106 | 23,2 | 0,63 / 5 |
| `deblock=-1,-1`, `-2,-2`, `no-deblock` | 618–621 / 4 889 / … | 0 | 568–570 | 106 | | aynı |
| `trellis=1` | 600 / 5 983 | 0 | 584 | 107 | | 0,63 / 4 |
| `mbtree=0` | 341 / 557 | 0 | 733 | 167 | | 0,67 / 5 |
| `aq-mode=2` | 579 / 0 | 0 | 766 | 119 | | 0,37 / 3 |
| `aq-mode=3` | 597 / 180 | 3 bant (640×720) | 737 | 132 | | 0,41 / 3 |
| `aq-strength=0.5` | 513 / 0 | 0 | | | | |
| `psy-rd=1.0,0.25` (psy-trellis) | 606 / 0 | 0 | 640 | 114 | | 0,63 / 4 |
| `psy-rd=1.0,0.5` | 606 / 0 / 1 614 / 76 / 648 | 0 | 679 | 117 | 50,5 | 0,67 / 6 |
| `tune grain`'in parametreleri | 33 / 0 | 0 | 771 | 120 | | 0,53 / 4 |
| `aq-strength=0.5:psy-rd=1.0,0.5` | 18 / 0 / 81 / 9 / 18 | 0 | 849 | 107 | | 0,46 / 4 |
| `qpmax=13` | 240 / 0 / 509 / 141 / 363 | 0 | 789 | 132 | 44,5 | 0,39 / 3 |
| `qpmax=11` | 0 / 0 / 0 / 0 / 6 | 0 | 915 | 149 | | 0,26 / 2 |
| `aq-strength=0.5:psy-rd=1.0,0.5:qpmax=12` | 0 / 0 / 0 / 0 / 0 | **3 bant, ADR 0057'nin rampası** | 1 130 | 146 | | 0,21 / 2 |
| `psy-rd=1.0,0.5:qpmax=13` | 0 / 0 / 0 / 0 / 0 | 0 | 922 | 147 | 55,8 | 0,43 / 4 |
| `psy-rd=1.0,0.5:qpmax=12` | 0 / 0 / 0 / 0 / 0 | 0 | 982 | 155 | 57,1 | 0,38 / 3 |
| `qpmax=12:trellis=0:deadzone 6/6` | 0 / 0 / 0 / 0 / 0 | 0 | 956 | 156 | 51,5 | 0,31 / 2 |
| **`psy-rd=1.0,0.25:qpmax=13`** | **0 / 0 / 0 / 0 / 0** | **0** | **871** | **144** | **54,7** | **0,42 / 3** |

- Marka kafesi her satırda aynı: en kötü ΔE2000 0,8934 (ADR 0041'in sınırı 1,56). Düz alan dither almıyor, QP ayarı onu oynatmıyor.
- `-x264-params` içinden `crf` ve `ipratio` bitleri değiştirmiyor (FFmpeg'in kendi `-crf 10`'u baskın); CRF bu taramada değişmedi ([0064](0064-crf-10-kalir-nobet-dirsege-bagli.md)).
- Sıfır bant, kenar bloklarının QP'sini 12–13'te tutmayı istiyor: `qpmax` bunu yapan tek ayar. AQ'yu zayıflatmak düz rampanın korumasını da azaltıyor (ADR 0057'nin rampasında bant açıyor); psy-trellis kenar bloğunda dither'ın enerjisini koruyor, gren filminde bedeli o.
- Düz rampaları da 0'da tutan bütün sıfır bantlı ayarların bedeli aynı mertebede: metin +%53–72, ilk film +%36–47, gren ×2,2–2,5, düz rampalar +%37–45 (3 kare), 60 karelik rampalar ±%1. CRF nöbeti hepsinde iyileşiyor (kenar blokları da düşük QP alıyor).

## Karar

Kurucuya iki seçenek sunuldu: önerilen ayar, ya da ayarların değişmemesi (çubuklu rampa bantlı kalır, 3 karede 621, 60 karede 4 889; kapıya eklenmez, kayıt ölçümü sabitler). Kurucu önce kararı oturuma devretti, sonra önerilen seçeneği onayladı: ayar ve bantlaşma testinde çubuklu rampa.

1. **H.264'e iki ayar** ([0040](0040-video-kodlama-ffmpeg-sureci.md)'a ek): `-qmax 13 -psy-rd 1.0:0.25`. FFmpeg'in adlı seçenekleri, ölçülen `-x264-params psy-rd=1.0,0.25:qpmax=13` ile bayt bayt aynı dosyayı veriyor (aynı kare, aynı ayarlar, md5 aynı); adlı seçenek `-x264-params`'ı ölçümün kendi ayarlarına bırakır. Kayıt bütün argümanları yazar.
   - Ölçülen her durumda 0 bant; marka rengi aynı; CRF nöbeti 0,63 / 5'ten 0,42 / 3'e (ürünün altın metin karesinde, 4×4'le).
   - Bedel bit hızı: metin filmi 570'ten 871 kbit/sn'ye (+%53), ilk film 106'dan 144'e (+%36), gren filmi 23,2'den 54,7 Mbit/sn'ye (+%136). 60 karelik çubuklu ve düz rampalar ±%1; 3 karelik düz rampalar +%37–42.
   - Gerekçe: gradyan zeminin üstünde açık bir bant hareketli grafiğin en olağan düzeni; bant görünür bir kusur (FELSEFE, kalite merdiveni). H.264 CRF 10 zaten kaliteyi bit hızına tercih eden bir teslim ayarı ([0064](0064-crf-10-kalir-nobet-dirsege-bagli.md)).
2. **Bantlaşma kapısının testi çubuklu rampayı ister** (cırcır; `a_gradient_crossed_by_bars_keeps_no_band_in_h264`): koyu 3 ve 60 kare, çubuklar kaydırılmış, gri, mavi; beşi de 0 bant. Kontrol, kodlayıcının eski ayarı (`start_tuned` ile `qpmax=69:psy-rd=1.0,0.0`): 621 bant, ölçümle aynı. Kapının kendisi ve eşikleri ([0057](0057-kalite-kapilari-ilk-set.md)) değişmedi.
3. **CRF 10 kalır**; `-x264-params` içinden `crf` FFmpeg'in `-crf`'ine yenik düşüyor, bu tarama CRF'ye dokunmadı.

## Sonuçlar

- **Kazanç:** kenarlı gradyanda da 8 bit H.264 bantsız; kodlayıcının kenar hatası küçülür (nöbet 0,63 / 5 → 0,42 / 3).
- **Bedel:** bit hızı; en çok yüksek varyanslı içerikte (gren ×2,4). `qpmax`, CRF'nin karmaşık bloklarda QP'yi yükseltme özgürlüğünü 13'te keser. ProRes'e dokunmaz.
- **Yeniden açma koşulu:**
  - **Platform bit hızı tavanı gelince** ([`render-mimarisi.md`](../render-mimarisi.md) §10.1'in platform ön ayarları): bit hızı artışı o gün bir sınıra çarpar; sıfır bant, hedef bit hızlı (iki geçişli) kodlamayla yeniden ölçülür ve bu ayar orada yeniden tartılır.
  - x264 sürümü ya da dither'ın genişliği değişirse: `dither_sweep x264=` yeniden koşar.
  - Gerçek bir filmde bant kapısı kenar bloklarında bant bulursa ya da gren filmlerinin bit hızı teslimi zorlarsa.
