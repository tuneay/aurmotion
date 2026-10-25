# 0069. Dither ve süper örnekleme: 8 bit H.264'te durağan mavi gürültü, değişen yerde, üç kod geniş; metin ve hareket eden katmanlar 2×2 örnekle çizilir, doğrusal ışıkta Mitchell–Netravali ile indirgenir; Vello'nun karo sınırı şeritlerle aşılır

- **Durum:** Kabul edildi (2026-10-25, kullanıcı onayı). Kurucu final için 4×4'ü seçti ("En iyisi 4x4 ise eğer onu yapalım sorun değil"); 3.1b sızıntıyı kapattı ve final 4×4'e çıktı: [0077](0077-vello-sizintisi-fine-alani-solda-tam-bir.md); kenarlı gradyan: [0078](0078-kenarli-gradyan-x264-qpmax.md)
- **Tarih:** 2026-10-25
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0 (kural 2, 3, 6), §4, §8, §9, §12; [0041](0041-video-renk-hatti.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0056](0056-altin-kareler.md), [0057](0057-kalite-kapilari-ilk-set.md), [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md), [0063](0063-her-yol-birlesmis-gider.md), [0064](0064-crf-10-kalir-nobet-dirsege-bagli.md); `crates/atelier-media/src/{dither,ycbcr,encode}.rs`, `crates/atelier-render/src/{resolve.rs,resolve.wgsl,compositor.rs,vello_backend.rs}`, `crates/atelier-engine/src/{exposure,reference}.rs`, `crates/atelier-engine/examples/{dither_sweep,supersample_sweep}.rs`

## Bağlam

A2'nin iki açığı A3.1'e kaldı:
- **Bantlaşma:** Dithersiz 8 bit H.264, ADR 0057'nin sentetik koyu rampasını bantlıyor: basamak 1,16 kod, plato 24 px, üç karede 4 992 görünür bant. ProRes'in 10 biti bantlamıyor.
- **Kılcal titreme:** Kayan metinde 0,0774. Eşik 0,1 olduğu için geçiyor; ama kusursuz 8 bit kapsamanın tabanı da 0,084. Titreme kapsamanın 8 bitliğinden geliyor; analitik kapsama bunu tek örnekle düşüremez.

render-mimarisi §4 ve §9 süper örneklemeyi şöyle tanımlıyor: final'de seçici 4×; ince ayrıntı ve alt piksel hız taşıyan katmanlarda; indirgeme doğrusal ışıkta Lanczos-3 ya da Mitchell-Netravali ile. §8 dither'ı "mavi gürültü ya da üçgen dağılımlı" olarak tanımlıyor ve her zaman açık istiyor.

Ölçüm düzenekleri:
- `examples/dither_sweep`: libx264 CRF 10, ürünün ayarları (ADR 0040), libavcodec ile çözme.
- `examples/supersample_sweep`: yedi altın karenin metni, CPU referansı.
- Ortam: Apple M5 Pro, Metal, macOS 27.0.1, FFmpeg 9.0.2.

## Değerlendirilen seçenekler

### Dither (8 bit)

Sekiz yuvarlama biçimi denendi. Rampa durumları:
- Koyu: `#101418 → #2a3440`.
- Gri: `#707070 → #808080`.
- Mavi: `#1d2b7a → #2f4bd8`.
- Çubuklu: koyu rampayı bir yatay ve bir dikey açık çubuk kesiyor.

Her durumda kaynak durağan ve görünür bant sayısı kodlamadan sonra ölçüldü.

