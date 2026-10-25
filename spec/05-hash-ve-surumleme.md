# 05 · Durum Hash'i ve Şema Sürümleme

> Durum hash'i; hash raporunun, adlandırılmış sürümlerin ve önbellek anahtarlarının temelidir (`veri-mimarisi.md` §3.3). Şema sürümleme, bu hash'in ve bu şartnamenin zaman içinde nasıl değiştiğini tanımlar.

---

## 1. Durum hash'i

| | |
|---|---|
| **Girdi** | Kök belge kaydının kanonik bayt dizisi ([01](01-kanonik-kodlama.md) §7) |
| **İşlev** | BLAKE3, `derive_key` kipi |
| **Bağlam dizgesi** | Tam olarak: `atelier 2026-10-23 intent document state hash v1` |
| **Çıktı** | 32 bayt; 64 karakter küçük harf onaltılık yazılır |

**Neden `derive_key`:**
- Aynı BLAKE3, varlıkların içerik adreslemesinde de kullanılır (`veri-mimarisi.md` §0 ilke 3).
- Bağlam olmasaydı, bir belgenin kanonik baytlarını varlık olarak yüklemek, belgenin durum hash'iyle aynı kimliği üretirdi.
- Bağlam dizgesi bu iki alanı ayırır. BLAKE3'ün belgelediği alan ayrımı yolu budur; dizge, önerilen "uygulama, tarih, amaç" biçimindedir.

**Bağlam dizgesi şema sürümüyle değişmez.** Şema sürümü zaten hash'lenen baytların içindedir (`schema` alanı). Dizge yalnızca hash'in **yapısı** değişirse değişir; o zaman sonundaki `v1`, `v2` olur.

