# Teknoloji Yığını ve Platform Kararları (v0.1)

> Ölçüt: **en doğru teknik karar**, yani en hızlı başlangıç değil, ürünün yıllarca üzerinde büyüyebileceği temel.
> İlgili: `docs/cekirdek-mimari.md` (motor), `docs/veri-mimarisi.md` (veri), `docs/render-mimarisi.md` (render çiftliği).
> Not: Bu belgedeki bazı entegrasyonlar (özellikle §3.3'teki pencere kompozisyonu) Faz 0'da bir **teknik deneyle** doğrulanacak. Deney başarısız olursa yedek yol yazılı.

---

## 0. Özet

| Katman | Karar |
|---|---|
| Masaüstü kabuğu | **Tauri 2** (Rust) |
| Arayüz panelleri | **React + TypeScript**, React Aria Components üzerine kendi tasarım sistemimiz |
| Tuval ve zaman çizelgesi | **Rust motorunun doğrudan GPU'da çizdiği yerli yüzeyler** (wgpu / Metal); HTML değil |
| Motor çekirdeği | Rust crate'leri. Masaüstü, senkron sunucusu, render çiftliği ve ileride web aynı crate'leri kullanır |
| Bulut | **AWS**, birincil bölge Frankfurt (`eu-central-1`) |
| Veritabanı | **Amazon Aurora PostgreSQL** (pgvector ile) |
| Nesne deposu | **S3** + CloudFront |
| İş akışları | **Temporal Cloud** |
| Kimlik | **WorkOS** (B2B: SSO, SCIM, MFA) |
| Ödeme | **Stripe** (yalnızca ödeme; kredi defterinin sahibi biziz) |
| Yapay zekâ | Claude API (doğrudan ya da Claude Platform on AWS; ikisinde de aynı özellikler) |
| Gözlemlenebilirlik | OpenTelemetry, Sentry (masaüstü çökme raporları dahil), PostHog (ürün analitiği) |
| Altyapı kodu ve CI | Terraform (ya da OpenTofu), GitHub Actions (macOS imzalama ve notarizasyon dahil) |

---

## 1. Supabase iyi bir tercih mi?

**İyi bir ürün, ama bizim için en doğru seçim değil.** Önceki taslakta "başlangıç için uygun" demiştim; bu kararı gerekçesiyle değiştiriyorum.

**Supabase'in güçlü olduğu yer:** Postgres; kimlik, satır düzeyinde güvenlik, depolama ve gerçek zamanlı özelliklerle tek pakette geliyor. Klasik bir SaaS uygulamasını en hızlı ayağa kaldırma yolu bu.

**Bizim mimarimizde bu paketin değeri azalıyor:**

| Supabase'in sunduğu | Bizde kim yapıyor |
|---|---|
| Gerçek zamanlı senkron | Kendi operasyon günlüğümüz ve senkron sunucumuz (belge semantiği bize özel) |
| Depolama | Büyük video ve render çıktıları; render çiftliğinin hemen yanında olmalı |
| Edge fonksiyonları | Ağır işler: yapay zekâ orkestrasyonu (Temporal) ve GPU render |
| Kimlik | B2B, kurumsal SSO ve SCIM ihtiyacı; özelleşmiş bir kimlik sağlayıcı daha doğru |

Yani Supabase'ten yalnızca Postgres'i kullanmış olurduk. O durumda doğru soru şu: **Postgres nerede durmalı?**

**Cevap: GPU render çiftliğinin, senkron sunucusunun ve yapay zekâ servislerinin olduğu yerde.** Aynı bulut ve aynı özel ağ, şu avantajları getiriyor:
- düşük gecikme
- bulutlar arası veri transferi ücreti yok
- tek bir güvenlik ve uyum modeli (ağ izolasyonu, şifreleme anahtarları, denetim)
- tek bir faturalama

Ayrıca birden fazla satıcıya bölünmüş bir altyapı, her kesintide "sorun kimde?" sorusunu da beraberinde getirir.

**Neden Aurora PostgreSQL:**
- Hızlı ve otomatik yük devri (çoklu erişilebilirlik bölgesi)
- Otomatik büyüyen depolama
- Zamana noktasal geri dönüş
- Dakikalar içinde veritabanı klonları: test ve önizleme ortamları için
- pgvector desteği

Küçük yükte daha ekonomik bir başlangıç için aynı Postgres sürümüyle RDS PostgreSQL de kullanılabilir; şema ve kod değişmez.

**Neden AWS:**
- **GPU erişimi:** Render çiftliği için grafik destekli (Vulkan) NVIDIA veri merkezi GPU'ları geniş bir yelpazede mevcut.
- **Bölge:** Frankfurt bölgesi, KVKK ve GDPR açısından Türkiye ve Avrupa kullanıcılarına yakın.
- **Claude aynı bulutta:** Claude, Claude Platform on AWS üzerinden aynı bulutun içinden de kullanılabiliyor. Kurumsal müşteriler için veri akışını sadeleştiren bir seçenek.
- **Olgunluk:** Uyum, denetim ve güvenlik araçları olgun.

**Dürüst bedel:** Supabase'e göre ilk kurulum daha fazla iş gerektiriyor. Kimlik, depolama ve altyapı kodu ayrı ayrı kurulacak. Bu ek iş bir kez yapılıyor; karşılığında yıllarca taşınmak zorunda kalmayacağımız bir temel kuruluyor.

---

## 2. Bulut mimarisi

```
                       ┌──────────────── AWS (eu-central-1) ────────────────┐
 Masaüstü uygulaması ──┤  API ve yapay zekâ beyni (TypeScript, ECS Fargate)  │──▶ Claude API
   (Tauri + Rust)      │  Senkron sunucusu (Rust, aynı belge crate'i)         │
        │              │  Temporal işçileri (üretim akışları)                 │──▶ Temporal Cloud
        │              │  GPU render işçileri (Rust, EC2 GPU, sabit imaj)     │
        │              │  Aurora PostgreSQL + pgvector                        │
        └── yükleme ──▶│  S3 (içerik adresli) + CloudFront (teslim)           │
                       │  ElastiCache (Valkey), KMS, Secrets Manager          │
                       └─────────────────────────────────────────────────────┘
   Kimlik: WorkOS      Ödeme: Stripe      Gözlem: OpenTelemetry, Sentry, PostHog
```

| Bileşen | Karar | Gerekçe |
|---|---|---|
| **API ve yapay zekâ beyni** | TypeScript (Node), ECS Fargate | Resmi Anthropic SDK; arayüzle aynı dil; uzun akışlı istekler için konteyner (edge fonksiyonu değil) |
| **Senkron sunucusu** | **Rust**, motorla aynı belge crate'i | Sunucu her operasyonu şemaya ve çözücüye karşı doğruluyor (`docs/veri-mimarisi.md` §3.2). Masaüstüyle aynı kodu çalıştırması, iki tarafın semantiğinin asla ayrışmaması demek |
| **Üretim akışları** | Temporal Cloud; işçiler ECS'te | Dayanıklı, yeniden denenebilir, insan onayı bekleyebilen, gözlemlenebilir akışlar |
| **Render çiftliği** | Rust motor, başsız; EC2 GPU örnekleri, sürücü ve motor sürümü sabitlenmiş imajlar; Temporal görev kuyrukları GPU sınıfına göre | Deterministik render (`docs/render-mimarisi.md` §11); talebe göre ölçeklenir |
| **Konteyner orkestrasyonu** | Başlangıçta ECS; ölçek ve iş yükü çeşitliliği büyüyünce EKS | Gereksiz karmaşıklığı ertelemek |
| **Nesne deposu** | S3 + CloudFront | Render çiftliğinin yanında; yaşam döngüsü kuralları (önbellek ve ara çıktılar otomatik silinir). Video teslimindeki veri çıkış ücreti kredi modeline yansıtılır; gerekirse teslim katmanı Cloudflare R2'ye taşınabilir |
| **Geçici durum** | ElastiCache (Valkey) | Çevrimiçi durum, kilitler, hız sınırları |
| **Anahtarlar** | KMS, Secrets Manager | Organizasyon bazında şifreleme anahtarlarına geçişe hazır |
| **Kimlik** | WorkOS AuthKit | Masaüstü için PKCE ile tarayıcı tabanlı giriş, ekipler, kurumsal SSO ve SCIM; B2B'nin olgun çözümü |
| **Ödeme** | Stripe | Kredi paketleri ve abonelikler. **Kredi defteri bizim veritabanımızda**; Stripe yalnızca ödeme olaylarını iletir |

**A8.2'de kuruldu** ([ADR 0079](adr/0079-kimlik-akisi-ve-belirtec-saklama.md), [0080](adr/0080-api-yeri-kimlik-veri-modeli-ve-migrasyonlar.md)):
- **Masaüstü girişi:** masaüstü AuthKit'in sayfasını sistem tarayıcısında PKCE ile açar ve cevabı `127.0.0.1` üzerinden bekler. Kodu doğrudan WorkOS'a götürür. Yenileme belirteci anahtar zincirinde, erişim belirteci bellekte durur.
- **API:** API `services/api-brain`'in içinde, ayrı bir giriş noktasıyla (`scripts/serve.ts`) çalışır. Her isteğin belirtecini JWKS ile kendisi doğrular.
- **Web:** web kaydı ve girişi AuthKit'in barındırılan sayfalarıyla yapılır; kendi web uygulaması A9'dadır.

---

## 3. Masaüstü uygulaması ve arayüz

### 3.1 Temel ilke: ağır yüzeyler yerli, paneller web teknolojisi

Profesyonel bir yaratıcı araçta iki tür yüzey var:

| Yüzey | Özellik | Nasıl çizilir |
|---|---|---|
| **Tuval (önizleme)** | 4K, 60 fps, renk doğruluğu, sıfır gecikme | Rust motoru, doğrudan GPU'da (wgpu → Metal) |
| **Zaman çizelgesi** | Binlerce anahtar kare, dalga formları, 60 fps ileri-geri sarma | Rust motoru, doğrudan GPU'da |
| **Paneller** | Özellikler, marka merkezi, yapay zekâ sohbeti, yorumlar, dışa aktarım, hesap | React + TypeScript |

Figma'nın kanıtladığı model de bu: ağır yüzey GPU'da, arayüz web teknolojisiyle.

### 3.2 Neden React + TypeScript (paneller için)
- **Tasarım hızı:** Arayüz kalitesi iterasyonla gelir. React ekosistemi bir fikri en hızlı deneyip iyileştirme ortamı.
- **Tekrar kullanım:** Aynı bileşenler paylaşım ve inceleme sayfalarında, ileride web editöründe de kullanılır.
- **Erişilebilirlik:** Adobe'nin React Aria Components kütüphanesi klavye, odak ve ekran okuyucu davranışlarını profesyonel düzeyde çözüyor. Adobe'nin kendi tasarım sistemi de bunun üzerine kurulu.
- **Geliştirme hızı:** Claude'un en iyi yazdığı arayüz teknolojilerinden biri. Kendi ürünümüzü geliştirirken de bu bir hızlandırıcı.

### 3.3 Neden Tauri 2 (Electron değil)
- Uygulamanın arka ucu zaten Rust. Motor, aynı süreç içinde yerli olarak çalışır; Node köprüsüne gerek kalmaz.
- Küçük paket boyutu ve düşük bellek kullanımı. Chromium uygulamayla birlikte gelmez; macOS'ta sistemin WebKit'i kullanılır.
- Tipli komut köprüsü: Rust tipleri TypeScript tiplerine otomatik dönüştürülür. Arayüz ile motor arasında tip uyuşmazlığı olmaz.
- Güncelleme, imzalama ve notarizasyon araçları hazır.

**Faz 0'da doğrulanacak risk: pencere kompozisyonu.** Yerli GPU yüzeyleriyle web görünümünün aynı pencerede birleşmesi şu konularda kusursuz olmalı:
- yeniden boyutlandırmada titreme olmaması
- girdi ve odak yönetimi
- katman sırası

Önerilen yol: Pencere içinde tuval ve zaman çizelgesi için yerli Metal görünümleri, paneller için web görünümleri; yerleşimi tek bir düzen motoru yönetir. Deney başarısız olursa iki yedek yol var:
1. Zaman çizelgesi web görünümü içinde Canvas/WebGPU ile çizilir, yalnızca tuval yerli kalır.
2. Electron'a geçilir; motor yerli bir Node eklentisi olarak bağlanır.

**P1 sonucu (2026-10-24):** Kapı, dört kuralla geçildi ([ölçüm raporu](p1-pencere-kompozisyonu-raporu.md), [ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md)). Tek dikiş, pencere dikey boyutlanırken web panelinin altında açılan şeritti; kaynağı WKWebView'un süreç dışı yeniden düzeniydi. Kurallar:
1. **Eşzamanlı yüzey boyutlandırma:** Yerli yüzeyler yeni boyutu, görünümleri taşıyan aynı Core Animation işleminde çizer (`presentsWithTransaction`).
2. **Web panelleri dikeyde boyutlanmaz:** Ekran yüksekliğinde, üste sabit durur, pencere onları kırpar. Görünen yükseklik panele ayrıca bildirilir.
3. **İlk kare çizilmeden pencere gösterilmez:** Açılışta boş pencere arka planı görünmez.
4. **Tuvalin üstüne yalnızca yerli öğe çıkar:** HTML, web görünümünün sınırında kesilir. Tuvalin üstüne taşan menü, popover ve ipucu yerlidir (`NSMenu`, `NSPopover`).

Girdiden görüntüye gecikme pencere içinde p50 ≈33 ms ölçüldü. Web görünümü olmadan da aynı; yani kabuktan bağımsız, macOS pencere bileşimine ait. 16 ms bütçesi A7'de tam ekran doğrudan sunum ve olay anında render ile yeniden ölçülür.

**A7.1 sonucu (2026-10-25):** Girdi geldiği anda çizilip sürüklerken drawable ekran tazelemesini beklemeyince gerçek sarma p50 9–10 ms, adımların %86–94'ü 16 ms içinde; oynatmada tazeleme beklenir, ritim tam nominal. Tek tık ve tuş p50 28–34 ms ile bütçeyi geçmiyor; tam ekranda doğrudan sunum, yüzey panellerin sütunlarında saydam olduğu için devreye girmiyor. Kurucunun canlı boyutlandırmasında 2481 karede dikiş 0 ([ADR 0072](adr/0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md), [rapor](a7.1-zaman-cizelgesi-ve-tuval-raporu.md)).

**A2.6 sonucu (2026-10-24):** Kabuk `apps/desktop`'ta açıldı ([ADR 0067](adr/0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)). Tuval ve zaman çizelgesi tek bir `CAMetalLayer` yüzeyindedir; yüzey pencerenin tamamını kaplar, panellerin sütunlarında saydamdır ve orada olayları web görünümüne bırakır. Web görünümü ekran boyutundadır ve iki eksende de boyutlanmaz (P1'in ikinci kuralı yataya da genişledi: tam genişlikteki paneller yatay büyümede şerit bırakıyordu); görünen boyut `layout` olayıyla panele gider. Pencere ilk kare sunulana kadar gizlidir. Tuvaldeki kare motorun karesidir ([ADR 0068](adr/0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md)); ölçümler [raporda](a2.6-goruntuleyici-raporu.md).

