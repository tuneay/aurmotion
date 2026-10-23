# 0005 · LangEase, "Under 30 Seconds" (canlı çekim + UI)

> Kaynak: `source.mp4` (orijinal ad: `langEase.mp4`) · Format: `promo-short` · Çıta: **B**
> Teknik: 31,73 sn görüntü / 31,79 sn ses · 1920×1080 · 30 fps · H.264 High (yuv420p, BT.709, ~1,8 Mbps) + AAC-LC stereo 44,1 kHz 128 kbps
> Yöntem: Saniyede 2 kare kontak föyleri (3×3), videonun tamamı için saniyede 10 kare föyler (5×5), kritik anlarda tek tek çıkarılmış kareler, sahne skoru (`gt(scene,0.12)`) ve 96×54 kare farkı eğrisi, 8×8 renk örnekleri, faz korelasyonuyla plaka hareketi, zamansal ortalama + yüksek geçirgen filtreyle filigran taraması. Ses: mono 8 kHz 50 ms RMS, stereo orta/yan (M/S) analizi, bant payları, EBU R128.
> Not: **Ölçüldü** etiketli bilgiler veriden geliyor. **Çıkarım** etiketli bilgiler karelere bakılarak yapılmış tahminler. Zamanlar ±1 kare (33 ms).

Bu dosya `references/` kütüphanesinin standart kırılım formatını izler (bkz. `product-explainer/0001-elevenlabs-agents-architect/breakdown.md`). 10. bölüm bu referansa özel ektir.

---

## 1. Tek cümlede

Canlı çekim plakalarını "gerçek dünya" dekoru olarak kullanıp üstüne vektörel olarak yeniden çizilmiş mavi-beyaz bir arayüzü HUD gibi bindiriyor. Videonun asıl gücü yüzeyde değil, **geçiş dilbilgisinde**: plan küçük resme, panel imlece, parıltı taşıyıcıya, kart sahneye dönüşüyor ve kesmelerin çoğu seslendirmenin nefes aldığı yere düşüyor. Yüzey (cam, parlama, grensiz mavi gradyan) ise şablon estetiğine yakın ve metinde hatalar var.

## 2. Çekim listesi