**Şema 2'de de aynıdır:** kanonik kodlama ([01](01-kanonik-kodlama.md) §7), işlev, bağlam dizgesi ve kapsam değişmez. Şema 2'nin yeni alanları (`film.shutter`, `film.grain`, `table` türündeki varlık yuvası, `align` ve `gap` kısıtları) belgenin öbür alanları gibi hash'e girer. Aynı içerik şema 1'de ve şema 2'de farklı hash verir, çünkü `schema` alanı farklıdır (§3.1). **Şema 3'te de** (`film.camera`, katmanın `depth_milli`'si) aynı kural geçerlidir.

**Bağımsız doğrulama:**
1. Belgenin kanonik baytlarını bir JCS uygulamasıyla üret ([01](01-kanonik-kodlama.md) §7).
2. Şu komutu çalıştır:

```bash
b3sum --derive-key "atelier 2026-10-23 intent document state hash v1" belge.kanonik.json
```

**Kapsam:**

| Hash'e girer | Hash'e girmez |
|---|---|
| Şema sürümü, düğümler, kısıtlar, token'lar, varlık yuvaları ve hash'leri, kilitler | Günlük zarfı (`seq`, aktör, `hlc`), belge ve dal kimliği, çözülmüş zamanlar, motor sürümü, render arka ucu. Bunlar provenance kaydındadır (`veri-mimarisi.md` §5.1) |

**Sonuç:** Bir kilit eklemek ya da bir `cause` metnini düzeltmek hash'i değiştirir, pikseller değişmese bile.
- Durum hash'i **belgenin** kimliğidir.
- **Karelerin** kimliği kare hash'leridir (A2.4).
- Cerrahi düzenlemede kapsam dışı karelerin değişmediğinin kanıtı kare hash'leriyle verilir (FELSEFE ilke 7, SRK-07).

**Altın değerler:** A1.2, `ornekler/` altındaki her belgenin kanonik bayt dizisini ve durum hash'ini altın test olarak sabitledi (`crates/atelier-doc/tests/golden/`, 2026-10-24). Sonraki her değişiklik bu değerlere karşı ölçülür; birinin değişmesi ya yeni bir şema sürümüdür ya da yeni bir hash yapısıdır (§3.2). **Tek istisna:** A2.2, şema 1 henüz depo dışına çıkmamışken `film.language` alanını şema 1'e ekledi ve altın değerleri yeniledi (2026-10-24, kullanıcı onayı, [ADR 0035](../docs/adr/0035-film-dili-sema-1e.md)). İlk yayından sonra §3.2 istisnasız uygulanır.

| Belge | Kanonik bayt | Durum hash'i |
|---|---|---|
| `01-tek-baslik` | 2069 | `46c3adfa046a1903aa735b28e1d897f3a761bd4f80a83e8f3871765692c6e60d` |
| `02-kart-basliktan-sonra` | 4201 | `fc959ba571e97c0a77898e3b50e62a99e599db060f25d559229a22dd53e54a9e` |
| `03-m2-0001-54-67` | 10 074 | `6fb370bd07261235938e931cd2124d6c823c1031900b241a2895fdbbd1038b67` |
| `04-celiski` | 4201 | `5b3b9e657fa592c2139a0ec9905d0b875c2259afc7551705b78544c24a7815bf` |
| `05-elle-sabitleme` | 2958 | `54294d4ef9b580d68408227c8768dedc41b43462b58b02795e7f34610813bfcf` |

Bayt sayıları A1.5'te düzeltildi (2026-10-25): tablo A2.2'den önceki sayıları gösteriyordu; `"language":"tr",` her belgeye 16 bayt ekledi, hash'ler o gün yenilenmişti. Altın dosyalar ve hash'ler değişmedi.

**Şema 2'nin altın değerleri** (A1.5, 2026-10-25): iki yeni örnek ve beş örneğin göçten sonraki hâli (§3.4). Göçürülmüş baytlar `crates/atelier-doc/tests/golden/sema-2/` altında; şema 1 baytlarından tek farkları `"schema":2`'dir.

| Belge | Kanonik bayt | Durum hash'i |
|---|---|---|
| `06-veri-tablosu` | 5506 | `6f6dcd66a19908c0972de60e23091158dbb8eef60a033f2953539fb2bc44dd19` |
| `07-uzamsal` | 4090 | `527c65e72ac505b92e7fe66468fffc0fa827f091eac192c8485852e22b86d2aa` |
| `01-tek-baslik`, göçten sonra | 2069 | `5bea752096f1f334d7dc7abae23311f6e019d78490a15392100fa7082b7344ae` |
| `02-kart-basliktan-sonra`, göçten sonra | 4201 | `8f5e274f69e42cca57bdd1db4e88f503ba3814a4aab734c6148bed1249eced78` |
| `03-m2-0001-54-67`, göçten sonra | 10 074 | `57379d53d8e3edcbb6d5a4b42eb789c54da01f168f8dffd97abb80f99da60441` |
| `04-celiski`, göçten sonra | 4201 | `32750bc889c9cf713afe7023171422a931bf2d32af36486ee04deec272e2f997` |
| `05-elle-sabitleme`, göçten sonra | 2958 | `72c4c1541bb08c487284c4d327890b1764f8e64d2d2546a7ea7cbdee3fcef87b` |

**Şema 3'ün altın değerleri** (3.3c, 2026-10-25): kamerayı ve derinliği taşıyan yeni örnek ve yedi şema 2 belgesinin göçten sonraki hâli (§3.4). Göçürülmüş baytlar `crates/atelier-doc/tests/golden/sema-3/` altında; şema 2 baytlarından tek farkları `"schema":3`'tür.

| Belge | Kanonik bayt | Durum hash'i |
|---|---|---|
| `08-kamera` | 3242 | `22cd909879cd4aebb409fe871cd192acc49be93848ad9f165a8ae5e71d419c9b` |
| `01-tek-baslik`, iki göçten sonra | 2069 | `2f4886abade3cb1d1026fe8ecfe78f182ac60390ce5d0b4684937fef0c69321a` |
| `02-kart-basliktan-sonra`, iki göçten sonra | 4201 | `d78505a57609326596c0104e11189e4aeed2d66fa61a4bae5abe29ba19bd6462` |
| `03-m2-0001-54-67`, iki göçten sonra | 10 074 | `6c84bd58517769b9937568deaab9b5fc266eae9b1d10f6a896e7e2dc62c80c7d` |
| `04-celiski`, iki göçten sonra | 4201 | `2d09b0a90d2da09ca46aadce2c190c9484c9199ff601ceaeb32ef9a0d799727f` |
| `05-elle-sabitleme`, iki göçten sonra | 2958 | `b37d4297dcb95b16509d323ba2d36fe9a93d3522b8c23953caca31d1d401301f` |
| `06-veri-tablosu`, göçten sonra | 5506 | `5b583248a62ab390553864ffcb5ab4685f9822b405243d2ddc5f0d5da75bd408` |
| `07-uzamsal`, göçten sonra | 4090 | `57107c7f0f941048267c3ed9f8b276216b76f642fc907cf43e98023895ededb6` |

Örnek 06'nın tablo varlığı (`ornekler/tablolar/06-dither-bantlari.json`, 263 bayt) düz BLAKE3 ile `62d9288be2fb97d410b5b678ab09f88a219395032502ee84cadb651dd02fbf03`'tür; belgedeki `assets/dither_bands/hash` budur.

- **Kanonik baytlar bağımsız doğrulandı:** Python'un sıralı anahtarlı, boşluksuz JSON çıktısı (JCS'nin bu alandaki eşdeğeri) yedi belgede ve tablo dosyasında da bayt bayt aynı çıktı.
- **Hash işlevi doğrulandı:** Kullanılan BLAKE3 uygulaması, BLAKE3'ün resmî `derive_key` test vektörlerini veriyor. `b3sum` bu makinede kurulu değildi; komutla bağımsız doğrulama henüz yapılmadı.

