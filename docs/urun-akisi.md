# Ürün Akışı (v0.1)

> Kullanıcının uygulamayı ilk açtığı andan yapabileceği her şeye kadar bütün akışlar ve her adımda sistemin arkada yaptığı iş.
> İlgili belgeler: `FELSEFE.md` (deneyim ilkeleri buradan türer), `docs/mimari.md` (arka plan katmanları), `docs/cekirdek-mimari.md` (motor), `docs/render-mimarisi.md`, `docs/veri-mimarisi.md`.

**Sürüm etiketleri:** **S1** ilk sürüm · **S2** ikinci dalga · **S3** sonrası. MCP / ajan erişimi S3'te.

---

## 0. Deneyim ilkeleri

1. **İlk dakikada "vay".** Kullanıcı daha karar vermeden kaliteyi görür: rota kartları durağan görsel değil, hareketli önizlemedir.
2. **Boş ekran yok.** Her alan, kullanıcının elindeki en az bilgiyle bile anlamlı bir başlangıç önerir.
3. **Soruya boğmak yok.** Her soru atlanabilir; atlanan her soru için sistem gerekçeli bir varsayılan önerir.
4. **Önce tahmin, sonra harcama.** Kredi harcayan her adımdan önce tahmini maliyet gösterilir.
5. **Geri alınamayan hiçbir şey yok.** Her değişiklik sürüm ağacındadır.
6. **L3'ün altı asla görünmez.** Kalite kapısından geçemeyen hiçbir şey kullanıcıya gösterilmez.
7. **Kanıt göster.** Her düzenlemeden sonra neyin değiştiği ve neyin değişmediği gösterilir.

---

## 1. Kullanıcılar ve modlar

| Kullanıcı | Ne ister | Varsayılan mod |
|---|---|---|
| Kurucu, pazarlamacı | Hızlı ve kusursuz bir film; teknik ayrıntı değil sonuç | **Otomatik pilot**: tek tıkla akış; sistem her şeyi seçer, kullanıcı yalnızca onaylar |
| Tasarımcı, ajans | Her aşamada kontrol, markaya sadakat | **Yönetmen koltuğu**: her aşamada seçim, onay ve müdahale |
| Motion designer | Eğri, kısıt, kare düzeyinde kontrol | **Uzman modu** (S2): eğri editörü, kısıt editörü, niyet belgesine doğrudan erişim |
| Ekip | Ortak marka, onay süreci | Çalışma alanı, roller, onay kapısı |

Mod, proje içinde istenildiği an değiştirilebilir. Otomatik pilotla başlayan bir proje yönetmen koltuğuna geçebilir.

---

## 2. Uygulamanın ana alanları

| Alan | İçerik |
|---|---|
| **Ana ekran** | Son projeler, "Yeni film" girişi, markalar, kredi durumu |
| **Marka merkezi** | Marka kitleri: renk, font, logo, ürün arayüzü kaynakları, **marka hareket kimliği**, ses kimliği, proje kuralları |
| **Editör** | Tuval, zaman çizelgesi, yapay zekâ paneli, özellik paneli, öneri dalları |
| **İnceleme** | Oynatıcı, zamana bağlı yorumlar, önce/sonra, hash raporu, onay |
| **Kütüphane** | Primitifler, kullanıcının kendi emsalleri ("beğendiğim videolar"), varlıklar |
| **Dışa aktarım** | Çıktı profilleri, render kuyruğu, teslim edilen dosyalar |
| **Hesap** | Krediler, kullanım geçmişi, ekip, faturalama |

Bu yedi alanın tasarımı ve boş, dolu ve hata durumları `tasarim-sistemi.md` §14'tedir; gerçek bileşenlerle kurulmuş hali galerinin ekran sayfasında çalışır (A6.5).

---

## 3. Akış A: İlk açılış ve marka kurulumu (S1)

Bir marka bir kez kurulur; sonraki her film ondan başlar.

