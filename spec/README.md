# Niyet Belgesi Şartnamesi (şema 2)

> **Durum:** Kabul edildi (A1.1; yazım 2026-10-23, kullanıcı onayı 2026-10-24). Şema sürümü 1. A1.2'de uygulama sırasında bulunan boşluklar kullanıcı onayıyla dolduruldu (2026-10-24): `wrong_type` kodu, 64 düzey derinlik sınırı, yol ve UUID dilbilgisi, `pin.at_ms` aralığı, ret ayrıntısının sırası. Anlam değişmedi; şema sürümü 1 kalır. A2.2'de, şema 1 yayımlanmadan önce, `film.language` zorunlu alanı eklendi; altın hash'ler yenilendi (2026-10-24, kullanıcı onayı, [ADR 0035](../docs/adr/0035-film-dili-sema-1e.md)). **Şema 2** (A1.5, 2026-10-25; kurucu devri: oturum kararı): obtüratör, film geneli gren, tablo varlığı ve uzamsal fark kısıtları; şema 1'den deterministik göç. Şema 1 değişmedi ve okunmaya devam eder ([ADR 0087](../docs/adr/0087-sema-2-icerik-ve-goc.md)–[0089](../docs/adr/0089-tablo-varligi-ve-bicimi.md)). **Şema 3** (3.3c, 2026-10-25; kurucu devri: oturum kararı): filmin kamerası (`film.camera`: anahtar kareler, kesmeler) ve katmanın derinliği (`depth_milli`); şema 2'den tek baytlık göç. Şema 1 ve 2 değişmedi ve okunmaya devam eder ([ADR 0096](../docs/adr/0096-sema-3-film-kamerasi.md)).
> **Ne:** aurmotion'ın kalbi olan niyet belgesinin bağlayıcı tanımı: tipler, kısıt dili, operasyonlar, kanonik kodlama, durum hash'i ve şema sürümleme. `atelier-doc` (A1.2) ve `atelier-solver` (A1.3) bu metnin uygulamasıdır. Metinle kod ayrışırsa hata koddadır; metin yanlışsa önce metin düzeltilir.
> **Kaynaklar:** [`cekirdek-mimari.md`](../docs/cekirdek-mimari.md) §2–§4 ve §8.1, [`veri-mimarisi.md`](../docs/veri-mimarisi.md) §3, [`mimari.md`](../docs/mimari.md) §2–§3, ADR [0001](../docs/adr/0001-motor-cekirdegi-rust.md)–[0003](../docs/adr/0003-semaya-bagli-operasyon-gunlugu.md). Bu adımın kararları: ADR [0016](../docs/adr/0016-rust-tiplerinden-typescript-ve-json-schema.md), [0017](../docs/adr/0017-kanonik-kodlama-ve-zaman.md), [0018](../docs/adr/0018-kisit-dili-fark-kisitlari.md).

---

## Dosyalar

Her dosya tek bir konunun sahibidir.

| # | Dosya | Sahip olduğu konu | Uygulayan |
|---|---|---|---|
| 1 | [`01-kanonik-kodlama.md`](01-kanonik-kodlama.md) | Değer modeli, birimler, zaman, kareye niceleme, kanonik bayt dizisi | A1.2 |
| 2 | [`02-belge-modeli.md`](02-belge-modeli.md) | Düğümler, özellikler, hareket niyetleri, elle sabitlenmiş anahtar kareler, token'lar, varlıklar (tablo varlığı dahil), obtüratör ve gren, filmin kamerası ve katmanın derinliği, kilitler, doğrulama | A1.2, A1.5, 3.3c |
| 3 | [`03-kisit-dili.md`](03-kisit-dili.md) | Çapalar, örtük ve açık kısıtlar, okuma süresi, vuruşa yapıştırma, en erken çözüm, çelişki raporu; uzamsal fark kısıtları (§10) | A1.3, A1.5 |
| 4 | [`04-operasyonlar.md`](04-operasyonlar.md) | Günlük kaydı, operasyon türleri, yollar, kilitler, birleşme, dallar | A1.2, A1.5, 3.3c |
| 5 | [`05-hash-ve-surumleme.md`](05-hash-ve-surumleme.md) | Durum hash'i, alan ayrımı, şema sürümleri ve göç | A1.2, A1.5, 3.3c |
| — | [`ornekler/`](ornekler/README.md) | Elle yazılmış yedi belge ve beklenen çözümleri; M2 bölümü, tablo varlığı ve uzamsal yerleşim dahil | A1.2, A1.3 ve A1.5 altın testleri |

## Bağlayıcı dil

Bu şartnamede **zorunlu**, **yasak** ve **serbest** kelimeleri bağlayıcıdır. "Öneri" diye işaretlenen her şey bağlayıcı değildir; uygulayan adım ölçerek karar verir.

## Altı ilke

Şartnamenin geri kalanı bu altı ilkenin ayrıntısıdır.

