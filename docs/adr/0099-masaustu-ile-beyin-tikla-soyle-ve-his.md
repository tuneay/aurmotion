# 0099. Masaüstü ile beyin: tıkla-söyle ve his kaydırıcıları şimdiki durum üstüne bir istektir, cevap öneri dallarıdır; sözleşme Rust'ta, taşıyıcı bu adımda yerel beyin sürecidir (anahtar beynin), bulut taşıyıcısı, kimliği ve kredi defteri A8'de; çevrimdışı ve beyinsiz yönetmen söylenir, doğrudan düzenleme çalışır; maliyet ölçüm olarak gösterilir; belirsizlikte en çok iki okuma; his sözlüğü direktiflerde (A9); editör yamayı belgenin sözlüğünde yazar; tek tık ve tuşun tabanı

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.4-yapay-zeka-paneli-raporu.md`](../a7.4-yapay-zeka-paneli-raporu.md) §3, §4.4–§4.7; [`urun-akisi.md`](../urun-akisi.md) §5; [`cekirdek-mimari.md`](../cekirdek-mimari.md) §6; [`cozumler.md`](../cozumler.md) Y9; [`direktif-mimarisi.md`](../direktif-mimarisi.md) §1; `directives/roles/editor.md`; [0008](0008-beyin-bulutta-eller-masaustunde.md), [0058](0058-film-yazim-sdk-bicimi.md) §8, [0075](0075-arac-yuzeyi-ve-onbellek-duzeni.md), [0079](0079-kimlik-akisi-ve-belirtec-saklama.md), [0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md), [0093](0093-masaustunde-dogrudan-duzenleme.md) §6, [0098](0098-oneri-dallari.md); `apps/desktop/src-tauri/src/{brain.rs,shell/director.rs}`, `services/api-brain/{src/agents/suggest.ts,src/tools/patch.ts,scripts/suggest.ts}`

## Bağlam

Ürün akışının üç düzenleme kanalından ikisi yapay zekâdır: tıkla-söyle (önizlemede bir yere tıkla ya da zaman çizelgesinde bir an seç, ne istediğini yaz) ve his kaydırıcıları (bütün filme ya da bir sahneye "daha premium", "daha enerjik", "daha sakin"). Beyin bulutta, eller masaüstündedir: masaüstü buluta belge anlık görüntüsünü gönderir, bulut operasyon batch'leri, öneri dalları ve köken döner (`cekirdek-mimari.md` §6); motor Claude'u doğrudan çağırmaz ([0008](0008-beyin-bulutta-eller-masaustunde.md)). A4.2'nin beyni Opus 5.5'te, dört dönüşü araçlar olarak çalıştırıyor ([0075](0075-arac-yuzeyi-ve-onbellek-duzeni.md)); düzenleme yolu yalnızca deneyin düzeneğindeydi ve betik düzeltiyordu: masaüstünün belgesinin betiği yok, doğrudan düzenlenmiş bir belgenin betiği de artık onu tarif etmiyor. A8.2'nin API'si kimliği taşıyor ama WorkOS ve Postgres istiyor, bu makinede kurulu değil; kredi defteri A8.5'in. His sözlüğü direktiflerin (A9). A7.3'ten devreden karar: tek tık ve tuşun tabanı bileştiricide ([0093](0093-masaustunde-dogrudan-duzenleme.md) §6, [0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md)'in yeniden açma koşulu tuttu).

## Değerlendirilen seçenekler

**Taşıyıcı:**

- **Bulut API'si (A8'in API'si):** ürünün yolu; kimlik, kredi defteri, direktifler bulutta. Bugün koşamaz: API sunucusu WorkOS ve Postgres ister, kurulu değil; bu adımın bitti tanımı gerçek bir koşu istiyor.
- **Yerel beyin süreci:** masaüstü beynin giriş betiğini `node` ile başlatır, istek standart girdide, cevap standart çıktıda; anahtar beynin ortamında ya da `.env`'inde. Aynı beyin kodu, aynı direktifler; geliştirme yolu.
- **Masaüstünden model çağrısı:** 0008 yasaklar; direktifler uygulamanın içine girer.

**Sözleşme:** TypeScript'te elle; ya da Rust'ta, üretilmiş TypeScript'le (0016'nın kuralı). Taşıyıcı değişince sözleşme değişmemeli.

**Editörün yazımı:** betik düzeltmek (A4.2'nin SDK kolu) masaüstünün betiksiz belgesinde çalışmaz; SDK'nın doğumdan sonra düzenleme betiği yok ([0058](0058-film-yazim-sdk-bicimi.md) §8). Editör direktifi bunu söylüyor: "until then you write the patch in the same vocabulary and the brain applies it". Belgenin sözlüğünde operasyon yazmak A4.2'nin ham kolunun yoludur (doğrulukta SDK 20/20, ham 18/20, [0076](0076-duzeltme-dongusu-deneyi-ve-0051in-akibeti.md)); 0051'in birincil arayüzü doğuş için SDK kalır.

**Belirsizlik:** her istekte soru sormak; tek okuma; en olası okuma ve bir alternatif (ürün akışı §5, editör direktifi).

**His kaydırıcısı:** sürekli bir değer ve her bırakışta bir istek (her istek para ve dakikalar); ya da adımlı bir değer (1–3) ve açık bir "Öner".

**Çevrimdışı:** isteği kuyruğa almak (cevap geldiğinde belge değişmiş olur, istek bayatlar); ya da söylemek.

**Tek tık ve tuş:** tuvali ayrı ve opak bir katmana almak, doğrudan sunum (tam ekranda tek katman), ya da R2'ye yazmak.

## Karar

1. **İstek ve cevap Rust'ta** (`brain.rs`, `packages/types/src/desktop.ts`): istek şimdiki durumun kanonik belgesini, durum hash'ini, yeri (oynatma kafasının karesi ve milisaniyesi, seçili katman, sahne) ve isteği (tıkla-söyle: kullanıcının sözü; his: hangi hisler, kaç adım, film ya da sahne) taşır. Cevap: önerilen okumalar (her biri okumanın sözü, yazan ajan `rol@sürüm`, sırayla değişiklikler: etiket ve operasyon), ya da sözle ret ("bu belgede yazılacak bir şey yok"), ya da sözle hata; ve maliyet (çağrılar, token'lar, liste fiyatı, beynin süresi). Cevabın kayıtları masaüstünde yeniden kabul hattından geçer: iki kez tutulur.
2. **Taşıyıcı bu adımda yerel beyin süreci:** `node services/api-brain/scripts/suggest.ts` (`ATELIER_BRAIN`, `ATELIER_NODE`); istek standart girdide, cevap standart çıktıda, en çok 15 dakika, kullanıcı durdurabilir (süreç öldürülür). Anahtar beynindir (ortam ya da kök `.env`); uygulama okumaz. Anahtar yoksa beyin hiç çağrı yapmadan sözle cevap verir. Bir anda tek istek; cevap ana iş parçacığını uyandırır. Kayıttan oynatılan cevaplar (`ATELIER_BRAIN_REPLAY`) betikli koşuların ve testlerin taşıyıcısıdır; model çağrılmaz. **Bulut taşıyıcısı A8'in:** aynı tipler bir API ucunda, giriş yapan kişinin erişim belirteciyle ([0079](0079-kimlik-akisi-ve-belirtec-saklama.md)) ve organizasyonun kredi defteriyle; o gelene kadar yerel süreçte hesap gerekmez. [0008](0008-beyin-bulutta-eller-masaustunde.md) değişmez: yerel süreç depoyla gelen bir geliştirme düzeneğidir; dağıtılan uygulama (7.6) beyni taşımaz, betiği bulamayınca yönetmen kapalıdır ve bunu söyler.
3. **Çevrimdışı ve beyinsiz:** beyin bulunamazsa, anahtar yoksa ya da cevap gelmezse yönetmen bir cümleyle söylenir; istek kuyruğa alınmaz, kullanıcı yeniden sorar. Doğrudan düzenleme, önceki öneriler (pakette) ve hepsinin kanıtı çalışır.
4. **Editör yamayı belgenin sözlüğünde yazar** (`services/api-brain/src/agents/suggest.ts`, `tools/patch.ts`): belge çekirdeğe doğuşu olarak girer (kullanıcının kaydı) ve durum hash'i masaüstünün gönderdiğiyle aynı olmalı, değilse model çağrılmaz. Editörün araçları: `reading` (en olası okuma ve, belirsizse, bir alternatif), `apply_ops` (bir okumanın sıradaki değişikliği: tek operasyon, birlikte gitmesi gerekenler için tek `batch`; her çağrı kullanıcının alabileceği ya da bırakabileceği bir kayıt), `claims`, `lint` (gönderilen belgede zaten olan bulgular editörün değil), `decline`. Model, rolün effort'u (`medium`), önbellek katmanları ve altı tur 0075'inkidir; değişmez. Her çağrı koşunun defterindedir (`runs/suggest/<istek>/calls.jsonl`, istek, cevap, konuşma ve iddialar yanında).
5. **Belirsizlikte en çok iki okuma:** en olası okuma ve bir alternatif, iki öneri dalı (alternatif işaretli; maliyet isteğindir, ilkinde yazılır). En olası okuma cevap gelince denenir (perde açılır: önce/sonra), alternatif yanındadır. "En olası yorum uygulanır" (ürün akışı §5) burada bir tık ötededir: yapay zekâ belgeye doğrudan yazmaz ([0098](0098-oneri-dallari.md)).
6. **His kaydırıcıları adımlıdır ve "Öner" ile istenir:** üç kaydırıcı (daha premium, daha enerjik, daha sakin), 0–3 adım (hiç, biraz, belirgin, çok), kapsam bütün film ya da oynatma kafasının sahnesi; enerjik ile sakin birlikte istenmez. **His sözlüğü direktiflerdedir** (`directives/lexicon/feel.json`, A9; tasarımcılar tanımlar); masaüstü yalnızca hangi his ve kaç adım der, anlamı beynindir. Sözlük gelene kadar editör hissi iki somut okumayla yazar (direktifi böyle diyor). Bırakmak istek göndermez: her istek paradır.
7. **Tek tık ve tuşun tabanı pencerenin bileştirilmesidir; tuvali ayrı ve opak bir katmana almak onu değiştirmez ve yapılmaz** (rapor §4.8). Olay kuyruğu girdisi, ilk-kare belgesi, A7.3'ün dürüst sayımı, koşu başına 11 girdi:
   - Pencerede tık p50 31,0 ve 32,8 ms, tuş 39,3 ve 32,8 ms.
   - Yüzey her yerde opakken (`ATELIER_DESKTOP_OPAQUE=1`; ayrı ve opak bir tuval katmanının kazanabileceğinin üst sınırı, paneller kararır): tık 32,8, tuş 32,9 ms. **Kazanç yok.**
   - Tam ekranda tık 14,9 ms (%91 ≤ 16), tuş 19,4 ms; opak ve tam ekranda tık 14,0 ms (%100), tuş 17,3 ms.
   - Kurucunun eliyle pencerede tık 28,0–28,3 ms, tuş 28,6–28,9 ms (§4.9).

   Tek yüzey ([0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)) kalır: opak katman pencerede kazandırmıyor ve panelleri iki katmana bölerdi. Pencerede tek girdide 16 ms bu mimariyle tutmuyor; tam ekranda tık bütçede, tuş 1–3 ms üstünde. Doğrudan sunumun ve drawable'a render'ın yolu R2'nindir ve tam ekranda ölçülür. [0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md)'in yeniden açma koşulu bu ölçümle kapandı.
8. **Maliyet ölçümdür:** cevabın maliyeti önerinin satırında ("0,61 $ · 41 sn · 4 çağrı · ölçüm, kredi değil") ve günlükte; kredi defteri A8.5'te. Liste fiyatı 0075'in tablosundan.
9. **Tıkla-söyle:** Yönetmen sekmesinin kutusu ya da paletin "Yönetmene sor: …"u (sorgu bir komuta uymayınca sorgudan türer; tasarım sistemi §14.3). Yer: seçili katman (tuvalde ya da izde tık) ve oynatma kafası; panel yeri sözle gösterir ("kare 36 · mark · sh02"). İstek sürerken Kutup çizgisi panelde yanar (yönetmen çalışıyor, §5.3), "Durdur" süreci öldürür.

Belirleyici gerekçe: sözleşme taşıyıcıdan bağımsız olunca bulut geldiğinde yalnızca taşıyıcı değişir. Editör, direktifinin istediği gibi belgenin kendisinde ve en küçük değişiklikle yazar; masaüstü onu yeniden denetler ve kayıtlarını bölmeden öneri dalı yapar. Para harcayan her şey açık bir düğmeyle olur ve ölçüsüyle gösterilir.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27.0.1, `--release`, 2026-10-25; rapor §4):
  - Gerçek koşu, film-1 (1080p, 864 kare): 4 istek, 19 çağrı, 1,08 USD. Tıkla-söyle 52,3 ve 57,8 sn (0,40 ve 0,31 USD); his 36,3 sn (0,17 USD). Önce yol dilbilgisi verilmeden yapılan bir his isteği 6 turda başarısız (0,19 USD). Girdi token'ı istek başına 8–14, bağlamın gerisi önbellekte.
  - Cevaptan öneri dalına 6,4–9,1 ms; perdeye konması 0,8–1,3 ms.
  - Tek tık ve tuş: 7. madde.
- **Kazanç:**
  - Tıkla-söyle ve his kaydırıcıları beyinden öneri dalı üretir; kullanıcı dener, kısmen alır, reddeder.
  - Beyin yokken uygulama aynıdır; yalnızca yönetmen bir cümleyle yoktur.
  - Bulut taşıyıcısı aynı tiplerle gelir.
- **Bedel:**
  - Yerel taşıyıcı geliştirme yoludur: depo, `node` ve anahtar ister; ürün A8'i bekler.
  - Editör belgenin sözlüğünde yazar; doğumdan sonra SDK betiği gelince (A4.3 ya da sonrası) yol değişir.
  - Belgenin tamamı her istekte gider (film-1: ~17 KB); büyük belgede önbelleğe alınmayan görev katmanı büyür.
  - İddialar koşunun kaydında kalır; proje kuralı olarak saklanmaları (ilke 9) sonraki adımın.
- **Yeniden açma koşulu:**
  - A8'in API'si kimlik ve kredi defteriyle hazır olunca: taşıyıcı bulut olur, yerel süreç geliştirme düğmesi kalır.
  - macOS'un bileştiricisi değişirse ya da kurucunun eliyle pencerede tek tık 40 ms'yi geçerse: tek tık tabanı yeniden ölçülür.
  - SDK doğumdan sonra düzenleme betiği yazınca: editör betik yazar, desen değişir.
  - Bir istek 6 turda ölçülür biçimde sık sık bitmiyorsa ya da maliyeti istek başına 2 USD'yi geçiyorsa: tur ve bağlam yeniden tartılır (0075'in alanı).
  - His sözlüğü (A9) gelince: kaydırıcının adımı sözlüğün parametre vektörüne bağlanır.