| Adım | Kullanıcı | Sistem |
|---|---|---|
| A1 | Ürün URL'sini girer ya da marka dosyalarını sürükler (logo, font, marka rehberi PDF'i, ekran görüntüleri, Figma bağlantısı) | Siteyi tarar; renkleri, fontları, logoyu, kopyanın tonunu ve ürün gerçeklerini çıkarır. Font lisansı bilinmiyorsa kaydeder ve sorar |
| A2 | Çıkarılan marka kitini görür; düzeltir | Eksikleri işaretler. Örnek: "Logonun vektör hali yok, SVG yükler misiniz?" |
| A3 | **Hareket kişiliğini seçer:** üç kişilik (ör. "kesin ve sakin", "cesur ve editoryal", "sıcak ve oyuncu"), her biri kendi logosuyla yapılmış 5 saniyelik hareketli önizlemeyle | Marka hareket kimliği taslağını üretir: marka eğrileri, tempo, motif sistemi, **imza geçişi** (logodan türetilmiş). Değerler değil aralıklar ve davranış kuralları (`docs/cozumler.md` Y13) |
| A4 | Ses karakterini seçer ya da atlar | Ses kimliği: müzik karakteri, SFX paleti, varsa sonik logo |
| A5 | Onaylar | Marka kiti sürümlenir ve kilitlenir. Her film bu sürüme bağlanır |

**Yeniden kullanım:** Marka kiti güncellendiğinde eski filmler eski sürümde kalır. İstenirse "yeni sürüme yükselt" tek tıkla, önce/sonra karşılaştırmasıyla yapılır.

---

## 4. Akış B: Yeni film (çekirdek akış, S1)

| Adım | Kullanıcı görür / yapar | Sistem arkada yapar | Kredi |
|---|---|---|---|
| **B1 · Anlat** | Tek bir giriş kutusu: "Ne anlatmak istiyorsun?" Format (explainer, lansman, özellik, kısa reklam), süre, platform (16:9 / 9:16 / 1:1), varlıklar. İsteğe bağlı: **"Beğendiğin bir video göster"** | Varlıkları alır; arayüz yeniden inşa hattını başlatır (Figma 3×, ekran görüntüsü → bileşen). Referans videoyu emsal alım hattından geçirip stil DNA'sı çıkarır; yalnızca teknik alınır, kimlik alınmaz | Yok |
| **B2 · Kısa görüşme** | 3–5 soru: hedef kitle, tek cümlelik vaat, ton, bir de "izleyici filmden sonra ne yapsın?". Hepsi atlanabilir | Yönetmen ajan **anlatı sözleşmesini** taslaklar ("Kullanıcı X yapar, ürün Y'yi değiştirir, Z olur"); kütüphaneden 2–3 emsal seçer | Yok |
| **B3 · Rota seç** | 3 rota kartı. Her birinde başlık, tek cümlelik fikir, **5 saniyelik hareketli önizleme**, müzik örneği. Kartlardan biri bilinçli olarak "beklenmedik rota". Seçer ya da iki rotayı karıştırır | Üç farklı rota üretir; stil kareleri ve kısa önizleme render eder; slop elemesinden, ürün takası testinden ve marka testinden geçmeyen rota hiç gösterilmez | Düşük |
| **B4 · Animatik** | Müzikli, gerçek zamanlamalı kaba film. Hikâye panosunda çekim sırasını, kopyayı ve süreyi değiştirebilir. **"Sessiz izle"** düğmesi | Müzik bu adımda seçilir ve vuruş ızgarası çıkarılır. Çekim listesi, çekim sözleşmeleri ve global geçiş grafiği kurulur | Düşük |
| **Onay kapısı** | "Hikâye ve tempo tamam mı?" Tahmini üretim kredisi gösterilir | Kapı soruları: hikâye sessizde çalışıyor mu, ton brief'le uyumlu mu, anlatı sözleşmesi her çekimde ilerliyor mu | — |
| **B5 · Üretim** | Çekimler tek tek "dolar": her çekim kartı önce animatik, sonra cilalanmış haliyle görünür. Kalite rozetleri (L1, L2, L3) | Paralel çekim ajanları, telemetri, linter'lar, eleştirmenler, şampiyon/rakip döngüsü, ses partisyonu, SFX, miks. L3'ü geçemeyen çekim kullanıcıya gösterilmez | Ana harcama |
| **B6 · İncele ve düzenle** | Bütün film. Akış C'ye geçer | Bütünleşik eleştirmen tüm filmi izler; L4 raporu (marka testi, logo kapalı tanıma) | Düzenlemeye göre |
| **B7 · Dışa aktar** | Akış H | Final render | Render'a göre |

**Yüklenen varlıklar ham girmez.** Ekran görüntüsü, Figma, logo ya da fotoğraf, B1'de ustalaştırılır: katmanlı ve canlandırılabilir hale gelir. Kullanıcı özgün ve ustalaştırılmış hali yan yana görür. Kaynakla uyuşmayan sonuç kullanılmaz; eksik ekran uydurulmaz, istenir ([`mimari.md`](mimari.md) §3.9).

