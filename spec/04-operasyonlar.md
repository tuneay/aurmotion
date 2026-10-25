# 04 · Operasyonlar ve Günlük

> Belge, kendisine uygulanan tipli operasyonların sırasıdır (`veri-mimarisi.md` §0 ilke 2, §3; ADR [0003](../docs/adr/0003-semaya-bagli-operasyon-gunlugu.md)). Her durum, bu sıranın yeniden oynatılmasıyla elde edilir.
> Uygulama saf bir fonksiyondur: `uygula(durum, kayıt) → durum | ret`. Duvar saati, rastgelelik ve ortam bu fonksiyona girmez. Aynı başlangıç ve aynı kayıt dizisi, her ev sahibinde aynı durumu ve aynı hash'i verir (A1.2'nin bitti tanımı).

---

## 1. Günlük kaydı

Günlüğün bir satırı bir **kayıttır**. Zarf, `veri-mimarisi.md` §3.1 ve §8'deki `document_ops` tablosuyla aynıdır:

| Alan | Tür | Anlamı |
|---|---|---|
| `op_id` | UUID | İstemci üretir. Aynı kaydın iki kez uygulanmasını engeller. Zaman sıralı olduğu için UUID v7 önerilir. Bütün UUID'ler küçük harfli 8-4-4-4-12 yazımındadır (`^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$`); sürüm denetlenmez |
| `document_id`, `branch_id` | UUID | Hangi belge, hangi dal |
| `seq` | tam sayı ≥ 1 | Sunucu verir. Dal içinde 1'den başlar, boşluksuz artar. Sıranın tek otoritesi |
| `parent_seq` | tam sayı ≥ 0 | İstemcinin kaydı üretirken gördüğü son `seq` |
| `actor` | `{kind, id}` | `kind`: `user`, `agent` ya da `system`. Ajanın `id`'si `rol@direktif_sürümü` biçimindedir. `id`, `Source` dilbilgisindedir ([01](01-kanonik-kodlama.md) §3.2) |
| `hlc` | `{ms, counter}` | Hibrit mantıksal saat: `ms` Unix milisaniyesi (0 ≤ ms < 2⁴⁸), `counter` sayaç (0–65 535). Yalnızca çevrimdışı kayıtları sıralamak içindir. JSON'da iki ayrı alandır, çünkü paketli 64 bitlik değer TypeScript'in güvenli tam sayı aralığını ([01](01-kanonik-kodlama.md) §2) aşar. Veritabanı `ms · 2¹⁶ + counter` biçiminde tek bir `bigint` saklayabilir (`veri-mimarisi.md` §8) |
| `schema_ver` | tam sayı | Kaydın yazıldığı şema sürümü: `1` ya da `2` |
| `type`, `payload` | | Operasyon (§2) |

- **Hash dışında:** Zarf durum hash'ine girmez ([05](05-hash-ve-surumleme.md) §1). Hash, durumun kimliğidir; onu kimin, ne zaman ürettiği değil.
- **Kodlama:** `payload` aynı kanonik kodlama kurallarına uyar ([01](01-kanonik-kodlama.md)).
- **Öneri:** Sunucu, kabul ettiği her kaydın ardından ulaştığı durum hash'ini de saklayabilir. Böylece istemci ile sunucunun aynı duruma vardığı her kayıtta denetlenebilir; ayrışma ilk kayıtta yakalanır. `document_ops` tablosunun şeması bu adımda değişmez; karar A8.3'ündür.

## 2. Operasyon türleri

Yedi tür vardır. Her biri tek bir yapısal değişikliktir. Bütünlük denetimi (başvurular, ağaç, kurallar) operasyonun içinde değil, kaydın sonunda bir kez yapılır (§4).

