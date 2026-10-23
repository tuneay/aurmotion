# Yol Haritası (v1)

> Kâğıt üstündeki mimariden ilk sürüme (S1) kadar bütün yol. Her adım ölçülebilir bir "bitti" tanımıyla biter; her aşama bir kapıyla kapanır.
> Bu belge aynı zamanda **ilerleme kaydıdır**: her oturum bitirdiği adımın durumunu §6'daki tabloda günceller.
> Kaynak belgeler: `docs/README.md` (okuma sırası). Kararlar değişirse önce ilgili belge, sonra bu harita güncellenir.

---

## 0. Çalışma ilkeleri

1. **Zanaat eseri gibi:** İlk satırdan itibaren testli, ölçülü, belgeli. "Sonra düzeltiriz" diye kod yazılmaz.
2. **Her adımın "bitti" tanımı vardır:** Tanım ölçülebilir olmalı (testler geçiyor, kapı ölçümü şu değerde). "Çalışıyor gibi" bitti sayılmaz.
3. **Kapılar ve cırcır:** Her aşama bir kapıyla kapanır. Kapıdan geçmeyen aşamanın üstüne inşa edilmez.
4. **Bir oturum, bir iş:** Her sohbet (oturum) tek bir adımı ya da kolu üstlenir, kendi dalında çalışır ve bitirdiğinde bu haritayı günceller. Paralel kollar ayrı oturumlarda yürür; aynı dosyalara iki oturum aynı anda dokunmaz.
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
| 1.4 | Hareket token'ları ve **primitive veri formatı**; ilk 3 primitive veri olarak | Token tablosu `docs/mimari.md` §3.2 ile birebir; linter varsayılan yayı reddediyor | O |
| ⏸ | **Durak:** Şartname ve çözücü demosu | Kullanıcı onayı | |

### A2 · Başsız render (R0)
1.2 tamamlanınca 1.3 ile paralel başlayabilir.

| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 2.1 | Render grafiği iskeleti; wgpu; Vello; doğrusal float kompozitör; PNG çıktı | Bir belge karesi PNG olarak çıkıyor; aynı arka uçta bit-bit tekrar ediyor | B |
| 2.2 | Metin: şekillendirme, yerleşim, glif render'ı (P2'deki doğrulanmış fontlarla) | Türkçe pangram ve serif test föyü doğru; kılcal çizgi ölçümü çalışıyor | B |
| 2.3 | Medya çıktısı: FFmpeg; H.264 ve ProRes; doğru renk etiketleri | Çıktılar bağımsız bir çözücüyle hatasız çözülüyor; etiketler doğru | O |
| 2.4 | **Kalite kapısı düzeneği:** CPU referans render'ı, altın kareler, bantlaşma ve determinizm ölçümleri | `docs/render-mimarisi.md` §12'deki kapıların ilk seti otomatik çalışıyor | O |
| 2.5 | Vello kalite kapısı kararı (gerekirse Skia yedeğine geçiş) | Ölçümlerle ADR | K |
| 🏁 | **M1 · İlk kare** | | |

### A3 · Hareket kalitesi (R1 + algı)
| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 3.1 | Uyarlamalı hareket bulanıklığı, seçici süper örnekleme, gren ve dither, shader düğümü | Kapılar: bantlaşma sıfır, kılcal titreme eşik altında | B |
| 3.2 | Algı modülü: hareket telemetrisi, analizör, **L1 linter paketi**, hareket şartnamesi metni | `docs/mimari.md` §3.5'teki L1 kuralları çalışıyor ve testli | B |
| 3.3 | İlk primitifler: T01, T04, T05, T06, T09, T12, T13, T14, T17, T18 ile ölçülmüş metin teknikleri T69 ve T70 | Her biri referans klibiyle yan yana; tasarımcı imzası | B |
| 3.4 | **M2 denemesi:** 0001'in 54–67 sn bölümü elle yazılmış belgeyle | Kör karşılaştırma yapıldı; farklar listelendi; cırcırla iyileştirildi | O |
| ⏸🏁 | **M2 · Zanaat kanıtı** (demo) | Kullanıcı onayı | |