## 2. Hash alanları

Her hash türü kendi alanındadır. Yeni bir tür kendi bağlam dizgesini alır.

| Ne | Girdi | İşlev | Sahibi |
|---|---|---|---|
| Varlık | Dosyanın baytları | Düz BLAKE3 (`b3sum`'ın varsayılanı) | `veri-mimarisi.md` §2 |
| Tablo varlığı (şema 2) | Tablonun kanonik baytları ([02](02-belge-modeli.md) §8.1) | Düz BLAKE3; öbür varlıklarla aynı alan | [02](02-belge-modeli.md) §8.1 |
| Belge durumu | Kanonik baytlar | `derive_key`, `atelier 2026-10-23 intent document state hash v1` | Bu bölüm |
| Kare | Karenin boyutu ve 16 bit sRGB kodları | `derive_key`, `atelier 2026-10-24 frame hash v1` | Aşağıda; [ADR 0050](../docs/adr/0050-kare-hashi-ve-hash-raporu.md) |

### Kare hash'i

| | |
|---|---|
| **Girdi** | Genişlik ve yükseklik, `u32` küçük uçlu; ardından karenin 16 bit RGB kodları, `u16` küçük uçlu. Satırlar yukarıdan aşağı, piksel içinde R, G, B |
| **İşlev** | BLAKE3, `derive_key` kipi |
| **Bağlam dizgesi** | Tam olarak: `atelier 2026-10-24 frame hash v1` |
| **Çıktı** | 32 bayt; 64 karakter küçük harf onaltılık yazılır |

**Neden kodlar:**
- Kodlar karenin motordan çıktığı hâlidir: PNG'nin örnekleri ve video kodlayıcısının girdisi bunlardır. Aynı hash, aynı PNG pikselleri ve aynı video karesi demektir.
- Doğrusal ya da kodlanmış f32 tampon hash'lenmez. Nicelemenin altında kalan bir fark (son bitte bir ulp) çıktıyı değiştirmez; kimliği de değiştirmemelidir.
- Boyut girdidedir: aynı örnekler başka bir boyutta başka bir karedir.

**Kapsam:**

| Hash'e girer | Hash'e girmez |
|---|---|
| Boyut ve kodlar | Kare numarası, belgenin durum hash'i, render kaydı (arka uç, sürücü, işletim sistemi), PNG'nin ve video dosyasının baytları. Bunlar hash raporundadır |

- Kare hash'i arka uca bağlıdır: aynı belge başka bir GPU arka ucunda başka bir hash verebilir (`cekirdek-mimari.md` §7). Söz, aynı arka uçta bit bit aynılıktır.

**Bağımsız doğrulama:** 1280 × 720 bir kare için, boyut baytları ve PNG'nin örnekleri (FFmpeg 16 bit küçük uçlu RGB'ye çözer):

```bash
{ printf '\x00\x05\x00\x00\xd0\x02\x00\x00'; ffmpeg -v error -i kare.png -f rawvideo -pix_fmt rgb48le -; } | b3sum --derive-key "atelier 2026-10-24 frame hash v1"
```

Bir test aynı yolu izler: FFmpeg PNG'yi çözer, baytlar boyutla birlikte hash'lenir, motorun hash'iyle karşılaştırılır (`crates/atelier-engine/tests/frames/report.rs`). `b3sum` bu makinede kurulu olmadığı için komutun kendisi henüz koşulmadı.