| Yöntem | Koyu 720p×60 | Gri | Mavi | 640×64×3 | 640×720×3 | 720p×3 | Çubuklu ×3 / ×60 | Koyu rampa kbit/sn | Marka ΔE, en kötü | İlk film / metin kbit/sn | CRF nöbeti ort. / en kötü |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Yuvarlama (A2) | 1 123 200 | 604 800 | 1 252 800 | 4 992 | 56 160 | 56 160 | 52 944 / 1 020 000 | 21 | 0,89 | 143 / 493 | 0,57 / 5 |
| TPDF ±1, her kare yeni | 12 417 | 6 712 | 13 417 | 219 | 1 043 | 800 | 1 307 / 15 616 | 10 671 | 2,17 | 13 141 / 12 353 | 0,60 / 25 |
| Beyaz eşik, 1 kod | 18 556 | 7 876 | 21 472 | 286 | 2 347 | 1 076 | 1 890 / 26 053 | 15 022 | 2,46 | 12 675 / 11 272 | 0,59 / 11 |
| Mavi gürültü, 1 kod, her kare yeni | 4 826 | 1 816 | 6 229 | 142 | 1 157 | 360 | 1 153 / 13 786 | 21 765 | 1,94 | 15 596 / 15 072 | 0,59 / 25 |
| Mavi, 1 kod, durağan | 0 | 0 | 456 | 30 | 369 | 16 | 733 / 10 551 | 924 | 1,96 | 4 346 / 2 394 | 0,57 / 5 |
| Mavi, 1 kod, durağan, yalnızca yavaş gradyanda | 0 | 0 | 456 | 30 | 369 | 16 | 820 / 11 944 | 924 | 0,89 | 144 / 495 | 0,57 / **26** |
| Mavi, 2 kod, durağan, değişen yerde | 0 | 0 | 0 | 0 | 0 | 12 | 624 / 8 371 | 1 450 | 0,89 | 98 / 515 | 0,60 / 6 |
| **Mavi, 3 kod, durağan, değişen yerde** | **0** | **0** | **0** | **0** | **0** | **0** | 621 / 4 889 | 1 831 | **0,89** | 106 / 547 | 0,63 / 5 |