| # | Zaman (sn) | Ne oluyor | Teknik |
|---|---|---|---|
| 1 | 0,0–1,43 | Sıcak, 70'ler renkli canlı plan: bereli adam kırmızı deri koltukta, arkada makaralı teyp. "You / can / use" 0,2 / 0,3 / 0,4'te, her kelime farklı bir taban çizgisi ofsetinden oturarak gelir. 0,8'de logo işareti, 0,9–1,0'da "LangEase" yazılır. Metin 1,0–1,4 arası yukarı süzülür | Kelime kademeli giriş, logo kilidi |
| 2 | 1,43–1,97 | Plan geri çekilir, köşeleri yuvarlanır ve kütüphanedeki bir video kartının küçük resmi olur ("How to fix it? -"). Etrafında buzlu mavi cam "Library" arayüzü belirir | **Plan → küçük resim geri çekilişi** |
| 3 | 1,97–2,7 | Karta Japon bayrağı oturur. Parıltı yıldızı sağa kayarken arkasında İtalyan, İngiliz ve Alman bayraklı kopyalar doğar: aynı video, dört dil | **Parıltı izinden çoğaltma** |
| 4 | 2,7–4,43 | Cam panel hafif perspektifle süzülür, ardından uzaklaşıp küçülür | Kamera sürüklenmesi |
| 5 | 4,43–4,77 | Küçülen panel dikey bir çubuğa, çubuk da metin imlecine incelir | **Panel → imleç çöküşü** |
| 6 | 4,77–6,13 | "I'll Show You How In Under" yazılır. Kamera imleci takip eder, metin sola akar. "I'll Show You" lacivert, "How In Under" mavi | **İmleç takipli kamera yazımı** |
| 7 | 6,13–7,70 | Satır bulanarak sola kayar. "30  Seconds" geniş aralıkla gelir, aralık kapanır, metin büyür. Arkada büyük, bulanık bir hayalet kopya ve 3–4 küçük parıltı yıldızı | **Genişlik/aralık oturması**, **hayalet yankı başlık** |
| 8 | **7,70** (sert kesme) – 8,07 | Aydınlık ofis/kafe planı (iki kişi, dizüstü). Soldan mavi cam panel girip plakayı sağa iter, ekran ikiye bölünür | **İtmeli bölünmüş ekran** |
| 9 | 7,8–8,93 | Parıltı yıldızı, canlı plan tarafında yay çizen bir ışık iziyle sola, boş beyaz karta uçar. Noktaya küçülür, nokta bulanık bir küçük resme açılır | **İzli parıltı taşıyıcı** |
| 10 | 8,93–10,30 | Kart "Library" arayüzüne açılır. Kamera arayüzde kayar, el imleci "All" sekmesine gidip tıklar | İmleç koreografisi |
| 11 | 10,30–11,5 | Tıklamayla panel tam bir pencereye büyür. Zemin artık **başka bir** odak dışı ofis plakası. Dosya listesi (mp3, docx, mp4) satır satır dolar | **Bokeh plaka üstü HUD paneli**, kademeli liste |
| 12 | 11,5–13,0 | İmleç bir dosyaya tıklar. Panel ~0,1 sn boş kalır (11,7), sonra detay sayfası gelir: Language "Italian", İtalyanca çeviri metni yukarıdan aşağı akar | Akan metin |
| 13 | 13,0–14,73 | "Copy Link" yeşil "Link Copied!" olur (~13,1). İmleç "Download"a gidip tıklar (~14,0–14,3) | Mikro durum değişimi |
| 14 | 14,73–15,87 | Panel perspektifle sol üste devrilerek çıkar. "Need" çok geniş harflerle girip normal genişliğe oturur, "subtitles or" (mavi) de aynı şekilde gelir. Kamera hafifçe içeri iter | **Devrilerek çıkış**, **genişlik/aralık oturması** |
| 15 | **15,87** (sert kesme) – 16,90 | Koyu, vinyetli derin mavi zeminde beyaz "voiceover?". Arkada bulanık ses dalgası çubukları ve nokta ızgarası. Metin yavaşça sola kayar | Açık/koyu kutup değişimi, **bulanık dalga formu zemini** |
| 16 | 16,90–17,90 | "We've / got / that / too" kelime kelime, yarı saydamdan netleşerek gelir | Kelime kademeli giriş |
| 17 | 17,90–18,90 | Mavi parlamalı bir video oynatıcı kartı alttan yükselir. Zemin, mavi sahneden canlı plana (dizüstüne bakan kadın, sığ alan derinliği) çapraz geçer. Kart sağ üste küçülür ve etrafında arayüz paneli kurulur | **Kart taşıyıcılı geçiş** |
| 18 | 18,90–20,57 | Mavi, parlamalı özellik baloncukları (çeviri 文A, altyazı, seslendirme) plakanın üstünde süzülür | Yüzen ikonlar |
| 19 | 20,57–21,0 | Panel öne ve merkeze gelir, arkadaki canlı plan iyice odaktan çıkar | Odak devri |
| 20 | 21,0–22,3 | Çeviri baloncuğu Language menüsüne gidip "tıklar" (halka dalgası) ve liste açılır. Altyazı baloncuğu videoya dokunur, videoda altyazı belirir. "Script & Replacements" metni mavi gelip griye oturarak akar | **İkon-imleç**, vurgu-oturan akış |
| 21 | 22,3–23,93 | Panel 3B olarak geriye devrilip yukarı fırlar. Kesmeden önce hareket bulanıklığı rampası var | **Devrilerek çıkış** |
| 22 | **23,93** (sert kesme) – 27,2 | Dil carousel'i: solda bayraklı cam satırlar dikey kayar. Ortada parıltılı mavi küre var, kürenin çevresinde dikey cam bir "zar" kabarır. Seçili dil sağda selama dönüşür: こんにちは。(24,13) → Olá (24,90) → Bonjour (25,67) → Привіт (26,42) → Hallo (27,17) | Kelime değişimi + ritim, **cam zar** |
| 23 | 27,2–28,4 | Küredeki yıldız 3B döner, büyüyüp kadrajı kaplar (düz mavi gradyan), döner, küçülür, bir an kareye dönüşür ve logo işaretine morflanır | Şekil → logo morfu |
| 24 | 28,4–29,4 | "Lang" yazılır, "Lang Ease" aralıklı gelir ve aralık kapanır | Wordmark kilidi, aralık oturması |
| 25 | 29,4–31,73 | Logo yukarı çıkar. "Try free" buzlu cam haptan katı maviye döner (29,5–29,9). "langease.ai" harf harf yazılır (29,9–30,4). Video 31,73'e kadar sabit kalır | **Camdan katılaşan CTA**, yazım |

**Ölçüldü:** Sahne skoru 0,12'nin üstünde yalnızca üç sert kesme var: **7,700** (0,52), **15,867** (1,00), **23,933** (0,66). Geri kalan her şey yumuşak geçiş. Kare farkı eğrisindeki geçiş tepeleri: 1,43–1,97 (tepe 1,63), 4,43–4,50, 8,93–9,50, 10,30–10,63 (tepe 10,43), 14,73–15,07, 16,80–16,93, 17,93–18,87, 20,57–20,97 (tepe 20,70), 23,67–23,90 (kesme öncesi bulanıklık rampası). Carousel değişimleri 24,13 · 24,90 · 25,67 · 26,42 · 27,17 sn'de, yani **0,75–0,77 sn aralıklı**.

## 3. Görsel dil