### 3.4 Gözle görülen yerli dokunuşlar
Kullanıcının "bu gerçek bir Mac uygulaması" hissini aldığı noktalar Tauri içinde de yerli olarak kullanılır:
- yerli menü çubuğu ve sağ tık menüleri
- pencere malzemeleri (vibrancy) ve tam ekran
- Finder'dan sürükle-bırak ve dosya diyalogları
- bildirimler
- sistem metin servisleri (yazım denetimi, dikte)

Tuval ve zaman çizelgesi zaten yerli Metal görünümleridir. Bu yüzden trackpad hareketleri (iki parmakla yakınlaştırma, momentumlu kaydırma) ve HDR önizleme, yerli bir uygulamadakiyle **aynıdır**.

### 3.5 Değerlendirilip seçilmeyenler
- **Yerli macOS kabuğu (SwiftUI + AppKit):** Ayrıntılı olarak tartıldı. Mac'te premium his veren uygulamaların çoğu (Final Cut Pro, Logic Pro, Pixelmator Pro, Sketch) bu yolu kullanıyor. Ama bizde gözle görülür kaliteyi belirleyen tuval ve zaman çizelgesi her iki yolda da yerli. Geriye kalan fark panellerin hissi; o da tasarım sistemi ve cila emeğiyle kapanabilen ince bir fark. Buna karşılık yerli kabuk, Windows ve web gelince ikinci bir arayüz kod tabanı demek ve cila emeği bölünür. Figma ve Linear, web arayüzüyle en iyi işçilikli profesyonel araçlar arasında sayılıyor; demek ki belirleyici olan çerçeve değil zanaat.
  - **Karar kapısı:** Faz 0'daki pencere kompozisyonu deneyi (§3.3) **gözle görülür hiçbir dikiş** bırakmamalı: yeniden boyutlandırmada titreme, odak kayması ya da katman hatası olmamalı. Bunu kusursuz yapamazsak Mac kabuğu SwiftUI + AppKit'e geçer. Rust çekirdek arayüzden bağımsız bir komut ve durum API'si sunduğu için bu geçişin maliyeti sınırlıdır.