**Otomatik pilotta** B2 ve B3 sistem tarafından seçilir. Kullanıcı yalnızca animatiği onaylar; istediği an yönetmen koltuğuna geçebilir.

---

## 5. Akış C: Düzenleme (S1)

Üç kanal, aynı belge, aynı geçmiş.

| Kanal | Nasıl | Örnek | Yapay zekâ? |
|---|---|---|---|
| **Tıkla ve söyle** | Önizlemede bir yere tıkla ya da zaman çizelgesinde bir an seç; ne istediğini yaz veya söyle | "Bu kelime biraz daha geç gelsin", "buradaki kart çok kalabalık" | Evet |
| **Doğrudan düzenleme** | Metni yerinde yaz, rengi seç, süreyi sürükle, bir elemanı kilitle | Başlık metnini değiştirmek | Hayır; anında ve bedava |
| **His kaydırıcıları** | Tüm filme ya da bir sahneye: "daha premium", "daha enerjik", "daha sakin" | Açılışı daha sakin yapmak | Evet (his sözlüğü) |

**Her düzenlemeden sonra:**
1. Belirsiz isteklerde en olası yorum uygulanır; bir alternatif yan yana gösterilir.
2. Önce/sonra karşılaştırması gösterilir.
3. **Hash raporu:** "Şu kareler değişti; kalan N karenin hash'i aynı."
4. Değişiklik sürüm ağacına bir commit olarak girer.
5. Verilen karar proje kuralına dönüşebilir ("Bu marka zıplama kullanmaz"); kullanıcıya sorulur.

**Öneri dalları:** Yapay zekâ kendi başına bir iyileştirme önerdiğinde belgeye doğrudan yazmaz; bir dal açar. Kullanıcı bunu kod incelemesi gibi görür: kabul et, reddet ya da bir kısmını al.

**Sürüm ağacı:** Geri al, dallan, iki sürümü yan yana karşılaştır, istediğin sürüme dön.

---

## 6. Akış D: Varyasyon motoru (S1)

Tek filmden türevler. Video bir niyet belgesi olduğu için bunların her biri bir **yeniden çözüm**dür, elle iş değildir.

| Türev | Ne olur |
|---|---|
| En-boy oranı (16:9 → 9:16, 1:1, 4:5) | Kompozisyon yeniden çözülür; güvenli alan ve okuma süresi kuralları korunur |
| Süre (60 → 30 → 15 sn) | Anlatı sözleşmesine göre çekimler önceliklendirilir; ritim yeniden kurulur |
| Dil | Metin çevrilir; uzayan metinler için yerleşim ve süre yeniden çözülür; varsa seslendirme yeniden üretilir; Türkçe gibi dillerde büyük/küçük harf dönüşümleri yerel kurallarla yapılır |
| A/B açılışlar | Aynı film, farklı ilk 3 saniyelerle (reklam testleri için) |

Kullanıcı türev setini bir kez seçer (ör. "LinkedIn + Instagram + YouTube paketi"). Sistem tahmini krediyi gösterir, türevleri tek iş olarak üretir.

---

## 7. Akış E: Ortak çalışma ve onay

