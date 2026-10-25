# Render Mimarisi (v0.1)

> Hedef: **çevrimdışı (offline) render kalitesi** ve **gerçek zamanlı önizleme**, tek motorda. Kalite çıtası UI kütüphanelerinin değil, kompozit yazılımlarının çıtası: doğrusal ışık, float hassasiyet, gerçek hareket bulanıklığı, renk yönetimi, bantlaşmasız çıktı.
> İlgili: `docs/cekirdek-mimari.md` (motor, §8.1 yerleşik varsayılanlar, §12 kararlar), `docs/veri-mimarisi.md` (önbellek, provenance), `FELSEFE.md` (ilke 7: dokunulmayan piksel değişmez).
> Eşik değerlerinin bir kısmı **öneri** niteliğindedir; insan paneli ve altın kare setiyle kalibre edilecek. Öneri olanlar `(öneri)` olarak işaretli.

---

## 0. Kalitenin yedi kuralı

1. **Doğrusal ışıkta hesapla.** Karıştırma, bulanıklaştırma, ölçekleme ve kompozit doğrusal ışıkta yapılır. sRGB uzayında yapılan karıştırma kenarlarda kararma ve çamurlu gradyanlar üretir.
2. **Float tut, en sonda nicele.** Ara tamponlar f16/f32'dir. 8 ya da 10 bite yalnızca kodlamadan hemen önce, dither ile inilir.
3. **Geometriyi analitik yumuşat, gerektiğinde süper örnekle.** İnce çizgiler (serif kılcalları), shader'lar ve hareket halindeki metin için final kalitede uzamsal süper örnekleme yapılır.
4. **Hareket bulanıklığı gerçektir.** Zamansal alt örnekleme ile hesaplanır, sahte yönlü bulanıklık filtresiyle değil.
5. **Renk sözleşmesi bozulmaz.** Marka renkleri SDR çıktıda kod değeri düzeyinde korunur; her dosya doğru renk etiketini taşır.
6. **Bantlaşma yasaktır.** Gradyanlar dither, gren ve gerektiğinde 10-bit çıktıyla korunur. Bu kontrol kodlamadan sonra da ölçülür.
7. **Aynı girdi, aynı bit.** Aynı belge, aynı render arka ucunda her zaman aynı kareleri üretir. Bu, hash raporunun ve cerrahi düzenleme sözünün temelidir.

---

## 1. Render boru hattı

```
Niyet belgesi ──▶ Zaman çözücü ──▶ Çözülmüş sahne (t)
                                        │
                                        ▼
                              Render grafiği derleyicisi
                                        │  (düğümler, bağımlılıklar, önbellek anahtarları)
                                        ▼
   ┌──────────── Render grafiği (her kare / her alt kare) ─────────────┐
   │ Vektör  Metin  Görüntü/Video  Shader  Efekt  Maske  3D düzlem       │
   │        ╲      │        │        │       │      ╱                    │
   │                 Doğrusal float kompozitör (wgpu)                     │
   └──────────────────────────────────┬──────────────────────────────────┘
                                      ▼
            Alt kare birikimi (hareket bulanıklığı) + süper örnek indirgeme
                                      ▼
                   Gren / renk derecelendirme / çıktı dönüşümü
                                      ▼
                     Dither + niceleme ──▶ Kodlayıcı ──▶ Dosya
                                      ▼
                         Kodlama sonrası kalite kontrolü
```

---

## 2. Render grafiği

Her kare, düğümlerden oluşan bir grafik olarak render edilir. Grafik niyet belgesinden derlenir; elle yazılmaz.

