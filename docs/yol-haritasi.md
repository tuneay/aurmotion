# Yol Haritası (v1)

> Kâğıt üstündeki mimariden ilk sürüme (S1) kadar bütün yol. Her adım ölçülebilir bir "bitti" tanımıyla biter; her aşama bir kapıyla kapanır.
> Bu belge aynı zamanda **ilerleme kaydıdır**: her oturum bitirdiği adımın durumunu §6'daki tabloda günceller.
> Kaynak belgeler: `docs/README.md` (okuma sırası). Kararlar değişirse önce ilgili belge, sonra bu harita güncellenir.

---

## 0. Çalışma ilkeleri

1. **Zanaat eseri gibi:** İlk satırdan itibaren testli, ölçülü, belgeli. "Sonra düzeltiriz" diye kod yazılmaz.
2. **Her adımın "bitti" tanımı vardır:** Tanım ölçülebilir olmalı (testler geçiyor, kapı ölçümü şu değerde). "Çalışıyor gibi" bitti sayılmaz.
3. **Kapılar ve cırcır:** Her aşama bir kapıyla kapanır. Kapıdan geçmeyen aşamanın üstüne inşa edilmez.
4. **Bir oturum, bir iş:** Her sohbet (oturum) tek bir adımı ya da kolu üstlenir, sırayla çalışır, yerel `main`'e doğrudan commit atar ve bitirdiğinde bu haritayı günceller. Dal yalnızca iki oturum aynı anda çalışacaksa açılır. Paralel kollar ayrı oturumlarda yürür; aynı dosyalara iki oturum aynı anda dokunmaz.
5. **Kararlar kayıt altında:** Her mimari karar bir ADR'ye (Architecture Decision Record, `docs/adr/`) yazılır. Bir karar değişirse ADR'si güncellenir.
6. **Kod adı:** Kodda ürün adı kullanılmaz; nötr bir kod adı kullanılır: **`atelier`**. Ürün adı ne olursa olsun kod değişmez.
7. **Dil:** Kod, kod yorumları ve commit mesajları İngilizce; ürün belgeleri Türkçe.
8. **Kullanıcının durakları:** §2'de ⏸ işaretli noktalarda birlikte durulur: demo, karar ya da birlikte tasarım.

---

## 1. Büyük resim

```
A0 Zemin ─▶ A1 Belge + çözücü ─▶ A2 Başsız render (R0) ─▶ A3 Hareket kalitesi ─▶ A4 YZ beyni v1 ─┐
   │            │                   ▲                        ▲                                    │
   │            └──── paralel ──────┘                        │                                    ▼
   ├─▶ P1 Pencere kompozisyonu deneyi (karar kapısı) ────────┼──────────────▶ ⏸ A6 TASARIM SİSTEMİ
   ├─▶ P2 Font doğrulama ve yazı ailesi kartları ────────────┘                     │
   └─▶ P3 Ses analizi çekirdeği ─────────▶ A5 Ses motoru                           ▼
                                                              A7 Masaüstü uygulaması ║ A8 Bulut
                                                                                   │
                                                              A9 S1 akışları ─▶ A10 Kapalı beta ─▶ S1
```

**Uygulama görüntüleyicisi (A2.6)** M1'in hemen arkasından gelir; uygulama ilk kez orada görünür. A6.4 bileşenleri onunla birlikte yürür.

**Görsel tavan kolları P6–P9** (görünüm ölçümü; ışık, malzeme ve kamera; gerçek 3D; imza hareket motorları) emsallerdeki ışık ve hareket seviyesine ulaşmak için var. P6 hemen başlayabilir (§3).

**P5 · Kodlu primitif çalışma zamanı** A1.4 ve A2.1'den sonra başlar ve A4.3'ü besler (§3, [ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)).

**Kilometre taşları:**

| Taş | Ne kanıtlanır |
|---|---|
| **M1 · İlk kare** | Elle yazılmış bir niyet belgesi, başsız motorda 4K ProRes'e render ediliyor; deterministik; hash raporu var |
| **M2 · Zanaat kanıtı** | 0001'in 54–67 sn bölümü, **yapay zekâ olmadan**, elle yazılmış niyet belgesi ve primitiflerle yeniden üretiliyor ve kör testte emsale yaklaşıyor. Motorun ve primitiflerin kalitesi yapay zekâdan bağımsız kanıtlanır |
| **M3 · Yapay zekâ kanıtı** | Aynı bölüm yapay zekâ hattıyla, L3 kapısından geçerek üretiliyor. İkinci kuzey yıldızı testi: aynı brief'le Claude Motion'a karşı kör A/B |
| **M4 · Uygulama** | Masaüstü uygulamasında bir film açılıyor, oynatılıyor, doğrudan düzenleniyor, yapay zekâyla düzenleniyor; hash raporu görünüyor |
| **M5 · Kapalı beta** | Gerçek girişimler için gerçek filmler; stüdyo işlerine ve Claude Motion'a karşı kör testler |

---

## 2. Aşamalar ve adımlar

Boyut: **K** küçük · **O** orta · **B** büyük (göreli; takvim değil).

### A0 · Zemin
| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 0.1 | Monorepo: git, dizin yapısı (`docs/teknoloji-yigini.md` §5, kod adıyla), Rust workspace, pnpm workspace, `rust-toolchain.toml`, biçimlendirme ve lint | `cargo build`, `cargo clippy -D warnings`, `cargo test`, TypeScript tip kontrolü temiz | K |
| 0.2 | CI (GitHub Actions): Rust ve TypeScript kontrolleri, referans kataloğu doğrulaması | İş akışları yerelde çalıştırılabilir ve yeşil | K |
| 0.3 | `CLAUDE.md`: bütün ajan oturumları için proje rehberi (okuma sırası, kalite çıtası, kurallar, iş akışı) | Yeni bir oturum yalnızca bu dosyayı okuyarak doğru çalışmaya başlayabiliyor | K |
| 0.4 | ADR'ler: şimdiye kadar alınan kararlar `docs/adr/` altında | Her ana karar için bir ADR | K |
| ⏸ | **Durak:** Zemin incelemesi | Kullanıcı onayı | |