| `type` | `payload` | Etkisi | Reddedildiği durum |
|---|---|---|---|
| `insert_node` | `{id, node}` | Yeni düğüm ekler. `node`, [02](02-belge-modeli.md) §1'deki eksiksiz düğümdür (`parent` ve `order` dahil). Çocuklar ayrı ayrı eklenir | `id` zaten var (`duplicate_id`) |
| `remove_node` | `{id}` | Yalnızca o düğümü siler. **Zincirleme değildir:** çocukları ve torunları aynı `batch`'te ayrıca silinir. Silinmezse ebeveynsiz kalırlar ve doğrulama kaydı reddeder | Yok (düğüm zaten yoksa etkisizdir) |
| `move_node` | `{id, parent, order}` | Düğümü yeni ebeveyne ve sıraya taşır | `id` yok (`not_found`) ya da kök (`root_immutable`) |
| `set` | `{path, value}` | Yazılabilir bir yola (§3) değer yazar. Harita girdisi yoksa ekler | Yol yazılabilir değil ya da yolun ebeveyni yok (`unwritable_path`) |
| `unset` | `{path}` | İsteğe bağlı bir alanı ya da bir harita girdisini kaldırır | Yol zorunlu bir alan (`required_field`) ya da yazılabilir değil (`unwritable_path`). Girdi ya da yolun ebeveyni zaten yoksa etkisizdir |
| `batch` | `{ops: [operasyon, …]}` | En az iki operasyonu sırayla uygular; hepsi ya da hiçbiri | Tek operasyonlu, iç içe ya da `migrate_schema` içeren `batch` (`batch_shape`) |
| `migrate_schema` | `{from, to}` | Belgeyi bir sonraki şema sürümüne çevirir ([05](05-hash-ve-surumleme.md) §3.4). Yayımlanmış tek göç `{"from": 1, "to": 2}`'dir | Aktör `system` değil (`actor_not_allowed`); `to ≠ from + 1`, `from` belgenin sürümü değil ya da bu göç yayımlanmamış (`schema_version`) |

**Örnekler:**

```json
[
  { "type": "set", "payload": { "path": "nodes/card/props/text", "value": { "text": "Anahtar kareler çözücüden gelir" } } },
  { "type": "set", "payload": { "path": "constraints/card_overlaps_title", "value": { "kind": "offset", "from": "title.enter.end", "to": "card.enter.start", "delta": { "ms": -120 }, "cause": "…" } } },
  { "type": "move_node", "payload": { "id": "s2", "parent": "film", "order": "am" } },
  { "type": "batch", "payload": { "ops": [
    { "type": "unset", "payload": { "path": "constraints/card_overlaps_title" } },
    { "type": "remove_node", "payload": { "id": "card" } }
  ] } }
]
```

Son örnek neden `batch`: Kartı silmek, ona başvuran kısıtı da silmeyi gerektirir. İkisi ayrı kayıt olsaydı, aradaki durum geçersiz olurdu (kırık başvuru). `batch` ara durumları doğrulamadan geçirir; yalnızca sonucu doğrular.

**Belgenin doğuşu:** Boş durum `{"schema": N, "nodes": {}, "constraints": {}, "tokens": {}, "assets": {}, "locks": {}}`'dir. N, ilk kaydın `schema_ver`'idir: `1` ya da `2`. Boş durum doğrulanmaz. İlk kayıt, geçerli bir belge üreten bir `batch`'tir: en azından `film` düğümü ve onun `background` token'ı.
- **Hangi sürümde doğar:** Yeni belge güncel sürümde, şema 2'de doğar; yazma yalnızca güncel sürümle yapılır ([05](05-hash-ve-surumleme.md) §3.5). Kabul hattı şema 1 doğuşunu da kabul eder, çünkü şema 1'le başlamış bir günlük yeniden oynatılabilmelidir. Bir yazarı (editör, SDK) şema 2'ye geçirmek o yazarın işidir.

## 3. Yollar

Yol, durumun içindeki bir yeri gösterir. Parçalar `/` ile ayrılır: `nodes/card/props/text`. Parçalar kimliktir ve `/` içermez, bu yüzden yazım tektir. Token kimliğindeki nokta parçanın içindedir: `tokens/spring.smooth`.

