# 0080. API'nin yeri, kimlik veri modeli ve migrasyonlar: API `services/api-brain`'in içinde, ayrı bir giriş noktasıyla; kimlik tabloları WorkOS'un yansımasıdır, mezar taşlıdır ve satır düzeyinde güvenlikle okunur; şema düz SQL'dir, migrasyonlar sürümlü ve SHA-256 ile sabitlenir, küçük bir koşturucuyla uygulanır; testler gerçek Postgres'e karşı koşar

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`teknoloji-yigini.md`](../teknoloji-yigini.md) §1, §2, §5; [`veri-mimarisi.md`](../veri-mimarisi.md) §0, §4, §5, §6, §7, §8, §9; [`urun-akisi.md`](../urun-akisi.md) §7; [0009](0009-aws-bulut-yigini.md), [0010](0010-kredi-tabanli-fiyat.md), [0075](0075-arac-yuzeyi-ve-onbellek-duzeni.md), [0079](0079-kimlik-akisi-ve-belirtec-saklama.md); WorkOS belgeleri (olaylar, webhook'lar, Events API, organizasyonlar, üyelikler, roller; 2026-10-25'te okundu); `services/api-brain/migrations/`, `src/db/`, `src/identity/`, `src/api/`, `test/api/`

## Bağlam

Sistem kaydı Postgres'tir (üretimde Aurora, [0009](0009-aws-bulut-yigini.md)). Şemanın düz SQL ve sürümlü migrasyonlarla yazılacağı karara bağlı, ama araç seçilmemişti. Postgres'teki ilk tablolar kimliğin tablolarıdır: `organizations`, `users`, `memberships` (roller sahip, editör, yorumcu; `veri-mimarisi.md` §5). Kredi hesabı da (A8.5) organizasyona bağlı olacak. Bu adımda açık kalanlar şunlardı:

- API hangi serviste yaşayacak?
- Rollerin sahibi kim?
- WorkOS'taki değişiklik Postgres'e nasıl yansıyacak?
- Kayıt olan kişinin organizasyonunu kim yapacak?
- Ne saklanacak, ne saklanmayacak?
- Kiracı izolasyonu veritabanında nasıl zorlanacak (`veri-mimarisi.md` §0.7)?
- Testler hangi Postgres'e karşı koşacak, CI'a nasıl girecek?

## Değerlendirilen seçenekler

- **API'nin yeri:** (a) ayrı bir `services/api`: yeni bir paket ve kimliğin beyne servisler arasında taşınması; (b) `services/api-brain`'in içinde `src/api/` ve `src/identity/`, ayrı bir giriş noktasıyla. Belgeler zaten tek servis diyor (`teknoloji-yigini.md` §2 "API ve yapay zekâ beyni", §5 "api-brain: API, yapay zekâ beyni"). Beyin çağrıları kimliği aynı süreç içinde alır ve tek bir dağıtım birimi olur.
- **HTTP çatısı:** Fastify ya da Hono yeni bir bağımlılık olurdu. Node'un kendi `http` modülü beş yol için yetiyor.
- **Rollerin sahibi:** (a) bizim Postgres; ama SSO ve SCIM'in dizin grubunu role eşlemesi WorkOS'ta yapılır ve iki kaynak oluşur. (b) WorkOS'un üyelik rolleri, Postgres'te yansımasıyla.
- **Yansıma:** (a) yalnızca webhook; WorkOS geliştirme makinesine ulaşamaz. (b) üretimde webhook, geliştirmede ve geride kalınca Events API çekmesi. İkisinde de olay kimlikleri aynı, işleyici de aynı. WorkOS sırayı garanti etmiyor ve aynı olayı birden çok kez gönderebiliyor.
- **Kişinin organizasyonu:** AuthKit kayıtta organizasyon yapmıyor. WorkOS'un belgelediği yol şu: belirteçte `org_id` yoksa organizasyonu ve üyeliği API ile yap, sonra o organizasyonla yenile. WorkOS organizasyon yaratmayı idempotency anahtarıyla tekilleştirmiyor.
- **Ne saklanır:** belirteçler sunucuda saklanabilirdi. Saklanmıyor; yalnızca WorkOS oturum kimliği, kullanıcı, organizasyon, son görülme zamanı ve bitiş tutuluyor.
- **Migrasyon aracı:** node-pg-migrate, Graphile Migrate, dbmate ya da sqitch; her biri yeni bir bağımlılık ya da araç. Öbür yol yaklaşık 80 satırlık kendi koşturucumuz.
- **Sürücü:** `pg` 8.23.1 (MIT, altı bağımlılık) ya da `postgres` 3.4.9 (Unlicense, sıfır bağımlılık).
- **Testlerin Postgres'i:**
  - PGlite: WASM'da tek kullanıcılı Postgres; roller ve RLS üretimdekinden farklı davranır.
  - Docker: kurulu ama çalışmıyor.
  - Yerel geçici küme: Homebrew'daki `postgresql@17` 17.11 ile kurulur. CI'da `postgres:17.11` servis konteyneri (özetiyle sabit) eşlik eder.