**Hash raporu:** Bir render'ın bütün kare hash'leri, belgenin durum hash'i, kare aralığı, bu bağlam dizgesi ve render kaydı (determinizm sabitleri) tek bir rapordur ([ADR 0050](../docs/adr/0050-kare-hashi-ve-hash-raporu.md)). Bir düzenlemenin kapsam dışı karelere dokunmadığının kanıtı, iki raporun o karelerde aynı hash'leri vermesidir.

## 3. Şema sürümleme

### 3.1 `schema` alanı

Pozitif bir tam sayıdır; bu şartname **3**'tür, motor **1** ve **2**'yi de okur. Hash'e girer. Aynı içerik farklı şema sürümünde farklı bir belgedir, çünkü aynı alanlar farklı anlamlara gelebilir.

### 3.2 Ne zaman yeni sürüm

| Değişiklik | Yeni sürüm? |
|---|---|
| Alan eklemek, isteğe bağlı olsa bile | Evet. Okuyucular bilinmeyen alanı reddeder ([01](01-kanonik-kodlama.md) §8). Eski bir motorun anlamadığı alanı sessizce yok sayması, filmi sessizce değiştirmek olurdu |
| Alan kaldırmak ya da yeniden adlandırmak | Evet |
| Bir aralığı, birimi ya da enum değerlerini değiştirmek | Evet |
| Anlamı değiştirmek: okuma süresi formülü, yapıştırma kuralı, niceleme, örtük kısıtlar | Evet, alanlar aynı kalsa bile |
| Unicode sürümünü yükseltmek ([01](01-kanonik-kodlama.md) §3.1) | Evet. NFC ve "atanmış mı" kararları değişebilir |
| Yeni bir primitif ya da primitif sürümü | Hayır. Primitifler kendi sürümlerini taşır (`text@2`) |
| Yeni bir kütüphane token'ı | Hayır. Token belgeye değeriyle kopyalanır |
| Şartname metninde yazım ya da açıklama düzeltmesi | Hayır |
| Kanonik kodlama kuralları ([01](01-kanonik-kodlama.md) §7) | Değişmemesi hedeflenir. Değişirse yeni bir hash yapısıdır (bağlam dizgesi `v2`) ve ayrı bir ADR gerekir |

### 3.3 Uyum

- Motor yalnızca bildiği sürümleri okur.
- Daha yeni sürümlü bir belgeyi açmaz; "bu belge daha yeni bir sürümle yazıldı" der. Hiçbir zaman kısmen açmaz.

### 3.4 Göç

N'den N+1'e her geçiş, iki saf işlevle birlikte yayımlanır:

| İşlev | Ne yapar | Şartı |
|---|---|---|
| **Durum göçü** | Bir N belgesini bir N+1 belgesine çevirir | Toplamdır: geçerli ve çözülebilir her N belgesini geçerli ve çözülebilir bir N+1 belgesine çevirir. Bunu sağlayamayan bir değişiklik bu biçimde yayımlanamaz |
| **Kayıt göçü** | Bekleyen bir N kaydını N+1 kaydına çevirir | Çeviremediği kayıt reddedilir ve kullanıcıya gösterilir |

- **Günlükte:** Göç, `migrate_schema` kaydı olarak yazılır ([04](04-operasyonlar.md) §2). Aktörü `system`'dir. Yeniden oynatma bu kaydı aynı işlevle uygular, böylece göç de belirlenimcidir. Göçten sonraki her kayıt N+1'dir.
- **Sunucu:** Belgenin güncel sürümünden farklı sürümlü bir kaydı reddeder. Eski sürümdeki bir istemci önce güncellenir, sonra bekleyen kayıtlarını kayıt göçüyle çevirir.
- **Test:** Her göç altın testle gelir. `ornekler/` ve altın setteki her N belgesi, beklenen N+1 belgesine bayt bayt dönüşmelidir.

#### Şema 1 → 2

Şema 2 yalnızca ekler ([02](02-belge-modeli.md) §0): isteğe bağlı iki film alanı, bir varlık türü, iki kısıt türü. Şema 1'in hiçbir alanı kaldırılmaz, yeniden adlandırılmaz, anlamı değişmez. Bu yüzden iki göç de en küçük biçimindedir ([ADR 0087](../docs/adr/0087-sema-2-icerik-ve-goc.md)):