| Düğüm | Ne yapar | Kalite notları |
|---|---|---|
| **Vektör** | Şekiller, yollar, gradyanlar, kırpmalar (Vello) | Analitik alan kapsaması; f32; gradyanlar doğrusal ışıkta interpolasyon seçeneğiyle |
| **Metin** | Glif konturları, değişken font eksenleri, glif bazlı dönüşümler | Hinting yok, alt piksel konumlama, gama-doğru kapsama (§5) |
| **Görüntü / video** | Fotoğraf, ekran görüntüsü, video klip örnekleme | Mipmap + anizotropik örnekleme; yüksek kaliteli yeniden örnekleme (Lanczos/EWA); kare doğru arama (§6) |
| **Shader** | WGSL ile prosedürel içerik: grenli gradyan alanı, akış, gürültü, ışık sızıntısı | Tohumlu ve kare-saf; zaman parametresi açıkça verilir. Kodlu primitifin modülü yalnızca fonksiyondur; ABI piksel, tuval, saniye, kare tohumu ve 32 değer yuvası; motor girişini ekler, birlikte doğrular ([ADR 0071](adr/0071-shader-dugumu-abi.md)) |
| **Efekt** | Gauss bulanıklığı, bokeh alan derinliği, parlama (kısıtlı), renk düzeltme, LUT | Hepsi doğrusal ışıkta; parlama slop listesine tabi. **Bugün** (A3.3, [ADR 0084](adr/0084-kanallar-ve-render-dugumleri.md)): Gauss bulanıklığı vektör düğümünün çözülmüş kapsamasında, ayrılabilir, ağırlıklar sırayla tam 1, CPU referansında aynı çekirdek f64 |
| **Maske / matte** | Alfa, luma, şekil maskeleri, yumuşak kenarlar | Kenar yumuşaklığı fiziksel birimde (px) tanımlı, çözünürlükten bağımsız. **Bugün:** şekil maskesi (daire, katmanın mürekkebinden kesilen dikdörtgen) bir vektör düğümüdür ve kompozitin kapsamasını çarpar; birden çok katmanı kırpan maske bir grup karesine uygulanır (hale yok) |
| **3D düzlem** | Eğik arayüz düzlemleri, kamera perspektifi, derinlik sıralama | Perspektif-doğru doku örnekleme; alan derinliği desteği |
| **Kompozit** | Porter-Duff işlemleri ve karışım modları | Doğrusal ışıkta; premultiplied alfa |

**Artımlılık:** Her düğümün bir **önbellek anahtarı** vardır: düğüm parametrelerinin t anındaki çözülmüş değerleri, girdi düğümlerinin anahtarları, varlık hash'leri, motor sürümü ve render arka ucu. Anahtar değişmediyse düğüm yeniden hesaplanmaz. Statik arka planlar karelerce yeniden kullanılır; cerrahi bir düzenleme yalnızca anahtarı değişen düğümleri ve kareleri yeniden render eder.

---

## 3. Renk yönetimi

| Konu | Karar |
|---|---|
| **Çalışma uzayı** | Sahne-doğrusal, geniş gamlı (ACEScg ya da doğrusal Rec.2020); f16/f32. Son karar renk testlerinden sonra verilecek. R0: doğrusal sRGB/Rec.709 primerleri, f32, premultiplied ([ADR 0031](adr/0031-render-grafigi-ve-dogrusal-kompozitor.md)) |
| **Girdiler** | Her varlık bir renk etiketi taşır (sRGB, Display P3, Rec.709, HDR PQ/HLG). Etiketsiz görsel sRGB kabul edilir ve kullanıcı uyarılır |
| **Marka rengi sadakati** | `#RRGGBB` olarak verilen marka rengi, SDR çıktıda aynı kod değerine geri döner. Çalışma uzayı dönüşümleri bu yüzden tam tersinir tutulur. Test: marka renk kartı her sürümde render edilir, ΔE2000 < 0,5 (öneri). 8 bit sınırlı aralık Y'CbCr her kodu taşıyamaz: H.264'te eşik bu sınırın ölçülmüş değeri, ≤ 1,56; ProRes 10 bitte < 0,5 ve kod birebir ([ADR 0041](adr/0041-video-renk-hatti.md)) |
| **Çıktı dönüşümleri** | Rec.709 / BT.1886 (web ve sosyal medya varsayılanı), sRGB, Display P3, Rec.2020 PQ ve HLG (HDR, S2). R0'ın videosu: kodlar karenin sRGB kodları, birincil renkler ve matris BT.709, aktarım sRGB, sınırlı aralık; etiketler 1-13-1 ([ADR 0041](adr/0041-video-renk-hatti.md)) |
| **Dosya etiketleri** | Her çıktı birincil renkleri, aktarım fonksiyonunu, matrisi ve aralığı (full/limited) **açıkça** yazar. Etiket eksikliği, oynatıcılarda soluk ya da kaymış renklerin en yaygın nedeni; kodlama sonrası kontrolde doğrulanır |
| **HDR** (S2) | Grafik beyazı için referans parlaklık (ör. 203 nit, öneri), SDR'a ton eşleme, HDR ve SDR versiyonlarının aynı belgeden üretilmesi |

---

## 4. Kenar yumuşatma ve süper örnekleme