## Karar

1. **API, `services/api-brain`'in içindedir.** `src/api/` sunucuyu, yapılandırmayı, hataları ve günlüğü tutar; `src/identity/` WorkOS istemcisini, yansımayı, hazırlamayı, oturumları ve belirteç doğrulamayı. Giriş noktası `scripts/serve.ts`'tir: önce migrasyonları uygular, sonra dinler (geliştirmede port 3400). HTTP sunucusu Node'un `http` modülüdür. Yollar şunlardır: `GET /me`, `POST /auth/logout`, `POST /webhooks/workos`, `GET /auth/sign-in`, `GET /auth/sign-up` ve `GET /auth/callback` ([0079](0079-kimlik-akisi-ve-belirtec-saklama.md)). Beynin modülleri (WASM çekirdeği, kum havuzu) API'nin yollarından içe aktarılmaz.

2. **Veri modeli** (`migrations/0001_identity.sql`):
   - **`organizations`, `users`, `memberships`:** WorkOS'un yansımasıdır. Her satır kendi kimliğini (UUID) ve `workos_id`'sini taşır.
   - **`workos_updated_at`:** her satırda tutulur; daha eski bir nesne satırı değiştirmez.
   - **Roller:** WorkOS ortamında tanımlı slug'lardır: `owner`, `editor`, `commenter`. Varsayılan rol `editor`'dür. Bizim olmayan bir slug (WorkOS'un silinemeyen `member`'ı gibi) olayı reddeder; olay uygulanmış sayılmaz ve WorkOS onu yeniden gönderir. Tanımsız rol böylece görünür kalır.
   - **Üyelik:** bir kişi ile bir organizasyon arasında aynı anda tek bir canlı üyelik olabilir.
   - **`sessions`:** oturumun WorkOS kimliğini, kullanıcıyı, organizasyonu, son görülme zamanını (dakikada bir güncellenir) ve bitişi tutar; belirteç tutmaz.
   - **`workos_events`:** uygulanmış her olayın kimliğini, türünü, nesnesini ve zamanını tutar. Yükü tutmaz, çünkü yük kişisel veri taşır.
   - **Kişisel veri:** API günlüğüne girmez.
   - **Kredi:** kredi hesabı (`credit_accounts`, A8.5) organizasyon başına birdir ve `organizations.id`'ye bağlanır. Bu adımda açılmadı.

3. **Silme bir mezar taşıdır.** WorkOS'ta silinen bir kimlik geri gelmez. Satır `deleted_at` ile kalır ve kişisel verisi temizlenir: kullanıcının e-postası ve adları, organizasyonun adı. Silinen kullanıcının üyelikleri biter ve oturumları kapanır. Geç gelen bir olay ne satırı diriltir ne de veriyi geri getirir.

4. **Yansıma.**
   - Her olay, kaydıyla birlikte tek işlemde ve bir kez uygulanır. Hata olursa işlem geri alınır ve WorkOS olayı yeniden gönderir.
   - Kullanıcısını ya da organizasyonunu henüz görmediğimiz bir üyelik, eksik nesneleri önce WorkOS'tan çeker. WorkOS'ta 404 dönen nesne silinmiştir ve mezar taşı olarak yazılır.
   - Webhook, imzası 300 saniyeden eski değilse ve gövdeye bağlıysa kabul edilir. 300 saniye, WorkOS SDK'larının varsayılanıdır.
   - Geliştirmede `scripts/events.ts`, son uygulanan olaydan sonrasını Events API'den çeker. Üretimde webhook adresi A8.1 ile bağlanır.
   - Bir belirteç, yansımanın bilmediği bir organizasyonu adlandırırsa yansıma o kişi için bir kez WorkOS'tan güncellenir.