1. **Bir değer, bir bayt dizisi.** Aynı belge her ev sahibinde (masaüstü, senkron sunucusu, render işçisi; Rust ve TypeScript) aynı baytlara kodlanır. Belgede kayan noktalı sayı, `null` ve varsayılan değer yoktur ([01](01-kanonik-kodlama.md), ADR 0017).
2. **Zaman kare değil, milisaniye ve vuruştur.** Kare, render'ın birimidir; niyetin değil. Aynı belge 30 ve 60 fps'te aynı filmdir ([01](01-kanonik-kodlama.md) §6).
3. **Belge kendi kendine yeterlidir.** Kullandığı token'ların değerlerini içinde taşır. Dış dünyaya yalnızca değişmez sürümle (`text@1`) ve içerik hash'iyle bağlanır. Belgenin dışında bir şey değişti diye film sessizce değişmez ([02](02-belge-modeli.md) §0).
4. **Kısıt dili fark kısıtlarıdır.** Her kısıt iki an (şema 2'de iki konum) arasındaki farka sınır koyar. Böylece çözüm matematikle tanımlı ve tektir, kesin aritmetikle hesaplanır, çelişki her zaman en küçük bir açıklamayla raporlanır ([03](03-kisit-dili.md), ADR 0018).
5. **Geçerli belge her zaman çözülebilir.** Çelişki üreten bir kayıt günlüğe girmez; gerekçesiyle reddedilir ([04](04-operasyonlar.md) §4).
6. **Varsayılan yok.** Her alan yazılır. "Config verilmemiş yay" diye bir şey olmadığı gibi, yazılmamış bir süre ya da eğri de yoktur.

## Kapsam dışı (şema 2)

Bilinçli olarak dışarıda bırakılanlar. Her biri gerektiğinde yeni şema sürümüyle gelir ([05](05-hash-ve-surumleme.md) §3):

- **Ses:** müzik ve SFX düğümleri, olay-SFX eşlemesi, miks, kısma (A5). Yalnızca tempo haritası (vuruş ızgarası) var; M2 örneğinde müzik varlığı yok.
- **Uzamsal dilin sınırları** ([03](03-kisit-dili.md) §10.7): katmanın kutusu (metnin genişliği font şekillendirmesine bağlı), oranlı ilişki, ızgaraya yapıştırma, paralaks. Şema 2'de konum, hizalama, boşluk ve güvenli alan çizgileri var.
- **Kamera ve kamera grubu:** film düzeyinde kamera yok. A3.3'ün odaklaması (T18) katman grubuyla yazılır; yetmezse istek A1.5'ten sonraki bir şema sürümüne gelir ([ADR 0087](../docs/adr/0087-sema-2-icerik-ve-goc.md)).
- **Deterministik benzetim (`simulate`):** belgeye alan getirmez; mantık modülünün bir giriş noktasıdır, sözleşmenin ve çalışma zamanının işi (P5, P9; [ADR 0052](../docs/adr/0052-kodlu-primitif-ciktilari.md) §3).
- **Azaltılmış hareket:** Çözücü düzeyinde genel bir kuraldır (`cekirdek-mimari.md` §8.1; A1.3 ve A1.4). Sahne düzeyinde ayar şema 1'de yok.
- **Primitif biçimi:** A1.4'ün işi. Burada yalnızca bir primitifin şartnameye karşı yükümlülükleri var ([02](02-belge-modeli.md) §10).
- **Değişken tempo** ve birden çok tempo haritası.
- **Linter kuralları ve kalite kapıları:** `atelier-perception`'ın işi (A3.2). Burada yalnızca bağlantılar var.
- **İfadeler ve özel bileşen kodu.**

## Önceki belgelerle ilişki

- `docs/mimari.md` §2'deki IR örneği bu şartnameden önce yazıldı ve fikri gösteriyor. Bağlayıcı biçim buradadır. Başlıca farklar:
  - Süreler etiketli nesnedir (`{"beats": 8, "div": 1}`).
  - Token'a `@` önekiyle değil, alan türüyle başvurulur.
  - Kilitler yol tabanlıdır.
  - Ses alanları şema 1'de yok.
- `docs/cekirdek-mimari.md` v0.4 bu şartnameye göre güncellendi:
  - §2: `en_yakın(müzik.ölçü_başı, …)`, yalnızca ileri yapışan `sonraki(…)` oldu ([03](03-kisit-dili.md) §5).
  - §4: "Cassowary sınıfı" çözücü önerisinin yerini fark kısıtları aldı (ADR 0018).
  - §8.1: Süreler değil **anlar** nicelenir. Kare süresinin tam katı olan süreler aynı kalır; diğerleri başlangıca göre bir kare oynayabilir ([01](01-kanonik-kodlama.md) §6.4).
- `docs/veri-mimarisi.md` §3.1'deki kayıt zarfı kullanılır. Tek fark: `hlc`, JSON'da `{ms, counter}` olarak iki alandır ([04](04-operasyonlar.md) §1).
- "Döngüsel kısıt" ifadesi burada "karşılanamayan döngü" olarak kesinleşir ([03](03-kisit-dili.md) §7.1).
- "Özellik düzeyinde son yazan kazanır" kuralında özellik, yazılabilir bir yoldur. İstemci değiştirdiği en derin yolu yazar ([04](04-operasyonlar.md) §3).

## Sözlük eki

`CLAUDE.md` §8'e eklenen terimler:

| Belgede | Kodda |
|---|---|
| çapa | anchor |
| zaman boyutu: sar / doldur / sabit | timing: hug / fill / fixed |
| düzen: sıralı / paralel | arrange: sequence / parallel |
| geçiş bağı | bond |
| okuma penceresi | reading window |
| vuruş ızgarası, tempo haritası | beat grid, tempo |
| vuruşa yapıştırma | snap |
| elle sabitleme | pin |
| en erken çözüm | least solution |
| çelişki döngüsü | conflict cycle |
| toplu operasyon | batch |
| yol | path |
| kilit | lock |
| uzamsal çapa | spatial anchor |
| hizalama / yerleştirme | align |
| boşluk | gap |
| güvenli alan | safe area |
| tablo varlığı | table asset |
| obtüratör | shutter |
| film geneli gren | film grain |
| şema göçü | schema migration |