### A1 · Niyet belgesi ve zaman çözücü (ürünün kalbi)
| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 1.1 | **Niyet belgesi şartnamesi** (`spec/`): tipler, kısıt dili, operasyon türleri, kanonik kodlama, hash, şema sürümleme | Şartname belgesi + örnek belgeler; kullanıcıyla gözden geçirildi | O |
| 1.2 | `atelier-doc`: tipler, operasyon günlüğü, doğrulama, durum hash'i, anlık görüntü | Özellik tabanlı testler ve fuzzing; aynı operasyon dizisi her zaman aynı hash'i veriyor | B |
| 1.3 | `atelier-solver`: kısıtlardan anahtar karelere; yay ve bezier token'ları (Apple formülü, ölçülmüş ev eğrileri); kareye niceleme; vuruş yapıştırma | Altın testler: bilinen kısıt kümeleri bilinen anahtar karelere çözülüyor; determinizm | B |
| 1.4 | Hareket token'ları ve **primitive veri formatı**; ilk 3 primitive veri olarak. Çözücü okuma pencerelerini ve R11'i sözleşmeden okur; `atelier-solver`'daki taslak sözleşme tablosu (`contract`) kalkar | Token tablosu `docs/mimari.md` §3.2 ile birebir; linter varsayılan yayı reddediyor; `spec/ornekler` altın testleri sözleşmeyle geçiyor | O |
| 1.5 | **Şema 2:** veri varlığı (tablo, içerik hash'li) ve uzamsal fark kısıtları; `migrate_schema` göçü ([ADR 0052](adr/0052-kodlu-primitif-ciktilari.md)). Sırası R2 deneyine bağlı: 10 gerçek brief'te `pin` ve koda kaçış > %20 ise öne alınır | Beş örnek belge şema 2'de aynı çözümü veriyor; veri varlıklı ve uzamsal kısıtlı birer örnek belge altın testte; göç testi | O–B |
| ⏸ | **Durak:** Şartname ve çözücü demosu | Kullanıcı onayı | |

### A2 · Başsız render (R0)
1.2 tamamlanınca 1.3 ile paralel başlayabilir.

| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 2.1 | Render grafiği iskeleti; wgpu; Vello; doğrusal float kompozitör; PNG çıktı | Bir belge karesi PNG olarak çıkıyor; aynı arka uçta bit-bit tekrar ediyor | B |
| 2.2 | Metin: şekillendirme, yerleşim, glif render'ı (P2'deki doğrulanmış fontlarla) | Türkçe pangram ve serif test föyü doğru; kılcal çizgi ölçümü çalışıyor | B |
| 2.3 | Medya çıktısı: FFmpeg; H.264 ve ProRes; doğru renk etiketleri | Çıktılar bağımsız bir çözücüyle hatasız çözülüyor; etiketler doğru | O |
| 2.4 | **Kalite kapısı düzeneği:** CPU referans render'ı, altın kareler, bantlaşma ve determinizm ölçümleri | `docs/render-mimarisi.md` §12'deki kapıların ilk seti otomatik çalışıyor | O |
| 2.5 | Vello kalite kapısı kararı (gerekirse Skia yedeğine geçiş); `vendor/vello_shaders` yamasının geleceği ([ADR 0039](adr/0039-vello-kapsama-toplami-sabit-noktada.md)) | Ölçümlerle ADR | K |
| 2.5b | **Örtüşen konturlar:** Vello aynı yolun örtüşen alt yollarını çift sayar, değişken fontların konturları örtüşür ([ADR 0061](adr/0061-ortusen-konturlar-cpu-da-birlesir.md)); birleşim CPU'da, ayrı glif başına; CRF nöbetinin yeniden ölçümü ([ADR 0055](adr/0055-cpu-referansi-ve-kenar-dogrulugu.md)); 4K metin föyü final render | Yedi altın kare kenar ve titreme kapısından geçiyor ve testler geçişi istiyor; CRF kararı ölçümle; M1 kapalı | K–O |
| 🏁 | **M1 · İlk kare** | | |
| 2.6 | **Uygulama görüntüleyicisi:** Tauri 2 kabuğu ([ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md)'un dört kuralıyla), motorun çizdiği yerli tuval (wgpu → Metal); belge açma, oynatma, zaman çizelgesinde ileri-geri sarma. Düzenleme ve yapay zekâ yok. Paneller A6.4 bileşenleriyle; `apps/desktop` bu adımda açılır | Bir belge uygulamada açılıyor, oynatılıyor ve sarılıyor; tuvaldeki kare, aynı arka uçta başsız render'ın karesiyle bit bit aynı; oynatma akıcılığı ölçülüp raporlanıyor (gerçek zamanlı önizleme profili R2'nin işi); 0019'un dört kuralı sağlanıyor | B |
| ⏸ | **Durak:** Görüntüleyici demosu; uygulama ilk kez görünür | Kullanıcı onayı | |

### A3 · Hareket kalitesi (R1 + algı)
| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 3.1 | Uyarlamalı hareket bulanıklığı, seçici süper örnekleme, gren ve dither, shader düğümü | Kapılar: bantlaşma sıfır, kılcal titreme eşik altında | B |
| 3.2 | Algı modülü: hareket telemetrisi, analizör, **L1 linter paketi**, hareket şartnamesi metni; **görünüm metrikleri** (kırpılmış vurgu, düz ve plastik ışık, derinlik ayrımı; P6'nın ölçümlerine karşı); 8 bit H.264'te ΔE2000 0,5'i aşan marka token'ı için uyarı ([ADR 0041](adr/0041-video-renk-hatti.md)) | `docs/mimari.md` §3.5'teki L1 kuralları çalışıyor ve testli | B |
| 3.3 | İlk primitifler: T01, T04, T05, T06, T09, T12, T13, T14, T17, T18 ile ölçülmüş metin teknikleri T69 ve T70 | Her biri referans klibiyle yan yana; tasarımcı imzası | B |
| 3.4 | **M2 denemesi:** 0001'in 54–67 sn bölümü elle yazılmış belgeyle | Kör karşılaştırma yapıldı; farklar listelendi; cırcırla iyileştirildi | O |
| 3.5 | **Azaltılmış hareket:** her belgenin azaltılmış hareket çözümü (`cekirdek-mimari.md` §8.1). Sözleşmedeki kanal türlerinden kurulur (ADR 0028): `translate` ve `depth` solmaya döner, `blur` ve `depth` canlandırılmaz, yaylar sıkılaşır. 3.3'ten sonra; M2'yi beklemez | Her primitifin azaltılmış çözümü altın karelerle; kanal türü olmayan yuva yok | O |
| ⏸🏁 | **M2 · Zanaat kanıtı** (demo) | Kullanıcı onayı | |

### A4 · Yapay zekâ beyni v1
| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 4.0 | **Film yazım SDK'sı** (`packages/sdk`): `packages/types` üstünde ince, üretilmiş TypeScript katmanı; betik → operasyon `batch`'i; çelişki raporu betik satırına bağlı; iddialar ([ADR 0051](adr/0051-film-yazim-sdk.md)). Motor değişikliği istemez; A2.4, P5 ve A4.1 ile paralel | Beş örnek belge SDK betiğinden altın hash'lerle bit bit üretiliyor; ilk deney ölçülmüş: SDK ham operasyona göre çıktı token'ını ≥ 3 kat düşürüyor ve deneme sayısını azaltıyor (düşürmüyorsa ADR 0051 yeniden açılır) | O |
| 4.1 | Direktifler v1 (`directives/`): anayasa, zanaat el kitabı, rol direktifleri, tarif kütüphanesinin yeri; şemalar Rust tiplerinden üretiliyor; hareket şartnamesi tek şema (plan, ölçüm, eleştiri) | Direktif CI'ının ilk hali: değişiklikler eval setinde koşuyor; kalibrasyon seti (50 çift) ve kör A/B düzeneği kurulu ([ADR 0053](adr/0053-hakem-protokolu.md)) | O |
| 4.2 | Beyin servisi (TypeScript): yönetmen, sanat yönetmeni, hareket tasarımcısı ajanları; IR üretimi SDK betikleriyle (A4.0); motor çekirdeği beyinde WASM; derleme döngüsünün dört dönüşü araç olarak (derle, uygula, lint, telemetri ve şartname farkı); tipiklik tahminli üç rota ve ürün takası sert kapısı ([ADR 0054](adr/0054-iraksama-kapisi.md)) | Bir brief'ten geçerli bir niyet belgesi ve animatik; düzenleme → telemetri raporu < 1 sn; ürün takası kapısı testli | B |
| 4.3 | **Yapay zekâ kod yazar:** brief'ten markaya özel kodlu primitif, shader ve geçiş üretimi ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md), [0052](adr/0052-kodlu-primitif-ciktilari.md)); imza anı turnuvası (logodan 3–5 motif adayı); sözleşme ve kalite kapılarından geçiş; kazananın sürümlü olarak markanın kütüphanesine terfisi; film başına kod projeyle taşınır | Bir brief'ten en az bir imza anı kodla yazılıyor, sözleşme ve kapılardan geçiyor ve filmde kullanılıyor; terfi eden primitif sonraki filmde kütüphaneden seçilebiliyor | B |
| 4.4 | Eleştirmenler hakem protokolüyle ([ADR 0053](adr/0053-hakem-protokolu.md)): kör, iki sıralı, yazarı görmeyen, çapraz aileli, Bradley–Terry; şampiyon/rakip döngüsü; portföy benzersizlik bekçisi v1 ve ikinci derece varsayılan sayacı ([ADR 0054](adr/0054-iraksama-kapisi.md)); altın set | Eleştirmen sıralaması altın sette insan sıralamasıyla tutarlı (kalibrasyon kapısı); konum çevirme oranı ve öz tercih farkı raporlu | B |
| 4.5 | Kuzey yıldızı testleri (yapay zekâ ile 0001 bölümü; Claude Motion'a karşı kör A/B), önceden yazılmış güçle (iddia başına ≥ 200 bağımsız karşılaştırma; [ADR 0053](adr/0053-hakem-protokolu.md)) | Sonuçlar, güven aralıkları ve farklar raporlandı | O |
| ⏸🏁 | **M3 · Yapay zekâ kanıtı** (demo) | Kullanıcı onayı | |

### A5 · Ses motoru
P3'ün üstüne kurulur; A3 ve A4 ile paralel yürür.

| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 5.1 | Vuruş ızgarası, bölüm tespiti, olay tabanlı SFX yerleşimi, tepe hizalaması | Kesme-vuruş sapması penceresi ölçülüyor | O |
| 5.2 | Nefes → vuruş, miks, kısma, loudness profilleri, kodlama sonrası ölçüm | Profil kapıları geçiyor | O |
| 5.3 | SFX ve müzik kütüphanesi kürasyonu, lisans kayıtları | İlk SFX aileleri, her dosyanın lisans kökeni kayıtlı | O |

### ⏸ A6 · Tasarım sistemi (birlikte)
Masaüstü arayüzü yazılmadan önce burada durulur. Kod oturumları (A4, A5) isterse paralel devam eder. İstisna: 6.4 (bileşenler), A2.6 görüntüleyicisiyle birlikte yürür (2026-10-24 kararı); 6.5 ve A7 burada durur.

| # | Adım | Çıktı |
|---|---|---|
| 6.1 | Ürünün adı ve kimliği (bu süreçte siz düşünüyorsunuz) | Ad, logo yönü, ürünün kendi tipografisi |
| 6.2 | Tasarım ilkeleri ve arayüz hareket dili | Ürünün hareketi, kendi hareket token'larımızla |
| 6.3 | Token'lar: renk (nötr gri çerçeve), tipografi, boşluk, yarıçap, gölge, hareket | Tek kaynak; Rust ve TypeScript'e otomatik üretim |
| 6.4 | Bileşenler: React Aria üzerine kendi görsel dilimiz; zaman çizelgesi ve tuval kontrollerinin görsel dili. A2.6 görüntüleyicisiyle birlikte yürür | Bileşen kütüphanesi, tasarım dosyası |
| 6.5 | Ana ekranların tasarımı (`docs/urun-akisi.md` §2) ve kritik akışların gerçek kodla prototipi | Onaylı ekranlar ve his prototipleri |

### A7 · Masaüstü uygulaması v1
P1'in sonucu ve A6'nın tasarım sistemiyle.

| # | Adım | Bitti tanımı |
|---|---|---|
| 7.1 | A2.6 görüntüleyicisinin üstüne: tam zaman çizelgesi ve tuval etkileşimi (kabuk Tauri, ADR 0019) | Kapı: gözle görülür dikiş yok |
| 7.2 | Proje paketi (D0): SQLite, içerik adresli varlıklar, yerel sürüm ağacı | Çökme sonrası kurtarma testleri |
| 7.3 | Doğrudan düzenleme, sürüm ağacı, önce/sonra, hash raporu | M4'ün yapay zekâsız yarısı |
| 7.4 | Yapay zekâ paneli: tıkla-söyle, his kaydırıcıları, öneri dalları | 🏁 **M4 · Uygulama** |

### A8 · Bulut
A7 ile paralel yürür.

| # | Adım | Bitti tanımı |
|---|---|---|
| 8.1 | Altyapı kodu (Terraform): AWS hesabı, ağ, Aurora, S3, KMS | Ortamlar (geliştirme, hazırlık, üretim) kodla kuruluyor |
| 8.2 | Kimlik (WorkOS), organizasyonlar, roller | Masaüstünden giriş çalışıyor |
| 8.3 | Senkron sunucusu (Rust, aynı belge crate'i), varlık senkronu | Çevrimdışı → çevrimiçi senaryo testleri |
| 8.4 | Temporal iş akışları, render çiftliği (EC2 GPU, sabit imaj) | Bulut render'ı yerel render'la aynı arka uçta bit-bit aynı |
| 8.5 | Kredi defteri ve ölçüm; Stripe ile ödeme | Rezerv, kesinleşme ve iade testleri; video başına maliyet raporu |

### A9 · S1 akışları
Marka kurulumu, yeni film akışı (B1–B7), varyasyon motoru, paylaşım/yorum/onay, dışa aktarım profilleri, kredi akışı (`docs/urun-akisi.md`).

### ⏸ A10 · Kapalı beta → S1
- 3–5 gerçek girişim için gerçek filmler
- Stüdyo işlerine ve Claude Motion'a karşı kör testler
- Tasarımcı paneliyle "öneri" eşiklerinin kalibrasyonu
- Hukuk kontrolleri: font ve codec lisansları, KVKK, kullanım koşulları

---

## 3. Paralel kollar

A0 bittikten sonra şu kollar ayrı oturumlarda yürüyebilir:

| Kol | İş | Bağımlılık | Bitti tanımı |
|---|---|---|---|
| **P1** | Pencere kompozisyonu deneyi: Tauri 2 penceresinde yerli Metal görünümü + React paneli; yeniden boyutlandırma, odak, girdi, katman sırası | A0 | Ölçümlü rapor ve **Mac kabuğu kararı** (ADR) |
| **P2** | Font doğrulama: çekirdek serif kütüphanesinin resmi kaynaklardan alınması (indirme onayıyla), lisans, Türkçe glif kapsamı, eksen envanteri, yazı ailesi kartları | A0 | Doğrulanmış aileler ve kartları; A2.2 bunları kullanır |
| **P3** | Ses analizi çekirdeği (`atelier-audio`): çözme, loudness (EBU R 128), tempo ve vuruş tespiti; referans kütüphanesindeki ölçümlerle doğrulama | A0 | 0001 ve 0007'deki ölçümler motorla yeniden üretiliyor |
| **P4** | Referans kütüphanesi büyütme: araştırmanın §9'undaki Apple ve Linear filmlerinden seçilenlerin kırılımı (videoları kullanıcı sağlar) | Yok | Yeni A çıtalı emsaller |
| **P5** | Kodlu primitif çalışma zamanı: kum havuzlu TypeScript mantığı (kare-saf, tohumlu; dosya, ağ ve saat yok; bellek ve süre sınırlı) ve WGSL; sözleşme doğrulaması; içerik hash'iyle sürümleme; JS motoru seçimi (ADR) | A1.4 (primitif formatı), A2.1 (render grafiği) | El yazımı bir kodlu primitif sözleşmeden geçiyor ve aynı arka uçta bit bit aynı render ediliyor; kum havuzundan kaçış testleri başarısız oluyor |
| **P6** | Görünüm ölçümü: A çıtalı emsallerin (0001, 0007) ve seçilen B'lerin ışığı ve dokusu kare kare ölçülür: parlaklık dağılımı, vurgu yuvarlanması, kontrast eğrisi, gren boyu ve şiddeti, renk sıcaklığı, bulanıklık ve bokeh. Sonuç ölçüm dosyaları ve görünüm token'ları | Yok (yalnızca analiz) | 0001 ve 0007'nin görünüm ölçümleri kayıtlı; motorun gren ve gradyanı (T04) bu değerlere karşı test edilebiliyor |
| **P7** | Işık, malzeme ve fiziksel kamera (2.5D): belgede ışık kaynakları, malzemeler, SDF normalleri, yumuşak gölge, speküler ve kenar ışığı, SDR'da filmik ton eşleme, enerjiden türeyen parlama, fiziksel kamera; ilk ışık primitifleri: ışık süpürmesi, gobo bantları (T32), mercek ızgarası (T03) ([`render-mimarisi.md`](render-mimarisi.md) §8.1) | A2.1, A3.1, P5, P6 | Altın kareler CPU referansıyla tutarlı; filmik ton eşlemede kırpılmış vurgu yok; cam ya da metal bir arayüz kartından geçen ışık süpürmesi, P6'nın ölçtüğü emsal görünüme kör testte yaklaşıyor; şema sürümü kullanıcıyla gözden geçirildi |
| **P8** | Gerçek 3D ve ürün render'ı: glTF, PBR, HDRI ile görüntü tabanlı ışık, yumuşak gölgeler; `final` profilde tohumlu yol izleme; cihaz tüneli (T47), nokta küresi (T16) gibi anlar | P7 | Bir cihaz kahraman çekimi aynı arka uçta bit bit tekrar ediyor ve bir Apple emsaline kör testte yaklaşıyor. S1'e mi S2'ye mi gireceği ⏸ kullanıcı kararı |
| **P9** | İmza hareket motorları: şekil morfu (yol eşleme; logo morfları ve imza geçişleri için), ikincil hareket (takip, gecikme, sürüklenme; slop sınırları içinde yay zincirleri), hız rampası; parametreleri emsallerden ölçülür | A1.4, P5 | ElevenLabs "II" logo morfu türünden bir geçiş, elle yazılmış belgeyle kuruluyor ve emsal klibiyle yan yana gösteriliyor |
| **P10** | Varlık ustalaştırma v1 ([`mimari.md`](mimari.md) §3.9, [ADR 0034](adr/0034-varlik-ustalastirma.md)): arayüz görüntüsü ve Figma → katmanlı, canlandırılabilir bileşen; raster logo → vektör ve motif parçaları; sadakat kapısı (metin birebir, renk ve düzen eşik içinde); köken kaydı; markanın kütüphanesine giriş; bileşenin belgedeki biçimi için şartname değişikliği | A2.1, A2.2 (metin) | Gerçek bir ürün ekranı ekran görüntüsünden yeniden kuruluyor, sadakat kapısından geçiyor ve elemanları ayrı ayrı canlandırılabiliyor; kaynakla yan yana kanıtı üretiliyor |
| **P11** | Tanıtım sitesi (`apps/site`, [ADR 0038](adr/0038-tanitim-sitesi.md)): Gumloop'un zanaatıyla tek sayfa; başlıkta yönetmen anı, köşelerde ürün sahneleri, kanıt şeridi, ilkeler; ziyaretçiyi Mac uygulamasına ve web'e gönderir | A6.1–A6.3 (logo, token'lar) | Statik çıktı CI'da derleniyor; her geçiş bir token'dan, sayılar hesaplanmış ve testli; açık ve koyu temada, 320 px'ten geniş ekrana yatay taşma yok |

A1.2'den sonra A2 ile A1.3 paralel yürür. P5, A1.4 ve A2.1'den sonra başlar ve A4.3'ten önce biter. P6 hemen başlayabilir. P7 ve P9, A4.3'ten önce bitmeli, çünkü yapay zekâ imza anlarını bu araçlarla yazar. P8'in zamanlaması kullanıcı kararıdır. P10, A2.2'den sonra başlar ve A4'ten önce biter; yapay zekâ beyni ürün ekranlarını bu hattan alır. A4.0 motor değişikliği istemez; A2.4 ve P5 ile paralel yürüyebilir. A1.5 (şema 2) R2 deneyine göre A4.2'den önce ya da sonra gelir. A4 başladığında A5 paralel yürür. A7 ve A8 paraleldir.

---

## 4. Oturum düzeni

- Her oturum şu promptla başlar: adımın numarası, bitti tanımı, okunacak belgeler, dokunulmayacak alanlar.
- Oturum yerel `main`'de çalışır ve doğrudan commit atar; dal yalnızca paralel oturumlar için açılır. Bitirince değişiklikleri özetler ve §6'daki durumu günceller.
- Bir sonraki adımın promptunu bu ana planlama oturumu ya da bitiren oturum hazırlar ve §5'teki yere yazar.

---

## 5. Oturum promptları

Her adımın promptu, oturum başlamadan [`oturumlar/`](oturumlar/) klasörüne `<adım>-<kısa-ad>.md` adıyla yazılır. Okuma listesi `CLAUDE.md` §1'deki haritadan çıkarılır ve bölüm numarasıyla verilir. Kullanılmış promptlar tarihî kayıttır; değiştirilmez.

---

## 6. İlerleme

| Adım | Durum | Oturum / not |
|---|---|---|
| Kâğıt üstündeki mimari | ✅ tamamlandı | Ana planlama oturumu |
| Mimari sıçrama araştırması | ✅ tamamlandı ve işlendi | Fable oturumu, 2026-10-24, kendi worktree dalında. Kod yok. [Öneri belgesi](oneriler/2026-10-mimari-sicrama.md): Claude Motion ve serbest kod tabanı, taban eşitliği boşlukları, merkez soru ("Claude ne yazmalı?"), yedi öneri, A4 döngüsü, beş kör nokta. Kullanıcı onayıyla ("ne lazımsa yap") hepsi işlendi: ADR [0051](adr/0051-film-yazim-sdk.md)–[0054](adr/0054-iraksama-kapisi.md); `mimari.md` v0.4; `cekirdek-mimari.md` §6, §12.8; `cozumler.md`; `direktif-mimarisi.md`; `veri-mimarisi.md` §5.1; `spec/README.md`. Yeni adımlar A1.5 ve A4.0. İki ek: hareket şartnamesi tek dil, marka paketi. ADR 0042–0050 paralel dallarda; numaralama 0051'den |
| A0.1 · Monorepo, araç zinciri, lint | ✅ tamamlandı | A0 oturumu, 2026-10-23. Rust 1.99.0 sabit; 8 crate + 2 Rust servisi iskelet; pnpm workspace, TypeScript 7.0.2 strict, Biome ([ADR 0013](adr/0013-typescript-bicimlendirme-ve-lint-biome.md)) |
| A0.2 · CI | ✅ tamamlandı | `.github/workflows/ci.yml`; işler `scripts/check.sh` üzerinden yerelde birebir çalışır |
| A0.3 · `CLAUDE.md` | ✅ tamamlandı | |
| A0.4 · ADR'ler | ✅ tamamlandı | `docs/adr/` 0001–0014 |
| ⏸ Zemin incelemesi | ✅ onaylandı | 2026-10-23, kullanıcı onayı. Depo `tuneay/aurmotion` (özel); videolar depo dışında ([ADR 0014](adr/0014-referans-videolari-depo-disinda.md)) |
| P1 · Pencere kompozisyonu deneyi | ✅ tamamlandı | 2026-10-24. Tauri 2 kalır, dört kompozisyon kuralıyla ([ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md)). Tek dikiş (dikey boyutlandırmada WKWebView şeridi) ekran yüksekliğinde web paneliyle 0'a indi. Gecikme p50 ≈33 ms, kabuktan bağımsız; 16 ms A7'de yeniden ölçülür. [Rapor](p1-pencere-kompozisyonu-raporu.md), deney `experiments/p1-window-composition/`. Kullanıcı onayı 2026-10-24 |
| P2 · Font doğrulama | ⏳ §7'nin 1–5. adımları tamamlandı, 6. adım kısmen; 7. adım (tasarımcı onayı) kullanıcıda | P2 oturumu, 2026-10-23. 16 aile (8 serif, 5 sans, 3 mono): kaynak, OFL 1.1 lisans hash'i, Türkçe ve Latin Gen.-A kapsamı, eksenler; kart taslakları [`fonts/`](../fonts/INDEX.md). Türkçe 16/16 tam. Font dosyaları depo dışında ([ADR 0020](adr/0020-font-dosyalari-depo-disinda.md)). A2.2, 2026-10-24: 5. adım, 16 ailenin statik test föyü motorun kendi render'ıyla (`type_sheet` örneği, [`fonts/README.md`](../fonts/README.md)); föyler kullanıcıya gösterildi. 6. adım kısmen: kılcal çizgi ölçümü ve alt piksel kaydırma testi var. Ölçek animasyonu, opsz taraması, italik geçişi ve kılcal titreme ölçümü metin kanallarıyla A3.3'te. Bulgular: 30 px'lik metinde sekiz serifin sekizi 1,2 px kılcal eşiğinin altında; Newsreader ile IBM Plex Sans'ta `locl` TRK yok, fi ligatürü Türkçede kalıyor |
| P3 · Ses analizi çekirdeği | ✅ tamamlandı | 2026-10-23. `atelier-audio`: MP4/AAC çözme (symphonia 0.6.1), BS.1770 loudness, gerçek tepe, tempo ve vuruş ızgarası ([ADR 0021](adr/0021-ses-cozme-ve-kendi-dsp.md)). 0007: −17,58 LUFS, LRA 8,52 LU, −2,32 dBTP, 94,00 BPM. 0001'in 6 geçişinde yükseliş kesmeye ±120 ms içinde, kırılımdan en fazla 40 ms farklı; çukur seviyeleri kırılımdan en fazla 2,0 dB farklı. Sapma: çukur-vuruş farkı 16,1–22,7 dB, yani iki geçiş kırılımın 20 dB üst sınırını aşıyor; çevreye (önceki 2 sn medyanı) göre derinlik 5,2–12,3 dB |
| P4 · Referans kütüphanesi büyütme | ⏳ 0008 eklendi; Apple ve Linear filmleri bekleniyor | Videolar kullanıcıdan. 2026-10-24, kendi worktree dalında: **0008** Claude Cowork, `feature-launch`, çıta **A** (dar kapsam: özellik filmi anlatısı, ışıkla zaman geçişi, ajanın cihazlar arası sürekliliği; ses mastering'i C). Ölçüldü: 7 sert kesme (ortalama plan 10,1 sn), −12,0 LUFS, LRA 7,7 LU, gerçek tepe +1,1 dBTP (atelier-audio ve ffmpeg aynı), nabız 0,3125 sn (motor 64 BPM, çıkarım 96 BPM 4/4), kesmeler vuruşa kilitli değil ama iki bas girişi görüntüye yerleştirilmiş, gren 0,00, yarım ton ızgarası 4K'da 35 px. Yeni teknikler T73–T75. 8,292'de gizli kesmede metin ~25 karakter geri gidiyor (süreklilik hatası). P6 için ışık ve doku notu kırılımın §11'inde |
| P5 · Kodlu primitif çalışma zamanı | ✅ tamamlandı (ADR 0045–0047, kullanıcı onaylı, 2026-10-24) | P5 oturumu, 2026-10-24, kendi dalında. Yeni crate `atelier-code`. JS motoru QuickJS-ng 0.16.2 (rquickjs 0.14.0, MIT; 3 yeni crate). Her çağrı taze bir çalışma zamanında koşar; `Date`, `WeakRef`, modül yükleyici ve host bağlamaları yok. Saat, dosya ve ağ adları zehirli; ihlal host tarafında kaydedilir, `try` ile yutulamaz. `Math.random` yalnızca tohumdan. Yakıt 1 000 kesinti yoklaması (belirlenimci); bellek 16 MiB; yığın 256 KiB; 2 sn duvar saati emniyeti yalnızca yakıta görünmeyen yerel iş için. Her ihlal kodlu bir ret ([ADR 0045](adr/0045-js-motoru-quickjs-ve-kum-havuzu.md)). TypeScript yazım anında TS 7.0.2 ile derlenir. Sözleşme `compiled` ile JS'i de sabitler; `check.sh types` tazeliği denetler. Mantık API'sinin tipleri Rust'tan üretilir (`packages/types/src/code.ts`). Çıktı kanal değerleridir (`opacity`, `scale`, `translate`); `content` kanalı token mürekkepli vektör yolları taşır ([ADR 0046](adr/0046-mantik-modulu-api-ve-yazim-aninda-derleme.md)). WGSL naga ile doğrulanır, yürütmesi A3.1'de ([ADR 0047](adr/0047-wgsl-modulleri-naga-ile-dogrulanir.md)). İlk kodlu primitif `burst@1` (T43) uçtan uca geçiyor: sözleşme, kabul hattı, değerlendirici, render, PNG. Ölçüldü (Apple M5 Pro, Metal): üç karede üç bağımsız render bit bit aynı. Mantık çağrısı 160 µs (12 ışın) ile 361 µs (64 ışın), taban 71 µs; bellek 125–209 KB. Kaçış testleri kodlu retle düşüyor: dosya, ağ, saat, rastgelelik, sonsuz döngü (düzenli ifade dahil), bellek, yığın. Bulgu: QuickJS-ng `JSON.stringify` OOM yolunda sızdırıyor, assert'i süreci düşürüyordu; NDEBUG ile kapandı, tarama testi var. Hatanın upstream'e bildirilmesi kullanıcı kararı. Sıradaki: P9 ([prompt](oturumlar/p9-imza-hareket-motorlari.md)) |
| P6 · Görünüm ölçümü | ✅ tamamlandı (ADR 0048–0049 kabul edildi, 2026-10-24) | P6 oturumu, 2026-10-24. `references/_tools/measure_look.py` (yalnızca standart kütüphane ve ffmpeg; `--check` ile bayt bayt yeniden üretiliyor) ve 0001, 0007 için `look-measurements.json`. Doğrusal ışık motorun çıktı dönüşümünün tersi: BT.709 matrisi, BT.1886 γ 2,4 ([ADR 0048](adr/0048-gorunum-olcumu-yontemi.md)). Codec ayrımı: σ alt sınır, boy üst sınır; beyaz yakını ve kenar yakını doku gren sayılmaz; I kare sondası; filmin bit/piksel değerinde libx264 kalibrasyonu. 0001: gradyan greni teslimde σ 0,77 kod (n = 46), kaynakta 0,70–3,8; piksel boyunda; her kare yenileniyor (I kareye geçişte ρ 0,21, P/B'de 0,94–0,98 codec); kodlu uzayda sabit (k = 0,55); ışık rampalarının hiçbiri kırpmaya ulaşmıyor; zemin D65'ten −153 K. 0007: gren yok (yamaların %72'si temiz, beyaz σ 0); canlı çekimde pencere ışığı sert kırpılıyor (A3.2 için karşı örnek). Gren bantlaşmayı ölçülür biçimde önlüyor: yumuşak gradyanlarda bant %20'ye karşı %82. Token önerisi `atelier.look@1` ve T04 testi ([ADR 0049](adr/0049-gorunum-tokenlari.md)). Bokeh diski görülmedi, token yok. B emsal 0006 (kullanıcı seçimi): grenli küre ve Venn σ 1,00 kod (n = 6, 9,5–11,5 sn); gren çıktı pikseline göre ölçekleniyor (4K'da 2,4 px); k = 0,61; 195 ışık rampasının hiçbiri kırpmaya ulaşmıyor; bant gren yamalarında %22, grensizde %72. Sıradaki: 0008 (0,049 bit/piksel, en düşük codec tabanı) ya da 0002'nin gobo bantları, kullanıcı seçimiyle |
| P7 · Işık, malzeme ve fiziksel kamera | ⬜ | A2.1, A3.1, P5, P6'dan sonra |
| P8 · Gerçek 3D ve ürün render'ı | ⬜ | P7'den sonra; S1/S2 kararı kullanıcıda |
| P9 · İmza hareket motorları | ⬜ | A1.4 ve P5'ten sonra |
| P10 · Varlık ustalaştırma v1 | ⬜ | A2.2'den sonra ([ADR 0034](adr/0034-varlik-ustalastirma.md)) |
| P11 · Tanıtım sitesi | ⏳ ilk sürüm tamamlandı | Kurucu isteği, 2026-10-24. Next.js 16.4.2 statik çıktı, Motion 14.3.0, React 19.3.1; CSS modülleri ve `tokens.css` ([ADR 0038](adr/0038-tanitim-sitesi.md)). İngilizce; düğmeler Download for Mac ve Open in browser. Hero: başlık okuma süresinden sonra yönetmen tarafından düzenleniyor ("keyframes" → "words"), kanıt satırı; dört sahne sırayla: HRK-10 düzeltmesi, vuruşa yapıştırma, marka okuma, zamana bağlı yorum. Kanıt bölümü: 240 kare, `spring.bouncy` → `spring.snappy`, 22 kare değişti · 218 aynı (modelden, testli). Motion'ın yayı token formülüyle kare kare aynı (fark < 1e-4). Başlık ölçeği apple.com'da ölçüldü. JS 229 KB gzip. İkinci tur (kurucu isteği): kaydırınca hapa dönüşen navbar ve bölüm işareti; Kutup "AI-native" hapı; yönetmenle parlayan Kutup gökyüzü; başlıkta üstü çizme yerine harf dönüşümü (ortak `r`, `s` taşınır, kerning ölçülür); düğme ikonlarında hover dönüşümü. Üçüncü tur (kurucu isteği): "Download for Mac"te işletim sisteminin fontundan Apple logosu; başlıkta harf dönüşümü yerine bütün kelimenin çözülmesi (harf aralığı açılıp bulanıklaşarak söner, yenisi netleşir, opaklıklar toplamda hep 1); gökyüzüne statik film greni (GRS-02); navbar logosunda kuruluşun tekrarı; kanıt şeridinde kare kare oynatma kafası; navbar'da kaydırma zaman çizelgesi; ilke çizimlerinin canlanması. 12 test. Kalan: gerçek indirme ve web adresleri (A7, A9), Open Graph görseli, S3 + CloudFront'a yayın (A8), sahada LCP ölçümü |
| A1 · Belge ve çözücü | ✅ tamamlandı | 1.1–1.4 bitti. ⏸ şartname ve çözücü demosu 2026-10-24'te kullanıcı kararıyla demosuz kapandı |
| A1.1 · Niyet belgesi şartnamesi | ✅ tamamlandı | A1.1 oturumu, 2026-10-23; kullanıcı onayı 2026-10-24. [`spec/`](../spec/README.md) şema 1: beş bölüm ve beş örnek belge (M2 bölümü dahil), beklenen çözümleriyle. ADR 0016–0018 kabul edildi; `cekirdek-mimari.md` v0.4'e güncellendi. M2 kopyası ve yer tutucular (renk, işaret, font) onaylı taslak. Sıradaki: A1.2 |
| A1.2 · `atelier-doc` | ✅ tamamlandı | A1.2 oturumu, 2026-10-24. Spec/01, 02, 04 ve 05'in uygulaması: katı JSON okuyucu ve kanonik yazıcı ([ADR 0022](adr/0022-niyet-belgesi-ayristiricisi.md)), Unicode 16.0.0 tabloları, bütün tipler, yapısal doğrulama, yedi operasyon, kilitler, kabul hattı, dal günlüğü, anlık görüntü, BLAKE3 durum hash'i. ADR 0016 kabul testi geçti; `packages/types` Rust'tan üretiliyor, CI tazeliğini denetliyor (`scripts/check.sh types`). Beş örneğin altın baytları ve hash'leri sabit (spec/05 §1); her biri tek doğuş batch'iyle kuruluyor. 51 Rust testi (özellik tabanlı testler ve kararlı proptest fuzzing dahil) ve 3 şema testi. Şartnamedeki boşluklar kullanıcı onayıyla kapatıldı (`wrong_type`, derinlik 64, yol ve UUID dilbilgisi). Çözülebilirlik (A1.3) ve primitif sözleşmesi (A1.4) birer trait. Sıradaki: A1.3 ve A2 |
| A1.3 · `atelier-solver` | ✅ tamamlandı (ADR 0027 kabul edildi, 2026-10-24) | A1.3 oturumu, 2026-10-24. Spec/03'ün ve spec/01 §6.3–§6.4'ün uygulaması. R1–R11 ve açık kısıtlar, i128 tiklerle en erken çözüm; yalnızca ileri, açgözlü vuruşa yapıştırma; §7.3'ün döngüsüyle çelişki raporu, kaynak etiketleri ve yazılabilir yollarda öneriler; `time_range` ve `keyframe_*`; kareye niceleme; yay, bezier, `exp_in` ve doğrusal eğrilerin kare-saf değerlendirmesi. Rapor tipi `atelier-doc`'ta (`Rejection.conflict`), `packages/types`'a üretiliyor; `Solvability` `atelier_solver::Solver` ile bağlı ([ADR 0027](adr/0027-zaman-cozucusu.md)). `spec/ornekler`'in bütün beklenen değerleri altın test: 04'ün raporu (8 kenar, 200 ms, üç öneri), 05'in sabitleme sınırı (50 ms), 02'nin 100 BPM ve uzun metin çözümleri, spec/01 §6.4 tablosu. Kısıt sırasından bağımsızlık, kaba kuvvet ve Bellman–Ford karşılaştırması, bağımsız kural denetçisiyle 1000 vakalık kararlı fuzzing. Ölçüm: 1201 düğüm ve 400 yapıştırma 44 ms, çelişki raporu 89 ms. Taslak primitif tablosu A1.4'e kadar `contract`'ta (§2, 1.4). Sıradaki: A1.4 |
| A1.4 · Hareket token'ları ve primitif sözleşmesi | ✅ tamamlandı (ADR 0028 kabul edildi, 2026-10-24) | A1.4 oturumu, 2026-10-24. Yeni crate `atelier-motion` ([ADR 0028](adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md)): `atelier.motion@1` veri olarak, `docs/mimari.md` §3.2 ve spec/02 §7 ile birebir (bir test üçünü karşılaştırır). `ease.layout` aralığı 0007'den ölçüldü: 586–700 ms (M05 629/633, M09 586/700). Apple'ın üç sistem eğrisi `ease.system_enter`, `ease.system_exit`, `ease.system_standard`, 100–500 ms. Primitif sözleşme biçimi (spec/02 §10'un altı yükümlülüğü; kod destekli primitif için birinci sınıf `behavior` yuvası, çalışma zamanı yok) ve altı sözleşme: `text@1`, `word_swap@1`, `mark@1` tanımlı; `grain_gradient@1`, `iris@1`, `solid@1` taslak. `PrimitiveContracts` = `atelier_motion::Contracts`; dört ret kodunun her biri testli. Çözücü R10 ve R11'i sözleşmeden okur, taslak tablo kalktı; R11'in önerisi parametrenin döngüdeki toplam etkisiyle. Linter `atelier-perception`'da: HRK-10 (çerçevelerin varsayılan yayı, T 628 / b 500) ve `library_token`. `spec/ornekler`'in bütün altın testleri sözleşmeyle aynen geçiyor. 129 Rust testi. Azaltılmış hareket: veri sözleşmede (kanal türleri), kural 3.5'te (kullanıcı kararı). Sıradaki: ⏸ şartname ve çözücü demosu |
| A1.5 · Şema 2 | ⬜ | Veri varlığı ve uzamsal kısıt ([ADR 0052](adr/0052-kodlu-primitif-ciktilari.md)); sırası R2 deneyine bağlı |
| A2 · Başsız render (M1) | ⏳ 2.1–2.5 tamamlandı (ADR 0030–0033, 0035–0037, 0039–0041, 0050 ve 0055–0057 kabul edildi; 0060 ve 0061 önerildi, 2026-10-24); sıradaki 2.5b, sonra M1 kapanışı | A2.1 oturumu, 2026-10-24, ana klasörde, doğrudan `main`'e. Yeni crate `atelier-eval`: belge + çözüm + kare → çözülmüş sahne. Görünürlük `[n(start), n(end))`; eğriler `atelier_solver::Curve`'den; yay kuyruğu sonraki harekette durur; elle anahtar kareler; çizim sırası derinlik öncelikli, sonraki kardeş üstte ([ADR 0030](adr/0030-degerlendirici-ve-cozulmus-sahne.md)). `solid@1` ve `mark@1`'in en küçük anlamı; yalnızca `opacity` kanalı; metin, kod destekli primitif ve öbür kanallar kodlu hata. `atelier-render`: render grafiği (vektör ve kompozit düğümleri, kararlı kimlikler, BLAKE3 önbellek anahtarları), `VectorBackend` arkasında Vello yalnızca kapsama çizer, wgpu kompozitör f32 premultiplied, R0 çalışma uzayı doğrusal Rec.709, SVG silueti `usvg` ile ([ADR 0031](adr/0031-render-grafigi-ve-dogrusal-kompozitor.md)). PNG 16 bit RGB sRGB, niceleme CPU'da IEEE-kesin, render kaydı ([ADR 0032](adr/0032-png-cikti-ve-render-kaydi.md)). Ölçüldü (Apple M5 Pro, Metal): üç bağımsız render bit bit aynı; token renkleri 16 bit çıktıda aynı 8 bit koda dönüyor. CI'da GPU testleri lavapipe'ta, atlanmadan ([ADR 0033](adr/0033-ci-gpu-testleri-yazilimsal-vulkan.md)); push edilmediği için CI koşusu henüz görülmedi. `atelier-render-worker <belge> <kare> <çıktı.png> [varlık…]`. 168 Rust testi. **A2.2** oturumu, 2026-10-24, ana klasörde, doğrudan `main`'e. `film.language` şema 1'e yayından önce eklendi; altın hash'ler bir kez yenilendi ([ADR 0035](adr/0035-film-dili-sema-1e.md)). Yeni crate `atelier-text`: harfrust 0.12 ile filmin dilinde şekillendirme, skrifa 0.44 ile hinting'siz konturlar. Her eksen açık: `wght` token'dan, `opsz` çıktı boyundan, öbürleri fontun `fvar`'ından. `text@1`: x `align`'a göre, y cap-taban kutusunun ortası, satır U+000A'da, tracking kümeler arasında. Eksik glif, aralık dışı ağırlık ve sağdan sola metin adıyla reddedilir ([ADR 0036](adr/0036-metin-sekillendirme-ve-text-1.md)). Glifler vektör düğümünde kapsama, renk kompozitörde; kapsamaya hile yok. Ölçüldü: iki kutupta aynı mürekkep; sRGB karışımı koyu metni %6,85 ağırlaştırırdı. Kılcal çizgi konturdan, em cinsinden ölçülüyor ve testli ([ADR 0037](adr/0037-gama-dogru-kapsama-ve-kilcal-cizgi.md)). Render kaydı fontların BLAKE3'ünü ve eksen değerlerini yazıyor. Bulgu: yoğun karelerde Vello'nun kapsama toplamı karo parçalarının sırasına bağlıydı (föyde koşudan koşuya 1–7 piksel). `vendor/vello_shaders` yamasıyla toplam sabit noktada; 32/32 föy ve beş render bit bit aynı ([ADR 0039](adr/0039-vello-kapsama-toplami-sabit-noktada.md)). Alt piksel kayma glif başına ≤ 0,035 px. Metin hareketleri (`reveal`, `accelerate_out`) A3.3'e kadar `unsupported_channel`; `word_swap@1` ayrı adım. Testler fontlarını `check.sh` ile getiriyor (2,7 MB). 200 Rust testi. **A2.3** oturumu, 2026-10-24, kendi worktree dalında (`claude/suspicious-shamir-8d58ba`), koordinatör oturum `main`'e birleştirir. `atelier-media`: FFmpeg ayrı süreç; renk dönüşümü bizde, tamsayıyla; FFmpeg yalnızca sıkıştırır ve kapsayıcıya yazar. H.264 High 8 bit 4:2:0 MP4 (libx264, `slow`, CRF 10, 8 iş parçacığı, 2 sn GOP) ve ProRes 422 HQ 10 bit MOV (prores_ks); her ayar kayıtta. Yeni crate yok. Lisans ve patent notu, dağıtım derlemesi açık karar; hukuki doğrulama kullanıcıda ([ADR 0040](adr/0040-video-kodlama-ffmpeg-sureci.md)). Kodlar karenin sRGB kodları, etiketler 1-13-1 (aktarım sRGB), sınırlı aralık. Ölçüldü: Apple'ın renk yönetimli yolunda `bt709` etiketi #808080'i #8B8B8B gösterirken sRGB etiketi #808080 gösteriyor ([ADR 0041](adr/0041-video-renk-hatti.md)). Çözücüler: libavcodec (her platformda; `-xerror`, ffprobe) ve AVFoundation (macOS, Swift yardımcısı); CI'da Linux'a apt ile FFmpeg, yeni macOS işi `scripts/check.sh media`. Marka rengi: kodlayıcılar düz alana bir şey eklemiyor; ProRes'te 8 bit kod birebir (ΔE ≤ 0,24); H.264'te 8 bit sınırlı aralık her kodu taşıyamıyor, tam küpte en kötü ΔE2000 1,5532, renklerin %2,38'i ≥ 0,5; eşik bu ölçülmüş sınır, ≤ 1,56 (kullanıcı onayı). Belirlenimcilik: libx264 (sabit iş parçacığıyla) ve prores_ks bayt bayt aynı; aynı belge iki kez aynı H.264 baytlarını veriyor; h264_videotoolbox bir SEI baytında farklı. Dither yok (A3.1), ses yok (A5). `atelier-render-worker <belge> <kare | ilk..son | film> <çıktı>`: `.mp4` ya da `.mov` video, kaydıyla. 220 Rust testi. **A2.4** oturumu, 2026-10-24, kendi worktree dalında (`claude/exciting-snyder-3bce7a`), koordinatör oturum `main`'e birleştirir. Kare hash'i karenin 16 bit kodlarından, boyutla, BLAKE3 `derive_key` `atelier 2026-10-24 frame hash v1` (`spec/05` §2); hash raporu bir render'ın bütün kare hash'leri, belgenin durum hash'i ve render kaydı; render kaydında işletim sistemi derlemesi (Metal'in sürücüsü) ([ADR 0050](adr/0050-kare-hashi-ve-hash-raporu.md)). Ölçüldü: FFmpeg'in PNG'den çözdüğü örnekler motorun hash'ini veriyor; kapanan katmanın rengini değiştirmek 60 karenin yalnızca 43–59'unu değiştiriyor. CPU referansı: aynı render grafiği, kendi analitik kapsamamız, f64, 10⁻⁴ px düzleştirme, satır başına 256 örnek satırı; ölçüttür, kapı değil. Kenar doğruluğu doğrusal ışıkta, eşik 8 bit kapsamanın sınırı: en büyük ≤ 1/255, ortalama ≤ 0,5/255 (öneri). **Bulgu:** Vello düz kenarlı yıldızda kusursuz 8 bit kapsamayla aynı (en büyük 0,00174), eğrilerde 0,19–0,49: `flatten.wgsl`'deki sabit 0,25 px düzleştirme toleransı; işaret ~0,05 px dışa taşıyor. CRF 10 kalıyor: kodlayıcının kenar hatası rasterleştiricininkinin onda birinden az, 10'dan 12'ye en kötü piksel 18'den 51 koda sıçrıyor ([ADR 0055](adr/0055-cpu-referansi-ve-kenar-dogrulugu.md)). Altın kareler: yedi kare arka uç başına hash olarak (`golden.txt`), yenileme `ATELIER_BLESS=1` ile bilinçli; Metal'de kaydedildi, lavapipe'ınki ilk push'ta kaydedilecek, CI o koşuda kırmızı ([ADR 0056](adr/0056-altin-kareler.md)). Kapılar `atelier-engine`'in `gate` modülünde; çözme, ffprobe, AVFoundation ve CIEDE2000 `atelier-media`'da, testler de bunları kullanıyor. Final video: determinizm (üç render), boş kare, tempo, çözülebilirlik (libavcodec ve AVFoundation), renk etiketleri, bantlaşma, flaş (WCAG 2.3.1), marka rengi (PNG ve video); render işçisi geçemeyen videoyu başarısız sayıyor, rapor `<çıktı>.gates.json`. Ölçüldü: ilk film iki codec'te dokuz kapının dokuzundan geçiyor; sentetik koyu rampada dithersiz 8 bit H.264 bantlaşıyor (basamak 1,16 kod, plato 24 px), ProRes bantlaşmıyor; kılcal titreme Vello'da 0,178, kusursuz 8 bit kapsamada 0,084, eşik 0,1 (öneri) ([ADR 0057](adr/0057-kalite-kapilari-ilk-set.md)). Test profilinde `atelier-engine`, `atelier-render` ve `blake3` optimize: ilk filmin kapıları 115 sn yerine 18 sn. Yeni bağımlılık yok. 245 Rust testi, hepsi 85 sn. **A2.5** oturumu, 2026-10-24, kendi worktree dalında (`claude/hopeful-leavitt-7e1108`), koordinatör oturum `main`'e birleştirir. Seçenekler tek düzenekle ölçüldü (`examples/flatten_gate`: yedi altın kare ve 4K'ya ölçeklenmiş ikisi; kenar hatası, bit eşitliği, süre, Vello'nun çizgi ve parça sayaçları). Vello'nun gölgelendirici toleransını yamamakla (a) eğrileri CPU'da düzleştirmek (b) aynı toleransta aynı hatayı ve %4–8 farkla aynı çizgi sayısını verdi; işaret 0,002 px'ten itibaren geçiyor. **Karar: Vello kalır, eğriler CPU'da 0,001 px içinde kirişlere düzleşir** (sınırdan: `√2·t` bir düzeyin 0,36'sı), Vello yalnızca çizgi görür; tolerans render kaydında; tampon sınırı (2²¹ çizgi) CPU'da sayılır ve adıyla reddedilir; Skia ölçülmedi, gerekçesi kalmadı ([ADR 0060](adr/0060-vello-kalir-egriler-cpu-da-duzlesir.md)). **İki yeni bulgu:** (1) `fine.wgsl` dikey kenarda f32 kareler farkını 10⁻⁶'ya bölüyordu, kapsama alt piksel konumuna göre 3,6/255 yanılıyordu; alan parçalı ortalama olarak yamalandı, kayan karelerde titreme 0,0202'den kusursuz 8 bit kapsamanın 0,0034'üne, metnin kılcal titremesi 0,178'den **0,077**'ye (eşik 0,1, geçiyor). (2) Vello aynı yolun örtüşen alt yollarını çift sayıyor; Fraunces'in konturları örtüşüyor: metin karelerinde kapıdaki piksel 816'dan 181'e indi, kalanların hepsi örtüşme (`text-sheet` 661), en büyük 0,32–0,41; çözüm önerisi birleşim CPU'da, ayrı glif başına, `i_overlay` 9.1.0 ya da melez yol, kurucu kararı ([ADR 0061](adr/0061-ortusen-konturlar-cpu-da-birlesir.md)). Ölçüldü: işaretin üç karesi, çokgen ve 121 karede kayan kareler kenar kapısını geçiyor; testler artık bunu istiyor (cırcır). Altın kareler bir kez yenilendi (yedi hash). CRF nöbeti açıldı: rasterleştirici 7,26'dan 0,61 luma koduna, H.264 CRF 10 0,58 (kıl payı tutuyor), ProRes 422 HQ 1,73 (geçti; format kararı kurucuda). **M1 ölçümü:** `first-frame` 4K (3840 × 2160) ProRes 422 HQ, 60 kare, üç render ve dokuz kapıyla 20,7 sn, en yüksek RSS 1,36 GB, dokuz kapı geçiyor; tanım karşılanıyor, metnin örtüşen konturları 2.5b'de. Yeni bağımlılık yok (`vello` motorun dev bağımlılığı, ölçüm için). 282 Rust testi (önceki 273). Sıradaki: A2.5b ([prompt](oturumlar/a2.5b-ortusen-konturlar.md)) |
| A2.6 · Uygulama görüntüleyicisi | ⬜ | M1'den hemen sonra; A6.4 ile birlikte (2026-10-24 kararı) |
| A3 · Hareket kalitesi (M2) | ⬜ | |
| A4 · Yapay zekâ beyni (M3) | ⬜ | Kararlar: ADR [0051](adr/0051-film-yazim-sdk.md), [0053](adr/0053-hakem-protokolu.md), [0054](adr/0054-iraksama-kapisi.md) |
| A4.0 · Film yazım SDK'sı | ⬜ | Hemen başlayabilir; motor değişmez ([prompt](oturumlar/a4.0-film-yazim-sdk.md)) |
| A5 · Ses motoru | ⬜ | |
| Belgelerde ürün adı → aurmotion | ✅ tamamlandı | 2026-10-23. Uzantı `.aurmotion`, kavram "Ev slop'u" ([ADR 0015](adr/0015-urun-adi-aurmotion.md)) |
| A6 · Tasarım sistemi | 6.1–6.4 ✅ tamamlandı, 6.5 ⬜ | A6 oturumu, 2026-10-24; her ana seçim kullanıcı onaylı. 6.1: logo Anahtar, klasik sparkle, Kutup gradyanı, Hanken Grotesk kelime işareti ([ADR 0023](adr/0023-logo-anahtar.md)); arayüz yazısı macOS sistem fontu, yalnızca işletim sistemi üzerinden ([0024](adr/0024-arayuz-yazisi-sistem-fontu.md)). 6.2–6.3: tek nötr düzlem, dört renk anlamı (yapay zekâ, durum, kişi, rol), büyük harf yok, arayüz hareket token'ları ve yönetmen anı ([0025](adr/0025-arayuz-gorsel-dili.md), [`tasarim-sistemi.md`](tasarim-sistemi.md), prototipler [`prototipler/`](prototipler/)). Token'lar `packages/tokens/tokens.json` → TypeScript, CSS ve `atelier-tokens` ([0026](adr/0026-tasarim-tokenlari-tek-kaynak.md)); 10 kural testi (WCAG AA, nötr çerçeve, rol tonu, hareket bantları), `check.sh tokens` ve CI işi. Kontrast testi koyu temada üçüncül metni 4,44:1'de yakaladı, token düzeltildi. 6.4 (A6.4 oturumu, 2026-10-24; bileşenler, çizim stratejisi ve kelime işareti kullanıcı onaylı): `packages/ui`, React Aria Components üzerine 15 bileşen, iki temada, klavyeyle ve azaltılmış harekette ([0042](adr/0042-bilesen-kutuphanesi-packages-ui.md), `tasarim-sistemi.md` §11); ikonlar `icons.json`'da tek kaynak; galeri `pnpm --filter @atelier/ui gallery`. Yaylar CSS `linear()` ile, formül çözücünün yayıyla aynı ve aynı altın değerlerle test edildi. Tuval ve zaman çizelgesinin yerli öğeleri: içeriğe bağlı olanı motor, taşanı alt pencere çizer ([0043](adr/0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md), §12). Eksik token'lar eklendi; kural testleri 10'dan 15'e çıktı. Yeni baş harf kontrast testi açık temada `person-2` üstünde 4,43:1'i yakaladı, `on-person` koyulaştırıldı. Kelime işareti dış hatlarda, elle aralıklı (`docs/marka/`). 33 etkileşim, yay ve CSS kuralı testi (Vitest + happy-dom). Sıradaki: A6.5 ekranlar |
| A7 · Masaüstü uygulaması (M4) | ⬜ | |
| A8 · Bulut | ⬜ | |
| A9 · S1 akışları | ⬜ | |
| A10 · Kapalı beta → S1 | ⬜ | |