5. **Kişinin kendi organizasyonu.** Davetsiz kayıt olan her kişiye bir organizasyon yapılır ve kişi onun sahibi olur. Bu, aşağıdaki üç yoldan hangisi önce gelirse onunla bir kez yapılır:
   - `user.created` olayı,
   - web geri çağrısı,
   - ilk `GET /me`.

   Tekillik iki katmanda sağlanır. Bu servisin kendi denemeleri kişi başına bir danışman kilitle sıraya girer. Süreçler arası ikinci deneme ise ilk denemenin organizasyonunu WorkOS'un `external_id`'si (`personal-<WorkOS kullanıcı kimliği>`) ile bulur ve yeni bir tane yaratmaz. Organizasyonun adı kişinin adıdır, ad yoksa e-postasıdır; kişi onu WorkOS'ta değiştirebilir. WorkOS'ta etkin bir üyeliği olan kişiye organizasyon yapılmaz. Daveti henüz kabul etmemiş kişi (üyeliği `pending`) kendi organizasyonunu alır: daveti kabul edene kadar da çalışabilir, kabul edince ikisinin de üyesidir.

6. **Satır düzeyinde güvenlik.**
   - `atelier_app` girişsiz bir roldür.
   - Kimliği bilinen bir isteğin okumaları tek bir işlemde `set local role atelier_app` ve `app.user_id` ile koşar.
   - Politikalar şunlardır:
     - kişi yalnızca etkin üyesi olduğu organizasyonları görür;
     - o organizasyonlardaki üyelikleri görür;
     - kendini ve takım arkadaşlarını görür;
     - yalnızca kendi oturumlarını görür, onları yalnızca bitirebilir (`ended_at`);
     - olay günlüğünü hiç göremez.
   - Yazma yetkisi yalnızca `sessions.ended_at` içindir.
   - Üyelik politikasının kendini sormaması için güvenlik tanımlı bir fonksiyon kullanılır (`member_organizations()`).
   - Sistemin yazmaları (yansıma, hazırlama, oturum kaydı) tablonun sahibiyle koşar.

7. **Migrasyonlar.**
   - Dosyalar `migrations/NNNN_ad.sql` biçimindedir; numaralar boşluksuzdur ve ad küçük harflidir.
   - Koşturucu (`src/db/migrate.ts`) bekleyen bütün dosyaları tek işlemde ve dosya başına bir kayıtla uygular: ya hepsi girer ya hiçbiri.
   - `schema_migrations` her dosyanın SHA-256'sını tutar. Uygulandıktan sonra değişen ya da kaybolan bir dosya bütün sonraki koşuları durdurur. Değişiklik yeni bir dosyadır.
   - Eşzamanlı koşturucular danışman kilitle sıraya girer.
   - Küme çapındaki rol yarışa dayanıklı yaratılır: aynı anda migrasyon koşan iki veritabanından kaybeden, rolü yapılmış bulur.
   - Şemanın tek sahibi bu klasördür. A8.3'ün senkron sunucusu kendi tablolarını da buraya ekler: tek sıra, tek koşturucu.

8. **Sürücü:** `postgres` 3.4.9 (kurucu onayı, 2026-10-25). Unlicense; sıfır bağımlılık; etiketli şablonlarla parametreli sorgular; çok ifadeli SQL için `unsafe`.