Notlar:
- Marka sütunu 4 096 renklik kafes (her 17. kod). Ölçüm, kartın merkez pikselinde ve kodlamadan sonra. ADR 0041'in sınırı 1,56.
- Son sütun ADR 0064'ün nöbeti: metin filminin ilk karesi, kenar pikselleri, luma kodu.
- Gönderilen düzlemler (kodlayıcıdan önce) TPDF ve beyaz eşikte de bantlı (rampada 9–206). Beyaz gürültünün düşük frekanslı bileşeni kendi platolarını kuruyor. Mavi gürültü kodlayıcıdan önce hiç bant bırakmadı.
- **Kareden kareye değişen desen** kodlayıcı için zamansal gürültü. Bit hızı durağan rampada 23 kat artıyor (21 765'e karşı 924 kbit/sn). libx264 bu gürültünün bir kısmını P/B karelerinde siliyor ve bantlar geri geliyor.
- **Düz alana dither** marka rengini 0,89'dan 1,96'ya çıkarıyor (sınır 1,56) ve düz bir filmin bit hızını 30 katına çıkarıyor.
- **Yalnızca yavaş gradyana dither** (kenarlar yuvarlanır) iki kusur gösterdi. Glif çevresindeki soluk piksellere dither düşünce, nöbetin en kötü kenar pikseli 26 koda çıkıyor (eşik 12). Uzun bir kenarın gradyanı kestiği yerde de, kenara bitişik satırlar dither almıyor ve orada bant kalıyor.
- **Genlik:** 1 kod geniş eşik (en az dither) bazı boyutlarda kodlayıcıdan sonra bant bırakıyor. 2 kod 720p×3'te 12 bant bırakıyor; 3 kod hiç. Üçgen dağılıma çevrilmiş mavi gürültü (±1) dikdörtgen ±1'den kötü. Genişlik tam sayı kod olmalı, yoksa ortalama değere göre kayar; 1, 2, 3 bu yüzden aday.
- **x264 ayarları** (`trellis=0`, `aq-mode` 2 ve 3, `aq-strength=1.5`, `-tune grain`, `no-dct-decimate`) ayrıca denendi. Hiçbiri bütün boyutlarda sıfır vermedi. `aq-mode=0` on binlerce bant bırakıyor: dither'ı koruyan AQ'nun kendisi. `aq-strength=1.5` metinde nöbeti 43–48 koda taşıyor. Kodlayıcı ayarı değişmedi (ADR 0040, 0064).

**10 ve 16 bit:**
- ProRes 422 HQ, koyu rampa: yuvarlamada 0 bant (basamak 0,82 kod, eşiğin altında). Ürünün dither'ıyla da 0 bant, ama bit hızı 11 922'den 85 621 kbit/sn'ye çıkıyor (7 kat).
- 16 bit PNG'de rampa her pikselde değişiyor; plato yok.

### Süper örnekleme ve süzgeç

Metin karelerinde ölçüldü. Her yapılandırmanın CPU referansı aynı örnekleri aynı süzgeçle indirgiyor.

| | text-frame ort. / en büyük | text-sheet ort. / en büyük | 8 bit örneklerin arkasında kusursuz, föy en büyük | Kılcal titreme | Kayan kareler | text-frame / föy / 4K föy ms | Basamak yanıtı 10–90 %, taşma |
|---|---|---|---|---|---|---|---|
| 1 örnek (A2) | 0,00089 / 0,00277 | 0,00091 / 0,00345 | 0,00173 | 0,0774 | 0,0034 | 7,9 / 17,7 / 48,9 | 0,80 px, 0 |
| **2×2 Mitchell** | **0,00012 / 0,00159** | **0,00013 / 0,00317** | 0,00091 | **0,0262** | 0,0017 | 8,5 / 26,2 / 104,8 | 1,07 px, %1,9 |
| 4×4 Mitchell | 0,00010 / 0,00174 | 0,00010 / **0,00532** ✗ | 0,00040 | 0,0077 | 0,0009 | 12,0 / 60,4 / 251,1 | 1,09 px, %1,7 |
| 4×4 Lanczos-3 | 0,00009 / 0,00211 | 0,00010 / **0,00631** ✗ | 0,00050 | 0,0087 | 0,0009 | 11,8 / 74,3 / 258,1 | 0,91 px, %7,5 |

- **Lanczos-3, Mitchell'den kötü.** Daha keskin ama halkası %7,5 (Mitchell'in dört katı) ve titremesi daha yüksek. Ağırlıkları `sin` istiyor: CPU'da platforma bağlı kayan nokta. Mitchell–Netravali (B = C = 1/3) tam rasyonellerin polinomu.
- **4×4, föyde kenar kapısını geçmiyor** (0,0053, eşik 0,0039). Hatanın yeri (418, 902) gibi, referansta ve birleşmiş geometride kapsaması tam 0 olan pikseller. GPU oraya %0,6 mürekkep sızdırıyor. Aynı aileden bir sızıntı 1 örnekte de var: (421, 901), 1/255, kenar dışı 0,00345. A2.5b'nin föy için ölçtüğü en büyük hata budur.
  - Bu kayıt sızıntıyı Vello'ya ait olarak sınıflıyor.
  - Hipotez sınandı ve tutmadı: `fill_path`'in sabit nokta ölçeğini (ADR 0039) 2¹⁶'dan 2²⁴'e çıkarmak hiçbir biti değiştirmedi.
  - Düzeltmesi üçüncü bir gölgelendirici yamasıdır; ADR ve kurucu onayı ister.
- **Vello'nun karo sınırı** (yeni bulgu):
  - `coarse.wgsl` her 16×16 karonun komut listesini `ptcl` tamponunda karo başına 64 kelimelik bir yerden başlatıyor. Tampon 2²³ kelime.
  - 2¹⁷ karoyu (~33,5 milyon piksel) geçen hedefte başlangıç bölgesi tamponu aşıyor. Vello bunu söylemiyor.
  - 4K föy 4×4'te (518 400 karo) üç render farklı bitler verdi; 3×3'te render takıldı.
  - Aynı sınır 1 örnekte de geçerli: 8K'nın ötesinde bir kare sessizce bozulurdu.