- **Geometri:** Vello'nun analitik alan kapsaması, keskin ve doğru kenarlar verir. Eğriler Vello'ya varmadan CPU'da, f64'te ve 0,001 px içinde kirişlere düzleşir; Vello yalnızca çizgi görür. Vello'nun kendi düzleştirmesi (sabit çeyrek piksel) ve `fine` gölgelendiricisinin dikey kenar hesabı kenar kapısını geçmiyordu; ikisi de ölçülüp kapatıldı ([ADR 0060](adr/0060-vello-kalir-egriler-cpu-da-duzlesir.md)). Vello aynı yolun örtüşen alt yollarını çift sayar ve değişken fontların konturları örtüşür ([ADR 0061](adr/0061-ortusen-konturlar-cpu-da-birlesir.md)); bu yüzden her yolun kirişleri Vello'ya varmadan CPU'da birleştirilir: örtüşmesiz alt yollar, delikler ters sarımlı. Metinde birleşim ayrı glif başına yapılır ve ötelemeyle taşınır; bir katmanın glifleri tek yoldur ([ADR 0063](adr/0063-her-yol-birlesmis-gider.md)). Vello'nun `path_tiling`'i karo kenarındaki dikey kirişi 0,001 px eğik ince bir parçaya çeviriyor, Metal'in hızlı matematiği `fine`'da o parçanın sağındaki pikselin alanını 1 ± 0,006 yapıyordu; üçüncü yama bilinen değeri yazar ([ADR 0077](adr/0077-vello-sizintisi-fine-alani-solda-tam-bir.md)). Yedi altın kare 4×4'te de kenar kapısını geçer.
- **Süper örnekleme gereken yerler:** İnce kılcal çizgiler (yüksek kontrastlı serifler), alt piksel hızlarda hareket eden metin, shader'lardaki yüksek frekanslı desenler, perspektif düzlemlerdeki ince ayrıntı.
- **Yöntem:** Final kalitede uzamsal N× süper örnekleme (§9'daki profillere göre). İndirgeme doğrusal ışıkta, kaliteli bir filtreyle (Lanczos-3 ya da Mitchell-Netravali) yapılır. Kutu filtresi kullanılmaz.
- **Uyarlamalı süper örnekleme:** Motor, hangi katmanların ince ayrıntı ya da hızlı hareket taşıdığını bilir. Süper örnekleme yalnızca onlara uygulanır, statik düz alanlara uygulanmaz.
- **Bugün (A3.1 ve A3.1b, [ADR 0069](adr/0069-dither-ve-super-ornekleme.md), [ADR 0077](adr/0077-vello-sizintisi-fine-alani-solda-tam-bir.md)):**
  - **Kime:** metin katmanları ve hareket eden katmanlar. Hareketi motor saptar: yerleşimi ya da çizimi yarım kare önce ya da sonra farklı olan katman.
  - **Nasıl:** final'de 4×4 örnekle ([ADR 0077](adr/0077-vello-sizintisi-fine-alani-solda-tam-bir.md)), doğrusal ışıkta ve ayrılabilir Mitchell–Netravali (B = C = 1/3) ile indirgenir.
  - **Ağırlıklar:** gölgelendiricinin sırasında tam 1'e toplanır. Bütünüyle örtülen piksel tek örnekteki bitini korur.
  - **Ölçüldü:** kılcal titreme tek örnekte 0,0774, 2×2'de 0,0262, 4×4'te 0,0077 (kusursuz 8 bit örneklerle 0,0073); metnin ortalama kenar hatası 0,00089'dan 0,00010'a, föyün en büyüğü 0,00345'ten 0,0017'ye indi.
  - **Bedel:** metin karesi 2×2'ye göre 2–2,6 kat yavaş (föy 28 → 63 ms, 4K föy 93 → 244 ms); 4K hareketli metin filmi ProRes'te %39 uzun. Lanczos-3 ölçüldü: halkası %7,5, seçilmedi.
  - **Karo sınırı:** Vello tek render'da 2¹⁶ karodan fazlasını taşıyamıyor; süper örnekler şeritlerle çizilir (1080p 4×4'te 2, 4K'da 8 şerit). Metal'in doku sınırı 16 384 örnek: 4K'nın ötesinde final adıyla reddedilir.
  - **Referans:** CPU referansı aynı örnekleri aynı süzgeçle indirger.
  - **Maskeler ve döndürme** (A3.3, [ADR 0084](adr/0084-kanallar-ve-render-dugumleri.md)): hareket eden bir maske (iris, kenar maskesi) de 4×4 süper örneklenir; maskesi ya da bulanıklığı değişen katman hareket ediyordur. Döndürmenin sinüsü ve kosinüsü platformdan bağımsız bir seriyle; döndürülmüş metin, işaret ve imleç kenar kapısını geçiyor.

---

## 5. Metin render'ı

Metin, motion design'ın en görünür kalite işareti. Ayrıntılı tipografi kuralları: `docs/tipografi-stratejisi.md`.

- **Glif konturları:** Hinting yok; hareket halindeki metinde hinting titreme yaratır. Konumlar alt piksel hassasiyetindedir. Konturlar bir vektör düğümünde kapsama olarak çizilir, renk kompozitördedir ([ADR 0036](adr/0036-metin-sekillendirme-ve-text-1.md)). Değişken fontlar glifleri örtüşen parçalardan çizer; parçalar rasterleştiriciye varmadan glif başına birleştirilir, fontun örtüşme bayrağı okunmaz ([ADR 0063](adr/0063-her-yol-birlesmis-gider.md)).
- **Gama-doğru kapsama:** Kapsama doğrusal ışıkta karışır; kapsamaya gama eğrisi, kontrast artırımı ya da gövde kalınlaştırması eklenmez. Ölçüldü: aynı metin iki kutupta aynı mürekkebi taşır; sRGB karışımı koyu metni yaklaşık %7 ağırlaştırırdı ([ADR 0037](adr/0037-gama-dogru-kapsama-ve-kilcal-cizgi.md)).
- **Kılcal çizgi koruması:** Yüksek kontrastlı serif fontlarda en ince çizginin çıktı çözünürlüğündeki kalınlığı hesaplanır (konturdan, em cinsinden; [ADR 0037](adr/0037-gama-dogru-kapsama-ve-kilcal-cizgi.md)). Belirli bir eşiğin altına düşerse (ör. 1,2 px, öneri) linter uyarır. Çözüm önerileri: optik boyut eksenini büyütmek, ağırlığı artırmak, puntoyu büyütmek ya da o katmanda süper örneklemeyi artırmak.
- **Değişken fontlar:** Eksenler (ağırlık, optik boyut, eğim, fonta özel eksenler) canlandırılabilir. Optik boyut ekseni, ekrandaki gerçek boyuta otomatik bağlanır; ölçek animasyonu sırasında da sürekli güncellenir.
- **Bulanıklıkla giriş:** Glif bazlı bulanıklık, glif yüksekliğine oranlı tanımlanır (WWDC24: yükseklik ÷ 16). Böylece farklı çözünürlüklerde aynı his elde edilir.
- **Yerel kurallar:** Büyük/küçük harf dönüşümleri dile göre yapılır (Türkçe: i → İ, ı → I). Satır kırma ve tireleme dile göredir.

---

## 6. Görüntü ve video kaynakları

- **Çözme:** FFmpeg ve sistem çözücüleri (macOS'ta VideoToolbox). Arama kare-doğrudur; çözme deterministiktir.
- **Yeniden örnekleme:** Mipmap, anizotropik filtreleme, yüksek kaliteli ölçekleme. Ekran görüntüsü ve arayüz varlıkları mümkünse yeniden inşa edilir; inşa edilemeyen görseller 3× kaynaktan örneklenir.
- **Kare hızı uyumu:** Zaman çizelgesi kare hızından farklı kare hızındaki klipler, sessizce kare tekrarlanarak oynatılmaz. Kütüphanedeki 0006'da ve 0007'de 24 fps klipler 30 fps zaman çizelgesinde kare tekrarıyla oynatılıyordu (0006'da her 5. kare); iki emsalde de görünür bir takılma kaynağı. Politika: klip, kendi kare hızında ya da bilinçli bir dönüşümle (kare harmanlama, optik akış) yerleştirilir. Linter tempo uyumsuzluğunu yakalar.
- **Proxy'ler:** Ağır kaynaklar için otomatik düşük çözünürlüklü proxy. Önizleme proxy ile, final orijinal kaynakla yapılır.

---

## 7. Hareket bulanıklığı

- **Gerçek zamansal örnekleme:** Her kare, bir obtüratör açısı (varsayılan 180°, öneri) boyunca N alt karede render edilip biriktirilir.
- **Uyarlamalı örnek sayısı:** Motor her katmanın ekran hızını **analitik olarak** bilir (telemetri, `docs/cozumler.md` Y1). Bu yüzden durağan katman 1 örnek, yavaş katman 4, hızlı katman 16–32 örnek alır. Kalite yükselir, maliyet düşer.
- **Önizlemede:** Hız vektörlerinden hesaplanan hızlı bir yaklaşım kullanılır; final ile görsel olarak tutarlıdır.
- **Kural:** Hareket bulanıklığı açık bir karardır. Arayüz filmlerinde çoğu zaman düşük ya da kapalı, savurma geçişlerinde (T41) belirgindir.
- **Bugün (A3.1, [ADR 0070](adr/0070-hareket-bulanikligi.md)):**
  - **Anlar:** Hareket eden katman obtüratör açıkken anlarının ortalamasıdır, katman başına. Anlar açık zamanın eşit dilimlerinin merkezleridir.
  - **An sayısı:** kenarın kaymasından (`⌈D / 1 px⌉`, en çok 32).
  - **Kesirli kare:** Değerlendirici kesirli kareyi çözümün `den` kat ince ızgarasında okur. Kare kendi anında bit bit aynıdır.
  - **Ölçüldü:** 180°'de 13,3 ve 40 px/kare kayan kenar 6,60 ve 20,00 px'lik rampaya yayılıyor (beklenen 6,67 ve 20).
  - **Belgeden** (3.3b, [ADR 0095](adr/0095-sema-2nin-motor-okuyuculari.md)): açı `film.shutter.angle_mdeg`'den; alan yoksa obtüratör kapalı, motorun varsayılan açısı yok. Anların kesri açının kaba biriminde yazılır: tam derece 0070'in anlarını bit bit verir, çünkü aradaki anın sahnesi kesrin ızgarasına bağlı (T70'in süzülmesi o ızgaraya yuvarlanır). 172,8°'de kare başına 40 px kayan kenarın rampası 19,20 px (beklenen 19,20). Render kaydı açıyı yazar.
  - **A3.3'ün hareketleri** ([ADR 0084](adr/0084-kanallar-ve-render-dugumleri.md)): yalnızca tek vektör düğümlü ve maskesiz katman an alır. Birden çok koşulu bir metin (T05'in oturan glifleri) ya da maskeli bir katman obtüratör açıkken kendi anında çizilir.
  - **Filmin kamerası** (3.3c, [ADR 0096](adr/0096-sema-3-film-kamerasi.md)): kamera katmanların yerini değiştirir, hareket eden katman anlarını kendiliğinden alır. **Kesme bulanmaz:** obtüratörü kesmeden geçen karede kamera kesmeye kıstırılır, kesme karesinin anları kesmeden sonraki çerçevelemeyi görür (ölçüldü: anlar kendi karesinin 20 px'lik komşuluğunda; kesmeden önceki çerçeveleme 300 px öteydi). Katmanların kendi hareketi kıstırılmaz. Shader zemini kameranın görüşüyle çizilir (motorun girişi pikseli zeminin düzlemine çevirir) ama an almaz.

---

## 8. Doku, ışık ve son işlem

| Efekt | Yöntem |
|---|---|
| **Film greni** | Doğrusal ışıkta, parlaklığa bağlı yoğunlukla, kareden kareye değişen ama tohumlu (deterministik) gren. Hem estetik bir katmandır (referanslarda premium görünümün imzası) hem de bantlaşmaya karşı korumadır. **Bugün** ([ADR 0071](adr/0071-shader-dugumu-abi.md)): `grain_gradient@2`'nin shader'ında; σ ADR 0049'un token'larından (kodlu uzayda sabit, doğrusalda `L^0,58`, renk greni 0,46). **Film geneli** (3.3b, [ADR 0095](adr/0095-sema-2nin-motor-okuyuculari.md)): `film.grain` grafiğin son aşamasıdır, son düğümden sonra ve çıktı dönüşümünden önce bütün kareye; aynı model, σ P6'nın biriminde (770‰ → 0,7695 luma kodu), akışı filmin: aynı tohumlu katman greniyle ilinti 0,0003, σ'lar dikine toplanır. Metnin üstünde gren artık yazılabiliyor. Render kaydı σ'yı ve tohumu yazar |
| **Dither** | Niceleme anında mavi gürültü ya da üçgen dağılımlı dither. Gren kapalı olsa bile dither her zaman açıktır. **Bugün** ([ADR 0069](adr/0069-dither-ve-super-ornekleme.md), ölçümle): 8 bit çıktıda durağan mavi gürültü, üç kod geniş, kaynağın değiştiği yerde; düz alan kendi kodunu korur (marka rengi). Kareden kareye değişen desen bit hızını 20 kat artırıp bandı geri getiriyordu. 10 bit ve 16 bit dithersiz (bant yok, ölçüldü) |
| **Bulanıklık** | Ayrılabilir Gauss (final), Kawase türevi (önizleme). Hepsi doğrusal ışıkta |
| **Alan derinliği** | Derinlik bilgisiyle bokeh; odak devirleri (T07 varyantı, T31) |
| **Renk derecelendirme** | Proje LUT'u (fotoğraf ve videolar arasında renk birliği için), kontrast ve doygunluk ayarları |
| **Vinyet, ışık sızıntısı** | Kısıtlı ve gerekçeli kullanım |

### 8.1 Işık, malzeme ve kamera (planlı)

Bugünkü grafikte ışık efektlerle taklit ediliyor: shader, parlama, ışık sızıntısı. Emsallerdeki etkileyici ışık ise ışığın kendisinden geliyor: kaynağı belli olan, malzemeye çarpan, gölge düşüren ve vurguları yumuşakça yuvarlanan ışık. Bunun için planlanan katman (yol haritası §3, P6–P9):

- **Işık belgede birinci sınıf:**
  - Işık kaynakları (alan, nokta, spot, yönlü, ortam) niyet belgesinin varlıklarıdır.
  - Konumları ve şiddetleri çözücüyle canlandırılır.
  - Her ışık dünya içinden bir kaynağa bağlanır (FELSEFE ilke 5).
- **Malzemeler:**
  - Türler: mat, cam, metal, ışık yayan.
  - Vektörden ve metinden türetilen işaretli uzaklık alanı (SDF) normalleri, 2.5D katmanların ışığı almasını sağlar: yumuşak gölge, temas gölgesi, speküler vurgu, kenar ışığı, ışık süpürmesi.
- **SDR'da da filmik ton eşleme:**
  - Sahne-doğrusal değerler 1,0'ı aştığında vurgular kırpılmaz, yumuşakça yuvarlanır.
  - Parlama ve halation bu enerjiden türetilir; bağımsız bir "glow" efekti değildir.
- **Fiziksel kamera:** Odak uzaklığı, diyafram (bokeh biçimi) ve deklanşör açısı (hareket bulanıklığı) birimlerle tanımlanır.
- **Gerçek 3D:**
  - glTF varlıklar ve PBR malzemeler.
  - HDRI ile görüntü tabanlı ışık.
  - `final` profilde tohumlu yol izleme (path tracing).
- **Ölçülmüş görünüm:**
  - Emsallerin ışığı ve dokusu ölçülür: parlaklık dağılımı, vurgu yuvarlanması, gren boyu ve şiddeti, renk sıcaklığı.
  - Ölçümler görünüm token'larına dönüşür; eleştirmenler bu değerlere karşı ölçer.

Kararlar ilgili adımlarda ADR ile verilir. Şartnameye ışık ve malzeme eklemek yeni bir şema sürümüdür.

---

## 9. Kalite profilleri

| Profil | Ne için | Çözünürlük | Süper örnekleme | Hareket bulanıklığı | Tampon |
|---|---|---|---|---|---|
| `draft` | Canlı önizleme, ileri-geri sarma | Ekran / 0,5× | Yok | Hız vektörü yaklaşımı | f16 |
| `review` | İnceleme, yorum, paylaşım bağlantısı | Hedef | Seçici 2× | Uyarlamalı, ≤8 örnek | f16 |
| `final` | Teslim | Hedef (≤4K) | Seçici 4× | Uyarlamalı, ≤32 örnek | f32 |
| `master` | Arşiv, broadcast, sonradan işleme | 4K–8K, HDR (S2) | Seçici 4–8× | Uyarlamalı, ≤64 örnek | f32 |

Profiller aynı belgeden aynı görüntüyü üretir; aralarındaki fark yalnızca kalite ve maliyettir. `review` ile `final` arasında kompozisyon ya da zamanlama farkı olmaz. **Bugün** `final`'in süper örneklemesi seçici 4×4'tür ([ADR 0069](adr/0069-dither-ve-super-ornekleme.md), [ADR 0077](adr/0077-vello-sizintisi-fine-alani-solda-tam-bir.md)). Obtüratör belge onu taşıyana kadar kapalıdır ([ADR 0070](adr/0070-hareket-bulanikligi.md)).

---

## 10. Çıktılar ve çoklu teslimat

### 10.1 Formatlar

| Tür | Formatlar | Not |
|---|---|---|
| **Web / sosyal** | H.264 High (8-bit), HEVC Main10, AV1 | Platform ön ayarları: bit hızı, ses, kapak karesi |
| **Profesyonel** | ProRes 422 HQ, ProRes 4444 (alfa), ProRes 4444 XQ | macOS'ta sistem kodlayıcısı. R0: H.264 ve ProRes 422 HQ, FFmpeg süreciyle ([ADR 0040](adr/0040-video-kodlama-ffmpeg-sureci.md)) |
| **Alfa kanallı** | ProRes 4444, WebM (VP9 alfa), PNG dizisi | Başka bir kurgu yazılımında üstüne bindirmek için |
| **Görüntü dizisi** | PNG 16-bit, OpenEXR (half/float) | Kompozit ve renk düzeltme için |
| **Hareketli görsel** | GIF, APNG, animasyonlu WebP | Palet ve dither optimizasyonu |
| **Durağan** | Poster karesi, küçük resim, kontak föyü, PNG/JPEG | Otomatik önerilen poster karesi |
| **Ses** | Miks (WAV 48 kHz / 24-bit), **stem'ler** (müzik, SFX, seslendirme ayrı) | Loudness profiline göre |
| **Altyazı** | SRT, WebVTT | Zorunlu çıktı |
| **Katmanlı teslimat** (S2) | Katman/pass dışa aktarımı (ör. yalnız metin, yalnız arka plan, alfa matte) | Sonradan işleme için |
| **Kurgu yazılımına devir** (S2) | OpenTimelineIO / FCPXML: çekim klipleri + zaman çizelgesi | Premiere, Resolve, Final Cut |
| **Canlı** (S2) | Web bileşeni; Lottie (yalnız Lottie-güvenli primitifler) | |

> ⚠️ **Lisans notu:** ProRes, H.264 ve HEVC kodlamasının ticari bir serviste (özellikle bulut çiftliğinde, yazılım kodlayıcılarla) lisans ve patent yükümlülükleri olabilir. macOS'ta sistem kodlayıcılarını kullanmak ve bulutta AV1'i tercih etmek bu riski azaltır. Ürün yayımlanmadan önce hukuki olarak doğrulanmalı.

### 10.2 Çoklu teslimat işleri
Tek bir dışa aktarım işi birçok çıktı üretebilir. Örnek "sosyal paket": 16:9 + 9:16 + 1:1, her biri H.264 + altyazı + kapak.
- Aynı en-boy oranındaki çıktılar **aynı kareleri** paylaşır, yalnızca kodlama farklıdır.
- Farklı en-boy oranları ayrı bir **yeniden çözümdür** (varyasyon motoru). Değişmeyen düğümler önbellekten gelir.

---

## 11. Dağıtık render ve yerel render

- **Yerel render:** Kullanıcının Mac'inde Metal ile. Öneri: yerel render kredi harcamasın, çünkü maliyeti kullanıcının donanımı karşılıyor; yapay zekâ adımları her zaman kredili kalır.
- **Bulut çiftliği:** Linux + GPU (Vulkan), sürücü ve motor sürümü sabitlenmiş. Hızlı teslim, yüksek çözünürlük, `master` profili ve paralel türevler için.
- **Bölme:** İş önce **çekimlere** bölünür (çekim sözleşmeleri sayesinde bağımsızdır), sonra kare aralıklarına. Her parça kapalı GOP'lu segmentler olarak kodlanır ve dikişsiz birleştirilir. Ses ayrı render edilip en sonda multiplekslenir.
- **Deterministik tohumlar:** Gren ve prosedürel içerik kare numarasıyla tohumlanır. Hangi makinede render edilirse edilsin aynı kare aynı sonucu verir (aynı arka uç içinde).
- **Doğrulama:** Birleştirmeden sonra kare hash'leri, kare sayısı ve kodlama sonrası kalite kontrolü (§12) çalışır.

---

## 12. Kalite kapıları

Her final render bu kapılardan geçer. Geçemeyen çıktı teslim edilmez; sistem nedenini ve çözüm önerisini raporlar.

| Kapı | Ölçüm | Eşik |
|---|---|---|
| **Kenar doğruluğu** | Altın karelerde, yüksek örneklemli CPU referans render'ına karşı ortalama ve en büyük hata, doğrusal ışıkta ([ADR 0055](adr/0055-cpu-referansi-ve-kenar-dogrulugu.md)) | En büyük ≤ 1/255, ortalama ≤ 0,5/255: 8 bit kapsamanın sınırı (öneri) |
| **Kılcal titreme** | Hareket halindeki metinde kareler arası parlaklık varyansı: yatay kayan metinde bir satırın toplam ışığının değişimi ([ADR 0057](adr/0057-kalite-kapilari-ilk-set.md)) | ≤ 0,1 parlaklık × px (öneri) |
| **Bantlaşma** | Kodlama **sonrası** gradyan bölgelerinde basamak tespiti ([ADR 0057](adr/0057-kalite-kapilari-ilk-set.md)); test düz rampayı ve iki açık çubuğun kestiği rampayı ister ([ADR 0078](adr/0078-kenarli-gradyan-x264-qpmax.md)) | Sıfır görünür bant: en az 8 px'lik iki plato arasında bir 8 bit kodluk basamak, kaynak orada her pikselde değişirken (ev kuralı) |
| **Marka rengi** | Marka renk kartı, SDR çıktıda | ΔE2000 < 0,5 (öneri) |
| **Renk etiketleri** | Çıktı dosyasında birincil renkler, aktarım, matris, aralık | Eksiksiz ve doğru |
| **Flaş** | Herhangi bir saniyedeki flaş sayısı | ≤ 3 (WCAG 2.3.1) |
| **Kare temposu** | Tekrarlanan ya da atlanan kare | Sıfır (bilinçli tasarım hariç) |
| **Siyah / boş kare** | Beklenmeyen boş kare | Sıfır |
| **Ses-görüntü** | Multipleks sonrası senkron | Ses en fazla 20 ms önde, 60 ms geride |
| **Loudness** | AAC kodlamasından sonra | Seçilen profil ±1 LU; true peak ≤ −1,0 dBTP |
| **Determinizm** | Aynı arka uçta üç bağımsız render'ın kare hash'leri ([ADR 0050](adr/0050-kare-hashi-ve-hash-raporu.md)) | Bit-bit aynı |
| **Çözülebilirlik** | Çıktının bağımsız bir çözücüyle baştan sona çözülmesi | Hatasız |

R0'ın seti (ses-görüntü ve loudness dışında) otomatik koşar ([ADR 0057](adr/0057-kalite-kapilari-ilk-set.md)): final videonun kapıları `atelier_engine::gate::final_video`'da, her final render'da; kenar doğruluğu ve kılcal titreme render'ı yargıladığı için altın karelerde ([ADR 0056](adr/0056-altin-kareler.md)).

---

## 13. Performans hedefleri (taslak)

- `draft` profilinde tipik bir ürün sahnesi (yüzlerce katman, gren, bulanıklık) için **4K'da 60 fps** ileri-geri sarma
- Bir düzenlemeden sonra değişen karelerin `review` kalitesinde yeniden render'ı: saniyeler
- `final` profilinde 60 saniyelik bir 4K film: bulut çiftliğinde dakikalar mertebesi (paralel çekimler)
- GPU bellek yönetimi: büyük varlıklar için akışlı yükleme, düğüm önbelleği için en uzun süre kullanılmayanı atma

---

## 14. Aşamalama

| Aşama | İçerik |
|---|---|
| **R0** | Başsız render: vektör, metin, görüntü, kompozit, doğrusal float, `final` profili, H.264/ProRes çıktı, hash raporu, kalite kapılarının ilk seti |
| **R1** | Hareket bulanıklığı, uyarlamalı süper örnekleme, gren ve dither, shader düğümü, renk yönetimi ve etiketler, çoklu teslimat |
| **R1+** | Işık ve malzeme modeli, SDR'da filmik ton eşleme, fiziksel kamera (P7); gerçek 3D ve yol izleme (P8) |
| **R2** | Gerçek zamanlı önizleme (`draft`), proxy'ler, bulut çiftliği ve bölme |
| **R3** | HDR, `master` profili, katmanlı teslimat, OpenTimelineIO devri, web bileşeni, Lottie |