9. **Testler gerçek Postgres'e karşı koşar** (`test/api/`, `pnpm --filter @atelier/api-brain test:api`).
   - `ATELIER_TEST_DATABASE_URL` verilmişse o kullanılır; CI'da bu, `postgres:17.11` servis konteyneridir.
   - Verilmemişse testlerin genel kurulumu geçici bir klasörde kendi kümesini açar: `initdb`, güven kipi, `127.0.0.1` ve boş bir port, `fsync` kapalı. Testler bitince küme silinir; makinede çalışan bir Postgres'e dokunulmaz.
   - Her test dosyası taze ve migrasyonu yapılmış bir veritabanı alır.
   - WorkOS sahtedir: gerçek bir HTTP sunucusu, WorkOS'un belgelediği tellerle (RS256 JWKS, PKCE S256, dönen yenileme belirteci, olaylar, Events API).
   - `scripts/check.sh api` yeni hedeftir, `all`'a girer. CI'a yeni `api` işi eklendi.
   - `ts` hedefi ağsız birim testlerini koşmayı sürdürür.

Belirleyici gerekçe: belgeler API ile beyni tek serviste toplar ve kimlik beynin köken kaydına aynı süreçte girer. WorkOS kimliğin ve rollerin sahibidir; Postgres yansımayı tutar, böylece her tablo bir kişiye ve bir organizasyona bağlanabilir ve izolasyonu veritabanı zorlar. Düz SQL, küçük bir koşturucu ve sıfır bağımlılıklı bir sürücü, şemayı taşınabilir tutar ve ([0009](0009-aws-bulut-yigini.md)) aracın varsayılanlarına teslim etmez.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Postgres 17.11, 2026-10-25):
  - 15 API testi geçici kümede 0,94 sn'de geçiyor (`initdb` dahil, üç koşuda 0,94–0,95 sn): uçtan uca akış, gizli değer taraması, rotaların retleri, webhook imzası, web girişi, sırasız, yinelenen ve silinen olaylar, uygulanamayan olayın iz bırakmaması, çekme, dört eşzamanlı hazırlamadan tek organizasyon, satır düzeyinde güvenlik, migrasyonların sabitlenmesi ve geri alınması.
  - 28 birim testi geçiyor; 7'si yeni (belirteç doğrulama, anahtarların tek yüklemesi ve yeniden denenmesi, webhook imzası, günlüğün sansürü, aktörün dilbilgisi).
  - İlk koşu bir yarış buldu: beş test dosyası küme çapındaki rolü aynı anda yaratmaya çalıştı ve hatadan sonra açık kalan bağlantılar süreci asılı bıraktı. Rol yaratma yarışa dayanıklı yapıldı, bağlantılar hata durumunda kapanıyor ve koşucuya `--test-force-exit` eklendi.
- **Kazanç:**
  - Her gelecek tablo (projeler, kredi hesabı, belgeler) `organizations.id` ve `users.id`'ye bağlanır ve aynı RLS kalıbını kullanır.
  - Yansıma sırasız ve yinelenen teslimata dayanıklı.
  - Şemada sır yok.
  - Migrasyon aracı ya da HTTP çatısı bağımlılığı yok.
- **Bedel:**
  - Tablo sahibinin bağlantısı RLS'yi atlar; sistem yolunun yazmaları dikkat ister. A8.1'de veritabanı rolleri ayrılmalı: migrasyonların sahibi ile uygulamanın bağlantısı farklı olmalı ve uygulama bağlantısı istek yolunda `atelier_app`'e geçmeli.
  - Yansımanın sırasız teslimat mantığı (eksik nesneyi çekmek, mezar taşı) birkaç WorkOS çağrısı ekler.
  - Events API çekmesinin imleci son uygulanan olaydır; webhook'larla karışık bir üretim uzlaştırması için yeterli değildir (A8.1).
  - Kişisel organizasyonun adı kişinin adıdır ve WorkOS'ta değiştirilebilir.
- **Yeniden açma koşulu:**
  - API ile beynin ölçek profilleri ayrışırsa (uzun model akışları ile kısa istekler) ya da beynin bağımlılıkları API'nin soğuk açılışını ölçülebilir biçimde yavaşlatırsa, API ayrı bir servise geçer.
  - Migrasyon sayısı ya da karmaşıklığı tek işlemi zorlarsa (uzun süren bir veri migrasyonu), koşturucu dosya başına işleme geçer.
  - WorkOS üretimde olay sırası ya da tekrar konusunda belgelediğinden farklı davranırsa, yansıma kuralları ölçümle yeniden yazılır.