**Dilbilgisi:** 1–6 parça; her parça `TokenId` dilbilgisinde ([01](01-kanonik-kodlama.md) §3.2). Uymayan yol `syntax_id` ile reddedilir. Kilit yolu da bu dilbilgisine uyar.

**Yazılabilir yol:** Kökten başlayıp kayıt alanları ve harita anahtarları boyunca inen her yol yazılabilir. Örnekler:

| Yol | Değer |
|---|---|
| `constraints/card_overlaps_title` | Kısıtın tamamı |
| `constraints/card_overlaps_title/delta` | Yalnızca `delta` |
| `nodes/card/motions/enter/curve` | Yalnızca hareketin eğrisi |
| `nodes/card/props/text` | Bir parametre |
| `assets/logo_mark/hash` | Kullanıcı dosyayı sağlayınca hash |
| `nodes/film/tempo` | Tempo kaydının tamamı |
| `nodes/s2/transition_in` | Geçişin tamamı: `{bond, via, overlap, cause}` ([02](02-belge-modeli.md) §3). Geçiş bu yolla eklenir ve `unset` ile kaldırılır |
| `nodes/s2/transition_in/bond` | Yalnızca bağ türü. `none`'dan bir bağa geçerken `via` aynı `batch`'te yazılır; bağdan `none`'a geçerken `via` aynı `batch`'te `unset` edilir |
| `nodes/s2/transition_in/via` | Bağı taşıyan eleman |
| `nodes/s2/transition_in/overlap` | Yalnızca örtüşme |
| `nodes/film/shutter` | Obtüratörün tamamı (şema 2). `unset` obtüratörü kapatır |
| `nodes/film/grain/sigma_milli` | Yalnızca gren şiddeti (şema 2) |
| `constraints/title_centered/delta_px` | Bir `align`'ın kayması (şema 2) |
| `constraints/subtitle_below/min_px` | Bir `gap`'in en küçük boşluğu (şema 2) |
| `nodes/film/camera` | Filmin kamerasının tamamı (şema 3). `unset` kamerayı kaldırır: kare tuvale döner |
| `nodes/film/camera/keyframes/x_cut` | Bir kamera anahtar karesi (şema 3); `…/value` yalnızca değeri |
| `nodes/card/depth_milli` | Katmanın derinliği (şema 3). `unset` onu tasarım düzlemine getirir |

**İstisnalar:**
- **Atomik değerlerin içine inilmez.** Atomik değerlerin tam listesi: `Time`, `Timing`, `PropValue`, `fps`, `canvas`, anahtar karenin `at`'i ve bütün diziler. Bunlar bütün olarak yazılır. Örneğin `nodes/s2/timing/mode` diye bir yol yoktur. Dizilerde indeks yolu yoktur.
- **Yazılamazlar:**
  - `schema`: yalnızca `migrate_schema` değiştirir.
  - `nodes/<Id>`: düğümün kendisi; `insert_node` ve `remove_node` kullanılır.
  - Her yerdeki `kind`: türü değiştirmek, girdinin tamamını yazmaktır (ör. `constraints/<Id>`).
  - `nodes/<Id>/parent` ve `nodes/<Id>/order`: yalnızca `move_node` değiştirir.
- **Ebeveyn şartı:** `set`, var olmayan bir girdinin içine yazamaz. Önce girdinin tamamı yazılır.
- **Şemada olmayan alan:** Kaydın türünde bulunmayan bir alana giden yol yazılabilir değildir (`unwritable_path`). Tür, girdinin güncel `kind`'ına göredir: `constraints/c/delta` yalnızca `c` bir `offset` ise yazılabilir.