- **Rust yerli UI çatıları (GPUI, Slint, egui, iced):** Çok hızlılar. Ama bileşen ekosistemi ve görsel cila açısından henüz profesyonel bir yaratıcı aracın ihtiyacını karşılamıyorlar; risk yüksek.
- **Flutter, Qt:** Olgunlar. Ama motorumuz, ekibimizin dili ve web'deki tekrar kullanımla daha zayıf bir uyumları var.

### 3.6 Durum yönetimi: arayüz motorun bir görünümüdür
- Belgenin tek sahibi Rust'taki belge çekirdeğidir. React tarafı belgeyi **kopyalamaz**; motorun yayımladığı tipli bir projeksiyona abone olur.
- Arayüzün kendi durumu (açık paneller, seçimler, sekmeler) ayrı ve hafif bir depoda tutulur.
- Her kullanıcı eylemi tipli bir komut olarak motora gider. Geri al ve yinele bu yüzden her yerde kendiliğinden çalışır.
- **A2.6'da kuruldu:** projeksiyon (`Projection`), komutlar (`Command`) ve pencere yerleşimi (`Layout`) `apps/desktop/src-tauri/src/bridge.rs`'te tanımlıdır; `packages/types/src/desktop.ts` onlardan üretilir ve `scripts/check.sh types` tazeliğini denetler ([ADR 0067](adr/0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)). Panel belgeyi kopyalamaz; kendi durumu seçili katmandır.
- **A7.1'de düzenleme:** açık belge operasyon günlüğünün bir dalıdır; panelin ve tuvalin her düzenlemesi tipli bir komut, kabuk onu kabul hattından geçen bir `set` kaydı olarak yazar; geri al ters kayıttır. Seçim projeksiyondadır. Her düzenlemeden sonra iki durumun bütün kareleri hash'lenir ve durum çubuğu kanıtı yazar ([ADR 0073](adr/0073-masaustunde-duzenleme-gunluk-ve-kanit.md)).

