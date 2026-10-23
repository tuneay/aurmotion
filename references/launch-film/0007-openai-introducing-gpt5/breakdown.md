# 0007 · OpenAI, "Introducing GPT-5" lansman filmi

> Kaynak: `source.mp4` (orijinal ad: `Introducing-Gpt-5.mp4`) · Format: `launch-film` · Çıta: **A** (öneri; kapsamı tipografi hareketi, takas grameri ve ses-kesme kilidi; gerekçe §10'da)
> Teknik: 89,4 sn (2682 kare; ses 89,47 sn) · 3840×2160 · 30 fps · H.264 Main (~3,0 Mb/s, dosya `h264_nvenc` ile yeniden kodlanmış) + AAC LC stereo 44,1 kHz (128 kb/s)
> Yöntem: Saniyede 1 kare kontak föyleri (10 föy, hepsine bakıldı), 27 pencerede saniyede 10 kare, 19 metin ve arayüz animasyonunda yerli 30 fps kırpılmış kareler (4K'dan alan ortalamasıyla 1920 genişliğe). Her karede mürekkep maskesi, alt-piksel profil korelasyonuyla konum, glif başına belirme karesi, kenar keskinliği ve genişlik ölçüldü. Kimograflar (sütun ve satır) çıkarılıp incelendi. Eğriler cubic-bezier, üstel, yay ve üs ailelerine en küçük kareler yöntemiyle uyduruldu. Takaslar sahne skoru (eşik 0,12) ve piksel değişim oranıyla bulundu. Ses: 50 ms ve 10 ms RMS (mono 8 kHz ve bant filtreli 44,1 kHz), onset ve vuruş ızgarası, dairesel istatistik, BS.1770 LUFS. Gren ve renk 4K PNG karelerden ölçüldü.
> Not: **Ölçüldü** etiketli bilgiler veriden geliyor. **Çıkarım** etiketli bilgiler karelere bakılarak yapılmış tahminler. Ölçüm sınırı: 30 fps'te bir kare 33,3 ms. Bundan kısa her ayrıntı (ör. tek kareden kısa bir fade) çıkarımdır. Konumlar 4K piksel cinsinden.
> Ham ölçümler: `motion-measurements.json` (19 animasyon kaydı ve makine okunur reçete).

Bu dosya, 0001'deki standart kırılım formatını izler (bkz. `references/product-explainer/0001-elevenlabs-agents-architect/breakdown.md`).

---

## 1. Tek cümlede

GPT-5'i özellik listesiyle değil, ChatGPT'nin kendi yanıt akışından türetilmiş tek bir tipografik jestle anlatıyor. Başlıklar bir sohbet yanıtı gibi önce kelime bloğu olarak, sonra harf harf geliyor. Satır tek bir yumuşak süzülmeyle ortalanıyor. Her sahne değişimi, hareketin en hızlı karesinde yapılan tek karelik bir takas ve müziğin vuruşuna kilitli. Film, çok modelden tek modele inen bir açılışla başlıyor, dört kullanım alanını (derin düşünme, hızlı yanıt, kod, yazım) ve kişiselleştirmeyi gösteriyor, "OpenAI" yazısının silinip "O" harfinin logoya açıldığı bir kapanışla bitiyor.

## 2. Çekim listesi

| # | Zaman (sn) | Ne oluyor | Teknik |
|---|---|---|---|
| 1 | 0,03–1,10 | Beyaz zeminde tek "GPT-4o · Great for most tasks" model kartı | Arayüz bileşeni. Kart gölgesi ~0,3 sn'de belirir |
| 2 | 1,10–1,67 | Kart akordeon gibi açılır, sekiz eski model satırı gruplar halinde eklenir | Kademeli satır ekleme (1,167 · 1,267 · 1,367–1,433) |
| 3 | 1,67–3,63 | Liste ~0,8 sn durur, 2,45'ten itibaren hızlanarak sıkışır (yükseklik −%13) | Üstel ease-in |
| 4 | **3,667**–5,50 | Tek karede "GPT-5 · Flagship model" kartına takas. Kart sıkışmayı sürdürerek oturur. 4,30'da onay işareti (2 kare), 4,55'te bas girer | **Momentum takası** (yükseklikte). Anlam: çok model → tek model |
| 5 | 5,53–6,33 | Kart sola ivmelenir. **5,800**'de aynı yerde "Introducing" belirir, sağdan 38 px kayarak oturur | Momentum takası, köprü eleman |
| 6 | 6,37–7,10 | "GPT-5" harf harf gelir (eşit 133 ms). Satır 327 px sola süzülerek ortalanır | **Blok + yazım + süzülme** |
| 7 | 7,27–8,10 | Sola ivmeli çıkış, **7,633**'te takas: "Our smartest, fastest," tek blok | Momentum takası |
| 8 | 8,10–10,34 | Blok 108 px yukarı S-eğrisiyle ortalanır. Eğrinin ortasında 2. satır başlar: "most useful", 600 ms duraklama, sonra yavaş "model" | Aşırı in-out, hızın tepesinde satır ekleme, anlamsal yazım ritmi |
| 9 | 11,44–13,20 | Sola ivmeli çıkış, **12,133**: "Thinks deeply when you" → "need it to" (475 px süzülme) | Momentum takası + blok/yazım |
| 10 | 15,50–16,57 | Başlık %1 küçülerek geri çekilir. **15,933** kesme: "Ask anything" kutusu %96'dan büyüyerek gelir | Ölçek takası |
| 11 | 16,57–18,70 | İstem yazılır (190 karakter): yavaş başlar, hızlanır. **17,900**'de kutu tek satırdan üç satıra büyürken ~105 karakter tek karede eklenir | Hızın tepesinde içerik sıçraması |
| 12 | 18,77–19,133 | Kutu yukarı ivmelenir → kesme: gri "Thinking", üzerinde soldan sağa koyulaşan shimmer | İvmeli çıkış, shimmer |
| 13 | 19,78–23,80 | "Thinking" → "Modeling MRR impact" → "Planning the model": eski metin soldan sağa silinir, yenisi ~940 px geriden aynı hızla açılır ("Modeli… king" görüntüsü) | **Maske önü takası** |
| 14 | 23,6–27,5 | Yanıt metni akar ve yukarı kayar. "12-Month MRR Trajectories" grafiği gelir, üç çizgi soldan sağa çizilir (**çıkarım:** ~25,3–27,3, 10 fps föyden) | Akan yanıt, grafik çizimi |
| 15 | 27,5–28,90 | Grafik sola ivmelenir, **28,033**: "Answers quickly when you" → "want it to" | Momentum takası + blok/yazım |
| 16 | 31,0–35,77 | Ölçekle geri çekilme → **31,233** giriş kutusu. İmleç "Annual Physical 25.pdf" çipini sürükler, **33,20**'de bırakır. İstem yazılır. **35,767**'de gönderilir, mesaj sağ üste taşınır | Ölçek takası, imleç koreografisi |
| 17 | 36,43–38,45 | Yanıt ~150 karakter/sn akar (glifler tek karede). **36,900**'de satırın kalanı ve 2. satır birden gelir, kayma başlar. Tablo satır satır dolar | Akış, hızın tepesinde sıçrama |
| 18 | 38,45–39,90 | Tablo sola kayar, **38,900**: "GPT-5 is great" → "at coding". 39,0'da 6,5 sn'lik kırılmanın ardından bas döner | Momentum takası + nefes → vuruş |
| 19 | **41,433**–50,30 | Kesme → giriş kutusu. "Create a beautiful infinite canvas app…" yazılır (kutu 43,73 ve 46,17'de büyür), gönderilir. "Thought for 10 seconds", yanıt ve kod bloğu (**çıkarım:** soluk satırlar tam renge oturuyor, 10 fps föyden) | Kutu büyümesi, kod satırı vurgu-oturma |
| 20 | **50,400**–51,63 | Grensiz mavi-mor-turuncu gradyan üzerinde canvas uygulaması (fotoğraf yığını) | Demo montajı başlar |
| 21 | **51,667**–52,90 | Açık tema kod editörü: mavi vurgu çubuğu satırdan satıra atlar, soluk satırlar tam renge oturur (67 ms/satır) | ≈ T05, satır düzeyinde |
| 22 | **52,933**–54,83 | Gradyan zeminde "Monochrome Dithering Tool" (koyu arayüz, lotus fotoğrafı) | Demo |
| 23 | **54,867**–56,73 | Canlı çekim: el takibiyle havaya çizim (yeşil iskelet, mavi çizgi). **55,933**'te omuz üstü monitör planı | Canlı çekim, 24p kaynak |
| 24 | **56,767** · **57,400** · **58,033** · **58,667** | Dizüstünde bisikletli kuş illüstrasyonu, neon platform oyunu, siyah-beyaz 3D küre bulutu (iki plan). Plan başına 0,63 sn | Hızlı montaj, vuruşa kilitli |
| 25 | **59,967**–63,77 | "Message ChatGPT" kutusu, "Rewrite my entire codebase in Rust and refactor the architecture" yazılır. Müzikte bas yok (59,85–65,6) | Kırılma (nefes) |
| 26 | **63,800**–65,70 | Sert kesme → koyu kod deposu (codex-rs), hızlı kaydırma | Açık/koyu kutup değişimi |
| 27 | **65,733**–67,63 | Koyu→beyaz sert kesme, bas döner: "An expressive writing" → "partner". Yukarı ivmeli çıkış | Kutup değişimi + vuruş, blok/yazım |
| 28 | **67,633**–74,10 | "Help me refine my short story…" → "Thirteen Years Later" ve hikâye akar. ~71,1–72,0 yakınlaşma (değişim oranı 71,5'te tepe yapar, in-out). Bir cümle seçilir (mavi), "Ask ChatGPT" çipine tıklanır, alıntı kutusuna "But does this quote make sense for this character's motivations?" yazılır | İmleç koreografisi, seçim |
| 29 | 74,8–77,17 | İçerik geri çekilir → **75,267**: "Make it" → "your own". Yukarı ivmeli çıkış | Momentum takası (dikey) |
| 30 | **77,200**–79,60 | Gri balon alttan yükselir. 77,933'ten itibaren 200 ms'de bir renk değiştirir (lavanta, gök mavisi, şeftali, pembe, sarı). **79,133**'te nane yeşili olur, yanıt "A hunter green would suit you best…" akar | ≈ T13 renk döngüsü, üçleme ızgarasında |
| 31 | **81,033**–83,53 | "Expert intelligence" → "for everyone" (647 px süzülme, filmin en uzunu) | Blok + yazım |
| 32 | **83,567**–86,10 | Sola takas "Try it in" → **84,000**'de "ChatGPT" tek blok halinde → "for free". Sağa ivmeli çıkış | Kelime bloğu + harf |
| 33 | **86,133**–87,60 | Müzik sönmüşken "OpenAI" wordmark sağa doğru oturur. 86,9'dan itibaren sağa ivmelenirken harfler sağdan 67 ms aralıkla silinir (I, A, n, e, p) | Sessizlik kapısı, silme |
| 34 | **87,633**–89,37 | Tek kalan "O" çiçek logoya açılır: ölçek %60→%100, ~75° dönüş, ~1 sn. 88,05'ten itibaren tam sessizlik. Film logo karesinde biter | **Logo-köprü morfu** |

**Ölçüldü:** İçerik değişimi kareleri (30 fps, kare hassasiyetinde): 3,667 · 5,800 · 7,633 · 12,133 · 15,933 · 17,900 · 19,133 · 28,033 · 31,233 · 33,200 · 35,767 · 38,900 · 41,433 · 50,400 · 51,667 · 52,933 · 54,867 · 55,933 · 56,767 · 57,400 · 58,033 · 58,667 · 59,967 · 63,800 · 65,733 · 67,633 · 75,267 · 77,200 · 79,133 · 81,033 · 83,567 · 84,000 · 86,133 · 87,633. Hepsi tek karede. **Çıkarım:** 10 fps föylerde ve 30 fps pencerelerde sahneler arası çapraz geçiş görmedim.

## 3. Görsel dil

- **Zemin:** Saf beyaz (**ölçüldü:** `#FFFFFF`, piksel sapması 0,00). Başlık mürekkebi saf siyah (`#000000`). Koyu yüzeyler kısa: kod deposu `#080C14` (63,8–65,7), dithering uygulaması, oyun.
- **Gren yok (ölçüldü):** Beyaz zeminde yüksek geçirgen sapması 0,00, kareler arası fark 0,00. Demo gradyanında 0,05–0,23 (renk geçiş kenarında 1,35). 0001'de bu değer 0,62–1,57 idi. **Çıkarım:** 4K için ~3 Mb/s çok düşük bir bit hızı; ince bir gren kodlamada silinmiş olabilir. Ama beyaz zeminin bit bit düz olması, filmin bilinçli olarak dokusuz tasarlandığını gösteriyor.
- **Tipografi:** Tek neo-grotesk sans (OpenAI marka fontu, ad doğrulanmadı). Başlıkta büyük harf yüksekliği 158 px (kare yüksekliğinin %7,3'ü), dikey merkez y≈1098. Satır genişlikleri %41,8 ("Make it your own") ile %90,2 ("Answers quickly when you want it to") arasında. Durum metni aynı boyda (M harfi 156 px) ama gri ve shimmer'lı. Hiçbir başlıkta renk, vurgu ya da ağırlık değişimi yok. Tek istisna kapanış wordmark'ı: daha kalın, "O" harfi 240 px.
- **Renk:** Rengi yalnızca arayüz taşıyor (**ölçüldü:**): PDF ikonu `#FC5484`, seçim vurgusu `#B4D0E8`, grafik çizgileri `#FCAC00` / `#F43070` / `#18C0E4`, balon pastelleri `#ECE4FC` (lavanta), `#E2F2FC` (gök), `#FCE6D6` (şeftali), `#FCE6F2` (pembe), `#FCF4D6` (sarı), `#D8F4E4` (nane). Durum metni gri, `#CFCFCF` ile `#717171` arasında dalgalanıyor.
- **Demo zemini:** 50,4–51,6 ve 52,9–54,8 arasında bulanık pastel mavi (`#CFDEFF`, `#9FCCF8`) üzerinde mor (`#D0A8F8`) ve mercan-turuncu (`#E84868`, `#F8A070`) lekeler. Grensiz.
- **Arayüz:** Gerçek ChatGPT bileşenleri: model seçici, "Ask anything" kutusu, "Thought for 10 seconds", "Ask ChatGPT" çipi, alıntı kutusu, tepki ikonları. **Çıkarım:** Ham ekran kaydı değil. Glif belirmeleri kare tam ve her başlıkta aynı eğri kullanılıyor, yani arayüz elle zamanlanmış animasyonla sahnelenmiş.
- **Canlı çekim:** 24p kaynak (**ölçüldü:** 30 fps dosyada her 5 karede bir kare tekrarlanıyor, `11110` deseni). Oyun ve 3D kayıtlarında da aynı desen var.

## 4. Hareket dili

- **Tek gramer, üç eğri (ölçüldü):** Ölçülen her hareket üç eğriden biriyle yapılıyor:
  1. **Ease-out**, `cubic-bezier(0, 0.25, 0, 0.95)`: girişler ve süzülmeler. 11 girişte medyan RMSE 0,06 px, 8 süzülmede 1,55 px.
  2. **Üstel ease-in**, τ ≈ 125 ms (86–149): çıkışlar.
  3. **Aşırı in-out**, `cubic-bezier(0.92, 0.03, 0.06, 0.98)`: yerleşim değişimleri.
- **Momentum takası (ölçüldü):** Sahneler kesmeyle değişiyor, ama kesme hiçbir zaman durağan bir karede yapılmıyor. Çıkan eleman ~0,3–0,7 sn boyunca üstel olarak ivmeleniyor (kare başına hız ×1,3). En hızlı karede tek karelik takas yapılıyor. Giren eleman aynı yönde 24–64 px'lik bir ofsetten ~300 ms'de oturuyor. Yön sahneye göre değişiyor: sol (7,633 · 12,133 · 28,033 · 38,900 · 83,567), yukarı (67,633 · 77,200), sağ (86,133), ölçek (15,933 · 31,233). Hız oranı giriş/çıkış medyan 1,65 (0,49–3,96). Hızlar tam eşit değil, ama yön ve büyüklük mertebesi aynı.
- **Blok + yazım + tek süzülme (ölçüldü):** Her başlıkta ilk 1–3 kelime tek karede blok olarak geliyor ve ortalanıyor. Medyan 333 ms sonra kalan harfler tek tek beliriyor. İlk yeni glifle aynı karede (±1 kare) satır, tam cümlenin son ortalanmış konumuna tek bir tween ile süzülüyor. Hedef her harfte güncellenmiyor.
- **Süreksizlik hızın tepesinde (ölçüldü):** İçerik sıçramaları en hızlı hareket karesine gizleniyor: 2. satırın başlaması (8,467, in-out eğrisinin ortasından 50 ms sonra), istemde 105 karakter (17,900, kutu büyümesinin %66'sının alındığı kare), yanıtta satır tamamlanması (36,900, kayma başlangıcı), listenin tek karta dönmesi (3,667, sıkışmanın en hızlı anı).
- **Taşma, bulanıklık, fade yok (ölçüldü):** Hiçbir eğride taşma yok (≤0,1 px). Kenar keskinliği en hızlı karede bile sabit (kenar gradyanı p95 156–158, oturmuş halde 157,2). Glifler 0'dan %100'e tek karede geliyor.
- **Kamera neredeyse yok:** Tek kamera hareketi hikâye sayfasındaki yakınlaşma (~71,1–72,0). Geri kalan her şey düzlemsel kayma ve ölçek. 0001'deki sonsuz tuval yok. Süreklilik uzayda değil zamanda, yani hız sürekliliğiyle kuruluyor.
- **Nesne sürekliliği kısmi:** GPT-5 kartı → "Introducing" (aynı merkez), "O" → logo, giriş kutusu her demonun ortak başlangıç noktası. Başlık ile arayüz arasında taşınan bir eleman ise yok.
- **Ritim:** Başlık (1,8–4,5 sn) ↔ demo dönüşümü 9 kez tekrarlanıyor. 50,4–60,0 arası tek hızlı bölüm: 10 kesme / 9,6 sn.

## 5. Ses: ölçümler

- **Ölçüldü, yapı:**

  | Bölüm | Zaman (sn) | Ölçüm |
  |---|---|---|
  | Ambiyans açılış | 0–4,55 | Bas yok: 1 sn'lik pencerelerde spektral merkez ~500 Hz, enerjinin <150 Hz payı 0,00, L/R korelasyonu ~0,6 |
  | Bas girişi | 4,55 | Düşük bantta 50 ms içinde −59 → −15 dB (+44 dB). Onay işaretinden (4,30) 250 ms sonra |
  | Müzik | 4,55–32,45 | Yüksek saniyelerde enerjinin %70–92'si <150 Hz'de, L/R korelasyonu 0,96–0,99 (mono-merkez bas) |
  | **Kırılma 1** | 32,45–39,00 | Bas çekilir, yalnızca pad kalır (~−30 dB, merkez ~500 Hz), 6,55 sn |
  | **Bas dönüşü** | 39,00–39,05 | Düşük bant −63 → −12 dB (+51 dB). "GPT-5 is great" takası 38,900'de, yani dönüşten 100–150 ms önce |
  | Müzik | 39,0–59,85 | — |
  | **Kırılma 2** | 59,85–65,60 | Bas yok, 5,75 sn ("Rewrite my entire codebase…" yazımı) |
  | **Dönüş** | 65,60–65,85 | Koyu→beyaz kesme 65,733'te, 10 ms'de +18,7 dB'lik yükseliş −33 ms'de |
  | Müzik | 65,6–85,2 | — |
  | Sönüş | 85,2–86,0 | −17 → −50 dB. "OpenAI" wordmark'ı 86,133'te, müzik bittikten sonra gelir |
  | Kuyruk | 86,0–88,05 | Zemin −49 dB, 87,30 ve 87,40'ta iki tık (−36 dB) |
  | **Dijital sessizlik** | 88,05–89,47 | Logo 1,4 sn sessizlikte durur |

- **Ölçüldü, seviye:** Bütünleşik −17,6 LUFS, LRA 8,5 LU, gerçek tepe −2,3 dBTP (ffmpeg ebur128 ve kendi BS.1770 uygulamam aynı sonucu verdi). 50 ms seviyeleri: p10 −32,4, medyan −25,3, p90 −13,9 dB.
- **Ölçüldü, tempo:** ~94 BPM (vuruş periyodu 0,638 sn). Onset otokorelasyonunda 0,64 sn'nin yanında 0,21 sn (üçleme alt bölümü) ve 1,92 sn (3 vuruşluk döngü) tepeleri var. Üç bölümün (4–32, 39–60, 65–85) üçünde de aynı.
- **Ölçüldü, kesme-vuruş kilidi:** 34 görsel olayı (takaslar, kesmeler, yerleşim olayları) vuruş ızgarasına göre dairesel istatistikle test ettim. Ortalama faz −87 ms, dairesel sapma 66 ms, Rayleigh p = 4·10⁻¹⁰. 34 olayın 25'i −120 ile −55 ms arasında. Rastgele zamanlarla beklenen değer homojen bir dağılım (R≈0). Yani takaslar vuruşa kilitli ve **vuruştan 2–3 kare önce** düşüyor. Basit "±50 ms" sayımı bu kilidi göstermiyor (6/40, rastgele %16), çünkü sistematik bir ön alma var. **Çıkarım:** Bu ya bilinçli bir kurgu kararı (kesmeyi vuruştan önce koymak) ya da kodlamada bir A/V kayması. İkisini ayırt edemiyorum.
- **Ölçüldü, "nefes → vuruş":** Büyük ölçekte iki net nefes var (kırılma 1 ve 2, yukarıda). Olay ölçeğinde (önceki 1 sn'deki çukur, önceki 2 sn medyanına göre; ±300 ms içindeki en güçlü 10 ms'lik yükseliş):

  | Olay | Zaman | Çukur | En güçlü yükseliş / zamanı |
  |---|---|---|---|
  | "Thinks deeply" takası | 12,133 | −13,2 dB (11,68) | +16,8 dB, −173 ms |
  | "Thinking" | 19,133 | −13,9 dB | +16,2 dB, −243 ms |
  | "Answers quickly" | 28,033 | −9,8 dB | +5,7 dB, +107 ms |
  | Canlı çekim kesmesi | 54,867 | −10,3 dB | +16,2 dB, +83 ms |
  | "Make it" | 75,267 | −8,2 dB | +16,4 dB, +113 ms |
  | Balon nane yeşili | 79,133 | −14,1 dB | +7,4 dB, +67 ms |
  | "Expert intelligence" | 81,033 | −19,6 dB | +26,5 dB, −103 ms |
  | "Try it in" | 83,567 | −17,4 dB | +22,7 dB, −117 ms |
  | "OpenAI" | 86,133 | −23,0 dB (müzik bitti) | — |
  | Zayıf: "Introducing", 15,933 kesmesi, 63,800 kesmesi | 5,800 / 15,933 / 63,800 | −1,0 / +0,1 / −1,8 dB | Belirgin yükseliş yok |

- **Ölçüldü, balon renk döngüsü:** Beş renk değişimi (77,933 · 78,133 · 78,333 · 78,533 · 78,733) üçleme ızgarasına +18, +5, −7, −20, −33 ms uzaklıkta, yani 5/5'i ±33 ms içinde.
- **Çıkarım, yazım sesleri:** 87,30 ve 87,40'taki iki tık, silmelerle (87,300 · 87,367) ±33 ms içinde. "need it to" yazımında 8 glifin 5'i, ±35 ms içinde bir yüksek frekans geçişine denk geliyor. Ama tüm başlıklarda test zayıf: 67 glifin %61'i ±50 ms içinde bir geçişe denk geliyor, rastgele beklenti %51 (p95 %61), çünkü müzikte hi-hat yoğun. Yazım tıkları muhtemel, ama ölçümle kanıtlanmadı.
- **Çıkarım, seslendirme:** Seslendirme (VO) yok. Yüksek bölümlerin enerjisi <150 Hz'de toplanıyor, ve konuşmaya özgü formant ya da hece modülasyonu imzası bulunmuyor. Dinleyerek doğrulamadım.

## 6. Anlatı yapısı

1. **Birleşme:** Model seçici açılır, sekiz eski model sıkışıp tek "GPT-5"e döner (0–5,5).
2. **Kimlik:** "Introducing GPT-5" (5,8–7,6).
3. **Vaat:** "Our smartest, fastest, most useful model" (7,6–12,1).
4. **Derin düşünme:** "Thinks deeply when you need it to" → MRR churn modeli istemi → Thinking / Modeling / Planning → yanıt ve grafik (12,1–27,5).
5. **Hızlı yanıt:** "Answers quickly when you want it to" → PDF sağlık raporu → özet ve tablo (28,0–38,4).
6. **Kod:** "GPT-5 is great at coding" → canvas uygulaması istemi → demo montajı (canvas, kod, dithering, el takibi, oyun, 3D) → "Rewrite my entire codebase in Rust" → kod deposu (38,9–65,7).
7. **Yazım:** "An expressive writing partner" → hikâye düzenleme, alıntı sorusu (65,7–75,2).
8. **Kişiselleştirme:** "Make it your own" → balon rengi sorusu, "hunter green" (75,3–81,0).
9. **Değer önermesi:** "Expert intelligence for everyone" (81,0–83,5).
10. **Davet:** "Try it in ChatGPT for free" (83,6–86,1).
11. **İmza:** OpenAI wordmark → "O" → logo, sessizlik (86,1–89,4).

Toplam 9 başlık, 45 kelime. Dört istem ekranda yazılıyor. Yanıt metinleri ~150 karakter/sn akıyor, yani okunmak için değil, "ürün çalışıyor" dokusu olarak kullanılıyor. 0001 gibi "göster, anlatma" ilkesine uyuyor, ama gösterilen şey tek bir hikâye değil, bir **yetenek turu**.

## 7. Zanaat imzaları

Bu filmi "akıcı" yapan, ilk bakışta fark edilmeyen detaylar:

- Sekiz modellik listenin hızlanarak sıkışması ve en hızlı anında tek "GPT-5" kartına dönmesi (3,667). Hareket "birleşme"yi anlatıyor
- "Introducing" kelimesinin model kartının tam yerinde belirmesi
- Başlıkların ChatGPT yanıt akışının diliyle yazılması: önce blok, sonra harf
- "GPT-5" harflerinin eşit ve yavaş (133 ms) gelmesi, "model"den önce 600 ms duraklama. Ritim anlamı vurguluyor
- "ChatGPT" marka adının harf harf değil, tek blok halinde gelmesi (84,000)
- Satırın her harfte titremesi yerine tek seferde son konumuna süzülmesi
- İkinci satırın, dikey hareketin tam ortasında başlaması (8,467)
- 105 karakterin, kutu büyümesinin en hızlı karesinde saklanması (17,900)
- Durum metninde silme önü ile açılma önünün paralel gitmesi ("Modeli… king")
- Gri durum metnindeki shimmer: "düşünme hâlâ sürüyor"
- Her takasta yön sürekliliği: çıkan ne yöne hızlanıyorsa, giren o yönden yavaşlayarak geliyor
- Balon renklerinin müziğin üçleme ızgarasına oturması
- Bas'ın 6,5 sn'lik yokluktan sonra "GPT-5 is great at coding" ile dönmesi
- "OpenAI" yazısının silinmesi ve kalan "O"nun aynı çizgi kalınlığıyla çiçek logoya açılması. Logonun müzik bittikten sonra, sessizlikte gelmesi

## 8. Teknik kataloğuna giden adaylar

T-ID'ler `references/techniques.md`'den alındı. Bu dosya yeni ID vermiyor: her teknik mevcut bir T-ID ile eşleştirildi ya da `YENİ` olarak işaretlendi. Ölçülmüş tam parametreler `motion-measurements.json`'da.

| Teknik | Eşleşme | Nerede (sn) | Tanım / parametreler (taslak) |
|---|---|---|---|
| Momentum takası | **YENİ** (akrabası T48; T41'in bulanıksız ve küçük genlikli hali) | 3,667 · 5,800 · 7,633 · 12,133 · 28,033 · 38,900 · 75,267 · 83,567 · 86,133 (dikey: 67,633 · 77,200) | **Tanım:** Çıkan eleman bir yönde üstel ivmelenir. Hızının en yüksek olduğu karede tek karelik takas yapılır. Giren eleman aynı yönde küçük bir ofsetten yavaşlayarak oturur. Çapraz geçiş ve bulanıklık yok. **Parametreler:** eksen (x / y / yükseklik), çıkış τ (125 ms; 86–149), çıkışın görünür süresi (0,3–0,7 sn), çıkış yolu (15–45 px @4K), giriş ofseti (medyan 46 px; 22–64), giriş eğrisi `cubic-bezier(0, 0.25, 0, 0.95)`, giriş süresi (medyan 300 ms; 217–632), vuruşa göre ön alma (−87 ms) |
| Blok + yazım + tek süzülme | **YENİ** (akrabaları T05 ve T09) | 5,8–7,1 · 7,6–10,3 · 12,1–13,2 · 28,0–28,8 · 38,9–39,7 · 65,7–66,3 · 75,3–76,1 · 81,0–82,0 · 83,6–84,9 | **Tanım:** İlk anlamlı kelime bloğu tek karede ortalanmış olarak gelir. Bir bekleme sonrası kalan harfler tek karede tam opak beliriyor. İlk harfle birlikte satır tek bir tween ile tam cümlenin son ortalanmış konumuna süzülür. **Parametreler:** blok boyu (1–3 kelime), blok → ilk harf (medyan 333 ms; 267–567), kelime içi aralık (medyan 67 ms; p10–p90 33–133), boşluk sonrası (medyan 133 ms), vurgulu kelime (133–200 ms/harf, öncesinde 600 ms), özel ad tek blok, süzülme eğrisi `cubic-bezier(0, 0.25, 0, 0.95)`, süre (medyan 600 ms; 360–780), mesafe = (tam genişlik − blok genişliği)/2 (327–647 px @4K) |
| Hızın tepesinde süreksizlik | **YENİ** | 3,667 · 8,417 · 17,900 · 36,900 | **Tanım:** İçerik değişimi (yeni satır, 100+ karakter, satırın tamamlanması, liste → kart) bir yerleşim hareketinin en hızlı karesine konur. Göz değişimi harekete atfeder. **Parametreler:** in-out eğrisi `cubic-bezier(0.92, 0.03, 0.06, 0.98)`, süre (630 ms; kutu büyümesinde 590 ms ve (1,0,0,1) sınırı), değişimin eğri üzerindeki yeri (u = 0,50–0,57), orta karede alınan yol (%41–66) |
| Maske önü takası | **YENİ** (akrabaları T17 ve T13) | 19,78–23,80 | **Tanım:** Eski ifade soldan sağa ilerleyen yumuşak bir maskeyle silinir. Yeni ifade aynı hızda, sabit bir mesafe geriden gelen ikinci bir maskeyle açılır. Arada boş bir şerit kalır. **Parametreler:** ön hızı (~1900 px/sn @4K = kare genişliğinin ~%50'si/sn; doğrusal, artık sapma ~5 px), açılma kenarı yumuşaklığı (~127 px), silme kenarı yumuşaklığı (~400 px), silme önü ile açılma önü arası mesafe (~940 px = kare genişliğinin %24'ü), yön (okuma yönü) |
| Ölçek takası (geri çekil, öne gel) | ≈ T45 (bulanıksız ve küçük genlikli) | 15,933 · 31,233 · 41,433 | Çıkan 1 → 0,99 (üstel ease-in, τ 111–121 ms, 0,4 sn), tek kare kesme, giren 0,963 → 1 (`cubic-bezier(0, 0.5, 0.29, 0.98)`, ~680 ms). Ölçek yönü kesmede tersine döner |
| Gri metin shimmer'ı | ≈ T46 | 19,13–23,8 | Gri metin üzerinde soldan sağa kayan bir koyulaşma bandı. Gri seviyesi 207 ↔ 113 (`#CFCFCF` ↔ `#717171`). Bant hızı kaba ölçümle ~1200–1400 px/sn @4K (**çıkarım**, korelasyon belirsiz) |
| Durum şeridi (Thinking / Modeling / Planning) | ≈ T02 (monospace değil) | 19,13–23,8 | "Arka planda zekâ çalışıyor" göstergesi, ürünün kendi durum metni. İfadeler arası ~1,85 sn |
| Silerek logoya kilit | ≈ T01 + T17 | 86,93–88,6 | Wordmark sağa ivmelenirken sağdan 67 ms aralıkla silinir. Son harf ("O") 67 ms tek başına kalır ve aynı çizgi kalınlığıyla logoya açılır: ölçek 0,60 → 1 (`cubic-bezier(0.13, 0.73, 0.42, 0.98)`, ~980 ms), dönüş ~75° (`cubic-bezier(0.08, 0.34, 0.25, 0.91)`, ~940 ms) |
| Okuma süresine bağlı bekleme | ≈ T09 | 9 başlık | Son glif → çıkış = 0,33 sn × kelime sayısı (r = 0,85). Toplam görünürlük 1,8–4,5 sn (1,1–2,3 kelime/sn) |
| Balon renk döngüsü (ızgarada) | ≈ T13 | 77,93–79,13 | Tek karelik renk adımları, 5 × 200 ms + 400 ms. Müziğin üçleme ızgarasına ±33 ms. Balon döngü boyunca büyür |
| Açık/koyu kutup değişimi | T19 | 63,800 · 65,733 | Köprüsüz sert kesme. Dönüş kesmesi bas dönüşüne oturuyor (65,733, +18,7 dB, −33 ms) |
| İmleç koreografisi | T06 | 31,9–33,2 · 71,0–72,6 | PDF sürükle-bırak, seçim, çipe tıklama |
| Kod satırı vurgu-oturma | ≈ T05 (satır düzeyi) | 51,667–52,90 (49,0–50,3 kod bloğunda benzeri, çıkarım) | Soluk ön-yerleşik kod satırları, mavi vurgu çubuğu geçerken tam renge oturur: 67 ms/satır (ölçüldü, 30 fps föy) |
| Köprü eleman (kart → başlık) | ≈ T48 | 5,800 | Kartın merkezinde kelime belirir. Momentum takasıyla birlikte |
| Kapanışta sessizlik kapısı | ≈ T44 (ters yönde: kapanışta) | 86,0–89,47 | Müzik söner (85,2–86,0), wordmark sessizlikte gelir, silme tıkları, logo 1,4 sn dijital sessizlikte |

## 9. Bu referansın "yapmadıkları" (en az yaptıkları kadar önemli)

- Hiçbir harf bulanık, kayarak, zıplayarak ya da solarak gelmiyor (ölçüldü: 67 glifin hepsi tek karede)
- Taşma ve yay yok (ölçüldü: tüm eğrilerde ≤0,1 px)
- Sahneler arası çapraz geçiş yok (çıkarım)
- Başlıklarda renk, gradyan dolgu, vurgu rengi ya da ağırlık değişimi yok
- Metin ekran dışından gelmiyor. Takas hareketleri kare genişliğinin %2'sinden küçük
- Hareket bulanıklığı yok, 3D kamera uçuşu ve parallax yok
- Cam, neon ve parlama yok (demo gradyanı hariç)
- Logo kapanışında parçacık ya da ışık efekti yok
- Seslendirme yok (çıkarım)
- Siyaha geçiş yok: film logo karesinde biter

## 10. Dürüst değerlendirme (0001'e göre)

**Çıta önerisi: A**, ama kapsamı dar. Bu film tipografi hareketi, takas grameri ve ses-kesme kilidi konusunda emsal kalitesinde ve kütüphanedeki en ölçülebilir sistem. Aynı ease-out eğrisi 11 farklı girişe 0,06 px medyan hatayla oturuyor. 34 görsel olay müziğe faz kilitli (p = 4·10⁻¹⁰). Hiçbir eğride taşma, bulanıklık ya da fade yok. Bu, elle "göz kararı" yapılmış değil, kurala bağlanmış bir hareket dili. Motorun varsayılan tipografi primitifleri bu dosyadan çıkmalı. Kamera, doku, kompozisyon ve canlı çekim için ise çapa 0001 olarak kalmalı. Bu alanlarda 0007 B seviyesinde.

**0001'den iyi yaptıkları:**
- **Metin hareketi tek bir sistem:** 0001'de easing "expo/quint benzeri" diye çıkarım olarak yazılmıştı. 0007'de üç eğri ailesi ölçülüp doğrulandı, ve filmin tüm metin hareketi bu üç eğriyle açıklanıyor.
- **Ses-kesme kilidi daha sistematik:** 0001'de büyük kesmeler ±120 ms içinde ses yükselişine oturuyordu (6 olay). 0007'de 34 olay aynı faz ofsetinde (−87 ms, sapma 66 ms).
- **Biçim ile ürün aynı şey:** Başlıkların yazılarak gelmesi, ChatGPT'nin yanıt akışının kendisi. Hareket bir süs değil, ürünün davranışı (FELSEFE ilke 5).
- **Anlamsal ritim:** "GPT-5" eşit ve yavaş, "model"den önce 600 ms nefes, "ChatGPT" tek blok. Yazım hızı anlamla değişiyor.
- **Kitap ayracına benzer anlam:** Açılış "çok model → tek model", kapanış "wordmark → O → logo". İkisi de bir indirgeme hareketi.

**0001'den zayıf ya da farklı yaptıkları:**
- **Mekânsal süreklilik:** 0001 tek kamerayla sonsuz bir tuvalde ilerliyordu. 0007 kesme ağırlıklı: 34 içerik değişimi var ve çapraz geçiş yok. Süreklilik zamanda, yani hız eşleştirmesiyle kuruluyor. Başlık ile demo arasında taşınan bir eleman yok.
- **Doku:** Gren hiç yok (ölçüldü 0,00). 0001'in fotoğrafik gradyanları ölçülebilir bir grene sahipti (0,62–1,57). 0007'nin demo gradyanı grensiz (0,05–0,23).
- **Demo montajı:** 50,4–60,0 arası 10 kesme / 9,6 sn, planlar arası taşınan eleman yok.
- **Canlı çekim:** 24p kaynak, 30p'ye kare tekrarıyla çevrilmiş. Hareketli planlarda takılma var.
- **Marka motifi:** Logo yalnızca son 1,7 sn'de görünüyor. Kimliği tipografi ve arayüz taşıyor.

**Lansman filmi olarak:** Duygu eğrisi yok (0003'teki gibi bir persona da yok). Film bir **yetenek turu** artı bir davet ("Try it in ChatGPT for free"). İnsan yüzü yalnızca 54,87–56,73 arasında görünüyor (1,9 sn, filmin %2'si). Gücü, ürünü kendi sesiyle (yazım akışı, durum metni, arayüz) konuşturması.

**AI slop sınırına yaklaştığı yerler (somut):**
1. **50,40–51,63 ve 52,93–54,83: Grensiz mavi-mor-turuncu bulanık gradyan zemin** (ölçüldü: yüksek geçirgen sapması 0,05–0,23; renkler `#CFDEFF`, `#D0A8F8`, `#E84868`). FELSEFE'deki "düz, plastik yapay zekâ gradyanı (mor-mavi, doku yok, gren yok)" maddesine doğrudan değiyor. Ürünün değil, demo çerçevesinin dekoru.
2. **50,40–59,97: Slayt gösterisi riski.** 10 sert kesme 9,57 sn'de, 56,767–58,667 arası plan başına 0,63 sn. Planları birbirine bağlayan tek şey müzik ızgarası.
3. **54,87–58,67: 24p→30p kare tekrarı** (her 5 karede bir). Pürüzsüz başlık hareketinin hemen yanında görünür bir takılma.
4. **77,933–78,733: Eşit 200 ms'lik renk döngüsü.** Mekanik bir adım ve beş farklı pastel. Ürünün kendi özelliği olduğu ve ritim ızgarasına oturduğu (±33 ms) için sınırda kalıyor.
5. **36,43–38,4 · 47,8–50,3 · 67,7–70,5 · 79,2–79,6: Okunamayan metin.** Yanıtlar ~150 karakter/sn akıyor. Doku olarak kullanılmış. Ama FELSEFE'deki "okunamayacak kadar kısa ekranda kalan metin" maddesine değiyor.
6. **17,900: 105 karakter tek karede.** Fark edilmiyor (kutu büyümesinin en hızlı karesi), ama "yazım" sözleşmesini bozan bir kısaltma. Bilinçli bir zanaat hilesi olarak not edilmeli, kopyalanırken bilinçli seçilmeli.
7. **63,800: Köprüsüz açık→koyu kesme.** Önünde ses çukuru yok (−1,8 dB). Geri dönüş (65,733) ise bas dönüşüne oturuyor.
8. **Kopya:** "Our smartest, fastest, most useful model" ve "Expert intelligence for everyone" üstünlük sıfatı ve genel vaat içeriyor. Ürün iddiası olarak kabul edilebilir, ama "boş kopya" sınırında.

**Kütüphane notu:**
- **Ajanlar alsın:** Glif belirme (tek kare), blok + yazım + tek süzülme, momentum takası, hızın tepesinde süreksizlik, üç eğri, okuma süresine bağlı bekleme, vuruştan 2–3 kare önce kesme, kırılma → bas dönüşüyle büyük başlık, kapanışta sessizlik.
- **Ajanlar almasın:** Grensiz AI gradyanı, kare tekrarlı canlı çekim, 0,6 sn/plan montaj, okunamayan yanıt akışı, OpenAI'a özgü "O → logo" morfu ve shimmer'lı durum metni (bunlar marka kimliği).
- **Eleştirmenler için:** L3 (akıcılık, easing, ses senkronu) metin ve arayüz hareketinde üst referans. L4'te (hikâye, duygu) 0003'ün altında. Kamera ve dokuda 0001'in altında.

## 11. Metin hareketinin anatomisi

### 11.1 Ölçülen animasyonlar

19 animasyon ölçüldü (`motion-measurements.json`, M01–M19). Metin odaklı olanlar:

| ID | Zaman (sn) | Ne | Tür |
|---|---|---|---|
| M02, M04, M06 | 5,53–6,33 · 7,27–8,10 · 11,44–12,37 | Kart/başlık → başlık momentum takasları | swap |
| M03, M07, M11, M12, M13, M14, M16, M17 | 6,33–7,10 … 83,57–86,13 | Blok + yazım + süzülme (8 başlık) | type |
| M05 | 8,10–10,34 | İki satırlı başlık: dikey ortalama + 2. satır | type |
| M08 | 15,50–16,50 (ve 31,0–31,9) | Ölçek takası: başlık → giriş kutusu | swap |
| M09 | 16,57–18,70 | İstem yazımı + kutu büyümesi | type |
| M10 | 19,13–23,80 | Durum şeridi maske takası | swap |
| M18 | 86,13–89,37 | Wordmark silme + logo açılışı | lockup |
| M19 | 36,43–37,00 | Yanıt akışı | type |

### 11.2 Kanal kanal

- **Opaklık (ölçüldü):** Her glif ilk göründüğü karede oturmuş yoğunluğunun %100'üne ulaşıyor (oran 1,00, bir önceki karede 0,00; 9 başlıkta 67 glif ve akan yanıtta 13 ölçüm). Çıkışlarda da opaklık geçişi yok, eleman tek karede kayboluyor. **Ölçüm sınırı:** 33 ms'den kısa bir fade görünmez. **Çıkarım:** Böyle bir fade yok, çünkü belirme karesindeki yoğunluk sonraki karelerle aynı.
- **Konum (ölçüldü):** Bütün hareket konumda. Kanalların ilişkisi şöyle: Opaklık konumdan önce biter (opaklık 1 karede, konum 300–800 ms'de). Süzülme ilk glifle aynı karede (±1 kare) başlıyor. Satır, son glif gelmeden medyan **280 ms önce** (64–474) %90'ına varıyor. Son glifler, neredeyse durmuş bir satıra ekleniyor.
- **Bulanıklık/keskinlik (ölçüldü):** Sabit. Yarım çözünürlükte 64 px/kare (4K'da 128 px/kare) hızla giden karede bile kenar gradyanı p95 156–158 (oturmuş halde 157,2). Hareket bulanıklığı da, giriş bulanıklığı da sıfır.
- **Genişlik/aralık (ölçüldü):** Genişlik yalnızca glif eklendikçe basamaklı artıyor. Harf aralığında ve ölçekte değişim yok: hareket boyunca blok penceresi korelasyonu ≥0,99, glifler sabit aralıkta. Tracking animasyonu yok. Ölçek yalnızca takaslarda kullanılıyor (−%1 / +%3,8).
- **Kademe (ölçüldü):** Harf düzeyinde, ama eşit değil:
  - Kelime içi aralık: medyan 67 ms (2 kare), ortalama 75, p10–p90 33–133 ms. "GPT-5" ve "model" hariç tutulursa ortalama 63 ms (16 karakter/sn).
  - Boşluktan sonraki ilk harf: medyan 133 ms (100–200).
  - Blok → ilk harf: medyan 333 ms (267–567; iki satırlı başlıkta 833).
  - Vurgu: "GPT-5" eşit 133 ms; "model" 133–200 ms ve öncesinde 600 ms duraklama.
  - Bazen iki glif aynı karede geliyor ("wa", "fo", "yo"). Sabit bir zamanlayıcı yerine insan benzeri bir dağılım.
  - "ChatGPT" (özel ad) harf harf değil, tek blok halinde geliyor.
  - Okuma hızına bağlı: son glif → çıkış = **0,33 sn × kelime** (r = 0,85).
- **Taşma (ölçüldü):** Yok. Bütün süzülme, oturma, ölçek ve logo eğrileri hedefe tek yönden yaklaşıyor (en büyük ters sapma 0,02 px, kutu ölçeğinde 1,0002).
- **Çıkış girişin tersi mi? (ölçüldü):** Hayır. Giriş "blok + harf + ease-out süzülme", çıkış ise "üstel ease-in kayma + tek kare kesme". Harfler geri silinmiyor. Tek istisna, kapanıştaki wordmark (67 ms aralıkla sağdan silme).

### 11.3 Eğri uydurmaları (en iyi aile ve RMSE)

| Hareket | n | En iyi uyum | RMSE | Alternatifler |
|---|---|---|---|---|
| Satır süzülmesi (8 başlık) | 8 | cubic-bezier, x1≈0, x2≈0, y1 0,11–0,57, y2 0,88–0,99; D 380–780 ms | 0,05–1,2 px (normalize %0,01–0,3) | Aşırı sönümlü yay (ζ 1,6–4,0): 1,2–5,4 px. easeOutCirc: 3,6–19 px. easeOutExpo: 6–21 px. Saf üstel: 6–21 px |
| Tek sabit eğri `(0, 0.25, 0, 0.95)` ile süzülme | 8 | — | medyan 1,55 px (normalize en kötü %4,4) | `(0, 0.3, 0, 1)`: medyan 2,04 px |
| Takas sonrası oturma | 11 | cubic-bezier (serbest); D 245–667 ms | 0,03–0,07 px | Sabit `(0, 0.25, 0, 0.95)`: medyan 0,06 px, en kötü 0,46 px. Sabit `(0.15, 0.9, 0.75, 1)`: 0,07 px. easeOutExpo: medyan 0,42 px. Üstel τ 49–160 ms: 0,29–1,33 px |
| Çıkış kayması | 7 | Üstel ease-in, τ 86–149 ms (medyan 125) | 0,14–0,59 px | Üs ease-in: n 8,5–12 (dejenere), RMSE biraz daha yüksek |
| İki satır dikey ortalama | 1 | cubic-bezier(0,918, 0,026, 0,064, 0,984), D 629 ms | **0,026 px** (%0,02) | Sabit (0.9, 0, 0.1, 1): 0,48 px. easeInOutExpo: 0,91 px. easeInOutQuint: 1,40 px. Dinlenmeden başlayan yay: 3,47 px |
| Kutu yüksekliği (istem) | 1 | cubic-bezier → (1, 0, 0, 1) sınırında, D 586 ms | 7,1 px | expo in-out k=30: 13 px |
| Kutu ölçek girişi | 2 | cubic-bezier(0,004, 0,496, 0,288, 0,977), D 681 ms | 0,00003 (ölçek) | Yay ζ 2,38, ω 26,3 rad/sn: 0,0004. Üstel τ 157 ms: 0,0009 |
| Logo ölçeği | 1 | cubic-bezier(0,13, 0,73, 0,42, 0,98), D 978 ms | 0,0001 | Üstel τ 220 ms: 0,003. Yay ζ 1,35: 0,0025 |
| Logo dönüşü | 1 | cubic-bezier(0,08, 0,34, 0,25, 0,91), D 944 ms, 76,5° | 0,11° | expo-out k=5,1: 0,52°. Üstel τ 257 ms: 0,90° |
| Maske önleri | 2+2 | Doğrusal, 1900–2116 px/sn | artık sapma 5–10 px | — |

**Tek eğri hipotezinin testi (ölçüldü):** Momentum takasının iki yarısı (çıkış + giriş) tek bir simetrik in-out eğrisiyle açıklanabilir mi diye baktım. Sabit eğrilerle (0,92/0,9/0,87/0,83 aileleri) RMSE 0,26–1,35 px çıkıyor, serbest bezier ile ise 0,06–0,15 px. Yani hareket asimetrik: uzun bir üstel ease-in (~0,5–0,65 sn) ve kısa bir ease-out (~0,3 sn). İki ayrı tween, hızları kabaca eşleştirilmiş.

### 11.4 Kelime maskeleme nasıl çalışıyor (M10, ölçüldü)

- **Yön:** İki maske önü de soldan sağa, okuma yönünde ilerliyor. Metinler maskeleme sırasında yatayda sabit (kimografta kolonlar dikey).
- **Hız:** Açılma önü 1902 px/sn @4K (kare genişliğinin %49,5'i/sn), silme önü 1916–2116 px/sn. İkisi de doğrusal (artık sapma ~5–10 px). Bu yüzden boşluk sabit kalıyor.
- **Kenar yumuşaklığı:** Açılma kenarında 10→90 geçişi kolon başına 2 kare (~127 px @4K). Silme kenarında 6 kare (~380–420 px). Yani silme açılmadan ~3 kat daha yumuşak: eski kelime "eriyor", yenisi "netçe yazılıyor".
- **Zamanlama ilişkisi:** Silme önü açılma önünün ~940 px (kare genişliğinin %24'ü, ~0,49 sn) önünde gidiyor. "Modeli… king" görüntüsü bu boşluktan oluşuyor: yeni kelimenin başı ile eski kelimenin sonu aynı anda ekranda. "Thinking" → "Modeling" geçişinde boşluk 736'dan 454 px'e daralıyor (kısa kelime, düşük güven).
- **Kademe:** Harf kademesi yok. Tek sürekli maske var, ve harfler maskenin geçtiği sırayla görünüyor.
- **Ritim:** Açılma başlangıçları 19,78 ve 21,63: ifadeler arası ~1,85 sn. Shimmer, maskeden bağımsız olarak sürekli devam ediyor.

### 11.5 Bu metin animasyonlarını "smooth" yapan şey, sayılarla

1. **Belirme anlık, hareket sürekli.** Akıcılık harf animasyonundan gelmiyor: harfler tek karede tam opak beliriyor. Akıcılık, satırın hiç kesilmeyen konum hareketinden geliyor. Ekranda her an ya hareket eden ya da hareketi yeni bitmiş bir satır var. Tam durgunluk yalnızca okuma beklemesinde.
2. **Başlangıçta dikey teğet.** Ease-out eğrisi `(0, 0.25, 0, 0.95)`. Yolun yarısı ilk 1–2 karede alınıyor (t50 medyan 53 ms), %90'ı 300 ms'de, son %10'u bir 300 ms daha sürüyor (1 px altına oturma medyan 630 ms). Göz hareketin "hemen başladığını" görüyor, ama "durduğu" bir anı hiç görmüyor.
3. **Hareket, değişimin üstünü örtüyor.** Her içerik değişimi (takas, yeni satır, 105 karakter) bir hareketin en hızlı karesinde. Çıkış üstel ease-in τ 125 ms (kare başına hız ×1,3), giriş aynı yönde 24–64 px ofsetten ~300 ms. Göz değişimi harekete atfediyor.
4. **Küçük mesafeler.** Takas ofsetleri 24–64 px (kare genişliğinin %0,6–1,7'si). Süzülmeler 327–647 px (%8,5–17). Dikey ortalama satır aralığının yarısı (108 px). Ölçek değişimi en fazla %3,8. Hiçbir metin ekran dışından gelmiyor.
5. **Tek hedef, tek tween.** Satır, yazılan her harfte yeniden hedeflenmiyor. İlk harfle birlikte son konumuna tek bir tween ile gidiyor, ve son harflerden ~280 ms önce %90'a varıyor. Harf başına titreme ya da "yetişme" hareketi yok.
6. **İnsan ritmi, makine düzeni değil.** Kelime içi 67 ms, boşluk 133 ms, vurgu 133–200 ms, vurgu öncesi 600 ms, özel ad tek blok. Aralıkların p10–p90'ı 33–133 ms: düzenli ama eşit değil.
7. **Sıfır süs.** Taşma 0, bulanıklık 0, fade 0, renk 0, tracking 0. Algılanan pürüzsüzlüğün nedeni gürültünün yokluğu: yalnızca bir kanal (konum) ve tek bir eğri ailesi hareket ediyor.
8. **Ses ile aynı nabız.** Takaslar ~94 BPM'lik ızgaraya faz kilitli ve vuruştan 2–3 kare (−87 ms) önce düşüyor. Büyük başlıklar 5–7 sn'lik bas'sız kırılmalardan sonra bas'ın dönüşüyle geliyor (+51 dB ve +18,7 dB).

### 11.6 Metin hareketi reçetesi (motor varsayılanı)

Her kural yukarıdaki ölçümlere dayanıyor. Makine okunur hali: `motion-measurements.json` → `summary.defaults`.

1. **Glif belirmesi:** Adım fonksiyonu. 0 → 1 tek karede. Fade 0 ms, blur 0 px, y-ofseti 0 px. (67/67 glif, oran 1,00.)
2. **Başlık yazımı:** İlk anlamlı blok (1–3 kelime) tek karede. 333 ms (267–567) sonra kalan harfler: kelime içi 67 ms (33–100 arasında doğal sapmayla, eşit değil), boşluktan sonra 133 ms. Vurgulu kelimede 133–200 ms/harf ve öncesinde 600 ms. Özel ad ve marka adı tek blok.
3. **Satır ortalaması:** İlk yeni glifle aynı karede başlayan tek bir tween. Hedef, tam satırın son ortalanmış konumu (mesafe = (tam genişlik − blok genişliği)/2). `cubic-bezier(0, 0.25, 0, 0.95)`, 600 ms (360–780). Harf başına hedef güncellemesi yok.
4. **Takas (kesme) varsayılanı:** Çıkan eleman üstel ease-in ile (τ = 125 ms) 0,3–0,7 sn boyunca 15–45 px kayar. Takas, en hızlı karede tek karede yapılır. Giren eleman aynı yönde ~45 px (24–64) ofsetten `cubic-bezier(0, 0.25, 0, 0.95)` ile 300 ms'de oturur. Çapraz geçiş yok.
5. **Yerleşim değişimi** (yeni satır, kutu büyümesi): `cubic-bezier(0.92, 0.03, 0.06, 0.98)`, 630 ms. Yeni içerik eğrinin ortasında eklenir (u = 0,50–0,57). İçerikte büyük bir sıçrama gerekiyorsa o kareye konur.
6. **Ölçek yalnızca takasta ve küçük:** Çıkış 1 → 0,99 (τ 115 ms), giriş 0,963 → 1 (`cubic-bezier(0, 0.5, 0.29, 0.98)`, 680 ms). Başlığın kendisinde ölçek animasyonu yok.
7. **Kelime değişimi (durum metni):** Okuma yönünde doğrusal iki maske önü, ~1900 px/sn @4K (kare genişliğinin ~%50'si/sn). Açılma kenarı ~127 px, silme kenarı ~400 px. Silme önü, açılma önünün kare genişliğinin ~%24'ü kadar önünde.
8. **Taşma 0, hareket bulanıklığı 0.** Yay kullanılacaksa yalnızca aşırı sönümlü (ζ ≈ 2,2, ω ≈ 24 rad/sn, başlangıç hızı yüksek).
9. **Bekleme:** Son glif → çıkış = 0,33 sn × kelime sayısı (en az ~0,7 sn). Toplam görünürlük 1,8–4,5 sn.
10. **Ses:** Takası müziğin vuruşundan 2–3 kare (~90 ms) önce koy. Ana başlığı 5–7 sn'lik bir kırılmanın ardından gelen vuruşa bağla. Kapanış imzasını müzik bittikten sonra, sessizlikte göster.

### 11.7 Ölçüm sınırları (dürüstçe)

- 30 fps: 33,3 ms'den kısa olaylar (tek kareden kısa bir fade, alt-kare bir zamanlama) görülemez. Tween başlangıç zamanları eğri uydurmasıyla kare arasına yerleştirildi (±10 ms güven).
- Konum ölçümleri yarım çözünürlükte (1920) alt-piksel korelasyonla yapıldı, 4K'ya ×2 ile çevrildi. Korelasyon kalitesi ≥0,99 (tek istisna, süzülmenin ilk karesi 0,72 → düzeltildi).
- Oturma eğrilerinin yalnızca kuyruğu görünüyor (çünkü kesmeden sonra başlıyorlar). Bu yüzden serbest bezier parametreleri iyi kısıtlanmıyor. Sabit eğri testi (`(0, 0.25, 0, 0.95)`, 0,06 px) daha güvenilir.
- Ses analizi sesin kulakla dinlenmesi değil. VO, SFX ve tıklar çıkarım. −87 ms'lik ön almanın kurgu kararı mı yoksa A/V kayması mı olduğu ayırt edilemiyor.
- Kaynak 4K için çok düşük bit hızında (~3 Mb/s). Gren ve ince doku ölçümleri bu yüzden alt sınır.
