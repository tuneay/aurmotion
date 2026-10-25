# 0079. Kimlik akışı ve belirteç saklama: masaüstü AuthKit'in sayfasını sistem tarayıcısında PKCE ile açar, cevabı loopback'te bekler, kodu doğrudan WorkOS'a götürür; yenileme belirteci yalnızca anahtar zincirinde, erişim belirteci bellekte; API her isteğin belirtecini JWKS ile kendisi doğrular ve çıkışta oturumu bitirir; web AuthKit'in barındırılan sayfalarıyla

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`teknoloji-yigini.md`](../teknoloji-yigini.md) §2, [`veri-mimarisi.md`](../veri-mimarisi.md) §4–§5, [`urun-akisi.md`](../urun-akisi.md) §1, §7, [`tasarim-sistemi.md`](../tasarim-sistemi.md) §14.1; [0009](0009-aws-bulut-yigini.md), [0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md), [0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md), [0080](0080-api-yeri-kimlik-veri-modeli-ve-migrasyonlar.md); WorkOS belgeleri (AuthKit yetki adresi, kod ve yenileme, oturum belirteçleri, yönlendirme adresleri, oturum iptali; 2026-10-25'te okundu); `apps/desktop/src-tauri/src/account.rs` ve `account/`, `services/api-brain/src/identity/`, `services/api-brain/src/api/`

## Bağlam

Kimlik sağlayıcı WorkOS AuthKit'tir ([0009](0009-aws-bulut-yigini.md)). Ürün üyelikle satılacak: kişi masaüstünden de web'den de kayıt olup girebilmeli. Masaüstü uygulaması kamuya açık bir istemcidir: içine gizli anahtar konamaz. Açık olanlar şunlardı: tarayıcının cevabının uygulamaya nasıl döneceği, kodu kimin belirtece çevireceği, belirteçlerin nerede duracağı, çıkışın neyi bitireceği, API'nin bir isteğin kimden geldiğini nasıl bileceği, çevrimdışı ne olacağı. Web uygulaması (`apps/web`) A9'da açılacak; o zamana kadar web kaydı ve girişi için kendi sayfamız yok.

## Değerlendirilen seçenekler

**Cevabın dönüşü:**

- **Özel URL şeması** (`aurmotion://callback`). Paketlenmiş ve LaunchServices'e kaydedilmiş bir uygulama ister. `cargo run` ile çalışmaz, çünkü paket kapalı (`bundle.active: false`). Tauri'nin deep-link eklentisi yeni bir bağımlılık olurdu. Ayrıca başka bir uygulama aynı şemayı kaydedebilir.
- **Loopback** (`http://127.0.0.1:<port>/callback`, RFC 8252 §7.3). Paket gerektirmez. WorkOS bunu üretimde de kabul ediyor: HTTPS zorunluluğunun tek istisnası yerel istemciler için `http://127.0.0.1`. Loopback adreslerinde port joker karakteri de var.
- **Cihaz kodu akışı.** Kişi bir kodu elle yazar; kendi tarayıcısı olan bir masaüstü için gereksiz bir adım.

**Kodu kim takas eder:**

- **Bizim API, gizli anahtarla.** Belirteçler API'nin içinden geçer.
- **Masaüstü doğrudan WorkOS'a, PKCE ile.** Gizli anahtar gerekmez; WorkOS'un kendi iOS ve macOS istemcisi de böyle çalışıyor. Yenileme belirteci yalnızca WorkOS ile cihaz arasında dolaşır.

**Saklama:** düz dosya ya da `UserDefaults` düz metindir. Anahtar zinciri işletim sisteminin sır deposudur.

**Bağlamalar:**

- HTTP için seçenekler: `reqwest`'in TLS özelliği (yeni bir crate ağacı), `ureq` (yeni crate) ya da sistemin `NSURLSession`'ı. `objc2-foundation` bağımlılıklar arasında zaten var ve varsayılan özelliklerinde `NSURLSession` açık. Sistem yolunda TLS, vekil sunucu ve sertifika güveni işletim sisteminindir.
- Anahtar zinciri için seçenekler: `keyring` ya da `security-framework` (yeni crate'ler) ya da Security.framework'e doğrudan FFI. FFI'da dört fonksiyon yeter; `NSDictionary`, `CFDictionary`'ye ücretsiz köprülüdür.

**API doğrulaması:** her istekte WorkOS'a sormak hem gecikme ekler hem oran sınırına takılır. Öbür yol, belirtecin RS256 imzasını ortamın JWKS'iyle yerelde doğrulamak ve çıkışı kendi oturum kaydımızla anında geçerli kılmaktır. WorkOS SDK'sı: toplam altı çağrı var ve doğrulama `node:crypto` ile yapılıyor; SDK eklenmedi.

**Operasyon günlüğünün `actor`'u:** WorkOS'un kullanıcı kimliği (`user_01…`) büyük harf içerir; `spec/01` §3.2'nin `Source` dilbilgisine (`^[a-z0-9_.:@/-]{1,128}$`) uymaz. Bizim `users.id` UUID'imiz küçük harflidir, dilbilgisine uyar ve kimlik sağlayıcıdan bağımsızdır.

## Karar

1. **Masaüstü akışı.** "Giriş yap…" ya da "Hesap oluştur…" komutuyla uygulama önce `127.0.0.1`'de boş bir portu dinlemeye başlar. Yetki adresi şunları taşır:
   - PKCE doğrulayıcısı: 32 rastgele baytın base64url'i (43 karakter).
   - Meydan okuma: S256.
   - `state`: 16 rastgele bayt.
   - Biçim: `…/user_management/authorize?response_type=code&provider=authkit&client_id=…&redirect_uri=…&code_challenge=…&code_challenge_method=S256&state=…`; kayıt için ayrıca `&screen_hint=sign-up`.

   Adres `/usr/bin/open` ile sistem tarayıcısında açılır. Dinleyici yalnızca beklenen `state`'i taşıyan `/callback` isteğini kabul eder. Başka bir `state` 400 alır ve bekleme sürer; başka bir yol (`/favicon.ico`) 404 alır. Bekleme 5 dakikadır ve iptal edilebilir. Kod ve doğrulayıcı doğrudan `POST /user_management/authenticate`'e gider; `client_secret` gönderilmez. Giriş bitince uygulama tarayıcının önüne gelir.

2. **Belirteçler.**
   - Yenileme belirteci giriş anahtar zincirinde tek bir genel parola öğesidir (servis `com.aurmotion.desktop`, hesap `workos-refresh-token`).
   - Erişim belirteci yalnızca bellektedir ve süreçle birlikte ölür.
   - WorkOS her yenilemede belirteci döndürür; gönderilen belirteç harcanır. Yeni belirteç, başka bir adım başarısız olmadan önce anahtar zincirine yazılır.
   - Son 60 saniyesindeki erişim belirteci kullanılmadan önce yenilenir.
   - HTTP isteği, ephemeral yapılandırmalı `NSURLSession` ile gider: belirteç taşıyan cevaplar diske önbelleklenmez ve çerez bırakmaz.

3. **Oturum ömrü WorkOS ortamınındır.** Süreler WorkOS panelinde ayarlanır; uygulama ve API hiçbirini koda yazmaz, uygulama süreyi belirtecin `exp`'inden okur. Ayarlanacak değerler:
   - **Erişim belirteci: 5 dakika.** WorkOS'un belgelediği değer budur. Çıkışı oturum kaydından okumayan bir servis, iptal edilmiş bir oturumun belirtecini en çok bu kadar kabul eder.
   - **Hareketsizlik: 14 gün.** Haftada bir açan kişi oturumda kalır; iki hafta açılmayan bir cihazın belirteci ölür.
   - **Azami oturum: 30 gün.** Çalınan bir yenileme belirtecinin ömrünü sınırlar. Kişi ayda bir yeniden girer; AuthKit'in oturumu tarayıcıda açıksa bu tek tıklıktır.

   Değerleri WorkOS hesabının sahibi olarak kurucu girer. Kurumsal müşterinin kendi SSO politikası bunları kısaltabilir.

4. **Açılış ve çevrimdışı.** Açılışta anahtar zincirindeki belirteç yenilenir ve `/me` çağrılır.
   - Ağ yoksa ya da 5xx gelirse görünüm "Çevrimdışı" olur. Belirteç saklanır ve dakikada bir yeniden denenir.
   - WorkOS `invalid_grant` derse ya da API 401 veya 403 dönerse belirteç unutulur ve "Oturum kabul edilmedi; yeniden giriş yap." gösterilir.
   - Giriş zorunlu değildir: giriş yapılmamış uygulama açılır ve çalışır, yalnızca bulut kapalıdır. `WORKOS_CLIENT_ID` verilmemişse hesap denetimi hiç görünmez.

5. **Organizasyon kapsamı.** İlk girişin belirtecinde `org_id` yoktur. `/me` kişinin organizasyonlarını döner; kişinin organizasyonu yoksa API önce birini yapar ([0080](0080-api-yeri-kimlik-veri-modeli-ve-migrasyonlar.md)). Masaüstü ilk organizasyonun `workos_id`'siyle yenileme yapıp o organizasyona kapsanmış bir belirteç alır; WorkOS'un belgelediği yol budur. Organizasyon değiştirme bu adımda yok.

6. **Çıkış.** Masaüstü en iyi çabayla `POST /auth/logout` gönderir. API oturumu önce kendi kaydında bitirir; o andan sonra son erişim belirteci de `session_ended` ile reddedilir. Sonra `POST /user_management/sessions/revoke` ile WorkOS'ta iptal eder ve yenileme belirteci ölür. Masaüstü anahtar zincirini her durumda, çevrimdışıyken de siler.

7. **API doğrulaması.** Belirteç `Authorization: Bearer` başlığından okunur ve sırasıyla şu denetimlerden geçer:
   - RS256 dışındaki algoritmalar (`none`, HS256) anahtara bakılmadan reddedilir.
   - Anahtar, `kid`'e göre JWKS'ten alınır (`/sso/jwks/<client_id>`). Bilinmeyen bir `kid` için JWKS en çok dakikada bir yeniden çekilir.
   - `exp` ve `iat` 30 saniye toleransla denetlenir.
   - `iss` yapılandırmadan gelir (`WORKOS_ISSUER`). Varsayılan, WorkOS adresinin eğik çizgili ve çizgisiz iki biçimidir, çünkü belgeler ikisini de yazıyor. Gerçek belirteçte hangisi olduğu canlı denemede ölçülecek.
   - `sub` ve `sid` zorunludur.

   Sonra kimlik çözülür:
   - Kullanıcı yansımada aranır; yoksa WorkOS'tan çekilir.
   - Belirtecin organizasyonunda etkin bir üyelik aranır. Yoksa yansıma WorkOS'tan bir kez güncellenir; yine yoksa 403 döner.
   - Oturum ilk görüldüğü istekte kaydedilir. Bitmiş bir oturum 401 `session_ended` alır.

   Hatalar tiplidir: `{ "error": { "code" } }`.

8. **Aktör.** Operasyon günlüğünün ve köken kaydının `actor`'u `{ kind: "user", id: users.id }`'dir. Beynin köken kaydı isteği yapanı `requestedBy` alanında taşır: kullanıcı ve organizasyon.

9. **Gizli değerler hiçbir yerde durmaz.** Anahtar, belirteç, kod ve doğrulayıcı depoya, günlüğe, rapora ya da veritabanına girmez.
   - API günlüğüne yalnızca yöntem, yol, durum ve süre yazılır; alanlar düz değerdir.
   - `redact` şu desenleri siler: JWT, `sk_`, `whsec_`, bearer ve `code=`.
   - Test, uçtan uca akışın bütün günlük satırlarında ve bütün tabloların bütün satırlarında sahte WorkOS'un verdiği her gizli değeri arar.
   - Masaüstünde `Session`'ın `Debug` çıktısı belirteç yazmaz; panelin gördüğü görünümde ve hata ayrıntısında belirteç olmadığı test edilir.
   - Yapılandırma yalnızca ortamdan gelir; `.env` git dışındadır.

10. **Web: AuthKit'in barındırılan sayfaları.** API web için üç yol açar:
    - `GET /auth/sign-in` ve `GET /auth/sign-up` kısa ömürlü bir `state` çerezi yazar ve AuthKit'e yönlendirir.
    - `GET /auth/callback` önce `state`'i denetler. Sonra kodu gizli anahtarla takas eder; belirteçler atılır, çünkü A9'a kadar web oturumu yok. Kişi yansıtılır, organizasyonu yapılır ve tarayıcı `ATELIER_WEB_RETURN_URL`'e `?account=ready` ile gider.

    AuthKit'in kendi sayfasında başlayan bir girişin `state`'i yoktur ve kabul edilir. Kendi web sayfamız yazılmadı.

11. **Bağımlılıklar** (kurucu onayı, 2026-10-25):
    - Rust: `sha2` 0.10.9, `getrandom` 0.3.4, `base64` 0.23.1 (MIT OR Apache-2.0). Üçü de kilit dosyasında Tauri'nin ağacından zaten vardı; yeni crate yok.
    - Security.framework bağlanır.
    - WorkOS SDK'sı, Tauri deep-link ya da opener eklentisi yok.
    - TypeScript'in Postgres sürücüsü için bkz. [0080](0080-api-yeri-kimlik-veri-modeli-ve-migrasyonlar.md).

Belirleyici gerekçe: loopback ve PKCE paketsiz geliştirme ikilisinde de, üretimde de aynı yoldur ve hiçbir gizli değer cihaza girmez. Belirteçlerin cihazdaki tek kalıcı yeri anahtar zinciridir. Çıkışın etkisi WorkOS'u beklemez: bizim API oturumu kendi kaydından anında reddeder.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27; sahte WorkOS ve sahte API ile, kişi hariç; `account.rs`'in TCP testi ve `test/api/e2e.test.ts`):
  - Masaüstünde `NSURLSession` ve gerçek anahtar zinciriyle giriş 89,7 ms: açma 0,1, sayfa 55,2, takas 17,1, `/me` ve kapsama 17,3. Sayfa süresine dinleyicinin 50 ms'lik yoklama aralığı dahil.
  - Aynı akış API tarafında gerçek Postgres'le 14,2 ms.
  - Çıkıştan sonra anahtar zinciri boş, son erişim belirteci `session_ended` ile reddediliyor, yenileme belirteci `invalid_grant` alıyor.
  - Gizli değer taraması: günlükte ve satırlarda 0.
  - Gerçek WorkOS, tarayıcı ve kişiyle süre, kurucu WorkOS ortamını kurunca canlı denemede ölçülecek.
- **Kazanç:**
  - Cihazda gizli anahtar yok.
  - Geliştirme ikilisi (`cargo run`) ile paketli uygulama aynı akışı kullanıyor.
  - TLS ve vekil sunucu sistemin.
  - Çıkış API'de anında geçerli.
  - Kişi, ürün ve ödeme gelmeden de aynı kimlikle tanınıyor.
- **Bedel:**
  - İmzasız geliştirme ikilisi her derlemede değişiyor. Anahtar zinciri öğesinin erişim listesi ikiliye bağlı olduğundan, yeniden derlenen uygulama öğeyi okurken macOS izin sorabilir. Kararlı bir imza (A9'un dağıtımı) bunu kaldırır. Veri koruma anahtar zinciri imzalı yetki gerektirdiği için kullanılmadı.
  - Loopback portu joker kayıtla boştan seçiliyor. WorkOS paneli `127.0.0.1` için jokeri kabul etmezse sabit port kullanılır (`ATELIER_AUTH_PORT`) ve o port meşgulse giriş açılmaz.
  - Son erişim belirteci, `exp`'ine kadar bizim API dışında geçerli kalır. Belirteci kabul edecek her servis (A8.3'ün senkron sunucusu) aynı oturum kaydını okumalıdır.
  - Çevrimdışıyken kişinin adı gösterilemez: profil önbelleklenmiyor.
- **Yeniden açma koşulu:**
  - WorkOS üretim ortamı loopback'i reddederse: paketli uygulamayla özel URL şemasına geçilir (A9).
  - Anahtar zinciri izinleri kurucunun günlük kullanımını bozarsa: geliştirme imzası.
  - WorkOS'un gerçek belirteci RS256 değilse ya da `iss` iki varsayılandan farklıysa: canlı denemenin ölçümüyle 7. madde düzeltilir.