---

## 4. En iyi arayüz nasıl tasarlanır?

Teknoloji gerekli ama yeterli değil. Mükemmel arayüz bir süreç ve bir sistem işi.

### 4.1 Tasarım sistemi: "kendi ilacımızı içmek"

Ayrıntı ve kilitlenen kararlar: [`tasarim-sistemi.md`](tasarim-sistemi.md) (ADR 0023–0026).
- **Kendi tasarım sistemimiz:** Token'lar, bileşenler ve hareket. React Aria'nın davranışları üzerine kendi görsel dilimiz kurulur; hazır bir görsel kütüphane kullanılmaz.
- **Arayüz hareketi bizim hareket token'larımızla yapılır:** Apple hizalı yaylar ve ölçülmüş ev eğrileri (`docs/mimari.md` §3.2). Kullanıcı, ürünün kendisinde bizim hareket kalitemizi hisseder.
- **Renk doğruluğu için nötr çerçeve:** Panel renkleri nötr gri tonlardır. Renkli bir arayüz, kullanıcının filmdeki renkleri doğru değerlendirmesini bozar. Tuval arka planı seçilebilir: dama, siyah, beyaz, %18 gri.
- **Koyu ve açık tema:** Yaratıcı araçlarda koyu tema yaygın beklenti; açık tema da desteklenir.

