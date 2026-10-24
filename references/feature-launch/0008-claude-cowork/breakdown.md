# 0008 · Anthropic, Claude Cowork özellik filmi (zamanlanmış görevler)

> Kaynak: `source.mp4` (orijinal ad: `claudecowork.mp4`) · Format: `feature-launch` · Çıta: **A** (öneri; kapsamı özellik filmi anlatısı, ışıkla zaman geçişi ve ajanın cihazlar arası sürekliliği; gerekçe §10'da)
> Teknik: 80,67 sn (1936 kare; ses 80,74 sn) · 3840×2160 · 24 fps · H.264 Main (~9,8 Mb/s, yuv420p, BT.709 sınırlı aralık, `Lavf62.3.100`) + AAC LC stereo 44,1 kHz (128 kb/s)
> Yöntem: Saniyede 1 ve 2 karelik kontak föyleri (hepsine bakıldı); 12 geçişte 24 fps'te kare kare föyler. Kesmeler 160×90 gri karelerde kare farkıyla (komşu medyanının 3 katı ve 2 seviye eşiği) bulundu, her aday kare çiftine bakılarak doğrulandı. Metin tutuşu 1920 genişliğe indirilmiş şeritlerde sütun başına mürekkep sınırlarıyla ölçüldü. Renkler 96×54 alan ortalamasından ve 4K karelerden renk kümeleriyle, gren 4K gri karelerde 96 px'lik düz yamalarda yüksek geçirgen RMS'iyle, yarım ton aralığı satır otokorelasyonuyla ölçüldü. Ses: `atelier-audio` (BS.1770 loudness, gerçek tepe, spektral akı onset zarfı, tempo, kesme etrafında "nefes → vuruş"), ffmpeg ebur128 çapraz kontrolü, alçak (<150 Hz) ve tiz (>3 kHz) bantta 10–100 ms RMS, onset otokorelasyonu ve nabza göre faz.
> Not: **Ölçüldü** etiketli bilgiler veriden geliyor. **Çıkarım** etiketli bilgiler karelere bakılarak yapılmış tahminler. Ölçüm sınırı: 24 fps'te bir kare 41,7 ms. Konumlar aksi yazılmadıkça 1080p piksel cinsinden.

Bu dosya, 0001'deki standart kırılım formatını ve 0007'nin bölüm yapısını izler.

---

## 1. Tek cümlede

Cowork'ün "sen yokken de çalışır" vaadini özellik listesiyle değil, tek bir kullanıcının tek bir gününü izleyerek anlatıyor: Maya akşam uzun bir istem yazar, dizüstünü kapatır, Claude gece çalışır, sabah 8:14'te telefona hazırlık belgesi düşer, Maya e-postayı iki yerden düzeltir, toplantıdan sonra özet kendiliğinden gelir. Zamanın geçişini saat yazısıyla değil, zeminin ve ekranın ışığıyla (mavi gündüz → gün batımı → lacivert gece → şafak → sıcak krem) anlatıyor. Claude'un spark işareti filmi cihazdan cihaza taşıyan kurye, kapanışta da logonun kendisi oluyor.

## 2. Çekim listesi

| # | Zaman (sn) | Ne oluyor | Teknik |
|---|---|---|---|
| 1 | 0,00–2,83 | Mavi (`#6898C9`) zeminde ince, açık renkli kesişen yaylar. Beyaz serif "Claude keeps working," kelime kelime soluktan tama gelir (0,00–0,33). 1,04–1,25'te satır sola ivmelenir (merkez −64 px), 1,29'da "even when you're not" belirir ve tüm satır 1,71'e kadar yeniden ortalanır | ≈ T70 (cümlecik bloğu + tek süzülme), ≈ T05 |
| 2 | 2,54–3,60 | Başlık ölçekle geri çekilerek söner (2,54–2,86; kenarlar ~%10 içe). Boş beyaz kart büyüyerek gelir, içerik ("How can I help you today?", Chat · Cowork) ~3,0'da kartın içinde belirir | Önce kap, sonra içerik (≈ T12) |
| 3 | 3,80–5,00 | İstem yazılmaya başlar: 4,00'te 28, 4,50'de 61 karakter (~66 karakter/sn). Tiz bantta yazımla eşzamanlı geçişler (**çıkarım:** klavye tıkları) | ≈ T44 (önce arayüz sesi, sonra müzik) |
| 4 | **5,000**–9,79 | Kesme → istemin aşırı yakın planı, kamera imleci izler. Kesmede ~87 karakter atlanır (83 → 170). 6,792 ve 8,292'de kamera hareketinin tepesinde gizli kesmeler. Dört komut yazıldıktan sonra arkalarına şeftali vurgu (`#E8C8B8`) soldan sağa ~0,4 sn'de dolar: "Build my prep doc", "Draft the renewal email", "Run the prep at 8am tomorrow", "After the meeting, give me the recap and action items." | T54, T42, T71, T20, **T75** |
| 5 | **9,792**–12,63 | Geniş plana kesme. Yazım aynı kelimede sürer ("After|" → "After the|"). İstem 11,0'de biter (415 karakter), son komut vurgulanır, imleç gönder düğmesine gider ve tıklar (**çıkarım:** ~12,2) | T42 + T48 (metin kesmeden geçer), T06 |
| 6 | **12,625**–13,96 | Krem zemin (`#F6F6F4`): serif "Got it." iki karede kelime kelime gelir, altında spark bir noktadan büyür | T36 |
| 7 | 13,96–24,92 | "Got it." yanıtın ilk kelimeleri olur ve sohbet görünümü kurulur. Yanıt yer yer kare başına bir kelime akar. "Used 4 integrations": Slack, Gmail, Calendar, Drive satır satır doğrulanır. Progress kartı iki adım, iki "Schedule task" kutusu imleçle onaylanır. "Both scheduled tasks are set. Here's what's queued: 8:00 AM PT" | T48, T09, T02, T06 |
| 8 | **24,917**–28,40 | Kesme → uygulama penceresi mavi zeminde. 26,0–26,5 kamera geri çekilir, dizüstü gri-mavi sahnede (`#C2D1DD`) belirir. Ekran 27,0'dan itibaren gün batımı sıcaklığına döner. 27,8–28,3 kapak kapanır, spark ekrandan ışık olarak yükselir | T39, **T73**, T57 |
| 9 | 28,40–35,00 | Gece: lacivert zemin (`#3C628C`), mercan yarım ton bulut. Beyaz karede spark, "Finding tools…" hapı. Çevrede farklı netlikte uydu etiketleri: Search email files, Acme leadership, 11am QBR, Locating files, Build prep document, Creating. ~32,5'te hap mercana döner ("Finishing up your task…"), 34,5'te spark karesine çöker | **T74**, T02, T07, T12 |
| 10 | 35,00–36,45 | Şafak: zemin açılır, spark mercan bir noktaya küçülüp düşer. Telefon alttan yükselir: kilit ekranı "Monday 8:14", kumsalda gün doğumu fotoğrafı, çerçevede sıcak kenar ışığı (`#C89878`). Nokta uygulama ikonuna oturur, **36,33**'te bildirim açılır ("Your Acme brief is ready"), bas **36,39**'da döner | T57, T73, nefes → vuruş |
| 11 | 36,45–47,00 | Telefonda yanıt ve "acme_qbr_artifact.html". "Acme Logistics — QBR prep" belgesi kaydırılır: Needs your attention (kaynak etiketli üç madde: Gmail, Slack, Transcript), Talking points, Before 11 AM listesi, "Renewal email redrafted — in your drafts, unsent." | T09 |
| 12 | 47,00–49,70 | Telefon e-posta taslağına geçer, saat 8:19 | — |
| 13 | **49,708**–51,50 | Kesme → e-postanın yakın planı. "[CONFIRM WITH JORDAN: current ticket status]" mavi seçili (`#C0D8F8`, metin `#1858A8`). **50,875**'te yerinde "tickets are down to 9, holding." ile değişir (tek karelik soluklaşma) | T21, T42 |
| 14 | **51,500**–58,20 | Telefon geniş plan, saat 8:21. İkinci seçim ("as in the sheet I sent in May…"). 54,4–55,3 kesmesiz itme ile yakın plana, metin yeniden yazılır ("but let's make the last month right before we talk numbers."). 56,6–57,4 kesmesiz geri çekilme | T21, T18 (kamera itişiyle odak) |
| 15 | 58,20–59,20 | Telefonun üstü mercan-kahveye döner (ekran kararır), telefon iner, spark yukarı çıkar ve "Acme QBR ended" hapına açılır | T57, T12 |
| 16 | 59,20–64,90 | Açık krem zemin, mercan yarım ton bulut: "Running your recap", ardından dört satır tek tek: "Found today's QBR transcript in Gmail", "Swept #acct-acme and inbox since 8am", "Action items — 2 yours, 1 theirs", "Drafting follow-up…". Spark işaretleri onay işaretine döner | T74, T09, T02 |
| 17 | 64,90–67,40 | Dizüstü alttan yükselir, ekran sıcak sarıdan maviye döner | T39, T73 |
| 18 | **67,417**–72,60 | Kesme → sohbetin yakın planı. Özet akar: "It went well…", Action items, "Renewal status: yellow → leaning green", "Follow-up email to Dana is in your drafts… Not sent." Kullanıcı ~70,6–72,4 arasında "Amazing! Let's do this for every client meeting on my calendar moving forward." yazar (79 karakter, ~44 karakter/sn) | T42, T09 |
| 19 | 72,60–74,00 | Pencere aşağı kayar, üstte slogan sahnesi açılır (kesmesiz dikey geçiş) | — |
| 20 | 74,00–76,85 | "Your thinking sets the direction." 74,00–74,33'te solarak gelir. "Claude keeps it moving." 250 ms sonra (74,25–74,50). Krem zemin, alttan mercan yarım ton parıltı | ≈ T05 |
| 21 | 76,60–77,80 | Satırlar söner, yarım ton bulut halkaya, **77,17**'de tek noktaya çöker. Ses 76,44–77,15 arasında neredeyse yok. Nokta spark'a büyür ve döner, ses vuruşu 77,20–77,55 | T17, T01 |
| 22 | 77,83–80,67 | "Claude" yazısı spark'ın sağından harf harf (kare başına bir harf) yazılır. 78,30'dan sona dijital sessizlik (2,4 sn) | T01, T36 |

**Ölçüldü, sert kesmeler (24 fps, kare hassasiyetinde):** 5,000 · 9,792 · 12,625 · 24,917 · 49,708 · 51,500 · 67,417. Gizli kesmeler (aşırı yakın planda, kamera hareketinin hız tepesinde): 6,792 · 8,292. Plan süreleri (gizli kesmeler hariç): 5,00 · 4,79 · 2,83 · 12,29 · 24,79 · 1,79 · 15,92 · 13,25 sn. Ortalama 10,1 sn, medyan 8,6 sn. **Ölçüldü, kesmesiz sahne değişimleri:** 2,9 (başlık → kart), 13,96 (başlık → sohbet), 26,0 (geri çekilme), 28,0 (gece), 35,5 (şafak → telefon), 47,0, 54,4 ve 56,6 (itme ve geri çekilme), 58,5 (telefon → bulut), 65,0, 73,0 (dikey geçiş), 76,6 (logoya çöküş). Kare farkı bu anlarda tek kareli tepe değil, 10–30 karelik rampa çiziyor.

## 3. Görsel dil

- **Üç zemin, üç dünya (ölçüldü, köşe ortalamaları):** Kullanıcının istem anları mavide (`#6898C9`, 0–4,9 ve 9,8–12,6, 25,0–25,9). Claude'un sohbeti ve belgeleri kremde (`#F6F6F4`). Cihazlar gri-mavi bir sahnede (`#C3D1DD`), üzerinde açılıştaki yay deseni. Kapanış sıcak kremde (`#F9F6F3`).
- **Gren yok (ölçüldü):** Düz yamalarda yüksek geçirgen RMS medyanı mavi zeminde, sohbet kreminde ve logo karesinde 0,00 (en fazla 0,14). Gece karesinde 0,33, ama orada düz yama sayısı az (19/84) ve değer yarım ton deseninden geliyor. Bit hızı 0007'nin üç katı (~9,8 Mb/s), yani grensizlik kodlama kaybı değil, tasarım kararı.
- **Doku yarım tondan geliyor (ölçüldü):** Gece bulutunda ve kapanış parıltısında aynı nokta ızgarası var: 4K'da 35 px aralık (satır otokorelasyonu 0,82–0,91), yani genişlikte ~110 sütun. Ekran uzayına kilitli görünüyor: 1,5 sn arayla dört kesitin üçünde 0 px kayma (dördüncüsü yarım aralıkta belirsiz). Nokta boyu ışık yoğunluğuyla büyüyor (**çıkarım**, karelerden).
- **Renk:** Rengi Claude'un mercanı (`#D87058`, spark) ve onun açık tonları taşıyor: istem vurgusu `#E8C8B8`, gece noktaları `#D8A898`, kapanış noktaları `#F0D0C0`. Tek soğuk vurgu seçim mavisi (`#C0D8F8` zemin, `#1858A8` metin), yani düzenlenecek yer. Mürekkep `#101010`.
- **Tipografi:** Claude'un sesi serif (slogan, "Got it.", yanıtlar, wordmark), kullanıcının sesi sans (istem). Sınıflama monospace küçük etiketlerde. Açılış sloganında satır yüksekliği ~80 px, satır genişliği tamamlandığında 1652 px (kare genişliğinin %86'sı). Kapanış sloganında iki satır (1180 ve 888 px).
- **Arayüz:** Yeniden inşa edilmiş, gerçek Cowork bileşenleri: Chat · Cowork seçici, "Project or folder", entegrasyon adımları, Progress, Schedule task, Outputs ve Context paneli. **Çıkarım:** Ham ekran kaydı değil. Yanıtın kare başına bir kelime gelmesi ve imlecin kare tam varışları elle sahnelenmiş animasyon.
- **İç veri tutarlı (çıkarım, karelerden okundu):** "Run the prep at 8am" → görev "Once — Jul 6 at 8:00 AM" → telefonda 8:14 bildirimi → e-postada 8:19 ve 8:21 → "Find the 11am QBR on Monday" ile kilit ekranındaki "Monday" → ikinci görev 1:00 PM ve "since 8am" taraması. Hikâyedeki her saat ve ad birbirini doğruluyor (`GRS-16`'nın tersi).

## 4. Hareket dili

- **Uzun planlar, az kesme (ölçüldü):** 7 sert kesme, ortalama plan 10,1 sn. Sahne değişimlerinin çoğu kamera (geri çekilme, itme, dikey kayma) ya da renk geçişiyle yapılıyor. 0007'nin tersine kesme ağırlıklı değil, süreklilik ağırlıklı.
- **Ölçek kesmesi, metin sürekli (ölçüldü):** Kesmelerin dördü (5,000 · 9,792 · 49,708 · 51,500) geniş ↔ aşırı yakın plan arasında ve düzenlenen metin kesmeden geçiyor: "After|" yakın planda, "After the|" geniş planda. 67,417 de aynı gramerde (dizüstü → özet yakın planı). Göz hiçbir zaman yeniden başlamıyor: kesme yeri değil, büyütme oranı değiştiriyor.
- **Hız tepesinde gizli kesmeler (ölçüldü):** Aşırı yakın planda kamera satırdan satıra hareket ederken iki kesme var: 6,792 (kare farkı 7 → 18 → 27 → **33** → 13) ve 8,292 (11 → 15 → **32** → 30 → 14). Kesme rampanın tepesinde, göz hareketi görüyor (T71).
- **Kurye spark (çıkarım, kare kare föylerden):** Spark üç kez cihaz değiştiriyor: kapanan dizüstünden ışık olarak yükseliyor (27,8–28,4), sabah bir nokta olarak telefona düşüp uygulama ikonu oluyor (35,5–36,3), kararan telefondan çıkıp "Acme QBR ended" hapına açılıyor (58,5–59,2). Ajanın "nerede" olduğu her an belli.
- **Önce kap, sonra içerik (çıkarım):** İstem kartı boş beyaz bir kart olarak büyüyor, arayüz içeriği sonra beliriyor (2,9–3,0). Haplar spark karesinden açılıyor (28,6 · 59,0).
- **Metin girişleri soluktan tama (ölçüldü, açılış):** Açılışta yeni kelimenin aydınlık kenarı, tam opak kenardan ~0,2 sn önde gidiyor (ör. 0,083'te aydınlık 1188 px'e kadar, tam opak 0,125'te 904 px'e kadar). Kapanışta satırlar ~0,3 sn'de solarak geliyor, ikinci satır 250 ms gecikmeli. 0007'deki tek karelik glif belirmesinden farklı.
- **Yazım hızı (ölçüldü, karelerden okunan karakter sayısıyla):** İstem ~48–66 karakter/sn yazılıyor. 3,80–11,0 arasında 415 karakter; 5,000 kesmesinde 87 karakter atlanıyor. Kapanıştaki kullanıcı yanıtı ~44 karakter/sn. Claude'un yanıtı yer yer kare başına bir kelime (~24 kelime/sn).
- **Taşma ve yay yok (çıkarım):** Kart, telefon ve dizüstü girişlerinde sıçrama görmedim. Eğri uydurulmadı.

## 5. Ses: ölçümler

- **Ölçüldü, yapı:**

  | Bölüm | Zaman (sn) | Ölçüm |
  |---|---|---|
  | Giriş | 0–5,12 | Bas yok (alçak bant −43…−50 dB), geniş stereo ped (yan kanal ≈ tam karışım). 3,80'den itibaren tiz bantta 60–120 ms aralıklı geçişler (**çıkarım:** yazım tıkları) |
  | **Bas girişi** | 5,12 | Alçak bantta 50 ms'de −47 → −12 dB (+35 dB). 5,000 kesmesi bastan **120 ms önce** |
  | Müzik A | 5,12–27,20 | Bas baskın (0,5 sn'de alçak bant tam karışımın ~2 dB altında). Bas boşlukları 6,00 · 10,94 · 16,00 · 20,94'te: 5 sn'lik döngü |
  | **Kırılma** | 27,20–36,39 | Bas çekilir (tizler 26,5'te düşer, −41 → −57 dB). Seviye −21…−26 dB, 9,2 sn. Dizüstü kapanması ve gece bölümü |
  | **Bas dönüşü** | 36,39 | Alçak bantta 50 ms'de −50 → −11 dB (+39 dB). Bildirim 36,33'te açılıyor, yani bas 60 ms sonra |
  | Müzik B | 36,39–76,44 | Bas boşlukları 37,26 · 42,20 · 47,26 · 52,18 · 57,26 · 62,18 · 67,24 · 72,18 (4,94 / 5,06 sn sırayla) |
  | **Boşluk** | 76,44–77,15 | Alçak bant −57…−87 dB, tam karışım −30…−43 dB. Bulut halkaya çöküyor |
  | **Logo vuruşu** | 77,20–77,55 | Nokta 77,17'de, yükseliş 77,20'de başlıyor. atelier-audio: çukur −43,3 dB (77,14), derinlik 24,3 dB, yükseliş +10,6 dB |
  | Kuyruk | 77,55–78,25 | Ses 78,25'te biter |
  | **Dijital sessizlik** | 78,30–80,74 | Wordmark 2,4 sn sessizlikte durur |

- **Ölçüldü, seviye:** Bütünleşik −12,0 LUFS, LRA 7,7 LU, **gerçek tepe +1,1 dBTP**. ffmpeg ebur128 ve atelier-audio aynı sonucu verdi (−12,02 LUFS, 7,70 LU, +1,08 dBTP). Gerçek tepe 0 dBTP'nin üstünde: `SES-03` sınırını (−1 dBTP) 2,1 dB aşıyor. Kodlayıcıda örnekler arası kırpılma riski var.
- **Ölçüldü, tempo:** Onset zarfı otokorelasyonunda tepeler 0,31 · 0,63 · 0,94 · 1,25 · 1,56 · 1,87 · 2,19 · 2,50 sn, yani 0,3125 sn'nin katları. En güçlüleri 2,50 (0,60) ve 1,25 (0,56). İnce taramada nabız 0,31255 sn. atelier-audio'nun tahmini 64,00 BPM (0,9375 sn = 3 nabız). **Çıkarım:** Ölçü 2,5 sn, yani ~96 BPM 4/4 ve 5 sn'lik iki ölçülük döngü. 64 BPM tahmini, 3+3+2 senkoplu bir kalıbın metrik belirsizliği olabilir. Hangisinin "doğru" vuruş olduğunu dinlemeden ayırt edemiyorum.
- **Ölçüldü, müzik görüntüye yerleştirilmiş:** İki bas girişi de döngünün aynı yerinde: girişten 0,88 sn sonra bir bas boşluğu geliyor (5,12 → 6,00 ve 36,39 → 37,26). Kırılmadan önceki ve sonraki döngülerin fazı 1,26 sn kayıyor (A: 6,00 mod 5 = 1,00; B: 37,26 mod 5 = 2,26). 1,26 sn, 96 BPM'de iki vuruş. **Çıkarım:** Müzik kırılmada kurgulanmış, böylece aynı müzikal cümle (bas girişi) hem ilk kesmeye hem sabah bildirimine oturuyor.
- **Ölçüldü, kesme-vuruş:** Kesmeler vuruşa kilitli değil. 7 sert kesmenin 0,3125 sn'lik nabza göre fazı: −150 · −46 · −26 · +77 · −136 · +93 · +70 ms. Yarım periyot ±156 ms olduğundan bu dağılım homojene yakın (n küçük, istatistik zayıf). 0007'deki faz kilidi (p = 4·10⁻¹⁰) burada yok. Kurgu müziğe değil, yazım ve tıklama gibi hikâye olaylarına göre yapılmış. Müzik ise yapısal anlarda görüntüye uyduruluyor.
- **Ölçüldü, "nefes → vuruş" (atelier-audio, kesme etrafında):**

  | Olay | Zaman | Çevreye göre çukur | En güçlü yükseliş / zamanı |
  |---|---|---|---|
  | Yakın plan → geniş | 9,792 | 10,6 dB | +13,4 dB, +58 ms |
  | "Got it." | 12,625 | 5,3 dB | +10,8 dB, +35 ms |
  | Pencere → geri çekilme | 24,917 | 8,2 dB | +12,9 dB, +143 ms |
  | E-posta yakın planı | 49,708 | 4,6 dB | +9,4 dB, +32 ms |
  | Telefon geniş | 51,500 | 8,6 dB | +10,4 dB, −90 ms |
  | Özet yakın planı | 67,417 | 5,8 dB | +5,1 dB, +253 ms |
  | Logo noktası | 77,30 | **24,3 dB** | +10,6 dB, 0 ms |
  | İlk kesme (bas girişi) | 5,000 | 0,0 dB (giriş zaten sessiz) | +17,1 dB, +160 ms |

  **Çıkarım:** 5 sn'lik döngü ve hi-hat yoğunluğu yüzünden müzik bölümünde her yerde 5–13 dB'lik yükselişler var. Bu tablodaki küçük çukurlar tasarlanmış nefes sayılmamalı. Tasarlanmış üç nefes var: giriş (0–5,1) → bas, kırılma (27,2–36,4) → bildirimle bas dönüşü, 0,7 sn boşluk → logo.
- **Çıkarım, seslendirme:** Seslendirme yok. 0,5 sn'lik seviyelerde konuşmaya benzer modülasyon görmedim. Dinleyerek doğrulamadım.

## 6. Anlatı yapısı

1. **Vaat:** "Claude keeps working, even when you're not" (0–2,8).
2. **İstek:** Tek uzun istem. Dört vurgulu komut filmin dört bölümünü önceden haber veriyor: hazırlık belgesi, e-posta taslağı, saat 8 çalıştırması, toplantı sonrası özet (2,9–12,6).
3. **Kabul ve planlama:** "Got it.", entegrasyonların doğrulanması, iki zamanlanmış görev (12,6–24,9).
4. **Gece:** Dizüstü kapanır, ajan yarım ton bulutta çalışır (24,9–35,0).
5. **Sabah:** 8:14 bildirimi, hazırlık belgesi (35,0–47,0).
6. **İnsanın son sözü:** E-posta taslağında Claude'un bıraktığı "[CONFIRM WITH JORDAN…]" boşluğunu Maya doldurur ve bir cümleyi yeniden yazar (47,0–58,2).
7. **Toplantıdan sonra:** "Acme QBR ended" → özet kendiliğinden çalışır (58,2–67,4).
8. **Sonuç ve genelleme:** Özet, "yellow → leaning green", kullanıcı "her müşteri toplantısı için yap" der (67,4–72,6).
9. **İmza:** "Your thinking sets the direction. Claude keeps it moving." → spark → wordmark (74,0–80,7).

Anlatı sözleşmesi tam: "Kullanıcı akşam bir istek bırakır, Cowork geceyi ve sabahı çalışarak geçirir, kullanıcı sabah hazır bir belge ve taslakla toplantıya girer." Film bunu ilerletmeyen tek çekim içermiyor. 0007'nin yetenek turunun tersine tek bir hikâye. İnsan yüzü hiç yok, ama insan iki yerde karar veriyor (e-posta düzeltmeleri). "Kontrol sende" mesajı sloganda değil, eylemde gösteriliyor.

## 7. Zanaat imzaları

Bu filmi "akıcı" yapan, ilk bakışta fark edilmeyen detaylar:

- Uzun istemin okunması beklenmiyor, ama dört vurgu okuma rotası çiziyor ve vurgular filmin bölümleri oluyor
- Yazım geniş ↔ yakın plan kesmelerinden kesintisiz geçiyor; kesme metnin yerini değil, büyütmeyi değiştiriyor
- Gizli kesmeler kamera hareketinin en hızlı karesinde
- "Got it." önce tam ekran bir cevap, sonra sohbetteki yanıtın ilk kelimeleri
- Saatin geçişi zeminin ışığında: mavi gündüz (B−R +93) → gece laciverti → şafak (+26) → sıcak krem (−6…−11). Film başladığından daha sıcak bitiyor
- Gece "çalışma"sı ekran görüntüsüyle değil, bir ışık bulutuyla gösteriliyor. Uydu etiketleri farklı derinlikte, odak dışında
- Spark üç kez cihaz değiştiriyor, kapanışta bulut onun içine çöküyor
- Telefonun çerçevesi spark yaklaşırken sıcak bir kenar ışığı alıyor
- Bas, bildirimin açıldığı anda (60 ms sonra) dönüyor; kırılma tam gece boyunca sürüyor
- Claude'un taslağı bilerek bir boşluk bırakıyor ("[CONFIRM WITH JORDAN…]"), yani insan döngüde
- Hikâyedeki her saat, gün ve ad (8:00, 8:14, 8:19, 8:21, 11am, Monday, 1:00 PM) birbirini doğruluyor
- Logo bir sessizlik kapısından sonra geliyor: 0,7 sn boşluk, noktadan spark, harf harf wordmark, 2,4 sn dijital sessizlik

## 8. Teknik kataloğuna giden adaylar

T-ID'ler `references/techniques.md`'den. Bu referanstan üç yeni teknik eklendi (T73–T75), geri kalanı mevcut T-ID'lerle eşlendi.

| Teknik | Eşleşme | Nerede (sn) | Tanım / parametreler (taslak) |
|---|---|---|---|
| Işıkla zaman geçişi | **T73 (yeni)** | 24,9–36,4 · 58,2–59,2 · 64,9–67,4 · 72,6–80,7 | Zeminin ve ekranın renk sıcaklığı saatin geçtiğini anlatır. Ölçülen köşe renkleri: `#6898C9` (gündüz, B−R +93) → `#C2D1DD` (sahne, +27) → ekranda gün batımı → `#3C628C` (gece, +71…+80) → `#C3D0DD` (şafak, +26) → `#F2EFEC` (öğleden sonra, −5) → `#F7F2ED` (kapanış, −11). Geçişler 0,5–1 sn'lik sürekli renk kaymasıyla, kesmeyle değil. Arayüzdeki saatlerle tutarlı olmalı |
| Yarım ton ışık bulutu | **T74 (yeni)** | 28,4–35,0 · 59,2–64,9 · 74,0–77,2 | Ekran uzayına kilitli nokta ızgarası (4K'da 35 px aralık). Nokta boyu ışık yoğunluğuyla büyür. Gece lacivertte `#D8A898`, gündüz kremde `#F0D0C0`. Kapanışta halkaya, sonra tek noktaya çöker (76,6–77,17). Grensiz düz parıltının yerine dokulu, okunur bir ışık |
| Vurgulu istem = anlatı haritası | **T75 (yeni)** | 5,0–11,0 | Uzun istemde yalnızca dört komut, yazıldıktan sonra vurgulanır. Vurgu soldan sağa ~0,4 sn'de dolar (**çıkarım**, 170 → 180. kareler). Her vurgu filmin bir bölümü olur. Okunamayacak hızdaki istemde (~58 karakter/sn) okuma rotasını vurgular çizer |
| Dikte vurgusu | T20 | 5,0–11,0 | T75'in mekanizması: yazılan cümlenin arkasında yumuşak dolgu (`#E8C8B8`) |
| İmleç takipli kamera yazımı | T54 | 5,0–9,79 | Aşırı yakın planda kamera imleci izler, satır değişimlerinde hızlı yeniden çerçeveleme |
| Ölçek kesmesi, metin sürekli | T42 + T48 | 5,000 · 9,792 · 49,708 · 51,500 · 67,417 | Geniş ↔ aşırı yakın plan kesmesi, düzenlenen metin kesmeden geçer. T42'deki gibi vuruşa kilitli değil (faz −150…+93 ms) |
| Tepe hızda süreksizlik | T71 | 6,792 · 8,292 · 5,000 | Gizli kesmeler kamera rampasının tepesinde. 5,000'de 87 karakterlik zaman atlaması kesmeye gizlenmiş |
| Kurye nesne | T57 | 27,8–28,4 · 35,5–36,3 · 58,5–59,2 | Spark cihazlar arasında taşınır, varışta içerik (bildirim, hap) doğurur. 0005'teki canlı plan → arayüz yerine cihaz → bulut → cihaz |
| Durum ifadeli marka avatarı | T36 | 12,6 · 28,6–35,0 · 77,17–77,8 | Spark düşünürken büyüyen nokta, çalışırken beyaz kare, bitince onay işareti, kapanışta logo |
| Logo-köprü morfu | T01 | 76,6–78,0 | Yarım ton bulut → halka → nokta → spark → wordmark |
| Kenardan içe çöküş | T17 | 76,6–77,17 | Bulutun halkaya ve noktaya çökmesi |
| Bağlam sarmalama | T39 | 24,9–26,5 · 64,9–67,4 | Pencere önce boşlukta, sonra dizüstü çerçevesi etrafında belirir |
| Şekil → arayüz morfu | T12 | 2,9–3,0 · 28,6 · 59,0 | Boş kart → istem kutusu; spark karesi → durum hapı |
| Durum şeridi | T02 | 28,6–35,0 · 59,2–64,9 | Monospace değil: hap içinde "Finding tools…", "Searching the web…", "Running your recap" |
| Derinlik yığını | T07 | 28,6–35,0 | Uydu etiketleri farklı bulanıklıkta (**çıkarım**). Parallax ölçülmedi |
| Seç-sil-yeniden yaz | T21 | 49,7–51,0 · 52,5–56,5 | Yer tutucunun ve bir cümlenin seçilip yeniden yazılması: "insanın son sözü" |
| Odaklama (kamera itişi) | T18 | 54,4–57,4 | Kesmesiz itme ve geri çekilme |
| Okuma hızlı kademeli inşa | T09 | 59,2–64,9 · 14–24 | Özet satırlarının ve entegrasyon adımlarının tek tek gelmesi |
| İmleç koreografisi | T06 | 11,4–12,3 · 21–24 | Gönder ve iki "Schedule" tıklaması |
| Blok + yaz + süzül | ≈ T70 | 0,0–1,71 | Harf harf değil cümlecik cümlecik: ilk cümlecik gelir, satır sola kayar, ikinci cümlecik gelir ve satır tek süzülmeyle ortalanır |
| Vurgu-oturan yazım | ≈ T05 | 0,0–1,7 · 74,0–74,5 | Kelimeler soluktan tam mürekkebe oturur (~0,2–0,3 sn) |

## 9. Bu referansın "yapmadıkları" (en az yaptıkları kadar önemli)

- Seslendirme yok, açıklayıcı alt yazı yok. Hikâyeyi yalnızca arayüz ve iki slogan taşıyor (çıkarım)
- Özellik listesi, ikon ızgarası ve "Unlock…" türü kopya yok
- Mor-mavi düz gradyan yok: tek "parıltı" yarım ton ve marka mercanında
- Gren yok (ölçüldü 0,00), hareket bulanıklığı yok (çıkarım)
- Hızlı montaj yok: en kısa plan 1,5 sn (gizli kesmeler dahil), sert kesmeler arasında 1,79 sn
- Kesmeler vuruşa kilitlenmemiş (ölçüldü)
- İnsan yüzü ve canlı çekim yok. Tek fotoğraf telefonun kilit ekranı
- Kapanışta parçacık ya da parlama yok: bulut çöküyor, logo sessizlikte yazılıyor
- Siyaha geçiş yok: film logo karesinde biter

## 10. Dürüst değerlendirme (0001, 0003 ve 0007'ye göre)

**Çıta önerisi: A**, ama kapsamı dar. Bu film özellik filmi anlatısında kütüphanedeki en net örnek: tek görev, tek gün, gerçek arayüz, baştan sona tutarlı iç veri ve "sen yokken çalışır" vaadinin zamanın ışıkla geçişiyle gösterilmesi. Kurguyu müziğe değil hikâyeye kilitliyor, müziği ise yapısal anlarda görüntüye uyduruyor (iki bas girişi aynı müzikal cümle). Tipografi hareketi ve ses-kesme kilidi için çapa 0007, doku ve kamera derinliği için 0001 kalmalı. Ses mastering'i C.

**0007'den iyi yaptıkları:**
- **Hikâye:** 0007 bir yetenek turuydu (dört kullanım alanı). 0008 tek bir kullanıcının tek bir sorununu çözüyor. FELSEFE ilke 11'deki anlatı sözleşmesi eksiksiz.
- **Süreklilik:** 34 kesmeye karşı 7. Sahneler kamera ve renk geçişiyle bağlanıyor, ajan (spark) her geçişte taşınıyor.
- **Uzun metnin yönetimi:** 0007 okunamayan yanıtları doku olarak bırakıyordu. 0008 de okunamayan bir istem yazıyor, ama dört vurguyla neyin önemli olduğunu söylüyor.
- **Işık:** 0007 dokusuz beyazdı. 0008 de grensiz, ama ışığı anlatı aracı olarak kullanıyor (T73, T74).

**0007'den zayıf ya da farklı yaptıkları:**
- **Ses-kesme kilidi yok:** 0007'de 34 olay faz kilitliydi. 0008'de kesmeler nabza göre dağınık.
- **Tipografi hareketi daha az sistemli:** Girişler soluktan tama geliyor, ama eğriler ölçülmedi ve tek bir gramer kanıtlanmadı.
- **Mastering:** −12,0 LUFS ve +1,1 dBTP. 0007 −17,6 LUFS ve −2,3 dBTP idi.

**0003'e göre (aynı marka):** Aynı kimlik (spark, serif, mercan, krem), ama 0003'ün slogan ↔ telefon döngüsünün yerine tek bir akış var. 0003'ün dikey selfie tanıklıklarına karşılık 0008'de insan yalnızca kararlarıyla var. 0003 B idi. 0008 aynı markanın anlatıda bir üst seviyesi.

**AI slop sınırına yaklaştığı yerler (somut):**
1. **Gerçek tepe +1,1 dBTP (ölçüldü):** `SES-03` sınırını (−1 dBTP) 2,1 dB aşıyor. Bütünleşik −12,0 LUFS. Bir L1 hatası, sıfır tolerans listesinde.
2. **8,292: Süreklilik hatası (ölçüldü).** Gizli kesmeden önce istem "…tomorrow so|" noktasındayken (197–198. kareler), kesmeden sonra "…Run t|" noktasına dönüyor (199–200. kareler): ~25 karakter geri. Kamera hızının tepesinde olduğu için fark edilmiyor, ama iki ayrı çekimden kurgulandığını gösteriyor (çıkarım). Motorumuz bunu yapmamalı: metin durumu kesmeden geçerken monoton olmalı.
3. **74,00–76,85: Kapanış sloganı okuma sınırında (ölçüldü).** 56 karakter ~2,75–2,85 sn ekranda: 19,6–20,4 karakter/sn. `TYP-01`'in 20 karakter/sn hata eşiğinde. Satır satır bakıldığında geçiyor (33 karakter 2,75 sn; 23 karakter 2,6 sn).
4. **Açılış sloganı:** 41 karakter, toplam 2,83 sn ekranda (eşik 2,41 sn, geçer), ama tam satır yalnızca ~0,96 sn duruyor. İlerleyerek okunduğu için kabul edilebilir.
5. **Okunamayan küçük metin:** Sohbet yanıtları, belge ve e-posta 1080p'de gövde boyu küçük (**çıkarım:** ~10–12 px, ölçülmedi), yer yer kare başına bir kelime akıyor. Doku olarak kullanılıyor ve odağa okunacakmış gibi konmuyor, ama telefonda izlenince içerik kayboluyor.
6. **5,000: 87 karakterlik zaman atlaması.** Kesmeye gizlenmiş, bilinçli bir kısaltma (T71). Kopyalanırken bilinçli seçilmeli.
7. **Yarım ton bulut "parlayan yapay zekâ bulutu" klişesine yakın.** Onu kurtaran ölçülebilir doku (35 px ızgara), anlatıdaki işlevi (yalnızca ajan çalışırken) ve kapanışta logoya çökmesi. Bu koşullar olmadan T74 slop'tur.

**Kütüphane notu:**
- **Ajanlar alsın:** Tek kullanıcı-tek gün anlatısı, ışıkla zaman geçişi, vurgulu istem, ölçek kesmesinde metnin sürekliliği, kurye marka nesnesi, insanın son sözünü taslakta boşluk bırakarak göstermek, müziğin yapısal anlarda görüntüye yerleştirilmesi, logodan önce sessizlik kapısı.
- **Ajanlar almasın:** Claude'un kimliği (spark, mercan, serif wordmark, yay deseni, Cowork arayüzü, sloganlar), 0 dBTP üstü master, kesmede metin geri gitmesi, okuma sınırındaki kapanış sloganı.
- **Eleştirmenler için:** L4'te (hikâye, sürpriz, duygu) özellik filmleri için üst referans. L3'te (akıcılık) süreklilik iyi, ama ses senkronu 0007'nin altında. L1'de ses mastering'i hata.

## 11. Işık ve doku notu (P6 için)

Bu filmin ışığı ve dokusu dikkat çekici ve kütüphanedeki diğerlerinden farklı. P6 ölçüm listesine almayı değerlendirebilir:

- **Gren yok, doku yarım tondan (ölçüldü):** Düz yüzeylerde yüksek geçirgen RMS 0,00. Doku, ekran uzayına kilitli 35 px'lik (4K) yarım ton ızgarasından geliyor. 0001'in grenli gradyanından (0,62–1,57) ve 0007'nin dokusuz beyazından farklı bir üçüncü yol.
- **Renk sıcaklığı anlatısı (ölçüldü, köşe ortalamaları):** B−R farkı +93 (açılış) → +27 (sahne) → +71…+80 (gece, ışıklılık ~95/255) → +26 (şafak) → −5…−11 (öğleden sonra ve kapanış). Film soğuk başlayıp sıcak bitiyor.
- **Ekran ışığı:** 27,0–28,3'te dizüstü ekranı gün batımı gradyanına dönüyor, 64,9–67,4'te sıcak sarıdan maviye. **Çıkarım:** Ekran sahnenin ışık kaynağı gibi davranıyor.
- **Kenar ışığı:** Spark telefona yaklaşırken telefon çerçevesi sıcak bir kenar ışığı alıyor (`#C89878` kümesi, 36,7). 58,5'te telefonun üstü mercan-kahveye kararıyor.
- **Alan derinliği:** Gece bölümünde uydu etiketleri farklı bulanıklıkta (**çıkarım**, ölçülmedi). Bokeh şekli yok, yalnızca yumuşak bulanıklık.
- **Vurgu yuvarlanması:** Ölçmedim. Kırpılmış beyaz zeminler (255) ve krem zeminler (245–249) var. Yarım ton noktalarının merkezde doygunluğa ulaşıp ulaşmadığı P6'nın ölçeceği bir soru.

## 12. Ölçüm sınırları (dürüstçe)

- Hareket eğrileri uydurulmadı. 0007'deki gibi bir `motion-measurements.json` yok. Konum ölçümü yalnızca açılış sloganında var (satır kenarları, kare kare).
- Karakter sayıları karelerden okunarak sayıldı, OCR kullanılmadı. Birkaç karakterlik hata payı var.
- Kesme tespiti 160×90'da yapıldı. Çapraz geçiş aranmadı, ama kare kare föylerde görmedim (çıkarım).
- Tempo ve ölçü yorumu (96 BPM 4/4) çıkarım. Motorun 64 BPM tahmini ile otokorelasyon aynı ızgarayı (0,3125 sn) gösteriyor, metrik seviye dinlenerek doğrulanmadı.
- Ses tasarımı (yazım tıkları, gönder sesi) müzikten ayrıştırılamadı.
- Yarım ton ızgarasının ekran uzayına kilitli olduğu dört kesitten üçünde 0 px kayma ile gösterildi. Bulutun kendi hareketi ölçülmedi.