**Tanecik:** Son yazan kazanır kuralının tanecikliği yoldur (§6). İstemci, değiştirdiği **en derin** yolu yazar, yani en küçük yamayı. Böylece aynı hareketin eğrisini değiştiren kullanıcı ile gerekçesini değiştiren ajan birbirinin yazısını ezmez. Bir yazı geçici olarak geçersiz bir ara durum üretiyorsa (ör. yayı bezier'e çevirirken `duration` eklemek), değişiklikler tek bir `batch`'te gider.

## 4. Kabul hattı

Her kayıt için sırasıyla:

1. **Sürüm:** `schema_ver`, belgenin güncel şema sürümüne eşit olmalı ([05](05-hash-ve-surumleme.md) §3.4).
2. **Kilit:** Aktör `agent` ise kilitli bir yola dokunmamalı (§5).
3. **Uygula:** Operasyonlar sırayla uygulanır; `batch` içindekiler dahil.
4. **Doğrula:** Sonuç durumu ayrıştırma ([01](01-kanonik-kodlama.md) §8) ve yapısal kurallara ([02](02-belge-modeli.md) §11) uymalı.
5. **Çöz:** Sonuç durumu çözülebilir olmalı ([03](03-kisit-dili.md) §6).
6. **Kabul:** Sunucu `seq` verir, kaydı günlüğe yazar.

Herhangi bir adım başarısız olursa kayıt **bütünüyle reddedilir**; durum değişmez. Ret, gönderene şunu döner: `op_id`, hata kodu ve ayrıntı. Ayrıntı, doğrulama hatalarının listesi ya da bir çelişki raporudur: zamanınki `conflict` ([03](03-kisit-dili.md) §7.4), uzayınki `space_conflict` alanında ([03](03-kisit-dili.md) §10.6).
- **Ayrıştırma** ilk hatada durur; ayrıntıda tek hata vardır.
- **Yapısal doğrulama** bütün hataları toplar. Liste, hatanın yoluna, sonra koduna göre bayt sırasıyla sıralanır. Ret kodu, listenin ilk hatasının kodudur. Böylece aynı kayıt her ev sahibinde aynı reddi alır.

**Ret kodları:**

| Adım | Kodlar | Tanımı |
|---|---|---|
| 1 | `schema_version` | Bu bölüm. Ayrıca 4. adımda: `schema` değeri `1` olan bir sonuç durumunda şema 2'nin bir yapısı ([02](02-belge-modeli.md) §0) |
| 2 | `locked`, `actor_not_allowed` | §5, §2 |
| 3 | `duplicate_id`, `not_found`, `root_immutable`, `unwritable_path`, `required_field`, `batch_shape` | §2, §3 |
| 4 | Ayrıştırma ve yapısal kodlar; şema 2'de `space_axis`, `space_keyframed`, `space_placement` | [01](01-kanonik-kodlama.md) §8, [02](02-belge-modeli.md) §11 |
| 5 | `infeasible`, `snap_blocked`, `keyframe_*`, `time_range`; şema 2'de `space_infeasible`, `space_range` | [03](03-kisit-dili.md) §7, §10 |

Doğrulamanın hangi crate'te koştuğu (`atelier-doc` mı, çözücüyü de çağıran motor mu) A1.2 ve A1.3'ün kararıdır. Senkron sunucusu masaüstüyle aynı kodu çalıştırır (ADR 0003).

## 5. Kilitler

Bir kilit ([02](02-belge-modeli.md) §9) yapay zekâ ajanlarına "buna dokunma" der.

- **Dokunma:** p yolu, L kilidinin yoluna dokunur, eğer biri ötekinin parça parça önekiyse.
  - Örnek: `nodes/title` kilidi, `nodes/title/props/text` yolunu kapsar.
  - Örnek: `nodes/title/props/text` kilidi, `nodes/title` düğümünün silinmesini de engeller.
- **Yapısal operasyonlar:** `insert_node`, `remove_node` ve `move_node`, `nodes/<id>` yoluna dokunmuş sayılır. Silme zincirleme olmadığı için (§2), kilitli bir torunu olan düğümü silmek o torunun da silinmesini gerektirir; o silme kilide takılır.
- **Ajan:** Aktörü `agent` olan bir kayıt kilitli bir yola dokunursa reddedilir (`locked`). Ajanlar `locks/…` yollarına da yazamaz; bir ajan kilidi kaldırıp düzenleme yapamaz.
- **Kullanıcı ve sistem:** Kilitlerden etkilenmez. Kullanıcı kilitli bir yeri düzenlerken editör onay ister (arayüz işi, A7).

## 6. Birleşme ve sıra

Birleşme ayrı bir algoritma değildir: **sunucu sırasıyla yeniden uygulama ve doğrulamadır.**

- **Sıra:** Sunucunun `seq`'i tek otoritedir. Bir kaydın `parent_seq`'i güncel `seq`'ten küçükse, sunucu kaydı yine de **güncel** durumun üstüne uygular (rebase) ve kabul hattından geçirir.
- **Son yazan kazanır:** Aynı yola yazan iki `set` için `seq` sırasında sonuncusu geçerlidir. Biri ötekinin öneki olmayan iki yol hiçbir zaman çakışmaz (`veri-mimarisi.md` §3.2). Önek ilişkisindeki iki yolda (ör. `constraints/c` ve `constraints/c/delta`) kayıtlar `seq` sırasıyla uygulanır; sonraki, öncekinin sonucunun üstüne yazar.
- **Çevrimdışı:** Bekleyen kayıtlar `hlc` sırasıyla tutulur. Bağlantı gelince sunucu durumunun üstüne sırayla yeniden uygulanır. Reddedilenler, ret raporuyla kullanıcıya gösterilir.
- **Tekrar:** Aynı `op_id` ikinci kez gelirse sunucu ilk sonucu döner, kaydı yeniden uygulamaz.
- **Kimlik ve sıra çakışması:** İki istemci aynı düğüm kimliğini ya da aynı `order` anahtarını üretebilir. O zaman ikinci kayıt `duplicate_id` ya da `duplicate_order` ile reddedilir. İstemci yeni bir anahtar üretip kendiliğinden yeniden gönderir; bu mekanik bir çakışmadır ve kullanıcıya gösterilmez.

## 7. Dallar

- **Öneri dalı:** Ana dalın bir `seq`'inden ayrılır ve kendi `seq` dizisini tutar (`cekirdek-mimari.md` §3).
- **Kabul:** Dalın kayıtları, ana dalın **güncel** başının üstüne sırayla yeniden uygulanır. Her kayıt aynı kabul hattından geçer.
- **Kısmi kabul:** Kayıtların bir alt kümesini uygulamaktır. Bir `batch` bölünmez.
- **Varyasyon dalları** (en-boy, dil, süre) aynı mekanizmayla çalışır.

## 8. Test

A1.2'nin bitti tanımı için asgari testler:

| Test | Ne kanıtlar |
|---|---|
| Rastgele geçerli kayıt dizileri iki bağımsız yeniden oynatmada aynı hash'i verir | Uygulama saftır |
| Anlık görüntü + kalan kayıtlar = baştan yeniden oynatma, bayt bayt | Anlık görüntü güvenlidir |
| Aynı yola eşzamanlı yazılar, `seq` sırasına göre aynı sonuca varır | Son yazan kazanır kuralı belirlenimcidir |
| Bulanık kayıt ve belge girdisi ayrıştırıcıyı ve uygulayıcıyı çökertmez | Her girdi ya kabul ya da kodlu ret |
| `ornekler/` altındaki her belge, tek bir doğuş `batch`'iyle kurulabilir ve aynı kanonik baytları verir | Örnekler operasyonlarla tutarlıdır |
| Şema 1 örneklerinin her biri `migrate_schema` kaydıyla beklenen şema 2 baytlarına göçer; bekleyen şema 1 kayıtları kayıt göçüyle şema 2'ye çevrilir ([05](05-hash-ve-surumleme.md) §3.4) | Göç belirlenimci ve toplamdır |
