# Veri Mimarisi (v0.2)

> **v0.2:** Bulut kararı netleşti: AWS üzerinde Aurora PostgreSQL, S3 + CloudFront, WorkOS, Stripe (`docs/teknoloji-yigini.md`).

> Masaüstündeki proje dosyasından buluttaki sistem kaydına, belge günlüğünden kredi defterine kadar bütün veri yapıları.
> İlgili: `docs/cekirdek-mimari.md` §12 (belge altyapısı kararı), `docs/render-mimarisi.md` (önbellek anahtarları), `docs/urun-akisi.md` §12 (kredi akışı).

---

## 0. Yedi ilke

1. **Tek doğruluk kaynağı.** Her bilginin tek bir sahibi vardır. Belgenin sahibi operasyon günlüğü, varlığın sahibi içerik hash'i, bakiyenin sahibi kredi defteridir.
2. **Olay kaynaklı belge.** Belge, kendisine uygulanan tipli operasyonların sırasıdır. Her durum bu sıradan yeniden oynatılarak elde edilebilir.
3. **İçerik adresli varlıklar.** Bir dosya, içeriğinin hash'iyle (BLAKE3) adreslenir. Aynı dosya iki kez saklanmaz; bir dosyanın değişmediği kanıtlanabilir.
4. **Değişmez sürümler.** Marka kiti, direktif, primitive ve fiyat tablosu sürümleri asla güncellenmez; yeni sürüm açılır. Her çıktı, kullandığı sürümlere kimlikle bağlıdır.
5. **Tam izlenebilirlik.** Her render ve her yapay zekâ adımı için "bu neyle, hangi sürümlerle, hangi tohumla üretildi?" sorusunun cevabı vardır.
6. **Yerel öncelikli masaüstü.** Proje, bulut olmadan da açılır, düzenlenir ve render edilir. Bulut bir senkron ve hesaplama ortağıdır.
7. **Kiracı izolasyonu.** Her satır bir organizasyona aittir; erişim veritabanı seviyesinde zorlanır.

---

## 1. Genel görünüm

```
 MASAÜSTÜ                                   BULUT
 ┌──────────────────────────┐      ┌──────────────────────────────────────────┐
 │ Proje paketi .aurmotion  │      │ Postgres: sistem kaydı                   │
 │  ├ project.sqlite        │◀────▶│  (organizasyon, proje, belge günlüğü,     │
 │  │  op günlüğü, anlık    │ senk │   sürümler, işler, krediler, öğrenme)     │
 │  │  görüntüler, indeks   │      │  + pgvector (benzerlik)                   │
 │  ├ assets/ (BLAKE3)      │◀────▶│ Nesne deposu (S3 uyumlu): varlıklar,      │
 │  └ cache/ (silinebilir)  │      │   render çıktıları, anlık görüntüler      │
 └──────────────────────────┘      │ Temporal: üretim ve render iş akışları    │
                                   │ Redis/Valkey: varlık, kilit, hız sınırı   │
                                   │ Olay deposu: telemetri, tercih (ölçeklenince ayrı) │
                                   └──────────────────────────────────────────┘
```

---

## 2. Masaüstü: proje paketi

Proje, macOS'ta tek dosya gibi görünen bir **paket klasördür**: `Lansman Filmi.aurmotion`