## Karar

**1. Dither yalnızca 8 bit çıktıda, nicelemenin tek yuvarlamasında** (`atelier_media::dither::Dither`):
- **Yer:** `ycbcr`'nin tek yuvarlaması örnek başına bir eşik alır: `floor(v + t)`. Dithersiz yol eşiği yarım kod tutar; bu, A2'nin "yarım yukarı yuvarlaması"dır ve bitler aynıdır. Matris, aralık, kroma süzgeci ve etiketler değişmedi (ADR 0041).
- **Eşikler:** 64×64'lük mavi gürültü sıra matrisinden gelir.
  - Matris void-and-cluster ile tamsayıda üretilir (Ulichney 1993). Enerji çekirdeği binom satırı `C(10, 5 + d)`, varyans 2,5.
  - Her platformda aynı bit; doku dosyası tutulmaz. Üretim kodu depoda, matris başlangıçta bir kez hesaplanır (64×64, ~10 ms).
  - Bir test spektrumu denetler: 12 yarıçap içindeki güç beyaz gürültününkinin ~160'ta biri.
- **Durağan:** Her düzlem matrisi sabit bir kaymayla okur. Kare numarası tohuma girmez. Belgenin içeriği de girmez, böylece bir düzenleme dokunmadığı karelerin dither'ını değiştirmez (FELSEFE ilke 7).
- **Üç kod geniş:** Eşik yarım kodun çevresinde `(−1, 2)` kod aralığına yayılır. Örnek değerinin çevresindeki üç ya da dört koddan birini alır; ortalaması kesin.
- **Değişen yerde:** Bir örnek, kaynağı çevresindeki 5×5 pikselde sabit değilse dither alır. Kroma örneği temsil ettiği 2×2 pikselden biri değişiyorsa alır. Düz alan yuvarlanmış kodunu korur: marka rengi ve düz filmin bit hızı A2'deki gibi.
- **Kayıt:** `dither: still blue noise at the rounding, three codes wide, where the source changes within 5×5 px …`.

**2. 10 bit ProRes ve 16 bit PNG dither almaz.** Ölçüldü: ikisinde de bant yok. ProRes'te dither bit hızını 7 katına çıkarır. Kayıt `none: 10 bits do not band (ADR 0069)` der. Kare hash'i 16 bit kodlardandır (ADR 0050); dither onu etkilemez.

**3. Süper örnekleme:**
- **Kime:** Metin katmanlarına (serif kılcalları §4'ün ince ayrıntısı) ve hareket eden katmanlara (§4'ün alt piksel hızı). Durağan şekil, işaret ve kodlu primitif tek örnekte kalır; analitik kapsaması kenar kapısını geçiyor.
- **Hareketi motor belirler** (`atelier_engine::exposure::frame_graph`): yerleşimi ya da çizimi yarım kare önce ya da sonra farklı olan katman hareket ediyordur. Opaklık hareket sayılmaz.

**4. Örnek sayısı final'de şimdilik 2×2** (`atelier_render::FINAL_SUPERSAMPLE`):
- render-mimarisi §9 4× istiyor. 4×4 titremeyi bir kez daha üçe bölüyor (0,0262'den 0,0077'ye), ama Vello'nun sızıntısı yüzünden föyde kenar kapısını geçmiyor.
- 2×2 bütün kapıları geçiyor ve titremeyi üçe bölüyor.
- 4×4'e geçiş, sızıntı kapanınca bu kaydın açtığı adımdır; seçim kurucunundur.