| İşlev | Ne yapar |
|---|---|
| **Durum göçü** | `schema` alanını `1`'den `2`'ye çevirir; başka hiçbir bayta dokunmaz. Kanonik baytlarda değişen tek şey `"schema":1` → `"schema":2`'dir |
| **Kayıt göçü** | Kaydın `schema_ver`'ini `1`'den `2`'ye çevirir; operasyon aynı kalır. Şema 1'in her operasyonu, her yolu ve her değeri şema 2'de aynı anlamdadır. `migrate_schema` kaydı göçürülmez: göç bir kez, sunucuda yazılır |

- **Toplamlık:** Geçerli ve çözülebilir her şema 1 belgesi, göçten sonra geçerli ve çözülebilir bir şema 2 belgesidir ve **aynı çözümü** verir: şema 2'nin yapılarından hiçbirini taşımaz, şema 1'in kuralları değişmedi. Kabul hattı göç kaydını öbür kayıtlar gibi doğrular ve çözer ([04](04-operasyonlar.md) §4).
- **Geri göç yok.** Şema 2 belgesi şema 1'e çevrilmez; yeni bir yapı taşıyorsa çevrilemez de.
- **Altın test:** beş örneğin şema 2 baytları ve hash'leri §1'de; göç kaydının çıktısı bunlara bayt bayt eşittir.

#### Şema 2 → 3

Şema 3 yalnızca ekler ([02](02-belge-modeli.md) §0): filmin kamerası (`film.camera`) ve katmanın derinliği (`depth_milli`), ikisi de isteğe bağlı. Şema 2'nin hiçbir alanı kaldırılmaz, yeniden adlandırılmaz, anlamı değişmez. Göç 1 → 2'ninkiyle aynı biçimdedir ([ADR 0096](../docs/adr/0096-sema-3-film-kamerasi.md)):

| İşlev | Ne yapar |
|---|---|
| **Durum göçü** | `schema` alanını `2`'den `3`'e çevirir; kanonik baytlarda değişen tek şey `"schema":2` → `"schema":3`'tür |
| **Kayıt göçü** | Kaydın `schema_ver`'ini `2`'den `3`'e çevirir; operasyon aynı kalır. `migrate_schema` kaydı göçürülmez |

- **Basamak basamak:** Göç bir sürüm atlar (`to` = `from + 1`); şema 1 belgesi önce 2'ye, sonra 3'e göçer, her biri ayrı bir `migrate_schema` kaydıyla.
- **Toplamlık:** Geçerli ve çözülebilir her şema 2 belgesi, göçten sonra geçerli ve çözülebilir bir şema 3 belgesidir ve **aynı çözümü** verir: kamera ve derinlik taşımaz; kamerasız belgenin karesi bit bit aynıdır.
- **Altın test:** yedi şema 2 belgesinin şema 3 baytları ve hash'leri §1'de; göç kaydının çıktısı bunlara bayt bayt eşittir. Örneklerin çözümü göçten önce ve sonra aynıdır (`atelier-solver`).

### 3.5 Tarihî hash'ler

- Adlandırılmış bir sürüm ("müşteriye gönderilen") bir `seq`'e ve o andaki durum hash'ine bağlıdır.
- O hash'i yıllar sonra yeniden üretebilmek için, yayımlanmış her şema sürümünün **okuma yolu** motorda kalır: ayrıştırma, doğrulama, operasyon uygulama, kanonik kodlama. Yazma yalnızca güncel sürümle yapılır.
- Eski bir sürümü **aynı karelerle** yeniden render etmek ayrı bir sözdür. Bu, provenance'taki motor sürümüyle ve sabit render imajıyla yapılır (`veri-mimarisi.md` §5.1, A8.4).

### 3.6 Sürüm geçmişi

| Sürüm | Tarih | Değişiklik |
|---|---|---|
| 1 | 2026-10-23 | İlk sürüm (A1.1) |
| 2 | 2026-10-25 | Obtüratör (`film.shutter`), film geneli gren (`film.grain`), tablo varlığı (`table`, `atelier.table@1`), uzamsal fark kısıtları (`align`, `gap`); göç §3.4 (A1.5, ADR [0087](../docs/adr/0087-sema-2-icerik-ve-goc.md)–[0089](../docs/adr/0089-tablo-varligi-ve-bicimi.md)) |
| 3 | 2026-10-25 | Filmin kamerası (`film.camera`: `x`, `y`, `zoom` anahtar kareleri, kesmeler), katmanın derinliği (`depth_milli`); göç §3.4 (3.3c, ADR [0096](../docs/adr/0096-sema-3-film-kamerasi.md)) |