| İçerik | Ne | Neden |
|---|---|---|
| `project.sqlite` | Operasyon günlüğü (her kayıt ulaştığı durum hash'iyle), anlık görüntüler, adlandırılmış sürümler, geri al geçmişi, dallar | SQLite, uygulama dosya formatı olarak kanıtlanmış: işlemsel, tek dosya, çökmeye dayanıklı (WAL modu). Biçim ve ayarlar [ADR 0090](adr/0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md) |
| `assets/ab/cd/<hash>` | Projenin varlıkları (görseller, videolar, fontlar, sesler), içerik hash'iyle | Tekilleştirme, bütünlük doğrulaması, buluta yalnızca eksik olanın yüklenmesi |
| `cache/` | Kare hash'leri (motorun derlemesi ve render kaydıyla anahtarlı); ileride render ve düğüm önbelleği | Her an silinebilir; yeniden üretilebilir |
| `manifest.json` | Paket biçimi, belgenin şeması, son yazan motor; marka kiti sürümü marka kitiyle gelir | Açılışta uyumluluk kontrolü, SQLite'a dokunmadan |

- **Çevrimdışı:** Bütün düzenlemeler yerel günlüğe yazılır ve bağlantı gelince buluta gönderilir.
- **Taşınabilirlik:** Paket kopyalanabilir, arşivlenebilir, e-postayla gönderilebilir. Eksik varlıklar buluttan hash ile çekilir.
- **Kurtarma:** Günlük yalnızca eklenir; bir çökmeden sonra son tutarlı duruma dönülür. Her kabul edilen kayıt tek işlemde yazılır; açılış en yakın anlık görüntüden yeniden oynatır ve durum hash'ini günlüğünkiyle denetler. Testi: yazan süreç öldürülür, WAL kesilir, her açılış günlüğün bir önekinde ve doğru hash'te (A7.2, [ADR 0090](adr/0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md)).

---

## 3. Belge günlüğü

Belgenin kendisi bir operasyon dizisidir. Karar ve gerekçesi `docs/cekirdek-mimari.md` §12'de: şemadan habersiz genel CRDT'ler yerine şemaya bağlı, kendi tipli günlüğümüz.

### 3.1 Bir operasyonun anatomisi

| Alan | Anlamı |
|---|---|
| `op_id` | İstemcide üretilen benzersiz kimlik. Aynı operasyonun iki kez uygulanmasını engeller (idempotency) |
| `document_id`, `branch_id` | Hangi belge, hangi dal (ana dal, öneri dalı, varyant) |
| `seq` | Sunucunun verdiği sıra numarası (çevrimiçiyken sıralamanın tek otoritesi) |
| `parent_seq` | İstemcinin operasyonu üretirken gördüğü son durum |
| `actor` | Kim: kullanıcı, yapay zekâ ajanı (rol ve direktif sürümüyle) ya da sistem |
| `hlc` | Hibrit mantıksal saat: çevrimdışı operasyonların sıralanması için |
| `type`, `payload` | Tipli operasyon (ör. `set_property`, `insert_node`, `move_node`, `set_constraint`) ve şema sürümü |

### 3.2 Birleşme kuralları
- **Özellik düzeyinde son yazan kazanır:** İki kişi aynı özelliği değiştirirse sunucu sırasında sonuncusu geçerli olur. Farklı özellikler hiçbir zaman çakışmaz.
- **Sıralı çocuklar:** Katman sırası kesirli indekslerle tutulur; araya ekleme diğer elemanları yeniden numaralandırmaz.
- **Doğrulama:** Her operasyon uygulanmadan önce şemaya ve zaman çözücüye karşı doğrulanır. Döngüsel bir kısıt ya da kırık bir referans üreten operasyon reddedilir ve istemciye gerekçesiyle döner.
- **Çevrimdışı dönüş:** Bekleyen operasyonlar sunucunun son durumunun üstüne yeniden uygulanır (rebase). Reddedilenler kullanıcıya gösterilir.

### 3.3 Dallar, sürümler, hash
- **Dallar:** Ana dal, yapay zekâ öneri dalları, kullanıcı dalları ve varyasyon dalları (en-boy, dil). Öneri dalı kabul edilince operasyonları ana dala aktarılır.
- **Adlandırılmış sürümler:** "Müşteriye gönderilen", "onaylanan" gibi işaretler; bir `seq` değerine ve bir **durum hash'ine** bağlıdır.
- **Durum hash'i:** Belgenin kanonik kodlamasının BLAKE3 hash'i. Hash raporunun ve önbellek anahtarlarının temeli.
- **Anlık görüntüler:** Her N operasyonda bir alınır ve nesne deposunda saklanır. Belge açılışı en yakın anlık görüntüden itibaren yeniden oynatmayla hızlanır.

---

## 4. Bulut: teknoloji seçimleri

| Bileşen | Seçim | Gerekçe |
|---|---|---|
| **Sistem kaydı** | **Postgres** | İlişkisel bütünlük, işlemler, satır düzeyinde güvenlik (RLS), JSON, tam metin arama, pgvector; olgun ekosistem |
| **Yönetilen Postgres** | **Amazon Aurora PostgreSQL** (AWS, `eu-central-1`) | Render çiftliği, senkron sunucusu ve yapay zekâ servisleriyle aynı bulutta ve aynı özel ağda. Hızlı yük devri, zamana noktasal geri dönüş, dakikalar içinde klon. Supabase değerlendirildi ve seçilmedi; gerekçe `docs/teknoloji-yigini.md` §1. Şema düz SQL ve sürümlü migrasyonlarla yazılır, taşınabilir kalır |
| **Nesne deposu** | S3, içerik adresli anahtarlar; teslim CloudFront ile | Render çiftliğinin yanında. Varlıklar, render çıktıları, anlık görüntüler; imzalı URL'lerle erişim; yaşam döngüsü kuralları. Video teslimindeki çıkış ücreti büyürse teslim katmanı Cloudflare R2'ye taşınabilir |
| **İş akışı motoru** | **Temporal** | Üretim akışı (B1–B7), render ve emsal alımı çok adımlı ve uzun süren işler: yeniden denemeler, zaman aşımları, insan onayı beklemeleri (animatik kapısı), iptaller ve tam gözlemlenebilirlik. Bir işin yarıda kalıp sessizce kaybolmaması için bu seviye gerekli |
| **Geçici durum** | ElastiCache (Valkey) | Canlı varlık (kim çevrimiçi), kısa kilitler, hız sınırları |
| **Kimlik** | WorkOS | B2B: ekipler, kurumsal SSO, SCIM, MFA. Kullanıcı ve organizasyon kimlikleri Postgres'e yansıtılır |
| **Ödeme** | Stripe | Yalnızca ödeme olayları; **kredi defterinin sahibi bizim veritabanımız** (§6) |
| **Benzerlik araması** | pgvector | Portföy benzerliği (`MRK-06`), emsal geri getirme, "beğendiğin video"ya en yakın emsaller |
| **Olay ve analitik deposu** | Başlangıçta bölümlenmiş Postgres tabloları; hacim büyüyünce sütunlu bir analitik veritabanı (ör. ClickHouse) | Telemetri, kullanım ölçümü, tercih olayları |
| **Gözlemlenebilirlik** | OpenTelemetry | Beyin, iş akışları ve render çiftliği boyunca uçtan uca izler |

---

## 5. Ana varlıklar

| Varlık | Açıklama | Önemli alanlar |
|---|---|---|
| `organizations`, `users`, `memberships` | Ekip ve roller | rol (sahip, editör, yorumcu) |
| `brand_kits`, `brand_kit_versions` | Marka kiti ve değişmez sürümleri | token'lar, fontlar, logolar, **hareket kimliği**, ses kimliği, proje kuralları |
| `projects` | Film projeleri | format, tür, platform, marka kiti sürümü |
| `documents`, `document_ops`, `document_snapshots`, `document_branches`, `document_versions` | Belge günlüğü (§3) | |
| `assets`, `asset_links` | İçerik adresli varlıklar ve projelere bağlantıları | `hash` (birincil anahtar), tür, boyut, renk etiketi, **lisans kaydı**, köken (yükleme, URL, üretim) |
| `references`, `techniques` | Emsal kütüphanesi ve teknik kataloğu | Kaynağı repodaki `references/` klasörü; `catalog.json` içe aktarılır |
| `primitives`, `primitive_versions` | İmzalı hareket primitifleri | imzalayan, durum, parametre aralıkları, Lottie-güvenli bayrağı, motif rolü |
| `directives`, `directive_versions` | Ajan direktifleri | katman, rol, eval sonucu |
| `jobs`, `job_steps` | Üretim ve render işleri | Temporal iş akışı kimliği, durum, kredi rezervi |
| `renders`, `render_outputs` | Render kayıtları ve teslim edilen dosyalar | profil, **provenance** (§5.1), kare hash'leri, kalite kapısı sonuçları |
| `critiques`, `comparisons` | Eleştirmen bulguları ve ikili karşılaştırmalar | eleştirmen rolü ve sürümü, sıra değiştirildi mi, kazanan |
| `comments` | Zamana ve konuma bağlı yorumlar | belge sürümü, zaman, eleman kimliği |
| `credit_accounts`, `credit_entries`, `usage_events`, `price_books` | Kredi defteri ve ölçüm (§6) | |
| `eval_sets`, `eval_runs` | Altın set ve değerlendirmeler | direktif/model sürümü, sonuçlar |

**Kimlik (A8.2, [ADR 0080](adr/0080-api-yeri-kimlik-veri-modeli-ve-migrasyonlar.md)):**
- `organizations`, `users` ve `memberships` WorkOS'un yansımasıdır. Kimliğin ve rollerin sahibi WorkOS'tur. Rol slug'ları `owner`, `editor` ve `commenter`'dır; varsayılan rol `editor`'dür.
- Yanlarında iki tablo daha var:
  - `sessions`: oturumun WorkOS kimliği ve bitişi; belirteç tutmaz.
  - `workos_events`: uygulanmış olayların kimliği; yükü tutmaz.
- Silinen nesne mezar taşı olarak kalır ve kişisel verisi silinir.
- Okumalar satır düzeyinde güvenlikle, `atelier_app` rolüyle yapılır.
- Davetsiz kayıt olan kişiye bir organizasyon yapılır ve kişi onun sahibidir.
- Kredi hesabı (`credit_accounts`, A8.5) organizasyon başına birdir.
- Şema `services/api-brain/migrations/` altındaki düz SQL dosyalarındadır.

### 5.1 Provenance: bir render neyle üretildi?
Her `renders` kaydı şunları taşır:
- belge durum hash'i ve `seq`
- motor sürümü ve render arka ucu
- marka kiti, primitive ve direktif sürüm kimlikleri
- varlık ve font hash'leri
- tohumlar
- profil
- yapay zekâ adımları için: model kimliği, effort ve token kullanımı
- yapay zekânın yazdığı **film betiği** ve ürettiği operasyon `batch`'inin kimliği: betik geçicidir ama köken olarak saklanır ve yeniden oynatılabilir ([ADR 0051](adr/0051-film-yazim-sdk.md))
- film başına yazılan kodlu primitiflerin kaynak ve derlenmiş hash'leri (`compiled`); bunlar derlemeye gömülü değildir, projeyle ya da marka paketiyle taşınır ([ADR 0052](adr/0052-kodlu-primitif-ciktilari.md))
- iddialar: hangi proje kuralları bu render'da koştu ve geçti

Bu kayıtla her çıktı yeniden üretilebilir ya da "neden böyle çıktı?" sorusu cevaplanabilir.

---

## 6. Kredi defteri ve ölçüm

Fiyatlandırma video başına krediyle yapılacak. Kredinin karşılığı ilerleyen günlerde gerçek maliyetten hesaplanacak; bu yüzden ölçüm ilk günden eksiksiz olmalı.

### 6.1 Çift girişli defter
- **Değişmez kayıtlar:** `credit_entries` tablosuna yalnızca ekleme yapılır; hiçbir kayıt güncellenmez ya da silinmez. Bakiye kayıtların toplamıdır (performans için ayrıca önbelleklenir ve kayıtlarla uzlaştırılır).
- **Kayıt türleri:** `grant` (deneme ve hediye), `purchase`, `reserve` (rezerv), `capture` (kesinleşme), `release` (kullanılmayan rezervin iadesi), `refund` (başarısız iş), `adjustment` (yalnızca denetim kaydıyla).
- **Rezerv akışı:** Pahalı bir adım onaylanınca tahmini tutar rezerve edilir. İş bitince gerçek tutar kesinleşir, fazlası serbest bırakılır.
- **Tutarlılık:**
  - Her kayıt bir idempotency anahtarı taşır; aynı işlem iki kez yazılamaz.
  - Bakiye kontrolü ve rezerv aynı veritabanı işleminde, hesap satırı kilitlenerek yapılır. Bakiye hiçbir zaman eksiye düşmez.
- **Birim:** Tam sayı (ör. mili-kredi). Ondalık yuvarlama hatası olmaz.

### 6.2 Ölçüm
Her iş adımı `usage_events` üretir. Ölçülen kalemler:
- Model başına girdi, çıktı ve önbellek token'ları
- Profil başına GPU-saniye
- Depolama (GB-saat) ve dışa veri aktarımı (GB)

Her olay, o anki birim maliyetin bir kopyasını taşır. Böylece **"bu film bize kaça mal oldu?"** sorusu kalem kalem cevaplanır; kredi fiyatı bu veriden türetilir.

### 6.3 Fiyat tabloları
`price_books`, ölçüm kalemlerini krediye çeviren **sürümlü** tablolardır. Fiyat değiştiğinde yeni sürüm açılır; eski işler eski sürümle faturalanmış olarak kalır.

---

## 7. Öğrenme verisi ve gizlilik

- **Tercih olayları:** İkili karşılaştırmalar, kabul ya da reddedilen yamalar, doğrudan düzenlemeler, his kaydırıcısı kullanımları, eleştirmen bulguları. Hepsi yalnızca eklenen, şema sürümlü olaylardır.
- **Açık rıza:** Müşteri içeriği, kendi küçük modellerimizi (estetik / ödül modeli) eğitmek için **yalnızca organizasyon açıkça izin verdiyse** kullanılır. Varsayılan kapalıdır. Kullanılan veri anonimleştirilir.
- **Model sağlayıcısı:** Claude API'ye giden içerik için Anthropic'in veri saklama koşulları geçerlidir. Kurumsal müşteriler için sıfır saklama (ZDR) seçenekleri değerlendirilmeli. Not: bazı modeller (ör. Claude Fable 5.1) ZDR altında kullanılamıyor ve 30 günlük saklama gerektiriyor; premium katmanda bu model kullanılacaksa sözleşmelere yansıtılmalı.
- **Uyum:** KVKK ve GDPR. Veri işleme sözleşmesi, dışa aktarma ve silme talepleri (silme, nesne deposundaki varlıkları ve türev önbellekleri de kapsar), saklama süreleri, ileride AB veri yerleşimi seçeneği.
- **Güvenlik:**
  - Erişim: Organizasyon bazında satır düzeyinde güvenlik; nesne deposuna yalnızca imzalı ve süreli URL'ler.
  - Şifreleme ve gizli anahtarlar: Durağan veride şifreleme; gizli anahtarlar ayrı bir kasada.
  - Denetim: Hassas işlemler için denetim günlüğü.
- **Yedekleme:** Postgres için zamana noktasal geri dönüş; nesne deposunda sürümleme; masaüstü projeleri için isteğe bağlı bulut senkronu aynı zamanda yedektir.

---

## 8. Şema taslağı (çekirdek tablolar)

Tam şema migrasyonlarla yazılacak. Burada yalnızca belge günlüğü ve kredi defterinin iskeleti var.

```sql
-- Belge günlüğü
create table document_ops (
  document_id   uuid        not null references documents(id),
  branch_id     uuid        not null references document_branches(id),
  seq           bigint      not null,              -- sunucunun verdiği sıra
  op_id         uuid        not null unique,       -- istemci kimliği (idempotency)
  parent_seq    bigint      not null,
  actor_kind    text        not null check (actor_kind in ('user','agent','system')),
  actor_id      text        not null,              -- kullanıcı kimliği ya da "rol@direktif_sürümü"
  hlc           bigint      not null,
  op_type       text        not null,
  schema_ver    int         not null,
  payload       jsonb       not null,
  created_at    timestamptz not null default now(),
  primary key (document_id, branch_id, seq)
);

create table document_versions (
  id            uuid primary key,
  document_id   uuid        not null references documents(id),
  branch_id     uuid        not null,
  seq           bigint      not null,
  state_hash    bytea       not null,              -- BLAKE3, kanonik kodlama
  label         text,                              -- "onaylandı", "müşteriye gönderildi"
  created_by    uuid,
  created_at    timestamptz not null default now()
);

-- Kredi defteri
create table credit_entries (
  id              bigint generated always as identity primary key,
  account_id      uuid        not null references credit_accounts(id),
  kind            text        not null check (kind in
                    ('grant','purchase','reserve','capture','release','refund','adjustment')),
  amount_milli    bigint      not null,            -- işaretli; tam sayı
  job_id          uuid        references jobs(id),
  idempotency_key text        not null unique,
  note            text,
  created_at      timestamptz not null default now()
);

create table usage_events (
  id              bigint generated always as identity primary key,
  job_id          uuid        not null references jobs(id),
  step            text        not null,
  meter           text        not null,            -- 'tokens_in:claude-opus-5-5', 'gpu_s:final' ...
  quantity        numeric     not null,
  unit_cost_usd   numeric     not null,            -- olay anındaki birim maliyetin kopyası
  created_at      timestamptz not null default now()
);
```

---

## 9. Aşamalama

| Aşama | İçerik |
|---|---|
| **D0** | Proje paketi (SQLite + içerik adresli varlıklar), tipli operasyon günlüğü, durum hash'i, yerel sürüm ağacı. Masaüstünde A7.2 ([ADR 0090](adr/0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md)) |
| **D1** | Bulut sistem kaydı (Postgres), varlık senkronu, nesne deposu, kimlik doğrulama ve organizasyonlar, kredi defteri ve ölçüm, Temporal iş akışları |
| **D2** | Öneri dalları ve yorumlar senkronu, pgvector benzerlik, tercih olayları, eval altyapısı |
| **D3** | Canlı çok kullanıcılı düzenleme, analitik deposu ayrımı, veri yerleşimi seçenekleri |