### A4 · Yapay zekâ beyni v1
| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 4.1 | Direktifler v1 (`directives/`): anayasa, zanaat el kitabı, rol direktifleri; şemalar Rust tiplerinden üretiliyor | Direktif CI'ının ilk hali: değişiklikler eval setinde koşuyor | O |
| 4.2 | Beyin servisi (TypeScript): yönetmen, sanat yönetmeni, hareket tasarımcısı ajanları; yapılandırılmış çıktıyla IR üretimi | Bir brief'ten geçerli bir niyet belgesi ve animatik | B |
| 4.3 | Eleştirmenler, ikili karşılaştırma, şampiyon/rakip döngüsü; altın set | Eleştirmen sıralaması altın sette insan sıralamasıyla tutarlı | B |
| 4.4 | Kuzey yıldızı testleri (yapay zekâ ile 0001 bölümü; Claude Motion'a karşı kör A/B) | Sonuçlar ve farklar raporlandı | O |
| ⏸🏁 | **M3 · Yapay zekâ kanıtı** (demo) | Kullanıcı onayı | |

### A5 · Ses motoru
P3'ün üstüne kurulur; A3 ve A4 ile paralel yürür.

| # | Adım | Bitti tanımı | Boyut |
|---|---|---|---|
| 5.1 | Vuruş ızgarası, bölüm tespiti, olay tabanlı SFX yerleşimi, tepe hizalaması | Kesme-vuruş sapması penceresi ölçülüyor | O |
| 5.2 | Nefes → vuruş, miks, kısma, loudness profilleri, kodlama sonrası ölçüm | Profil kapıları geçiyor | O |
| 5.3 | SFX ve müzik kütüphanesi kürasyonu, lisans kayıtları | İlk SFX aileleri, her dosyanın lisans kökeni kayıtlı | O |

### ⏸ A6 · Tasarım sistemi (birlikte)
Masaüstü arayüzü yazılmadan önce burada durulur. Kod oturumları (A4, A5) isterse paralel devam eder; arayüz işi başlamaz.

| # | Adım | Çıktı |
|---|---|---|
| 6.1 | Ürünün adı ve kimliği (bu süreçte siz düşünüyorsunuz) | Ad, logo yönü, ürünün kendi tipografisi |
| 6.2 | Tasarım ilkeleri ve arayüz hareket dili | Ürünün hareketi, kendi hareket token'larımızla |
| 6.3 | Token'lar: renk (nötr gri çerçeve), tipografi, boşluk, yarıçap, gölge, hareket | Tek kaynak; Swift ve TypeScript'e otomatik üretim |
| 6.4 | Bileşenler: React Aria üzerine kendi görsel dilimiz; zaman çizelgesi ve tuval kontrollerinin görsel dili | Bileşen kütüphanesi, tasarım dosyası |
| 6.5 | Ana ekranların tasarımı (`docs/urun-akisi.md` §2) ve kritik akışların gerçek kodla prototipi | Onaylı ekranlar ve his prototipleri |

### A7 · Masaüstü uygulaması v1
P1'in sonucu ve A6'nın tasarım sistemiyle.

| # | Adım | Bitti tanımı |
|---|---|---|
| 7.1 | Kabuk (P1 kararına göre Tauri ya da SwiftUI + AppKit), yerli tuval ve zaman çizelgesi | Kapı: gözle görülür dikiş yok |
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

A1.2'den sonra A2 ile A1.3 paralel yürür. A4 başladığında A5 paralel yürür. A7 ve A8 paraleldir.

---

## 4. Oturum düzeni

- Her oturum şu promptla başlar: adımın numarası, bitti tanımı, okunacak belgeler, dokunulmayacak alanlar.
- Oturum kendi git dalında çalışır, bitirince değişiklikleri özetler ve §6'daki durumu günceller.
- Bir sonraki adımın promptunu bu ana planlama oturumu ya da bitiren oturum hazırlar.

---

## 5. İlk oturumun promptu (A0 · Zemin)

> **Tarihî kayıt:** Bu prompt A0 oturumunda (2026-10-23) kullanıldı ve olduğu gibi korunuyor. İçindeki "Upvera Studio", ürünün o zamanki geçici adı. Ürünün adı artık **aurmotion** ([ADR 0015](adr/0015-urun-adi-aurmotion.md)).

Yeni bir sohbet açıp aşağıdaki metni yapıştırın:

```
Upvera Studio (geçici ad; kodda nötr kod adı `atelier` kullanılacak) projesinin A0 · Zemin aşamasını yap. Çalışma klasörü: /Users/tuneay/dev/Studio

ÖNCE OKU (sırayla): FELSEFE.md, docs/README.md, docs/yol-haritasi.md (özellikle §0, §2 A0 ve §5), docs/teknoloji-yigini.md (özellikle §5 kod tabanı yapısı), docs/cekirdek-mimari.md §12 (kararlar). Bu belgeler projenin anayasası ve mimarisi; kararları yeniden tartışma, uygula. Çelişki görürsen bana sor.

GÖREV (A0 adımları 0.1–0.4):
1. Git deposu: Klasör henüz git deposu değil. `git init`, ana dal `main`. references/ altındaki source.mp4 dosyaları büyük (toplam ~200 MB): bunları Git LFS ile mi izleyelim yoksa depo dışında mı tutalım, bana sor; cevaba göre .gitignore ya da .gitattributes yaz. Uzak depo ekleme ve push yapma.
2. Monorepo: docs/teknoloji-yigini.md §5'teki yapı, crate ve paket adlarında `upvera-` yerine `atelier-` önekiyle. Rust workspace (rust-toolchain.toml ile sabit stable sürüm), pnpm workspace (TypeScript strict), biçimlendirme ve lint (rustfmt, clippy -D warnings; TypeScript için tek bir araç seç ve gerekçesini ADR'ye yaz), EditorConfig. Crate'ler yalnızca derlenen iskeletler olsun; erken kod yazma. Mevcut FELSEFE.md, docs/ ve references/ yerinde kalsın; taşıma.
3. CI: GitHub Actions iş akışları: Rust (fmt, clippy, test), TypeScript (tip kontrolü, lint), referans kataloğu doğrulaması (`python3 references/_tools/build_catalog.py` sıfır hatayla bitmeli).
4. CLAUDE.md (kökte): Gelecekteki bütün ajan oturumları için proje rehberi. Okuma sırası, kalite çıtası ve FELSEFE'nin özü, kod kuralları (kod ve commit mesajları İngilizce, belgeler Türkçe), test ve ADR disiplini, oturum düzeni (docs/yol-haritasi.md §4) ve "yapma" listesi (çerçeve varsayılan yayı, SF Pro, GSAP, lisanssız varlık vb.). Kısa ve keskin olsun; ayrıntı için belgelere bağlantı ver.
5. ADR'ler (docs/adr/, kısa MADR formatı): şimdiye kadarki kararlar. Rust motor, niyet belgesi, şemaya bağlı operasyon günlüğü (CRDT değil), Vello + soyutlama, ara renderer yok, Tauri + React + yerli GPU yüzeyleri ve karar kapısı, AWS bulut yığını, kredi tabanlı fiyat, serif odaklı OFL font stratejisi, kod adı ve dil kuralları, TypeScript lint aracı.

KURALLAR: Araç eksikse (rustup, cargo, node, pnpm) kurmadan önce bana sor. İndirme yapacaksan önce sor. Hiçbir şeyi uzak bir yere gönderme.

BİTTİ TANIMI: `cargo build`, `cargo test`, `cargo clippy -- -D warnings` ve TypeScript tip kontrolü temiz; katalog doğrulaması sıfır hata; CLAUDE.md ve ADR'ler yazılı; ilk commit `main` dalında; docs/yol-haritasi.md §6'da A0 satırları güncellendi. Sonunda yaptıklarını, bilinçli olarak yapmadıklarını ve sıradaki adım (A1.1) için önerilerini kısaca raporla.
```

---

## 6. İlerleme

| Adım | Durum | Oturum / not |
|---|---|---|
| Kâğıt üstündeki mimari | ✅ tamamlandı | Ana planlama oturumu |
| A0.1 · Monorepo, araç zinciri, lint | ✅ tamamlandı | A0 oturumu, 2026-10-23. Rust 1.99.0 sabit; 8 crate + 2 Rust servisi iskelet; pnpm workspace, TypeScript 7.0.2 strict, Biome ([ADR 0013](adr/0013-typescript-bicimlendirme-ve-lint-biome.md)) |
| A0.2 · CI | ✅ tamamlandı | `.github/workflows/ci.yml`; işler `scripts/check.sh` üzerinden yerelde birebir çalışır |
| A0.3 · `CLAUDE.md` | ✅ tamamlandı | |
| A0.4 · ADR'ler | ✅ tamamlandı | `docs/adr/` 0001–0014 |
| ⏸ Zemin incelemesi | ✅ onaylandı | 2026-10-23, kullanıcı onayı. Depo `tuneay/aurmotion` (özel); videolar depo dışında ([ADR 0014](adr/0014-referans-videolari-depo-disinda.md)) |
| P1 · Pencere kompozisyonu deneyi | ⬜ | A0'dan sonra |
| P2 · Font doğrulama | ⬜ | A0'dan sonra |
| P3 · Ses analizi çekirdeği | ⬜ | A0'dan sonra |
| P4 · Referans kütüphanesi büyütme | ⬜ | Videolar kullanıcıdan |
| A1 · Belge ve çözücü | ⬜ | |
| A1.1 · Niyet belgesi şartnamesi | ✅ tamamlandı | A1.1 oturumu, 2026-10-23; kullanıcı onayı 2026-10-24. [`spec/`](../spec/README.md) şema 1: beş bölüm ve beş örnek belge (M2 bölümü dahil), beklenen çözümleriyle. ADR 0016–0018 kabul edildi; `cekirdek-mimari.md` v0.4'e güncellendi. M2 kopyası ve yer tutucular (renk, işaret, font) onaylı taslak. Sıradaki: A1.2 |
| A2 · Başsız render (M1) | ⬜ | |
| A3 · Hareket kalitesi (M2) | ⬜ | |
| A4 · Yapay zekâ beyni (M3) | ⬜ | |
| A5 · Ses motoru | ⬜ | |
| Belgelerde ürün adı → aurmotion | ✅ tamamlandı | 2026-10-23. Uzantı `.aurmotion`, kavram "Ev slop'u" ([ADR 0015](adr/0015-urun-adi-aurmotion.md)) |
| A6 · Tasarım sistemi | ⬜ | Birlikte. 6.1'in ad kısmı karara bağlandı: aurmotion. Logo yönü ve tipografi açık |
| A7 · Masaüstü uygulaması (M4) | ⬜ | |
| A8 · Bulut | ⬜ | |
| A9 · S1 akışları | ⬜ | |
| A10 · Kapalı beta → S1 | ⬜ | |