### 4.2 Etkileşim ilkeleri
- **Gecikme bütçeleri:** Tuvalde girdiden görüntüye bir kare (16 ms). Panellerde 100 ms altı. Yapay zekâ işleri hiçbir zaman arayüzü kilitlemez; ilerleme gösterilir.
- **Klavye öncelikli:** Profesyonel kullanıcılar kısayolla çalışır. Komut paleti, tam kısayol haritası; After Effects kullanıcıları için isteğe bağlı tanıdık kısayol seti.
- **Kademeli açığa çıkarma:** Otomatik pilot kullanıcısı yalnızca gerekeni görür. Yönetmen koltuğu ve uzman modu katman katman açılır. Arayüz kullanıcıyı korkutmaz ama uzmanı da sınırlamaz.
- **Doğrudan manipülasyon:** Tuvalde tıklama, sürükleme, yerinde yazma. Yapay zekâya söylemek bir seçenektir, zorunluluk değil.
- **Her şey geri alınabilir;** her değişiklik sürüm ağacında görünür.

### 4.3 Süreç
1. **Kıdemli bir ürün tasarımcısı:** Profesyonel yaratıcı araç deneyimi olan biri. Bu rol ekipte kritik.
2. **Hissi gerçek kodla prototiple:** Zaman çizelgesinde ileri-geri sarma, tıkla-düzenle ve öneri dalı incelemesi gibi akışlarda his maketten değil gerçek prototipten anlaşılır. Bu akışlar erken aşamada kodla denenir.
3. **Kullanıcı testleri:** Motion designer'lar, pazarlamacılar ve kurucularla düzenli testler.
4. **Tasarım token'ları tek kaynaktan:** `packages/tokens/tokens.json`; paneller için TypeScript ve CSS, motor için Rust üretilir, elle kopyalanmaz ([ADR 0026](adr/0026-tasarim-tokenlari-tek-kaynak.md)).

