# 0006 · ElevenLabs, "Image & Video" özellik lansmanı

> Kaynak: `source.mp4` (orijinal ad: `ElevenLabs-Image-Video.mp4`) · Format: `feature-launch` · Çıta: **B** (öneri, gerekçe §10'da)
> Teknik: 48,10 sn görüntü (1443 kare) / 48,18 sn ses · 3840×2160 · 30 fps · H.264 Main (yuv420p, ~6,5 Mb/s) + AAC-LC stereo 44,1 kHz 128 kb/s
> Yöntem: 4K kaynaktan 960×540 çalışma kopyası. Saniyede 1 kare kontak föyleri (6 föy, hepsine bakıldı), filmin tamamı için saniyede 10 kare föyler (20 föy, hepsine bakıldı), 9 kritik pencerede saniyede 30 kare (tam kare hızı), 15 anahtar anda 4K'dan tek kare ve 4K kırpmalar. Sahne skoru (`gt(scene,0.12)`) ve 240×136 kare farkı eğrisi, piksel ölçümleri (yazı sınır kutusu, liste kayması, logo genişliği), 8×8 renk örnekleri, yüksek geçirgen gren ölçümü (0001 de aynı yöntemle ölçüldü). Ses: mono 8 kHz 50 ms RMS, 10 ms spektral akıyla tempo ve vuruş ızgarası, rastgele faz tabanına karşı senkron testi, orta/yan analizi, bant payları, EBU R128 (karşılaştırma için 0001 de ölçüldü).
> Not: **Ölçüldü** etiketli bilgiler veriden geliyor. **Çıkarım** etiketli bilgiler karelere bakılarak yapılmış tahminler. 10 fps föylerden okunan zamanların hata payı ±50 ms. Kesmeler ve anlık değişimler kare hassasiyetinde (±33 ms). Piksel ölçüleri aksi belirtilmedikçe 960×540 çalışma kopyasında.

Bu dosya, `references/` kütüphanesindeki standart kırılım formatını izler (bkz. `references/README.md`, örnek: 0001).

---

## 1. Tek cümlede

Logonun "II" işareti bir karet gibi özelliğin adını yazar. Ardından tek bir nesne, yalnızca bir sert kesmeyle, 48 saniye boyunca biçim değiştirerek yolculuk eder: kelime → model listesi → küre → Venn → arayüz kartı → galeri → düğme → istem → görsel → klip. Hiç slogan yok. Zanaatın gücü süreklilikte ve tasarım aracı diyagramlarında. Zayıf yanları metin doğruluğu ve ses ile kurgu arasındaki bağ.

## 2. Çekim listesi

| # | Zaman (sn) | Ne oluyor | Teknik |
|---|---|---|---|
| 1 | 0,00–0,73 | Açık gri zemin, ilk karede "II" hazır duruyor. İki çubuk sola kayarken arkalarında "ElevenLabs" sağdan sola açılıyor, grup sürekli ortada kalıyor. **Ölçüldü:** genişlik 30 → 366 px, %10–90 arası 0,18–0,49 sn, en yüksek hız 0,30–0,33 sn | **Logo-karet açılışı** |
| 2 | 0,73–1,07 | Logo kilitli, 366 → 364 px'e çok yavaş küçülüyor | — |
| 3 | 1,07–2,47 | Çubuklar sağa ilerleyip logoyu "yiyor", arkalarında bırakılan "Image & Video" önce gri geliyor, sonra siyaha oturuyor. Kelimeler geniş aralıkla gelip 2,13'te sıkışıyor. Karet önce tek çubuğa, sonra kıl çizgiye inceliyor ve 2,47'de kayboluyor. **Ölçüldü:** başlığın genişliği 364 px, logonunki 366 px | Logo-karet takası, griden mürekkebe oturma, kelime aralığı sıkışması, **genişlik kilidi** |
| 4 | 2,47–3,10 | "Image & Video" tek başına duruyor. Müzik filmin en derin çukurunda (−42,3 dB, 3,00) | Nefes |
| 5 | 3,10–3,53 | Başlık bölünüyor: "Image &" yukarı kalkıp siliniyor, "Video" aşağı düşüp beliren seçim çizgisinin üstüne oturuyor (solda ▸). "Video" yerini "Kling 2.5"e bırakıyor | **Köprü kelime** |
| 6 | 3,53–8,37 | 11 modellik liste slot makinesi gibi dönüyor ve üç kez duruyor: Veo 3.1 (~4,13), Sora 2 Pro (~5,60), Seedance 1 Pro (~6,67). Seçili ad sağa yaslı ve siyah, liste sola yaslı, gri ve kenarlara doğru soluk | **Slot makinesi seçici** |
| 7 | 8,37–8,80 | "Pro"dan başlayan mor-pembe gradyan adın tamamına yayılıyor, liste sönüyor | Akan gradyan dolgu |
| 8 | **8,80** (anlık) | Gradyanlı metin, aynı paletteki grenli bir küreye dönüşüyor | Renk köprüsü kesmesi |
| 9 | **9,57** (anlık)–11,40 | Küre ikiye bölünüyor (kesişim zemin renginde), **10,40**'ta mavi üçüncü daire geliyor. Toplamsal karışımla merkez beyazlıyor, daireler dönüyor. Zemin griden pastel gradyana ısınıyor | **Toplamsal Venn** |
| 10 | 11,40–12,40 | Daireler merkeze çöküyor → beyaz nokta (11,77) → squircle (12,07–12,20) → içinden galeri görünen beyaz kart. Zemin pembeden kırmızıya geçiyor | Morf zinciri, ana bölüm vuruşu (12,35–12,40) |
| 11 | 12,40–13,90 | "Image Generator" arayüzü bulanık kırmızı ışık zemininde. Kamera itişiyle kadrajı dolduruyor | Kamera itişi, zemin renk devri |
| 12 | 13,90–14,40 | Arayüz kabuğu (kenar çubuğu, sekmeler) sönüyor, galeri serbest kalıp gri zeminde yüzüyor | **Kabuk soyma** |
| 13 | 14,40–16,50 | Galeri karoları birer birer başka varyantlara dönüşüyor. **Ölçüldü:** takaslar arası ortalama ~0,23 sn (6–8 kare) | Ritim ızgarası |
| 14 | 16,50–17,20 | Galeri yatayda sıkışıp bir hapın içine giriyor. Hap, görsel/video segmentli düğmeye dönüşüyor | Panel → düğme çöküşü |
| 15 | 17,20–18,50 | Düğme. **Ölçüldü:** 18,20–18,33'te seçim vurgusu görselden videoya kayıyor | Arayüz durum değişimi (imleçsiz) |
| 16 | 18,50–18,90 | Düğme küçülüp istem çubuğunun sol alt çipine iniyor. Çizgi ve seçenek çipleri beliriyor (Veo 3 · 16:9 · 2 · 1080p) | Köprü eleman |
| 17 | 18,90–20,27 | "Describe your video" ~24 karakter/sn hızla yazılıyor, ardından 0,1 sn aralıklarla "..." bekleme | Düz yazım |
| 18 | **20,267** (sert kesme)–21,10 | Kırmızı stüdyoda kameraya yürüyen model: üretilen kahraman video | Filmin tek sert kesmesi |
| 19 | 21,10–24,50 | Klip küçülüp ikileniyor: sol üstte ilk kare, sağ altta son kare. Dış köşeleri ince çizgiler bağlıyor. Ortada kırmızı bir ara kare ve yarı saydam "soğan kabuğu" kopyaları var. Gri ve kırmızı varyantlar arasında geçiş | **Ara kare tüpü** |
| 20 | 24,50–25,50 | Kareler dağılıyor. Ortadaki kare, kesik çizgili perspektif "tuval kutusu" içinde küçük ve pikselli bir görsele dönüşüyor (etiket "360x360px") | **Çözünürlük açılışı** |
| 21 | 25,50–27,00 | Görsel tuvali dolduruyor (en hızlı an 25,77–25,80). **Ölçüldü:** etiket canlı sayıyor (360x360 → 764x547 → … → 1920x1080, 26,13), sonra 1920x1074'e kayıyor. Mozaik blokları ~26,9'a kadar kademeli inceliyor | Canlı ölçü etiketi |
| 22 | 27,00–29,00 | Görselin etrafında detay penceresi açılıyor: istem metni, "25 mins ago", "Use as Reference / Upscale Image / Recreate / **Create Video**". Arkada bulanık sayfa | Bağlam sarmalama, derinlik bulanıklığı |
| 23 | 29,00–30,00 | Görsel pencereden kalkıyor, pencere kayarak çıkıyor | Eleman kaldırma |
| 24 | 30,15–31,30 | Kırmızı kartın arkasından altın ve mavi varyantlar çapraz doğuyor | Varyant yelpazesi |
| 25 | 31,30–32,60 | Studio 3.0 editörü sağdan giriyor. Üç kart küçülüp zaman çizelgesi kliplerine oturuyor, kamera çizelgeye itiyor, zemin kırmızılaşıyor | Kart → klip köprüsü |
| 26 | 32,60–37,10 | Klipler film şeridine uzuyor. Ses izleri kuruluyor: Voice Over 1/2, Cinematic Whoosh, Amber Soundscape (soldan sağa büyüyerek) | Kademeli inşa |
| 27 | 37,10–38,10 | Çizelge hızla sola kayıyor, editör kadrajdan çıkıyor | Yatay savurma |
| 28 | 38,10–41,67 | Kılavuz çizgili ızgarada tek görsel. **Ölçüldü:** 38,67'den 41,67'ye kadar tam **10 karede bir (0,333 sn)** değişiyor. Görseller kare kare büyüyor (360x360 → tam kadraj 16:9). 40,7'den itibaren bulanıklaşıyorlar ve üstlerine beyaz "Image & Video" yazılıyor (40,8–41,0) | **Format merdiveni montajı** |
| 29 | 41,75–42,60 | "II" kareti sağdan gelip "Image & Video"yu siliyor, arkasında "ElevenLabs"i bırakıyor. Görsel aynı kenarla siliniyor | Kitap ayracı (açılışın tersi) |
| 30 | 42,60–48,10 | Logo kilitli. 44,0–44,4 arasında "elevenlabs.io/image-video" beliriyor. **Ölçüldü:** logo 42,7–47,3 arasında 370 → 340 px küçülüyor (−%8). Siyaha geçiş yok, film logo karesinde bitiyor | Kapanış kartı |

**Ölçüldü:**
- Sahne skoru 0,12 eşiğinde yalnızca bir sert kesme var: **20,267** (skor 0,364). Diğer eşik aşımları 40,00–41,67 arasındaki görsel takasları.
- Anlık durum değişimleri 8,800 · 9,567 · 10,400 sn'de. 25,767–25,800'de, büyümenin ortasında iki karelik bir sıçrama var (**çıkarım:** mozaik basamağı).
- Izgara montajında takaslar 38,667 · 39,000 · 39,333 · … · 41,667 sn'de, yani tam 10 kare aralıklı.
- Slot dönüşlerinin başlangıçları 3,53 · 4,77 · 6,00 sn'de (1,23 sn aralıklı).
- Kahraman klipleri (20,3–30,0) 24 fps kaynak gibi davranıyor: 30 fps zaman çizelgesinde her 5. kare tekrar ediyor (20,4 · 23,2 · 26,0 pencerelerinde kare farkı 2–4 iken her beşinci farkta 0,2–0,8).

## 3. Görsel dil

- **Zemin:** Nötr açık gri (**ölçüldü:** `#E7E7E7`, açılış ve kapanışta aynı). 4K'da yüksek geçirgen sapması 0,00, yani tamamen düz ve dijital. 0001'deki sıcak kâğıt beyazı (`#F5F3F1`) burada yok, desen de yok.
- **Mürekkep:** Saf siyah (**ölçüldü:** logo çubuğunun içi `#000000`). Liste ve ikincil bilgiler gri.
- **Üç renk alanı ailesi (ölçüldü):**
  - Grenli küre: mor-pembe-mercan (`#BA80BB`, `#D187B3`). 0001'in magenta örneğiyle (`#B67E94`) aynı aile.
  - Venn üçlüsü: mavi `#6BB1D1`, amber `#D19056`, pembe `#E29AC1`, mercan kenar `#C15434`. Arkasında pastel zemin (`#DCBEC0`, `#B5C1D3`, `#E9BED3`).
  - Kırmızı ışık zemini: UI arkasında `#AE4C47` → köşede `#620E0C`, zaman çizelgesinde `#80231F`. Kahraman görseldeki kırmızı (`#851C17`) ve varyantlar (altın `#B48532`, mavi `#346098`) aynı sıcak-soğuk aileden.
- **Gren (ölçüldü, 1080p, 96 px yama, 7×7 kutu yüksek geçirgen sapması):**
  - Küre 1,44–1,68, Venn daireleri 0,71–1,37. Aynı yöntemle 0001 gradyanları 0,41–2,72 (çoğu 0,47–1,22). Yani küre ve Venn 0001 ile aynı dokuda.
  - **Ama tam ekran alanlar grensiz:** pastel zemin 0,00–0,05, kırmızı zemin 0,36–0,49.
- **Tipografi:** Logoyla aynı neo-grotesk tek aile. Başlık kalın, siyah, tek satır, ortada. Seçili model adı kalın siyah, liste normal ağırlıkta gri. Boyut etiketleri ("1920x1080px") küçük ve gri sans. 0001'deki monospace mikro etiketler bu videoda yok.
- **Logo ölçüsü (ölçüldü, 1080p):** Yazı yüksekliği (sınır kutusu) 95 px (kadraj yüksekliğinin %8,8'i), genişlik 731 px (%38). 0001'de aynı ölçü 56 px, yani logo burada ~1,7 kat büyük.
- **Arayüz:** ElevenLabs Creative Platform'un "Image Generator" sayfası, detay penceresi ve Studio 3.0 editörü. 4K'da metinler keskin (**çıkarım:** vektör olarak yeniden kurulmuş ya da yüksek çözünürlükte yakalanmış). Gerçek mikro metin var: tam istem cümlesi, "25 mins ago", "Topaz Upscale" çipi.
- **Görüntüler:** Hepsi ürün çıktısı gibi duruyor (kaplan, samuray, vitray, koşucu, kurbağa…). Kahraman serisi tek bir modelin kırmızı, altın ve mavi varyantlarından oluşuyor. Gerçek insan fotoğrafı yok.
- **Çok hafif ortam şekli (ölçüldü):** Kapanışta (43,4–47,0) sol üstte ≤3 kod değerlik yumuşak bir gölge dolaşıyor. **Çıkarım:** ortam ışığı. Pratikte algılanmaz.

## 4. Hareket dili

- **Tek nesne, tek yolculuk:** Film boyunca tek sert kesme var (20,267). O da "istem → sonuç" anını işaretliyor. Geri kalan her şey morf ya da köprü elemanla bağlanıyor: logo → başlık → liste satırı → gradyanlı metin → küre → Venn → beyaz nokta → squircle → UI kartı → galeri → hap → düğme → istem çipi | kahraman → ilk/son kare → tuval → pencere → varyant → klip → ızgara → başlık → logo. Karşılaştırma için 0001'de 67 sn'de 9 sert kesme vardı.
- **Easing (ölçüldü, taşma yok):**
  - Logo açılışı asimetrik bir S-eğrisi: ~0,32 sn hızlanma, ~0,4 sn uzun yavaşlama kuyruğu.
  - Slot dönüşlerinde ~0,4 sn yumuşak hızlanma (kare başına 1 → 19 px), ardından üstel oturma (8 → 6 → 5 → 4 → 3 → 3 → 2 → 2 → 1 px/kare, kare başına ~0,8 oran, yani τ ≈ 0,15 sn).
  - Upscale büyümesinin orta kısmı doğrusala yakın (etiket biriminde, 1920 genişlik ölçeğinde ~93 px/kare), son ~0,3 sn ease-out.
  - Ölçtüğüm hiçbir harekette taşma ya da geri sekme yok.
- **Kamera:** 2D düzlemde itiş (12,4–14,0 ve 31,5–33,0), kayma ve ölçek. Derinlik yalnızca bulanık arka sayfayla (27–29) ve ara kare tüpündeki perspektif çizgileriyle ima ediliyor. 0001'deki parallax ve derinlik yığını burada neredeyse yok.
- **Tek odak:** Her an tek bir okunacak şey var. Model listesi gri ve kenarlara doğru soluk. Bulanık arka sayfa ve bulanıklaşan montaj görselleri öndeki tek öğeye yer açıyor.
- **Yoğunluk eğrisi (ölçüldü, hareket enerjisi):**
  - 0–12,3: tipografik ve soyut.
  - 12,3–32,6: ürün akışı, sürekli hareket.
  - **33,0–37,0: filmin en durgun dört saniyesi** (kare farkı 0,1–0,6).
  - 37,1–42,6: savurma ve hızlı montaj.
  - 42,6–48,1: logo.
- **Kadanslar kare sayısıyla kurulmuş (ölçüldü):** Slot dönüşleri 1,23 sn, galeri takasları ~0,23 sn, ızgara takasları tam 10 kare (0,333 sn) aralıklı. Izgara takasları müziğe kilitli değil (§5).
- **Kitap ayracı:** Açılıştaki karet takası kapanışta aynalanıyor. 0001'deki "kenardan çöküş → II" ayracıyla aynı fikir, farklı mekanik.
- **Yavaş logo geri çekilmesi (ölçüldü):** Hem açılışta (366 → 364 px) hem kapanışta (370 → 340 px, 4,6 sn) logo kilitlendikten sonra çok yavaş küçülmeye devam ediyor. Logo hiçbir zaman tamamen donmuyor.

## 5. Ses: ölçümler

- **Ölçüldü, genel:**
  - Ses 0,35 sn'de giriyor (0,40'ta −13,4 dB). Logo açılışının en yüksek hızından 70–100 ms sonra.
  - Final sönümüne kadar kesintisiz müzik var. 42,5'ten itibaren söner, 47,95'te dijital sessizlik başlıyor. Görüntü siyaha geçmiyor.
  - **EBU R128:** −15,2 LUFS entegre, LRA 3,7 LU, true peak 0,0 dBFS (sol kanalda örnek tepe +0,03 dBFS). Karşılaştırma için 0001: −11,7 LUFS, LRA 4,1 LU, true peak +0,3 dBFS. İkisi de sıcak ve yoğun sıkıştırılmış master.
  - **Karakter:** Bas ağırlıklı (3,2–41,5 arası enerjinin %68,7'si 120 Hz'in altında, %1,5'i 6 kHz'in üstünde) ve neredeyse mono (L/R korelasyonu 0,94–0,97, yan kanal ortanın 16–20 dB altında).
- **Ölçüldü, yapı:**

  | Bölüm | Zaman (sn) | Orta kanal medyanı | 1 sn içi dalgalanma (std) |
  |---|---|---|---|
  | Logo açılışı | 0,40–2,40 | −18,6 dB | 3,0 dB |
  | Nefes | 2,45–3,10 | −27…−42 dB | — |
  | Liste / Venn | 3,15–12,30 | −19,5 dB | 3,7 dB |
  | **Ana bölüm** (12,35'te kat atlıyor) | 12,30–38,00 | −15,2…−15,6 dB | 2,0–2,1 dB |
  | Izgara montajı | 38,00–41,55 | −14,9 dB | 1,5 dB |
  | Nefes | 41,55–41,95 | −25,8…−35,2 dB | — |
  | Sönüm | 42,0–47,95 | −20 → −80 dB | — |

- **Ölçüldü, tempo:** ~**123,7 BPM** (vuruş periyodu 0,4851 sn, faz 0,237 sn; 0,4–42 sn arası spektral akı otokorelasyonu). Dört ayrı pencerede (0–12, 12–25, 25–38, 30–42) aynı periyot çıkıyor. Güçlü onsetlerin %41'i vuruşa ±40 ms içinde (rastgele beklenti %16), %67'si yarım vuruşa (rastgele %33). Yani nabzı net, sekizlik dokulu bir yatak. 0001'e aynı yöntem uygulandığında belirgin bir nabız çıkmadı (otokorelasyon tepeleri 0,15–0,19, burada 0,47).
- **Ölçüldü, "nefes → vuruş":** 21 görsel olay için, olaydan önceki 1 sn'deki en düşük seviye, önceki 2 sn medyanına göre derinlik, ±300 ms içindeki en büyük 50 ms yükseliş ve en yakın vuruşa uzaklık ölçüldü. Belirgin olanlar ve karşılaştırma için zayıflar:

  | Olay | Zaman (sn) | Önceki 1 sn'deki çukur | Derinlik | En büyük 50 ms yükseliş (olaya uzaklık) | En yakın vuruş |
  |---|---|---|---|---|---|
  | Başlık bölünür → liste | 3,10 | −42,3 dB (3,00) | **−23,4 dB** | +17,3 dB (+50 ms) | −48 ms |
  | Metin → küre | 8,80 | −29,1 dB (7,85) | −6,2 dB | +13,5 dB (+50 ms) | −169 ms |
  | Squircle → UI kartı (ana bölüm) | 12,27 | −34,1 dB (11,25); 12,25–12,35 arası −28,6/−32,3 | **−16,2 dB** | +12,8 dB (+80 ms), ardından bölüm seviyesi ~4 dB yukarıda kalıyor | −94 ms |
  | Düğme → istem çubuğu | 18,87 | −26,2 dB (18,55) | −11,6 dB | +6,3 dB (−170 ms) | +199 ms |
  | **Sert kesme → kahraman** | 20,267 | −24,4 dB (19,75) | −8,0 dB | +3,0 dB (−117 ms) | +141 ms |
  | Çözünürlük sıçraması | 25,767 | −17,3 dB | −1,4 dB | +5,3 dB (+183 ms) | −180 ms |
  | Görsel UI'dan kalkar | 29,83 | −21,2 dB | −5,2 dB | +4,8 dB (−280 ms) | +2 ms |
  | Çizelge çıkar → ızgara | 38,07 | −23,5 dB (37,85) | −7,8 dB | +7,2 dB (−70 ms) | −5 ms |
  | Kapanış silmesi → logo | 42,00 | −35,2 dB (41,90) | **−19,6 dB** | +12,2 dB (**0 ms**) | +44 ms |

- **Özet (ölçüldü):**
  - Gerçek bir nefes → vuruş (≥15 dB çukur, ardından ≤80 ms içinde ≥12 dB yükseliş) yalnızca üç yapısal anda var: başlığın listeye bölündüğü an, ana bölümün girişi (UI kartı) ve kapanış. 18,87 orta şiddette. Geri kalan 17 olayın çoğu 1–8 dB'lik sığ çukurlara oturuyor. 0001'de büyük kesmelerin altısında da 10–20 dB'lik çukur vardı.
  - Filmin **tek sert kesmesi (20,267) sesle işaretlenmemiş:** ±300 ms içindeki en büyük yükseliş +3,0 dB ve kesme vuruştan 141 ms kayık.
  - 21 olaydan 7'si vuruşa ±50 ms içinde düşüyor (%33). Rastgele beklenti %21, rastgele faz tabanına karşı p ≈ 0,11. **Anlamlı değil.** Olayların vuruşa medyan uzaklığı 103 ms, rastgele beklenti 121 ms.
  - **Galeri takasları** (14,68–16,48, 9 takas) vuruşa kilitli değil (Rayleigh p = 0,82). Yarım vuruşa ortalama +110 ms faz ile zayıf bir kilit var (R = 0,59, p ≈ 0,04). Sonuç sınırda.
  - **Izgara takasları** (10 kare aralık) müzikten kayıyor: yalnızca her üçüncüsü (39,00 · 40,00 · 41,00) vuruşa ±45 ms içinde düşüyor, diğerleri ±107–197 ms uzakta. Üç takas iki vuruşa denk geliyor (0,970 sn'ye karşı 1,000 sn), bu yüzden takaslar müziğe göre saniyede ~30 ms kayıyor.
  - **Zanaat imzası (ölçüldü):** Özellik adı ("Image & Video") ekranda iki kez tek başına duruyor ve iki seferde de müziğin en derin iki çukurunun içinde okunuyor (2,47–3,10: −42,3 dB; 41,55–41,95: −35,2 dB). Ardından gelen dönüşüm vuruşa oturuyor.
- **Çıkarım:** Seslendirme (VO) yok. 1 sn içi dalgalanma 1,5–3,7 dB, yani müzik profili (konuşmada 6–9 dB beklenir, bkz. 0003). Merkezde konuşma imzası yok. Dinleyerek doğrulayamıyorum.
- **Doğrulanmadı:** UI efekt sesleri. Düğme değişiminde (18,27) 50 ms'de +1,6 dB'den büyük bir tepe yok, yazım sırasında (18,9–19,7) tıklama deseni görülmüyor. Ama 50 ms çözünürlük ve yoğun müzik bunu dışlamaya yetmiyor. İnsan kulağıyla kontrol edilmeli.

## 6. Anlatı yapısı

1. **Kimlik:** "II" yazıyor: ElevenLabs → Image & Video (0–3,1).
2. **Seçenek:** Bütün modeller tek yerde (slot: Veo, Sora, Seedance…) (3,1–8,8).
3. **Birleşim (çıkarım):** Küre → üç daireli Venn → beyaz. Anlamı etiketlenmemiş; "modeller/ortamlar bir araya geliyor" okuması muhtemel (8,8–12,3).
4. **Ürün:** Image Generator, canlı galeri (12,3–17,0).
5. **Mod:** Görsel → video düğmesi (17,0–18,9).
6. **İstem:** "Describe your video..." (18,9–20,27).
7. **Sonuç:** Tek sert kesme, kahraman video (20,27–21,1).
8. **Yetenekler:** İlk/son kare (21,1–24,5) → upscale (24,5–27,0) → detay penceresi ve "Create Video" (27,0–29,8) → varyantlar (30,2–31,3).
9. **Marka çapası:** Studio zaman çizelgesi ve ses izleri. Görsel özellik markanın ses mirasına bağlanıyor (31,3–38,1).
10. **Ölçek/çeşitlilik:** Format merdiveni ve özellik adı (38,1–41,7).
11. **Kitap ayracı ve logo + URL** (41,7–48,1).

Ekranda okunması beklenen metin: özellik adı (iki kez), istem cümlesi ve URL. Slogan cümlesi **sıfır**. Model adları ve arayüz mikro metni doku işlevi görüyor.

## 7. Zanaat imzaları

İlk bakışta fark edilmeyen ama filmi "premium" yapan detaylar:

- Özellik adının logonun genişliğine kilitlenmesi (**ölçüldü:** 364 ve 366 px, fark %0,5)
- "II"nin hem yazan hem silen bir karet olması. Kaybolurken önce tek çubuğa, sonra kıl çizgiye inceliyor (2,30–2,47)
- Karetin bıraktığı kelimelerin griden siyaha oturması ve aralıklarının kapanması
- Slot listesinde seçili adın sağa yaslanıp siyahlaşması, gri listenin kenarlara doğru solması
- Seçilen modelin adının gradyanla dolup aynı paletteki küreye dönüşmesi
- Venn'in toplamsal karışımla merkezde beyaz üretmesi ve o beyaz noktanın UI kartının beyazı olması (**çıkarım:** "renkler birleşir → ürün olur")
- Arayüz elemanlarının birbirine "inmesi": galeri → hap → düğme → istem çipi
- Canlı ölçü etiketi (764x547 … 1920x1080) ve kesik çizgili tuval kutusu: tasarım aracı dili
- Ara kare tüpündeki soğan kabuğu kopyaları: interpolasyonu bir diyagramla anlatmak
- Varyant kartlarının zaman çizelgesi kliplerine dönüşmesi, kliplerin kendi renklerini film şeridinde koruması
- Studio'daki ses izleri (Voice Over, Cinematic Whoosh, Amber Soundscape): yeni özelliği markanın asıl işine bağlıyor
- Özellik adının iki kez de müziğin en derin çukurunda okunması (§5)
- **Çıkarım:** Üçlü renk motifi. Venn'in mavi/amber/pembe üçlüsü, varyantların kırmızı/altın/mavi üçlüsünde ve zaman çizelgesinin mavi/altın/kırmızı kliplerinde tekrar ediyor

## 8. Teknik kataloğuna giden adaylar

Bu dosya yeni ID vermiyor. Her teknik `references/techniques.md`'deki T01–T62'den biriyle eşleştirildi ya da `YENİ` olarak işaretlendi.

| Teknik | Eşleşme | Nerede (sn) | Tanım / parametreler (taslak) |
|---|---|---|---|
| Logo-karet (açılış, takas, ters kapanış) | ≈ T50 (T01 ailesi) | 0–2,47 · 41,75–42,6 | Logonun iki çubuğu silme kenarı gibi hareket ediyor: önünde eski metni yiyor, arkasında yenisini bırakıyor, satır sonunda karet gibi bekleyip inceliyor. Parametreler: yön, hız eğrisi (ölçülen açılış 0,73 sn, %10–90 arası 0,31 sn, en yüksek hız sürenin ~%43'ünde), takas süresi (1,07–2,47), inceltme sırası (2 çubuk → 1 → kıl çizgi → yok, ~0,17 sn), grubun ortada kalması |
| Griden mürekkebe oturma | ≈ T05 | 1,77–2,13 · 40,8–41,0 | T05'in vurgu rengi yerine griyle çalışan hali. Kapanışta beyaz metin bulanık fotoğrafın üstüne yazılıyor |
| Kelime aralığı sıkışması | ≈ T26 | 1,77–2,13 | "Image  &  Video" geniş aralıkla gelip sıkışıyor. Ölçülen: sol kenar 362 → 297 px, ~0,4 sn |
| Logo genişliğine kilitli başlık | **YENİ** | 2,13–3,10 | **Tanım:** Özellik adının punto ve aralığı, wordmark ile aynı genişliği verecek şekilde ayarlanıyor. Logo ve başlık aynı "kutuyu" paylaşıyor. **Parametreler:** hedef genişlik = wordmark genişliği, tolerans ±%1 (ölçülen %0,5), hizalama (ortalı), aralığın ayarlanma sırası |
| Başlıktan liste satırına köprü kelime | ≈ T48 | 3,10–3,53 | Başlığın bir kelimesi listenin seçim satırına düşüp ilk öğeyle yer değiştiriyor. Parametreler: köprü kelime, düşüş mesafesi, değişim karesi |
| Slot makinesi seçici | **YENİ** (T13 ailesi) | 3,53–8,37 | **Tanım:** Dikey ad listesi döner ve seçim çizgisinde durur. Seçilen ad sağa yaslanıp siyahlaşıyor, liste solda gri kalıyor, uçlarda opaklık düşüyor. **Parametreler:** öğeler, durak sırası, dönüş başlangıç aralığı (ölçülen 1,23 sn), hızlanma (~0,4 sn, yumuşak), oturma (üstel, τ ≈ 0,15 sn), durak bekleme süreleri (ölçülen ~0,63 / 0,40 / 1,70 sn), uç solması. **Uyarı:** Kısa beklemede ad okunur kalsın (≥0,4 sn) |
| Akan gradyan dolgulu ad | ≈ T46 | 8,37–8,80 | Gradyan seçilen adın son kelimesinden başlayıp tamamına yayılıyor. Hangi kelimenin dolgu alacağının kuralı burada açık: "seçilen model" |
| Renk köprüsü kesmesi (metin → küre) | ≈ T48 | 8,80 | Gradyanlı metin tek karede aynı paletteki küreyle değişiyor. Parametreler: palet eşleşmesi, konum (ad sağda, küre ortada: konum köprüsü yok, yalnızca renk köprüsü) |
| Grenli gradyan küre | ≈ T04 | 8,8–9,57 | Ölçülen gren 1,44–1,68. T04 koşulunu sağlıyor |
| Toplamsal Venn | **YENİ** ⚠ | 9,57–11,77 | **Tanım:** Tek küre ikiye, sonra üçe bölünüyor. Daireler toplamsal (screen) karışımla örtüşüyor, merkez beyaza gidiyor ve grup dönüyor. **Parametreler:** daire sayısı ve renkleri, bölünme tipi (anlık, ölçülen 9,567 / 10,400), dönüş hızı, karışım modu, ince açık kontur, zemin sızması. **⚠ Uyarı:** Etiketsiz kullanıldığında anlamsız süs ve "AI parıltısı" klişesine yaklaşıyor. Yalnızca dairelerin neyi temsil ettiği yazıyla ya da sonraki sahneyle açıkça bağlanıyorsa kullanılır |
| Venn → nokta → squircle → UI kartı | ≈ T12 | 11,40–12,40 | Morf zinciri. Ölçülen: çöküş ~0,37 sn, nokta bekleme ~0,3 sn, squircle 0,13 sn, karta büyüme ~0,2 sn |
| Zemin renk devri | ≈ T19 (renk versiyonu) | 9,6–12,4 · 31,5–33,0 · 37,8–38,2 | Kutup değil renk sıcaklığı çevriliyor: gri → pastel → kırmızı → gri. Bölüm sınırını işaretliyor |
| Kamera itişi (tutamaçsız odaklama) | ≈ T18 | 12,4–14,0 · 31,5–33,0 | Arayüze ya da zaman çizelgesine itiş |
| Arayüz kabuğu soyma | ≈ T38 | 13,90–14,40 | Kenar çubuğu ve sekmeler sönüyor, içerik ızgarası serbest kalıyor. T38'deki "eleman kaldırma"nın tüm içerik ızgarasına uygulanmış hali |
| Canlı galeri karo takası | ≈ T10 | 14,40–16,50 | Karolar birer birer varyantlara dönüşüyor. Ölçülen ortalama 0,23 sn, yarım vuruşa zayıf kilit (p ≈ 0,04) |
| Galeri → düğme çöküşü | ≈ T12 (T53 ailesi) | 16,50–17,20 | İçerik yatayda bir hapa sıkışıyor, hap segmentli düğme oluyor |
| Düğme → istem çipi | ≈ T48 | 18,50–18,90 | Düğme küçülüp istem çubuğunun içindeki küçük kopyasına iniyor |
| Düz istem yazımı + bekleme noktaları | ≈ T05 (vurgusuz) | 18,90–20,27 | ~24 karakter/sn, sonra 0,1 sn aralıklarla "...". Vurgu rengi ve dikte vurgusu (T20) yok |
| Ara kare tüpü | **YENİ** | 21,10–24,50 | **Tanım:** Bir klibin ilk ve son karesi çapraz konumlarda duruyor, dış köşeleri ince çizgilerle bağlanıp bir hacim (tüp) çiziyor. Ortadaki ara kare yarı saydam soğan kabuğu kopyalarıyla "üretilen arayı" gösteriyor. **Parametreler:** iki anahtar kare, çizgi kalınlığı ve rengi, ara kare sayısı, soğan kabuğu opaklığı, varyant geçişi. Ne zaman: "ilk/son kareden video" ya da interpolasyon anlatırken |
| Çözünürlük açılışı + canlı ölçü etiketi | **YENİ** (sayaç kısmı ≈ T22, dil ≈ T18) | 24,50–27,00 | **Tanım:** Küçük ve pikselli görsel, kesik çizgili perspektif kılavuzlarla çizilmiş bir tuval kutusunu doldurana kadar büyüyor. Köşedeki etiket anlık piksel ölçüsünü canlı sayıyor, mozaik blokları büyüme boyunca inceliyor. **Parametreler:** başlangıç ve bitiş çözünürlüğü, büyüme eğrisi (ölçülen ~0,6 sn, 25,5–26,13; orta kısım doğrusala yakın, son 0,3 sn ease-out), mozaik inceltme süresi (ölçülen ~1,1 sn), etiket biçimi. **Uyarı:** Etiket, görselin oranıyla tutarlı olmalı (burada 16:9 görselde "360x360px") ve bitişte yuvarlak bir değerde kilitlenmeli (burada 1920x1074'e kayıyor) |
| Bağlam sarmalama (görsel → detay penceresi) | ≈ T39 | 27,00–27,60 | Görsel önce boşlukta, sonra pencere etrafında açılıyor |
| Derinlik bulanıklığı | ≈ T07 | 27,0–29,0 | Pencerenin arkasında bulanık sayfa. Tek katman, parallax yok |
| Eleman kaldırma | ≈ T38 | 29,00–30,00 | Görsel pencereden kalkıyor, pencere kayarak çıkıyor |
| Varyant yelpazesi | ≈ T52 | 30,15–31,30 | Kaynak kartın arkasından iki varyant çapraz doğuyor (ölçülen tepe 30,27) |
| Kart → zaman çizelgesi klibi | ≈ T48 | 31,30–32,60 | Varyant kartları küçülüp editördeki klip yuvalarına oturuyor, sonra film şeridine uzuyor. Renkleri korunuyor |
| Zaman çizelgesi katman inşası | ≈ T09 | 34,1–36,4 | Ses izleri sırayla giriyor, "Amber Soundscape" soldan sağa büyüyor. **Uyarı:** Burada izler küçük ve soluk, okuma hızına bağlı olup olmadığı doğrulanmadı |
| Yatay savurma | ≈ T41 | 37,10–38,10 | Çizelgenin hızlı kayması ve editörün çıkışı (ölçülen tepe 38,07). Yön bulanıklığı doğrulanmadı |
| Format merdiveni montajı | **YENİ** | 38,10–41,67 | **Tanım:** Kılavuz çizgili bir ızgarada tek görsel sabit kadansla değişiyor. Her görsel bir öncekinden büyük ve farklı oranlı (kare → 16:9 tam kadraj), köşede ölçü etiketi var. Son görseller bulanıklaşıp başlığa zemin oluyor. **Parametreler:** kadans (ölçülen 10 kare), oran ve ölçü dizisi, kılavuz çizgi rengi, bulanıklaşma başlangıcı, başlık yazım zamanı. **Uyarı:** Kadansı kare sayısına değil müziğe kilitle (burada ±200 ms kayıyor) |

## 9. Bu referansın "yapmadıkları" (en az yaptıkları kadar önemli)

- Slogan yok: tek okunan metin özellik adı, istem ve URL
- İmleç yok: 0001'deki imleç koreografisinin yerini arayüz elemanlarının birbirine dönüşmesi almış
- Zıplayan, esneyen yay yok. Ölçülen hiçbir harekette taşma yok
- Monospace "makine çalışıyor" etiketi yok. Teknik doku ölçü etiketlerinden geliyor
- Koyu sahne yok: tema baştan sona açık, renk alanları kısa
- Siyaha geçiş yok: film logo ve URL karesinde bitiyor
- Gerçek insan fotoğrafı yok: insanlar ürünün çıktısı
- Seslendirme yok (çıkarım)
- Cam efekti, neon, parçacık yok. Tek parlama Venn'in beyaz merkezi

## 10. Dürüst değerlendirme (0001'e göre)

**Çıta önerisi: B.** Hareket sürekliliği ve marka davranışı 0001 seviyesinde, bazı yerlerde üstünde. 48 saniyede tek sert kesme, kesintisiz bir morf zinciri, logo-karet kitap ayracı ve tasarım aracı diyagramları var. Ama kalite merdiveninin **L1 ("Doğru")** basamağında birden çok ölçülebilir hata var: metin ve etiket tutarsızlıkları, 24/30 fps titremesi, yarım kalan upscale. Ses ile kurgu arasındaki bağ 0001'in açıkça altında: 21 olaydan 3–4'ünde nefes var, vuruş isabeti rastgeleden ayırt edilemiyor. Filmin ortasında (9,6–17,0) da markaya özgü olmayan, herhangi bir yapay zekâ görsel aracının tanıtımına benzeyebilecek bir blok var. Bu yüzden emsal (A) olamaz, seçici olarak öğrenilmeli. Kalite merdiveninde L3'ün süreklilik ayağı için üst referans, L1'de 0001'in altında, L4'te (hikâye) orta düzeyde: duygusal bir yay değil, bir özellik turu.

**0001'den iyi yaptıkları:**
- **Süreklilik:** 0001'de 67 sn'de 9 sert kesme vardı, burada 48 sn'de 1. Tek kesme de rastgele değil, "istem → sonuç" anında. Göz 48 saniye boyunca neredeyse hiç yeniden başlamıyor (FELSEFE ilke 5).
- **Kısıt:** Sıfır slogan. Özellik adı logonun genişliğine kilitli. "Anlatmak yerine göster" (ilke 11) 0001'den daha uç uygulanmış.
- **Diyagramla anlatım:** Ara kare tüpü (ilk/son kare), canlı ölçü etiketi (upscale), varyant → klip (düzenleme). Özellikler kelimeyle değil, tasarım aracı grafiğiyle anlatılıyor.
- **Marka çapası:** Görsel bir özelliği markanın asıl işine (ses izleri) bağlıyor. Studio sahnesi, "neden ElevenLabs'te görsel?" sorusunun cevabı.
- **Net nabız:** 123,7 BPM ölçüldü. 0001'de belirgin nabız ölçülemedi. Ana bölüm girişindeki kat atlama (12,35, +4 dB) ile UI kartının gelişi aynı anda.

**0001'den zayıf ya da farklı yaptıkları:**
- **Senkron:** 0001'de büyük kesmelerin tamamı ±120 ms içinde 10–20 dB'lik nefesin üstüne oturuyordu. Burada nefes yalnızca 3,10 · 12,3 · 42,0'da (ve orta şiddette 18,87'de) var. Tek sert kesme (20,267) aksansız ve vuruştan 141 ms kayık.
- **Doğruluk (L1):** Aşağıdaki 4. maddeye bakın. 0001'de ölçülebilir bir metin hatası kaydedilmemişti.
- **Doku:** Gren yalnızca küre ve Venn'de var (0,7–1,7). Tam ekran pastel ve kırmızı alanlar grensiz (0,00–0,49). 0001'de gradyanların hepsi grenliydi.
- **Mikro etkileşim:** İmleç, vurgu-oturan yazım, dikte vurgusu, diff yok. İstem düz ve gerçekçi olmayan bir hızla (~24 karakter/sn) yazılıyor.
- **Derinlik:** 0001'deki derinlik yığını ve parallax yerine düz 2D ölçek ve kayma var.
- **İnsan:** 0001'de gerçek müşteri fotoğrafları sıcaklık katıyordu. Burada insanlar ürün çıktısı: mükemmel ışıklı, ama kimse değil.

**AI slop sınırına yaklaştığı yerler (somut):**
1. **9,57–11,77: toplamsal Venn.** Etiketsiz, 2,2 sn süren soyut bir gösteri. Yumuşak gradyanlı daireler, merkezde beyaz parlama, arkada grensiz pastel zemin (0,00–0,05). Dairelerin neyi temsil ettiği hiçbir yerde söylenmiyor. FELSEFE'nin "düz yapay zekâ gradyanı / parlama" maddesine en çok yaklaştığı an. Daireler grenli olduğu için sınırda kalıyor.
2. **14,4–16,5: yapay zekâ demo klişeleri.** Kaplan, samuray, vitray önünde siluet, sahilde koşucu. Konu seçimi, yapay zekâ görüntü aracı tanıtımlarının ortak dağarcığından. Karolar ~0,23 sn'de bir değiştiği için tek tek okunmuyor. Doku olarak kabul edilebilir, ama markaya ait değil.
3. **25,0–26,9: yarım kalan upscale.**
   - 25,0–25,7'de 16:9 görselin üstünde "360x360px" yazıyor.
   - Etiket 1920x1080'e ulaştıktan sonra 1920x1074'e kayıyor.
   - 4K karede 25,9 ve 26,5'te mozaik blokları açıkça görülüyor, görüntü ancak ~26,9'da netleşiyor. Yani "upscale" iddiası en yakın bakışta zayıf.
4. **Metin ve etiket hataları (ölçüldü, karelerde okundu):**
   - Listede gri "Sora Pro 2" (4,0–4,5), seçiliyken "Sora 2 Pro" (5,3–6,3).
   - Liste "Veo 3.1", istem çipi "Veo 3" (19,2–20,2).
   - Image Generator sayfasında kenar çubuğunda "Music" seçili (12,4–13,9).
   - Studio editöründe yeni özellikle ilgisiz Studio 3.0 / "Speech Correction" metni (31,4–38,0, **çıkarım:** başka bir lansmandan kalmış yer tutucu).
   - Bunların hepsi FELSEFE'nin L1 basamağını ("metin kusursuz") ihlal ediyor.
5. **20,3–30,0: 24/30 titremesi.** Üretilmiş klipler her 5. karede tekrar ediyor (ölçüldü). Yürüme ve dönme hareketlerinde düzensiz kadans yaratıyor.
6. **20,267: sessiz kesme.** Filmin tek sert kesmesi, filmin en önemli "sonuç" anı, seste hiçbir karşılık bulmuyor.
7. **38,67–41,67: kare sayılı montaj.** 10 kare kadans müzikten ±200 ms kayıyor. Son dört görsel bulanık (başlık okunurluğu için bilinçli), bu da "format çeşitliliği" iddiasını zayıflatıyor. Görsel başına 0,333 sn, detay okumaya yetmiyor.
8. **33,0–37,0: durgunluk.** Filmin en hareketsiz dört saniyesi küçük ve soluk ses izlerine harcanıyor. Marka çapası sahnesi olduğu hâlde okunurluğu en düşük bölüm (çıkarım).

**Kütüphane notu:**
- **Ajanlar alsın:** Logo-karet açılış ve kapanışı (mekanik olarak, kendi markanın işaretiyle), başlığın logo genişliğine kilitlenmesi, köprü kelime ve köprü eleman zinciri (galeri → düğme → çip, kart → klip), ara kare tüpü, canlı ölçü etiketi fikri, "özellik adı nefesin içinde okunur" sesi, tek kesmeyi sonuca saklamak.
- **Ajanlar almasın:** Etiketsiz soyut Venn, yapay zekâ demo konu klişeleri, metin/etiket tutarsızlıkları, 24 fps klipleri tekrar kareyle 30 fps'e koymak (ya 24'te kal ya da optik akışla dönüştür), kare sayılı ve müzikten kopuk takas kadansı, aksansız sert kesme.
- **Eleştirmenler için:** L3'ün süreklilik ayağı için üst referans (tek kesme, morf zinciri). L1 hata avı için iyi bir test vakası: hataların hepsi ancak kare kare bakınca görülüyor. Senkron kalibrasyonunda 0001 ile bu film arasındaki fark (6/6'ya karşı 3–4/21 nefes) eleştirmenin ölçmesi gereken şeyin ta kendisi.

## 11. Marka hareket kimliği (0001 ile karşılaştırma)

İki film aynı markadan ama farklı ürün hatlarından: 0001 Agents (konuşma ajanı), 0006 Creative Platform (görsel/video). Aşağıda "Ölçüldü" iki videoda da ölçülmüş, "Gözlendi" iki videoda da karelerde görülmüş, "Tek" yalnızca birinde var demek.

### Ne sabit kalıyor, ne değişiyor

| Boyut | 0001 | 0006 | Hüküm |
|---|---|---|---|
| Logo davranışı | "II" ikiye ayrılıp metnin iki yanında imleç-nokta oluyor. Kapanışta metin kenarlardan çöküp "II"ye dönüşüyor | "II" karet gibi metni yazıyor ve siliyor. Kapanışta aynı hareketin tersi | **Sabit (gözlendi):** "II" metin üzerinde iş yapan bir araç. Film onunla açılıp tersiyle kapanıyor. Mekanik değişiyor |
| Logo kilidi | Ürün adıyla ("Eleven Agents Architect"), yazı yüksekliği 56 px @1080p, siyaha geçiş | Yalnızca wordmark + URL, yazı yüksekliği 95 px, siyaha geçiş yok | **Değişiyor** |
| Tipografi | Neo-grotesk tek aile + monospace etiketler | Aynı neo-grotesk, monospace yok, gri ölçü etiketleri | **Sabit:** tek grotesk aile, siyah başlık, gri ikincil bilgi. **Değişiyor:** teknik etiketin türü |
| Zemin | Sıcak kâğıt `#F5F3F1` + squircle deseni | Nötr gri `#E7E7E7`, desensiz | **Sabit (ölçüldü):** açık ve düz zemin (4K'da/1080p'de gren 0,00). **Değişiyor:** sıcaklık ve desen |
| Renk vurgusu | Lavanta ("Architect") | Mor-pembe gradyan (seçili model), ardından içerikten gelen kırmızı | **Değişiyor:** vurgu ürüne ya da içeriğe göre seçiliyor |
| Gradyan küre | Var (35,3), grenli | Var (8,8), grenli, mor-pembe-mercan | **Sabit (ölçüldü):** gren 0,41–2,72 ve 1,44–1,68. Renk ailesi magenta-mor |
| Squircle | Desen ve "II" butonu | Beyaz nokta → squircle → UI kartı | **Sabit (gözlendi):** soyut şekilden arayüze köprü olarak squircle |
| Geçiş dili | Nesne sürekliliği, 9 sert kesme / 67 sn | Nesne sürekliliği, 1 sert kesme / 48 sn | **Sabit (ölçüldü):** morf ve köprü eleman birincil, kesme ikincil. Yoğunluk değişiyor |
| Easing | Güçlü ease-out, taşma yok (çıkarım) | S-eğrisi, üstel oturma, taşma yok (ölçüldü) | **Sabit:** kritik sönümlü, yaysız |
| Metin yoğunluğu | ~6 slogan / 67 sn | 0 slogan / 48 sn | **Sabit:** çok düşük. Arayüz anlatıyor |
| Son perde | "Connect" kelime takası, ~0,66 sn (54–57) | Görsel takası, 0,333 sn (38,7–41,7) | **Sabit (ölçüldü):** final öncesi sabit kadanslı takas dizisi, ardından logoya ayraç. İki kadans da 1/3 saniyenin katı |
| İmleç | Var, insan gibi | Yok | **Değişiyor** |
| İnsan | Gerçek fotoğraflar | Ürün çıktısı | **Değişiyor** |
| Ses: VO | Yok (çıkarım) | Yok (çıkarım) | **Sabit (çıkarım)** |
| Ses: master | −11,7 LUFS, LRA 4,1, TP +0,3 dBFS | −15,2 LUFS, LRA 3,7, TP 0,0 dBFS | **Sabit (ölçüldü):** yoğun sıkıştırma (LRA ≤ 4,1), tepe 0 dBFS'e dayanıyor. Seviye değişiyor (3,5 LU) |
| Ses: nabız | Belirgin nabız ölçülemedi | 123,7 BPM net | **Değişiyor** |
| Nefes → vuruş | 6 büyük kesmenin 6'sında 10–20 dB | 21 olayın 3–4'ünde; açılış, ana bölüm, kapanış | **Sabit (ölçüldü):** en azından yapı sınırlarında nefes var. Disiplin değişiyor |

### ElevenLabs hareket kimliği: kurallar (taslak)

1. **"II" bir yazı aracıdır.** Logo işareti statik bir kartta belirmez. Metni yazar, siler ya da metne dönüşür (imleç-nokta, karet). Film bu davranışla açılır ve tam tersiyle kapanır. *Kanıt: 0001 ve 0006 açılış/kapanış. Güven: iki videoda gözlendi.*
2. **Tek nesne, tek yolculuk.** Sahneler morf ya da köprü elemanla bağlanır. Sert kesme anlam sınırına saklanır (0006: "istem → sonuç"; 0001: bölüm sınırları). Üst sınır taslağı: ≤ 8 kesme/dk. *Güven: iki videoda ölçüldü (0001: 8,0, 0006: 1,25 kesme/dk).*
3. **Açık, düz, desensiz ya da çok sakin zemin; renk geçici.** Zemin açık nötr (`#E7E7E7`–`#F5F3F1`). Tam ekran renk alanları kısa sürer ve bölüm değişimini işaretler. Renk içerikten ya da üründen türetilir. *Güven: iki videoda ölçüldü. Sıcaklık sabit değil, bu yüzden şablonda değer değil aralık olmalı.*
4. **"Üretken zekâ" grenli bir gradyan küreyle gösterilir.** Magenta-mor-mercan ailesi, gren 1080p'de yüksek geçirgen sapması ~0,7–1,7. Küre bir sonraki forma dönüşmek için vardır, süs olarak beklemez. *Güven: iki videoda ölçüldü.*
5. **Squircle, soyuttan arayüze köprüdür.** Daire, küre ya da nokta arayüze girerken squircle'dan geçer. *Güven: iki videoda gözlendi.*
6. **Kritik sönümlü hareket.** Taşma ve zıplama yok. Hızlanma yumuşak ve uzun, oturma üstel (0006'da τ ≈ 0,15 sn). *Güven: 0006'da ölçüldü, 0001'de çıkarım.*
7. **Tek grotesk aile, siyah başlık, gri ikincil.** Başlık ortalı ve tek satır. Teknik doku küçük gri etiketlerden gelir (monospace durum etiketi ya da ölçü etiketi). Okunması beklenen metin minimumdur. *Güven: iki videoda gözlendi.*
8. **Ses: VO yok, yoğun sıkıştırılmış müzik, yapı sınırlarında nefes → vuruş.** LRA ≤ ~4 LU. Açılış, ana bölüm girişi ve logo dönüşü ≥15 dB'lik bir çukurun ardından vuruşa oturur (±80 ms). *Güven: iki videoda ölçüldü. 0001 bunu her büyük kesmede yapıyor, 0006 yalnızca yapı sınırlarında. Şablonda "en az" kural olarak.*
9. **Son perdede sabit kadanslı takas dizisi, ardından logoya ayraç.** Kelime ya da görsel ~0,33–0,66 sn aralıkla değişir, sonra "II" geri gelir. *Güven: iki videoda ölçüldü. Kadansın müziğe kilitlenmesi kural olarak eklenmeli (0006'da değil).*
10. **Ürün kendi mikro metniyle konuşur.** Gerçek UI metni (istem, "Thought for 1s", "25 mins ago") doku ve kanıt olarak kullanılır. Bu metin kusursuz olmak zorundadır. *Güven: iki videoda gözlendi. 0006 ikinci yarıyı ihlal ediyor.*

**13. ilke testi ("logo kapatılsa marka anlaşılır mı?"):**
- 0–8,8 ve 38–48 (karet, gri zemin, siyah grotesk, slot listesi) ile 31–38 (ses izleri): **evet**.
- 9,6–17,0 (Venn ve yapay zekâ galerisi): **hayır**. Çıkarım: bu blok başka bir yapay zekâ görüntü aracının tanıtımından ayırt edilemez.

Yani markanın sesi, kendi motiflerini (II, küre, squircle, ses) kullandığı yerde net. Kütüphanenin ortak dağarcığına (Venn, demo galerisi) yaslandığı yerde kayboluyor.

### Şablon testi notu (platformun "marka hareket kimliği" şablonu için)

- **İki videodan güvenle doldurulabilen alanlar:** logo davranışı, geçiş dili, easing ailesi, tipografi hiyerarşisi, zemin ailesi, gradyan nesne ve gren aralığı, VO politikası, master yoğunluğu (LRA), nefes kuralının asgari hali.
- **Sabit olmayan, kampanyaya bağlı alanlar:** vurgu rengi, zemin sıcaklığı, imleç kullanımı, insan görüntüsü, tempo/BPM, entegre ses seviyesi (−11,7 / −15,2 LUFS), logo kilidinin biçimi.
- **Öneri:** Şablon her kural için "değişmez / kampanya değişkeni / aralık" alanı ve bir güven alanı (kaç videoda, ölçüldü mü gözlendi mi) taşımalı. İki videoyla 10 kuraldan 6'sı "iki videoda ölçüldü ya da gözlendi" düzeyine çıkabiliyor. Easing (6) ve son perde kadansının müziğe kilidi (9) için üçüncü bir ElevenLabs videosu gerekli.