| Özellik | Sürüm |
|---|---|
| Paylaşım bağlantısı (web'de görüntüleme, giriş gerektirmeyen inceleme) | S1 |
| Zamana ve konuma bağlı yorumlar; her yorumun tek tıkla yama önerisine dönüşmesi | S1 |
| Onay kapısı: "Müşteri onayladı" damgası; onaylanan sürüm kilitlenir | S1 |
| Ekip çalışma alanı, roller (sahip, editör, yorumcu) | S1 |
| Aynı anda çok kullanıcılı düzenleme (canlı imleçler) | S2 |

---

## 8. Akış F: Yaşayan video (S2)

Ürünün arayüzü değişince video da güncellenir.

1. Arayüz kaynağı (Figma dosyası ya da bileşen kiti) projeye bağlıdır.
2. Kaynak değiştiğinde sistem bir **öneri dalı** açar: "Ayarlar ekranı değişti; 3 çekim etkileniyor."
3. Kullanıcı önce/sonra karşılaştırmasıyla kabul eder.
4. Uzantı: bir sürüm notu ya da yeni özellik bilgisinden otomatik "yeni özellik" filmi taslağı.

---

## 9. Akış G: Uzman modu ve primitive pazar yeri

| Özellik | Sürüm |
|---|---|
| Eğri editörü; kısıt editörü ("bu, şunun bitişinden 120 ms sonra") | S2 |
| Niyet belgesine doğrudan erişim, ifade (TypeScript) ve shader (WGSL) yazımı | S2 |
| Kendi primitifini oluşturma ve kendi kütüphanesinde kullanma | S2 |
| **Primitive pazar yeri:** Motion designer'lar imzalı primitiflerini satar; kalite kapısından ve lisans incelemesinden geçenler yayımlanır | S3 |

Uzmanların düzenlemeleri, sistemin en değerli tercih verisidir (`docs/veri-mimarisi.md` §7).

---

## 10. Akış H: Dışa aktarım (S1)

| Adım | Kullanıcı | Sistem |
|---|---|---|
| H1 | Bir çıktı profili seçer (ör. "Web 1080p", "Master 4K ProRes", "Sosyal paket") ya da formatları tek tek seçer | Seçimlere göre teslimat listesini ve tahmini krediyi çıkarır |
| H2 | Onaylar | Render çiftliği, ortak önbelleği paylaşan çoklu teslimat işi olarak çalışır (`docs/render-mimarisi.md` §10) |
| H3 | İlerlemeyi görür; işi kapatabilir | Kodlama sonrası kalite kontrolü: bantlaşma, flaş, loudness, renk etiketi, kare temposu, ses-görüntü senkronu |
| H4 | Dosyaları indirir ya da paylaşım bağlantısı alır | Altyazı dosyası, ses stem'leri, küçük resim ve poster karesi otomatik eklenir |

Web'e gömülebilir canlı bileşen ve Lottie çıktısı S2'de.

---

## 11. Akış I: Performans geri bildirimi (S3)

Yayınlanan filmin izlenme ve izleyiciyi tutma verisi (kullanıcı izin verirse) geri gelir. Sistem hangi saniyede izleyici kaybedildiğini filmin çekimleriyle eşler. Böylece sistem yalnızca neyin güzel olduğunu değil, **neyin işe yaradığını** da öğrenir.

---

## 12. Kredi akışı (S1)

- **Kredi nedir:** Video başına harcanan tek birim. Karşılığı (token, GPU-saniye, depolama) ilerleyen günlerde gerçek maliyet ölçümleriyle belirlenecek.
- **Nerede harcanır:** Rota üretimi (düşük), animatik (düşük), üretim (ana harcama), yapay zekâlı düzenlemeler, final render (çözünürlük ve kalite profiline göre), türevler.
- **Bedava olanlar:** Doğrudan düzenleme, önizleme, yorum, paylaşım.
- **Tahmin ve rezerv:** Pahalı bir adımdan önce tahmin gösterilir. Onaylanınca kredi **rezerve** edilir, iş bitince kesinleşir, kullanılmayan kısım geri döner.
- **Başarısız iş:** Sistem kaynaklı başarısızlıkta kredi otomatik iade edilir.
- **Şeffaflık:** Her filmin kredi dökümü görülebilir: hangi adım ne harcadı.

---

## 13. Sürüm planı

| Fonksiyon | S1 | S2 | S3 |
|---|---|---|---|
| Marka kurulumu ve marka hafızası | ✔ | | |
| Marka hareket kimliği ve imza geçişi | ✔ | | |
| Yeni film akışı (otomatik pilot + yönetmen koltuğu) | ✔ | | |
| "Beğendiğin bir video göster" | ✔ | | |
| Düzenleme: tıkla-söyle, doğrudan, his kaydırıcıları | ✔ | | |
| Öneri dalları, sürüm ağacı, hash raporu | ✔ | | |
| Varyasyon motoru (en-boy, süre, dil, A/B) | ✔ | | |
| Paylaşım, yorum, onay, ekip | ✔ | | |
| Dışa aktarım profilleri ve çoklu teslimat | ✔ | | |
| Kredi sistemi | ✔ | | |
| Canlı çok kullanıcılı düzenleme | | ✔ | |
| Yaşayan video | | ✔ | |
| Uzman modu, kendi primitifi | | ✔ | |
| Web bileşeni ve Lottie çıktısı | | ✔ | |
| Windows | | ✔ | |
| Web'de hafif düzenleme | | ✔ | |
| Primitive pazar yeri | | | ✔ |
| Performans geri bildirimi | | | ✔ |
| MCP / ajan erişimi | | | ✔ |