**5. İndirgeme:**
- Ayrılabilir: önce satırlar, sonra sütunlar.
- Doğrusal ışıkta: kapsama tek renkte ışıkla doğrusaldır.
- Süzgeç Mitchell–Netravali, B = C = 1/3, yarıçap 2 px. Ağırlıklar örneklerin merkezinde alınır.
- **Ağırlıklar gölgelendiricinin sırasında f32'de tam 1'e toplanır.** Son ağırlık `1 − (öncekilerin toplamı)` yapılır. Toplam [½, 2] aralığında olduğu için çıkarma tam (Sterbenz). Böylece bütünüyle örtülen ya da hiç örtülmeyen piksel tam 1 ya da 0'a çözülür ve kompozitör onu tek örnekteki gibi bırakır.
- **Negatif kanatlar kırpılmaz.** Çözüm doğrusal kalır, ışık yerinden oynamaz; çıktı dönüşümü zaten [0, 1]'e kırpar.
- **Çerçeve dışındaki örnekler** kenar örneğini tekrarlar.

**6. Vello'nun karo sınırı** (`VELLO_TILES` = 2¹⁶):
- Arka uç, tek render'da 2¹⁶ karoyu aşan hedefi adıyla reddeder. Payın yarısı büyüyen listelere bırakılır.
- 1080p föy 4×4 (129 600 karo) Vello'nun kendi sınırının içinde, ama büyüyecek yalnızca 94 208 kelimesi kalıyor. Tek render'da üç kez aynı bitleri verdi; şeritli render'dan farklı bitlerle. Kenar kapısıyla ölçülen şeritli olandır; tek render'ın hangi karoda ayrıldığı ölçülmedi.
- Süper örnekler bu sınıra sığan yatay şeritlerde çizilir. Satır geçişi satırları bağımsız indirgediği için şeritler dikişsiz birleşir.
- 4K föy: 3×3 ve 4×4'te üç render aynı (150 ve 260 ms).