---

## 5. Kod tabanı yapısı

Tek bir depo (monorepo). Kodda ürün adı değil, nötr kod adı **`atelier`** kullanılır; ürün adı değişse de kod değişmez (`docs/yol-haritasi.md` §0):

```
crates/                 Rust
  atelier-doc            belge modeli, şema, operasyon günlüğü, hash
  atelier-solver         zaman çözücü, kısıtlar
  atelier-motion         hareket kütüphanesi ve primitif sözleşmeleri (veri)
  atelier-eval           değerlendirici: belge + çözüm + kare → çözülmüş sahne
  atelier-render         render grafiği, wgpu, Vello entegrasyonu
  atelier-text           şekillendirme, yerleşim, glif render
  atelier-audio          analiz, miks, loudness
  atelier-media          video kodlama: renk hattı bizde, FFmpeg süreci sıkıştırır (ADR 0040, 0041); çözme kendi adımında
  atelier-perception     telemetri, linter'lar
  atelier-engine         yukarıdakileri birleştiren motor API'si
apps/
  desktop               Tauri 2 + React (paneller) + yerli yüzeyler
  web                   paylaşım, inceleme, hesap (React)
  site                  tanıtım sitesi: statik Next.js; ziyaretçiyi Mac uygulamasına ve web'e gönderir (ADR 0038)
services/
  api-brain             TypeScript: API, yapay zekâ beyni, Temporal akışları
  sync                  Rust: senkron sunucusu (atelier-doc'u kullanır)
  render-worker         Rust: başsız render işçisi (atelier-engine'i kullanır)
packages/
  ui                    tasarım sistemi (React)
  types                 Rust'tan üretilen TypeScript tipleri
directives/  evals/  references/  docs/  infra/ (Terraform)
```

- **Tek kaynak tipler:** Belge ve komut tipleri Rust'ta tanımlanır, TypeScript tipleri otomatik üretilir. Arayüz, beyin ve motor aynı sözleşmeyle konuşur.
- **Aynı crate, dört ev sahibi:** `atelier-doc` ve `atelier-engine` masaüstünde, senkron sunucusunda, render işçisinde ve ileride web'de (WASM) aynı kodla çalışır.

---

## 6. Açık konular

1. **Pencere kompozisyonu deneyi** (§3.3): Faz 0'ın ilk teknik işi. Sonucu Mac kabuğunun kararını verir (§3.5).
2. **Claude erişim yolu:** Doğrudan Claude API mi, Claude Platform on AWS mi? İki yolda da aynı model ve özellikler var. Karar faturalama ve kurumsal müşteri tercihlerine göre verilecek; kod tarafında fark yok.
3. **Render GPU sınıfı:** Maliyet ve performans ölçümüyle seçilecek; hedef, tipik bir 60 saniyelik 4K filmin kredi maliyeti.
4. **KVKK yurt dışı aktarım koşulları:** Frankfurt bölgesi için hukuki doğrulama.