- **Zemin:** Buz mavisi-beyaz (**ölçüldü:** metin sahnesi `#E7EDF9`, carousel `#E4ECF7`, kapanış `#EBF1FB`). Bir köşeden mavi ışık lekesi taşıyor (**ölçüldü:** `#87AFFB`).
- **Koyu kutup:** Yalnızca 15,87–18,0 arasında: derin mavi (**ölçüldü:** merkez `#2F72FB`) ve neredeyse siyah vinyet (`#00040C`).
- **Metin renkleri:** Lacivert (**ölçüldü:** `#021D4A`) ile mavi gradyanın ikilisi. "30 Seconds" soldan sağa `#003CB9` → `#358AFE` gradyanı. Cümlenin ilk yarısı lacivert, anahtar kelimeler mavi: "I'll Show You" / "How In Under", "Need" / "subtitles or".
- **Marka mavisi tek ton değil, bir aile:** Logo `#0055FF`, buton `#0D73FD`, küre `#2B4AFF`, baloncuk `#3F6DFF`, yıldız gradyanı `#263EFF` → `#75C6FF` (hepsi **ölçüldü**). Yakın ama birbirinin aynı olmayan beş mavi var. Palet disiplini orta düzeyde.
- **Gradyan dokusu (ölçüldü):** Düz zeminlerde 5×5 yüksek geçirgen standart sapma 0,12–0,41. 0001'in gradyan bölgelerinde aynı ölçüm 0,79–1,43. Yani gradyanlar 0001'e göre 2–4 kat daha pürüzsüz, **gren yok**. (Uyarı: 0005'in bit hızı düşük, sıkıştırma greni bir miktar silmiş olabilir.) Yalnızca mavi VO sahnesi doku taşıyor (2,14), o da nokta ızgarasından geliyor.
- **Tipografi (çıkarım):** Inter benzeri tek bir neo-grotesk. Başlıklarda kelime ya da harf **genişliği/aralığı oturuyor** ("Need", "30  Seconds", "Lang Ease"). Bu bir yatay ölçek ya da genişlik ekseni animasyonu ve videonun en ayırt edici tipografik imzası.
- **Marka motifleri:** 4 köşeli parıltı yıldızı her yerde: kütüphanede kopya doğuran, "30 Seconds" çevresinde parıldayan, canlı plandan UI'a uçan, carousel küresinin içinde duran ve sonunda logoya dönüşen yıldız. Logo, "J" çubuğu ile yıldızın birleşimi.
- **Arayüz:** Vektörel olarak yeniden çizilmiş (her ölçekte keskin). Panel tam beyaz (**ölçüldü:** `#FFFFFF`), açılıştaki kütüphane paneli ise buzlu mavi cam (`#CCD9F6`). Kenarlarda ince mavi ışıma var. İçerik büyük ölçüde yer tutucu: her kart "How to fix it? -", her tarih "Jun 15 2024, 11:23 AM", kullanıcı "John Smith". Bunun istisnası script ve çeviri metni: İngilizce script ile İtalyanca çeviri gerçekten birbirinin karşılığı.
- **Canlı çekim:** Üç farklı dünya var. Açılış sıcak ve doygun bir retro plan (**ölçüldü:** takım `#BEA574`, koltuk `#943423`), ofis planları nötr ve aydınlık (duvar `#DCDCDC`), odak dışı ofis zemini zeytin-gri (`#808566`). Ofis planlarının nötr derecelendirmesi beyaz-mavi arayüzle uyuşuyor. Açılış planı bilinçli olarak zıt (çıkarım: "içerik" ile "araç" ayrımı).

## 4. Hareket dili

- **Nesne sürekliliği zinciri:** Videonun en güçlü yanı bu. Plan → küçük resim (1,43), panel → imleç (4,43), parıltı → nokta → küçük resim → arayüz (7,8–8,93), tıklama → pencere (10,30), video kartı → yeni sahne → panel (17,9–18,9), ikon → imleç (21,0), yıldız → logo (27,2–28,4). Üç sert kesme dışında göz hep bir nesneyi takip ediyor.
- **Kamera (çıkarım):** Arayüz sahnelerinde sanal kamera imleci ve odaklanılan elemanı izliyor (6. çekim: imleç ekranın sağ üçte birinde sabit tutuluyor, metin sola akıyor). Geçişlerde itme ve 3B devrilme kullanılıyor.
- **Easing (çıkarım):** Girişler yumuşak ease-out. 10 fps örneklemede belirgin taşma ya da zıplama görülmedi. Baloncukların girişinde küçük bir ölçek taşması olabilir, doğrulanmadı. Çıkışlarda (14,73 ve 22,3–23,93) hızlanan ease-in ve hareket bulanıklığı var.
- **Ritim:** Bir giriş sahnesi (0–4,4), iki gösterim bloğu (7,7–15 ve 17,9–23,9), aralarında kısa tipografik kartlar ve bir ritim bölümü (carousel). Yoğunluk eğrisi dalgalı ama bloklar birbirine benziyor: "panel gel, imleç tıkla, panel devril".
- **Kademeli giriş:** Kelime girişleri 100 ms arayla (0,2/0,3/0,4), liste satırları da eşit aralıkla geliyor (10,5–10,9). Mekanik tarafa yakın. Kütüphane kopyaları ise hızlanarak doğuyor (2,0 → 2,3 → 2,5 → 2,6).

**Canlı çekim + UI entegrasyonu:**

- **Takip yok (ölçüldü):** Açılış plakası 0–1,4 sn arasında 1080p ölçeğinde ~116 px sağa ve ~44 px yukarı kayıyor. Bu sırada metin plakadan bağımsız, ekran uzayında ~65 px yukarı süzülüyor. Kadın planı 18,9–20,5 arasında neredeyse sabit (~24 px kayma). Paneller plakaya hiçbir yerde kilitlenmiyor.
- **Perspektif yok:** Arayüz hiçbir zaman bir cihaz ekranına yerleştirilmiyor. Dizüstü ekranları kameraya dönük değil, ekran değiştirmeye gerek kalmıyor (çıkarım: takip maliyetinden bilinçli kaçınma). 3B perspektif yalnızca panelin kendi devrilme çıkışında var.
- **Alan derinliği:** Plakalar sığ odaklı ya da sentetik olarak bulanık, panel her zaman keskin. 20,57–21,0 arasında panel öne gelirken plaka ek olarak bulanıklaşıyor. **Ölçüldü:** Panelin kapatmadığı sol üst bölgede keskinlik (Laplace varyansı) 19,1 → 20,7 sn arasında ~%50 düşüyor. Bu bir "odak devri": dikkat insandan ürüne geçiyor.
- **Işık uyumu yok (çıkarım):** Panel saf beyaz, plakadan renk ya da ışık almıyor, plakaya gölge düşürmüyor. Plakayla bağını yalnızca mavi kenar ışıması kuruyor.
- **Sonuç:** Fiziksel bir kompozit değil, **HUD/üst katman stilizasyonu**. "Ekrandan çıkan arayüz" iddiası olmadığı için eksik takip göze batmıyor. Ama "gerçek dünyaya oturmuş" hissi de yok.

## 5. Ses: ölçümler

- **Ölçüldü, seviye:** Entegre −13,5 LUFS, LRA 3,7 LU (yoğun sıkıştırılmış), tepe −0,6 dBFS. 50 ms RMS en yüksek −10,1 dB, medyan −19,5 dB. Ses 0,10'da başlıyor. 30,25→30,30 arasında 36 dB düşüyor, 31,10'dan sonra dijital sessizlik var. **Son 0,63 sn sessiz.**
- **Ölçüldü, VO imzası:** Yüksek seviyeli kareler orta bant ağırlıklı (250–4000 Hz payı medyan 0,84) ve neredeyse mono (yan/orta oranı −24,9 dB). Düşük seviyeli kareler bas ağırlıklı (250 Hz altı payı 0,75) ve geniş stereo (yan/orta −4,3 dB). Seviye ile yan/orta oranı arasındaki korelasyon −0,67. Sinyal hece hızında açılıp kapanıyor: 50 ms içinde 15–25 dB salınım var.
- **Çıkarım:** Bu, geniş stereo bir müzik yatağının üstünde merkeze panlanmış bir **seslendirmenin (VO)** imzası. Ekrandaki "You can use", "I'll Show You How", "We've got that too" metinleri büyük ihtimalle VO'nun altyazı gibi görselleştirilmesi. Dinleyerek doğrulayamıyorum. Ses perdesi tahminleri müzikle karıştığı için cinsiyet ya da konuşanın açılıştaki karakter olup olmadığı belirlenemedi (karakterin ağzı 0–1,4 arasında hareket ediyor).
- **Ölçüldü, VO bölümleri** (merkez kaynak aktif, 250 ms'den kısa boşluklar birleştirildi): 0,35–3,35 · 4,90–7,30 · 7,80–8,45 · 8,85–11,10 · 11,35–14,70 · 15,35–17,85 · 18,35–23,60 · 24,20–27,40 · 28,80–30,25.
- **Ölçüldü, müzik yatağı** (yan kanal): Çoğunlukla −35 ile −45 dB arasında, yani VO'nun ~20 dB altında. 1,05–2,00 arası −46 ile −63 dB'ye düşüyor, 2,05'te geri geliyor (çıkarım: plan → küçük resim geçişi boyunca müzik çekiliyor, arayüz oturunca giriyor). 29,0–30,0 arası sönüyor. 27,40–28,80 arası (yıldız → logo) VO yok, yalnızca müzik var.
- **Ölçüldü, sert kesmeler ("nefes → vuruş"):**

  | Kesme | Çukur (öncesi) | VO durumu | Yükselişin kesmeye uzaklığı |
  |---|---|---|---|
  | 7,70 | −35,6 dB @7,45 (çevreye göre −13,7 dB) | VO boşluğunda (7,30–7,80) | VO girişi +100 ms, tam seviye +200 ms |
  | 15,87 | −23,9 dB @15,80 (kısa hece arası) | Cümle içinde | Hece başlangıcı 15,85: **0 ms** (±50) |
  | 23,93 | −37,9 dB @23,85 (−22,0 dB) | VO boşluğunda (23,60–24,20) | +267 ms |

  Kesmelerin ±150 ms çevresinde müzik yatağında (yan kanal) 5 dB'yi aşan bir vuruş **yok**.
- **Ölçüldü, yumuşak geçişler:** Panel → imleç (4,43) VO boşluğunda (3,35–4,90). Yazım 4,77'de, VO 4,90'da başlıyor (+130 ms). Arayüz dolumu (8,93) VO girişiyle çakışıyor (8,85, −80 ms). "Need" girişi (14,73) VO boşluğunda (14,70–15,35, çukur −39,1 dB). Mavi → canlı plan (17,93) VO boşluğunda (17,85–18,35, çukur −43,6 dB, −25,9 dB derinlik), VO +420 ms sonra giriyor. Wordmark "Lang" (28,9) VO girişinin (28,80–28,85) ~50 ms ardından geliyor.
- **Ölçüldü, carousel senkronu:** Beş dil değişiminin (24,13 / 24,90 / 25,67 / 26,42 / 27,17) her biri bir RMS çukuruna denk geliyor (çukurlar 24,15 / 24,90 / 25,60 / 26,40 / 27,10, yani −70 ile +20 ms arası). Sonraki yükseliş +30 ile +150 ms içinde geliyor. **Çıkarım:** VO her selamı kendi dilinde söylüyor olabilir.
- **Desen:** 0001'de kesmeler bir **müzik** vuruşuna oturuyordu. Burada kurgu **VO'ya** göre yapılmış: geçişler VO'nun nefes aldığı yere konuyor, sonraki cümle 100–420 ms sonra giriyor. 15,87 tek istisna: o kesme bir kelimenin başına oturuyor ("voiceover?" ekrana geldiği an). Müzik kurguya hiç vurgu yapmıyor. Kapanışta bir müzik "butonu" da yok: müzik 30,0'da bitmiş, VO 30,25'te sert kesiliyor.
- **Ses efekti:** Doğrulanmadı. Geçişlerde stereo-geniş bir whoosh ya da transient ölçülmedi. Tıklama sesleri olup olmadığını insan kulağı kontrol etmeli.

## 6. Anlatı yapısı

1. **Kanca:** Karakterli bir canlı plan ve "You can use LangEase".
2. **Ürün mantığı:** O plan kütüphanede bir videoya dönüşüyor ve dört dile çoğalıyor. Açılış görüntüsü, ürünün işlediği içeriğin kendisi.
3. **Vaat:** "I'll Show You How In Under 30 Seconds".
4. **Gösterim 1 (çeviri):** Ofis → parıltı → kütüphane → dosya → İtalyanca çeviri → bağlantıyı kopyala → indir.
5. **Gösterim 2 (altyazı/seslendirme):** "Need subtitles or voiceover? We've got that too" → video kartı → dizüstündeki kadın → özellik baloncukları → dil menüsü → altyazı → script.
6. **Duygu ve ölçek:** Dil carousel'i, beş selam.
7. **Kilit:** Yıldız → logo → "Try free" → langease.ai.

Ekrandaki metin dört başlık cümlesi, beş selam, CTA ve URL'den ibaret (31,7 sn). Asıl anlatıyı VO taşıyor (çıkarım).

## 7. Zanaat imzaları

İlk bakışta fark edilmeyen ama işi taşıyan detaylar:

- Açılış planının kendisinin "kullanıcının videosu" olması (1,43): canlı çekim dekor değil, veri
- Arayüz panelinin uzaklaşıp metin imlecine dönüşmesi (4,43–4,77)
- Yazım sırasında kameranın imleci izlemesi ve cümlenin iki renge bölünmesi
- Parıltının canlı plandan arayüze, bölme çizgisini aşan bir yayla uçması (7,8–8,7)
- Özellik ikonlarının imleç görevi görmesi (21,0–21,9)
- Panel öne gelirken plakanın odaktan çıkması (20,57)
- Gerçek İngilizce script ile onun İtalyanca çevirisinin tutarlı olması
- "Link Copied!" gibi mikro durum değişimleri
- Genişlik/aralık oturmasının tekrar eden bir tipografik imza olması ("Need", "30  Seconds", "Lang Ease")
- Carousel ritminin VO çukurlarına 70 ms içinde oturması

## 8. Teknik kataloğuna giden adaylar

ID verilmedi. Her teknik 0001'deki T01–T20 ile eşleştirildi ya da `YENİ` olarak işaretlendi. Yenilerin global ID ataması `references/techniques.md` dosyasında yapılmalı.

| Teknik | Eşleşme | Nerede (sn) | Tanım ve parametreler (taslak) |
|---|---|---|---|
| Kelime kademeli giriş (taban çizgisi ofsetinden oturma) | ≈ T09 | 0,2–0,4 · 16,9–17,3 | Kelime gecikmesi (~100 ms, ölçüldü), dikey ofset, opaklık/bulanıklık eşiği |
| Plan → küçük resim geri çekilişi | YENİ | 1,43–1,97 | Tam kadraj canlı plan ölçek küçültülerek bir UI kartının küçük resmine iner, köşeleri yuvarlanır, çevresinde arayüz belirir. Parametreler: hedef kart rect, köşe yarıçapı 0 → ~24 px, süre ~0,55 sn (ölçüldü), çerçeve ve başlık fade gecikmesi |
| Parıltı izinden çoğaltma | YENİ | 1,97–2,7 | Taşıyıcı bir nesne yatay giderken arkasında kaynak kartın varyant kopyaları doğar. Parametreler: kopya sayısı (4), doğma aralığı (hızlanan, ~0,3 → 0,1 sn), rozet (bayrak), taşıyıcı yolu |
| Panel → imleç çöküşü | YENİ (T12 ailesi) | 4,0–4,77 | Bir UI paneli uzaklaşır, dikey çubuğa çöker, metin imlecine incelir ve yazım başlar. Parametreler: uzaklaşma (4,0–4,43), çökme (4,43–4,6), incelme (4,6–4,73), hedef imleç boyutu ve rengi |
| İmleç takipli kamera yazımı | YENİ | 4,77–6,13 | Yazım sırasında kamera imleci kadrajın sabit bir noktasında tutar, metin sola akar. Parametreler: karakter/sn (~24, ölçüldü: 26 karakter / 1,10 sn), imleç kadraj konumu (~%65–80 x), takip gecikmesi, kelime renk haritası (lacivert/mavi), çıkış (bulanıklıkla sola kayma ~0,1 sn) |
| Genişlik/aralık oturması | YENİ | 6,13–6,4 · 15,0–15,4 · 28,9–29,1 | Kelime ya da harfler aşırı geniş ya da aralıklı gelip normal genişliğe oturur. Parametreler: başlangıç genişliği/aralığı (çıkarım: %150–200), oturma süresi (~0,1–0,2 sn), kelime gecikmesi, ekseni (genişlik / tracking / boşluk) |
| Hayalet yankı başlık | YENİ | 6,5–7,7 | Ana başlığın arkasında, büyük ölçekli, çok bulanık ve soluk bir kopyası durur. Parametreler: yankı ölçeği (~1,3–1,5×), opaklık (~0,1–0,2), bulanıklık, ana metin büyüme eğrisi |
| İtmeli bölünmüş ekran | YENİ | 7,70–8,07 | UI paneli kenardan girip canlı plakayı yana iterek kadrajı böler. Parametreler: bölme oranı (~%47 UI), itme süresi (~0,35 sn), plaka kayması (~70 px) |
| İzli parıltı taşıyıcı | YENİ | 7,8–8,93 | Marka nesnesi canlı plan ile UI arasında yay çizerek ve ışık izi bırakarak uçar, hedefte noktaya küçülüp içerik doğurur. Parametreler: başlangıç/bitiş, yay yüksekliği, iz uzunluğu ve opaklığı, varışta küçülme, doğan içerik |
| İmleç koreografisi (tıklama, mikro durum) | ≈ T06 | 9,5–14,3 | Hedefe yavaşlayarak varış, tıklama sonrası durum değişimi ("Link Copied!") |
| Liste kademeli dolum | ≈ T09 | 10,5–10,9 | Satır gecikmesi (eşit aralıklı, ~0,1 sn) |
| Bokeh plaka üstü HUD paneli | YENİ | 10,30–15,0 · 18,7–23,9 | Keskin bir UI penceresi, odak dışı bir canlı plakanın üstünde takip edilmeden süzülür. Parametreler: plaka bulanıklık yarıçapı, panel ölçeği (~%76 genişlik), kenar ışıması rengi ve kalınlığı, süzülme hızı |
| Vurgu-oturan akan metin | ≈ T05 | 12,4–13,0 · 22,0–23,5 | Metin satır satır akar, kelimeler mavi gelip griye oturur |
| Devrilerek çıkış | YENİ | 14,73–15,07 · 22,3–23,93 | Panel 3B'de geriye devrilip hızlanarak kadraj dışına çıkar, hareket bulanıklığıyla kesmeye ya da yeni sahneye bağlanır. Parametreler: dönme ekseni ve açısı, ease-in, bulanıklık rampası (~0,25 sn) |
| Kelimeye senkron kutup değişimi | ≈ T19 | 15,87 | Açıktan koyuya sert kesme, VO'nun kelime başlangıcına 0 ms (±50) |
| Bulanık dalga formu zemini | YENİ (düşük öncelik) | 15,87–18,0 | Koyu zeminde bulanık, dikey ses dalgası çubukları, nokta ızgarası ve vinyet. Parametreler: çubuk sayısı, bulanıklık, yükseklik animasyonu (ses zarfına bağlanabilir), ızgara yoğunluğu |
| Kart taşıyıcılı geçiş | YENİ | 17,9–18,9 | Bir UI kartı sahne değişiminin üstünde sabit kalarak iki sahneyi bağlar, sonra yeni sahnedeki panelin parçası olur. Parametreler: kart yükselişi (17,9–18,1), zemin çapraz geçişi (18,0–18,4), karta küçülme (18,3–18,7), panel inşası (18,7–18,9) |
| İkon-imleç | YENİ | 18,9–21,9 | Özellik ikonları süzülür, sonra imleç gibi hedef elemana gidip "tıklar" ve özelliği tetikler. Parametreler: ikon seti, süzülme yolu, tıklama halkası (yarıçap, süre), parlama |
| Odak devri (canlı → UI) | ≈ T07 (varyant) | 20,57–21,0 | Panel öne gelirken plaka bulanıklaşır (ölçüldü: keskinlik ~%50 düşüş) |
| Dil carousel'i + cam zar | ≈ T13 (+ YENİ cam zar varyantı) | 23,93–27,2 | Dikey liste, kürenin bulunduğu bir cam zarın arkasından geçer, seçilen öğe zarın öbür yanında çevrilmiş haliyle çıkar. Parametreler: adım süresi (~0,76 sn, ölçüldü), zar konumu, kabarma yarıçapı, satır yüksekliği, vurgu satırı |
| Şekil → logo morfu | ≈ T01 (ters yön) / T17 | 27,2–28,4 | Marka yıldızı büyür, döner, küçülür, logo işaretine dönüşür |
| Camdan katılaşan CTA | YENİ | 29,4–29,9 | Buton buzlu, saydam bir hap olarak yükselir ve katı marka rengine döner. Parametreler: başlangıç bulanıklığı/saydamlığı, yükseliş mesafesi, dolgu geçiş süresi (~0,4 sn) |
| URL yazımı | ≈ T05 (vurgusuz) | 29,9–30,4 | Karakter/sn, imleçsiz |

## 9. Bu referansın "yapmadıkları"

Erdem olanlar:

- Zıplayan, esneyen yay animasyonu yok (10 fps örneklemede)
- Emoji ve stok ikon çorbası yok. İkonlar üç tane ve her biri bir özelliği temsil ediyor
- "Unlock the power of…" türü boş kopya yok. Kopya somut: subtitles, voiceover, 30 seconds
- Ekran değiştirme veya sahte cihaz mockup'ı yok. Takip edemeyeceği şeyi denemiyor

Eksiklikler:

- Plakaya takip, perspektif, gölge ve ışık uyumu yok. Arayüz her zaman ekran uzayında
- Gradyanlarda gren ya da doku yok (ölçüldü)
- Kesmelerde müzik vurgusu yok, ses efekti doğrulanmadı, kapanışta müzik butonu yok
- Gerçek ürün mikro metni yok, yer tutucu veri kullanılıyor ("John Smith", hep aynı başlık ve tarih)
- Bir renk paleti kuralı yok. Mavi bir aile olarak kullanılıyor, tek bir token yok

## 10. Dürüst değerlendirme (0001'e göre)

**Çıta önerisi: B, yüzeyde C'ye yakın.** Geçiş dilbilgisi (nesne sürekliliği zinciri) ve VO'ya göre yapılmış kurgu kütüphaneye girecek kadar iyi ve büyük kısmı 0001'de olmayan yeni teknikler. Ama yüzey estetiği şablon paketi düzeyinde ve **kalite merdiveninin L1 basamağında takılıyor** (metin hataları, aşağıda). A olamaz. C de değil, çünkü slop listesini sistematik olarak uygulamıyor, belirli anlarda sınıra yaklaşıyor. Hareket dili L3 civarında, yüzey ve metin L1–L2 arasında.

**0001 ile kalibrasyon:**

| Boyut | 0001 (A) | 0005 |
|---|---|---|
| Süreklilik | Tek kamera, tek tuval, neredeyse kesmesiz | Güçlü nesne sürekliliği, ama 3 sert kesme ve bloklar arası tekrar eden kalıp |
| Doku | Grenli fotoğrafik gradyan (YG std 0,79–1,43) | Grensiz, pürüzsüz mavi gradyan (YG std 0,12–0,41) |
| Palet | Tek vurgu rengi | Beş farklı marka mavisi, parlama |
| Metin doğruluğu | Gerçek ürün mikro metni | Yazım hatası, ülke ve dil karışıklığı, yer tutucu veri |
| Ses ve kesme | Müzik vuruşuna ±120 ms | VO nefesine; müzik vurgu yapmıyor |
| Canlı unsur | Fotoğraf duvarı (sıcaklık) | Canlı plan hem dekor hem "veri" (1,43'teki fikir 0001'de yok) |

**Canlı çekim + UI kompoziti ne kadar inandırıcı?** Fiziksel olarak değil, stilize HUD olarak inandırıcı. En iyi anlar kompozitin değil **fikrin** olduğu yerler: 1,43 (plan ürünün içindeki videoya dönüşüyor), 7,8–8,7 (parıltı bölme çizgisini aşıp gerçek dünyadan ürüne geçiyor), 17,9–18,9 (kart iki sahneyi taşıyor), 20,57 (odak insandan ürüne devrediliyor). Zayıf olan yerler: 10,30'da zemin hiçbir gerekçe olmadan başka bir ofis plakasına geçiyor (8,0'deki kafe planı kayboluyor). Panel hiçbir plakadan ışık almıyor. 18,9–22,0'daki baloncuklar plakanın derinliğiyle hiçbir ilişki kurmuyor, kadının üstünde süzülüyor.

**Cam, parıltı ve mavi gradyan gerekçeli mi?**

- **Gerekçeli:** Carousel'deki cam zar (23,93–27,2) bir çeviri metaforu: dil zardan geçip selama dönüşüyor. Parıltı yıldızının logonun parçası olması motife bir mantık kazandırıyor, 28,4'te bu döngü kapanıyor.
- **Şablon:** 2,0–4,4 buzlu cam kütüphane paneli (arkasında okunacak bir şey yok, cam efektinin gerekçesi yok). 6,6–7,7 "30 Seconds" çevresinde parıldayan küçük yıldızlar (dekoratif parçacık). 18,0–18,6 video kartının neon mavi ışıması ve 18,9–22,0 baloncukların dış ışıması (FELSEFE: "gerekçesiz neon, parlama"). 27,3–28,3 kadrajı kaplayan düz, grensiz mavi gradyan yıldız (FELSEFE: "plastik gradyan"). 29,5 buzlu cam buton.
- 4 köşeli parıltı, 2024–25'in jenerik "AI" ikonu. Marka bunu logosu yapmış, ama motifin kendisi ayırt edici değil.

**AI slop sınırına yaklaşılan anlar:**

1. **6,6–7,7:** Hayalet kopya ile dekoratif parıltılar aynı karede. Hayalet kopya tek başına yeterliydi, parıltılar çıkarılmalı.
2. **15,87–18,0:** Derin mavi, vinyet, bulanık dalga çubukları ve nokta ızgarası bir arada: "voice AI" stok zemini. Gerekçesi (ses) doğru ama uygulama klişe.
3. **18,0–22,0:** Neon ışımalı kart ve baloncuklar. İkon-imleç fikri iyi, ışıma onu ucuzlatıyor.
4. **27,3–28,3:** Grensiz dev gradyan yıldız 3B dönüyor ("anlamsızca dönen obje" sınırı). Logoya dönüştüğü için yarı gerekçeli.
5. **24,0–27,2:** Eşit aralıklı (~0,76 sn) mekanik değişim. VO çukurlarına ölçülü olarak oturduğu için kabul edilebilir.
6. **L1 metin hataları (somut):**
   - 19,0–23,9: Panel başlığı **"Abondened Cart"**, aynı ekrandaki Name alanında "Abandoned Cart" yazıyor.
   - Dil listesinde dil yerine ülke adları: **"Ireland"** (23,93–24,3), **"Korea"** ve **"Turkey"** (~27,0–27,3).
   - 21,8–23,9: Dil "Italian" seçiliyken videoda **İngilizce** altyazı çıkıyor, yani çeviri vaadini görsel olarak çürütüyor.
   - İki farklı arayüz sürümü kullanılıyor: 2,0–15,0 arası kenar çubuğu "Workspace / Dashboard / Library", 18,7–23,9 arası "BETA / Home / Library".
7. **11,7:** Panel ~0,1 sn boş kalıyor. Sayfa geçişi bir boşluk karesi gibi okunuyor.
8. **3,0–4,4 ve 10,5–11,5:** Arayüz metinleri okunamayacak kadar küçük. Doku olarak kabul edilebilir, ama dosya listesi bir bilgi gibi sunuluyor.
9. **Ses:** Müzik ~20 dB geride, kurguya hiç vurgu yapmıyor. 30,25'te VO sert kesiliyor, son 0,63 sn dijital sessizlik.

**Öneriler (FELSEFE §10 biçiminde):**

- 6,6'da parıltıları kaldır, yalnızca hayalet yankıyı bırak.
- 18,0–22,0'da dış ışımayı ~%70 azalt, baloncuklara plakanın sığ alan derinliğine uygun hafif bir bulanık gölge ver.
- 27,3'teki dev yıldıza zemindeki grene eşit bir doku ekle.
- 30,25'te VO'nun bitişine bir müzik vuruşu yerleştir ve son 0,63 sn'yi müziğin kuyruğuyla doldur.
- Tüm metinleri kontrol listesinden geçir ("Abandoned", "Irish / Korean / Turkish").
- Altyazıyı seçili dilde göster.

**Aynı stüdyo mu? (0004 ile)**

- **Ölçüldü:** Zamansal ortalama + yüksek geçirgen taramasında 0004'ün sol üstünde sabit bir **"zelios"** filigranı net çıkıyor (klasör adı "zellos"). 0005'te aynı yöntemle **filigran yok**.
- **Çıkarım:** Ortak unsurlar çok fazla. Aynı vektör UI kiti (Library, BETA, "Leave Feedback", "421.5 Credits", John Smith, bayraklı video kartları), aynı "Lang Ease" aralık kapanması, aynı langease.ai yazımı, aynı 4 köşeli parıltı, aynı lacivert/mavi iki tonlu tipografi, aynı buz mavisi zemin. Ya aynı stüdyonun (büyük olasılıkla "zelios") işi, ya da aynı proje dosyasından türetilmiş. 0005 filigransız bir müşteri teslimi ya da farklı bir kurgu olabilir. Kesin değil.

**Öğrenilecekler:** Plan → küçük resim, panel → imleç, izli parıltı taşıyıcı, kart taşıyıcılı geçiş, ikon-imleç, odak devri, VO nefesine kesme, carousel'i VO ritmine bağlama, genişlik/aralık oturması.

**Kopyalanmayacaklar:** Neon ışıma, dekoratif parıltı, grensiz düz mavi gradyan, buzlu cam CTA, jenerik AI parıltı ikonu, yer tutucu UI verisi, tek tonu olmayan marka mavisi. LangEase marka kimliği (J + yıldız logosu, mavi aile) alınmaz; yalnızca teknikler alınır.
