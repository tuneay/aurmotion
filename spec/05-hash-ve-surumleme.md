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

**Altın değerler:** A1.2, `ornekler/` altındaki her belgenin kanonik bayt dizisini ve durum hash'ini altın test olarak sabitledi (`crates/atelier-doc/tests/golden/`, 2026-10-24). Sonraki her değişiklik bu değerlere karşı ölçülür; birinin değişmesi ya yeni bir şema sürümüdür ya da yeni bir hash yapısıdır (§3.2).

| Belge | Kanonik bayt | Durum hash'i |
|---|---|---|
| `01-tek-baslik` | 2053 | `8aee74e9bd5363643c1fa751ca04f6240cd65570a2bd3472c747c249da1c441b` |
| `02-kart-basliktan-sonra` | 4185 | `10e8872318d56ff8f9894759e87c1fe9b01428e2a78076a0f12607692bce2e3c` |
| `03-m2-0001-54-67` | 10 058 | `935124056e4c93d6144ee58b8f7b1728a770b66bb74cd3dc174b2561f42c8fc8` |
| `04-celiski` | 4185 | `da5153eaddb2cb30060031125d20be6ab631cd84cc7b4c69413812442e23abfb` |
| `05-elle-sabitleme` | 2942 | `3db9df3453f5c82ba7656c3941d7ab94bac4ec41540b4f6406c84e8c3ca05833` |

- **Kanonik baytlar bağımsız doğrulandı:** Python'un sıralı anahtarlı, boşluksuz JSON çıktısı (JCS'nin bu alandaki eşdeğeri) beş belgede de bayt bayt aynı çıktı.
- **Hash işlevi doğrulandı:** Kullanılan BLAKE3 uygulaması, BLAKE3'ün resmî `derive_key` test vektörlerini veriyor. `b3sum` bu makinede kurulu değildi; komutla bağımsız doğrulama henüz yapılmadı.

## 2. Hash alanları

Her hash türü kendi alanındadır. Yeni bir tür kendi bağlam dizgesini alır.

| Ne | Girdi | İşlev | Sahibi |
|---|---|---|---|
| Varlık | Dosyanın baytları | Düz BLAKE3 (`b3sum`'ın varsayılanı) | `veri-mimarisi.md` §2 |
| Belge durumu | Kanonik baytlar | `derive_key`, `atelier 2026-10-23 intent document state hash v1` | Bu bölüm |
| Kare | A2.4 tanımlar | `derive_key`, kendi bağlam dizgesiyle | A2.4 |

## 3. Şema sürümleme

### 3.1 `schema` alanı

Pozitif bir tam sayıdır; bu şartname **1**'dir. Hash'e girer. Aynı içerik farklı şema sürümünde farklı bir belgedir, çünkü aynı alanlar farklı anlamlara gelebilir.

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

### 3.5 Tarihî hash'ler

- Adlandırılmış bir sürüm ("müşteriye gönderilen") bir `seq`'e ve o andaki durum hash'ine bağlıdır.
- O hash'i yıllar sonra yeniden üretebilmek için, yayımlanmış her şema sürümünün **okuma yolu** motorda kalır: ayrıştırma, doğrulama, operasyon uygulama, kanonik kodlama. Yazma yalnızca güncel sürümle yapılır.
- Eski bir sürümü **aynı karelerle** yeniden render etmek ayrı bir sözdür. Bu, provenance'taki motor sürümüyle ve sabit render imajıyla yapılır (`veri-mimarisi.md` §5.1, A8.4).

### 3.6 Sürüm geçmişi

| Sürüm | Tarih | Değişiklik |
|---|---|---|
| 1 | 2026-10-23 | İlk sürüm (A1.1) |