**7. CPU referansı aynı örnekleri aynı süzgeçle indirger** (ADR 0055'in yeniden açma koşulu):
- Düğümün örnekleri örnek satırı başına `256 / çarpan` alt satırla tümlenir; satır başına toplam yoğunluk aynı kalır.
- İndirgeme f64'te yapılır; ağırlıklar f64'te tam 1'e toplanır.
- Kenar pikseli: çözülmüş kapsaması 0 da 1 de olmayan piksel.
- Kapı eşikleri değişmedi.

**8. Düzleştirme toleransı ve birleşim ızgarası örnekleme çözünürlüğünde yeniden okundu** (ADR 0060 ve 0063'ün yeniden açma koşulları):
- Tolerans tuval pikselinde 0,001 px kalır.
- Kiriş geometriden en çok `t` uzaklaşır. Çözülmüş kapsama da tuval pikseli ölçeğinde bir alan ortalamasıdır, bu yüzden hata sınırı aynı kalır (`√2·t`, bir düzeyin 0,36'sı).
- Ölçüm de bunu gösteriyor: metnin ortalaması tek örnekteki 0,00089'dan 0,00012'ye iniyor.
- Izgara tuval pikseli cinsindendir; çarpanla ölçekleme (2'nin kuvveti) kesin olduğu için değişmez.

**9. Altın kareler yenilendi** (`ATELIER_BLESS=1`):
- Üç metin hash'i değişti: metin artık süper örnekleniyor.
- İşaret ve çokgen durağan; bitleri aynı.
- Kenar, titreme ve bantlaşma raporları önce ve sonra kaydedildi (aşağıda).

## Sonuçlar

- **Ölçüldü:** Apple M5 Pro, Metal, macOS 27.0.1 (26A434). Raporlar `target/tmp/{edge-accuracy,hairline-flicker,sliding-squares,burst-edges,encoded-edges,banding}.txt`.

  | | Önce (A2.5b) | Sonra |
  |---|---|---|
  | Sentetik rampa, 8 bit H.264, görünür bant | 4 992 | **0** (test ister; dithersiz kontrol 4 992) |
  | Sentetik rampa, ProRes | 0 | 0 |
  | Kılcal titreme, `text-frame` 0..=120 | 0,0774 | **0,0262** (8 bit örneklerin arkasında kusursuz: 0,0229) |
  | Kayan kareler, titreme / en büyük | 0,0034 / 0,0017 | 0,0017 / 0,00081 |
  | `text-frame 0`, ort. / en büyük | 0,00089 / 0,00277 | 0,00012 / 0,00159 |
  | `text-frame 30` | 0,00090 / 0,00264 | 0,00012 / 0,00159 |
  | `text-sheet 0` | 0,00091 / 0,00345 | 0,00013 / 0,00317 |
  | `first-frame` 0 / 51 / 59, `polygon-frame 0` | geçiyor | bitleri aynı |
  | `burst-frame 9` (ışınlar büyüyor, hareket ediyor) | 0,0009 / 0,0018 | 0,00006 / 0,00073 |
  | H.264 CRF nöbeti, ort. / en kötü | 0,57 / 5 | 0,63 / 5 (eşik < 1 / ≤ 12) |
  | ProRes 422 HQ kenar hatası | 1,64 / 24,75 | 0,91 / 19,5 |

- **Süre** (release, kare başına render): `text-frame` 7,9 ms'den 8,5 ms'ye, föy 17,7 ms'den 26,2 ms'ye, 4K föy 48,9 ms'den 104,8 ms'ye. 4K ilk film ProRes 60 kare (üç render ve dokuz kapı): 22,0 sn, 1,33 GB RSS (önce 20,9 sn, 1,38 GB). Hareket denetimi her kare iki değerlendirme ekliyor.
- **Kazanç:**
  - 8 bit H.264'te gradyan bantlaşmıyor; marka rengi ve düz filmin bit hızı aynı.
  - Kılcal titreme üçte birine indi; metnin kenar hatası yedide birine.
  - Vello'nun sessiz karo taşması artık adıyla reddediliyor ve aşılıyor.
- **Bedel:**
  - Gradyanlı H.264 daha pahalı: bütün kareyi kaplayan durağan bir rampa 21 kbit/sn yerine 1,8 Mbit/sn.
  - Metin karesi süper örneklemeyle %10–50 yavaş.
  - Dither kenar piksellerine de düşüyor; nöbetin "yuvarlanmış düzlemlere karşı" ortalaması 0,54'ten 0,90 koda çıkıyor (kodlayıcının kendi hatası 0,63).
  - Altın hash'ler bir kez daha değişti; lavapipe'ınki hâlâ ilk push'ta.
- **Kalan açık (ölçüldü):** Uzun bir kenarın kestiği gradyanda x264'ün AQ'su kenar bloklarının QP'sini yükseltiyor ve dither orada siliniyor. Çubuklu rampada 3 karede 621, 60 karede 4 889 bant var; dithersiz bu sayılar 52 944 ve 1 020 000. ADR 0057'nin rampası bu değil; kapı bugün yalnızca onu ister. Düzeltmesi kodlayıcı ayarı (ADR 0040) ya da 10 bit H.264'tür (ADR 0041'in reddettiği); yol haritasında adım.
- **Yeniden açma koşulu:**
  - Vello'nun sızıntısı kapanırsa: final'de 4×4.
  - Kurucu 4×4'ü sızıntıyla birlikte isterse: kenar kapısı föyde geçmez; eşik ancak ADR'yle değişir.
  - x264 sürümü ya da kodlayıcı ayarı değişirse: `dither_sweep` yeniden koşar.
  - Gerçek bir filmde bant kapısı koşu bulup geçemezse: genişlik ya da maske yeniden ölçülür.
  - HDR ya da 10 bit H.264 teslimi gelirse: 10 bitte dither yeniden ölçülür.
