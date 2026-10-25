# 01 · Kanonik Kodlama, Birimler ve Zaman

> Bu bölüm iki şeyi sabitler. Birincisi, belgede hangi değerlerin bulunabileceği: değer modeli, birimler, zaman. İkincisi, bu değerlerin tek bir bayt dizisine nasıl kodlandığı.
> Burada bırakılan her belirsizlik, ileride iki ev sahibi arasında farklı bir hash ya da farklı bir kare olarak geri döner. Bu yüzden bu bölüm şartnamenin en katı bölümüdür.
> Karar ve alternatifleri: ADR [0017](../docs/adr/0017-kanonik-kodlama-ve-zaman.md).

---

## 1. Değer modeli

Belgede yalnızca beş tür değer bulunur:

| Tür | JSON karşılığı | Not |
|---|---|---|
| Nesne | `{…}` | İki çeşidi var: **kayıt** (alanları şemada sabit) ve **harita** (anahtarı bir kimlik, değeri aynı türde) |
| Dizi | `[…]` | Yalnızca sırası anlamlı veriler için (ör. kelime listesi). Sırasız topluluklar haritadır |
| Metin | `"…"` | §3 |
| Tam sayı | `120` | §2 |
| Mantıksal | `true`, `false` | |

**Yasak olanlar:**
- `null`
- kesirli ya da üslü sayı (`0.5`, `1e3`, `1.0`)
- `-0`
- yinelenen anahtar
- kayıtta şemada olmayan alan

Belge kayan noktalı tek bir değer bile taşımaz. Kesir gereken her nicelik, birimi sabit bir tam sayıdır (§5).

## 2. Tam sayılar

- **Aralık:** [−(2⁵³ − 1), 2⁵³ − 1]. Bu, I-JSON'un (RFC 7493) güvenli aralığıdır. TypeScript'in `number` türü bu aralıkta kesindir; bu yüzden üretilen TypeScript tipleri değeri bozmadan taşır. Her alanın kendi, daha dar aralığı [02](02-belge-modeli.md)'dedir.
- **Yazım:** `-?(0|[1-9][0-9]*)`. Başta sıfır, `+` işareti ve `-0` yasaktır.
- **Ayrıştırma:** Sayı metinden doğrudan tam sayıya çevrilir; hiçbir aşamada kayan noktadan geçirilmez.

## 3. Metinler, kimlikler ve biçimli dizgeler

### 3.1 Metin

- **Kodlama:** UTF-8.
- **Unicode sürümü:** Şema 1 ve şema 2, **Unicode 16.0.0**'ı kullanır. NFC denetimi ve "atanmış mı" denetimi bu sürümün verisiyle yapılır.
  - Unicode 16.0.0'da atanmamış kod noktaları (genel kategori Cn) yasaktır.
  - Neden: Atanmamış bir kod noktası, farklı Unicode tabloları kullanan iki ev sahibinde farklı NFC kararı alabilir. Bir motor güncellemesi de aynı belgenin kararını değiştirebilirdi. Sürüm sabitlenince karar her yerde ve her zaman aynıdır.
  - Unicode sürümünü yükseltmek yeni bir şema sürümüdür ([05](05-hash-ve-surumleme.md) §3.2).
- **Normalleştirme:** NFC zorunludur. NFC olmayan metin reddedilir, sessizce normalleştirilmez. Sessiz normalleştirme, kullanıcının yazdığından farklı bir belgeyi hash'lemek olurdu. Girişte normalleştirme editörün ve beynin işidir.
- **Yasak karakterler:**
  - U+0000–U+001F denetim karakterleri. Tek istisna U+000A (satır sonu); o da yalnızca kullanıcıya görünen metinde (`{"text": …}`) serbesttir.
  - U+007F–U+009F.
  - U+2028 ve U+2029. Satır kırmak için U+000A kullanılır.
- **Uzunluk:** Kullanıcıya görünen metin ve açıklama alanları (`cause`, `intent` vb.) en az 1, en fazla 500 Unicode skaler değeridir. Boş açıklama yasaktır (HRK-20).

### 3.2 Kimlikler ve biçimli dizgeler

| Ad | Dilbilgisi | Kullanıldığı yer |
|---|---|---|
| `Id` | `^[a-z][a-z0-9_]{0,63}$` | Düğüm, kısıt, hareket, anahtar kare, varlık, kilit, özellik adları; enum değerleri |
| `TokenId` | `Id` parçaları noktayla; toplam ≤ 64: `spring.smooth` | Token haritası |
| `PrimitiveRef` | `^[a-z][a-z0-9_]{0,63}@[1-9][0-9]{0,8}$`: `text@1`. Sürümde başta sıfır yok; `text@01` yasak | Katmanın primitifi |
| `Anchor` | [03](03-kisit-dili.md) §1 | Kısıtlar ve anahtar kareler |
| `SpaceAnchor` | `<düğüm>.x`, `<düğüm>.y` ya da `film.<çizgi>`: `^[a-z][a-z0-9_]{0,63}\.(x\|y\|left\|center_x\|right\|safe_left\|safe_right\|top\|center_y\|bottom\|safe_top\|safe_bottom)$`. Çizgi adları yalnızca `film` için, `x` ve `y` yalnızca katman için anlamlıdır ([03](03-kisit-dili.md) §10.1); bu ayrım yapısal doğrulamadadır | Uzamsal kısıtlar (şema 2) |
| `Path` | [04](04-operasyonlar.md) §3 | Operasyonlar ve kilitler |
| `Order` | `^[0-9a-z]{1,64}$`, son karakter `0` olamaz | Kardeş sırası (kesirli indeks) |
| `Hash` | `^[0-9a-f]{64}$` | Varlık içerik hash'i |
| `Srgb` | `^#[0-9a-f]{6}$` | Renk token'ı. Büyük harf yasak; tek yazım olsun diye |
| `Language` | `^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}\|[0-9]{3}))?$` | BCP 47 dil etiketi: dil, isteğe bağlı yazı ve bölge, her biri tek yazımıyla (`tr`, `en-US`, `sr-Latn`). Film metninin dili |
| `Source` | `^[a-z0-9_.:@/-]{1,128}$` | Token'ın kaynağı (`atelier.motion@1`, `document`) |

- **Ayrılmış adlar:** Kök düğümün kimliği her zaman `film`'dir. Bir hareketin adı `start` ya da `end` olamaz, çünkü çapa yazımında bu adlar düğümün kendi çapalarıdır.
- **ASCII:** Bütün anahtarlar ve kimlikler ASCII'dir. Bayt sırası, UTF-16 sırası ve kod noktası sırası bu yüzden aynıdır (§7).

## 4. İsteğe bağlı alanlar ve varsayılanlar

- **Varsayılan değer yoktur.** Zorunlu bir alan her zaman yazılır. Okuyucu eksik bir alanı tahminle doldurmaz.
- **İsteğe bağlı alan** yalnızca yokluğun kendine ait bir anlamı olduğu yerde vardır. Örneğin `tempo` yoksa belgede vuruş ızgarası yoktur; varlığın `hash`'i yoksa varlık istenmiş ama henüz sağlanmamıştır. Yokluk, alanın hiç yazılmamasıdır.
- **Harita ve dizi alanları her zaman zorunludur;** boş olabilirler (`{}`, `[]`). Böylece "boş" ile "yok" arasında, aynı anlama gelip farklı hash veren iki yazım doğmaz.
- **Birlik türleri tek biçimle yazılır.** Örneğin `Time` ya `{"ms": …}` ya `{"beats": …, "div": …}` olur; ikisinin karışımı yasaktır.

## 5. Birimler

Kural: **Tek birimli bir alan, birimini adında taşır** (`duration_ms`, `size_px`, `bounce_milli`). **Birden çok birim alabilen bir değer etiketli nesnedir** (`{"ms": 120}`, `{"px": 40}`). Birimsiz sayı yalnızca sayaçtır (`{"int": 3}`).

| Nicelik | Birim | Yazım | Örnek |
|---|---|---|---|
| Süre ya da zaman farkı | milisaniye | `{"ms": n}` | `{"ms": -120}`: 120 ms örtüşme |
| Müzikal süre | vuruş, rasyonel | `{"beats": n, "div": d}` | `{"beats": 1, "div": 2}`: yarım vuruş |
| Mutlak an (elle sabitleme) | film başından milisaniye | `at_ms` | `2000` |
| Uzunluk ve konum | tasarım pikseli | `{"px": n}`, `*_px` | `{"px": 960}` |
| Oran: opaklık, ölçek, zıplama, bezier noktası, satır yüksekliği | binde bir (‰) | `{"milli": n}`, `*_milli` | `{"milli": 850}` = 0,85 |
| Harf aralığı | em'in binde biri | `tracking_milli_em` | `-15` = −0,015 em |
| Açı | derecenin binde biri | `{"mdeg": n}` | `90000` = 90° |
| Kare hızı | rasyonel | `{"num": p, "den": q}` | `{"num": 30000, "den": 1001}` |
| Tempo | BPM'in binde biri | `bpm_milli` | `90000` = 90 BPM |
| Renk | sRGB, onaltılık | `"#rrggbb"`; yalnızca token içinde | `"#f2efe8"` |
| Font ağırlığı | `wght` ekseni değeri | `weight` | `600` |

- **Tasarım pikseli:** Kanvasın koordinat birimidir. Render ölçeği çıktı çözünürlüğünü belirler: 1920×1080'lik bir kanvas 4K'ya 2× ölçekle çıkar. Alt piksel gerekiyorsa kanvasın kendisi büyütülür (3840×2160 tasarım alanı).
- **Rasyonel sayılar** her zaman en sade biçimde yazılır: `ebob(|n|, d) = 1`, payda ≥ 1. Pay 0 ise payda 1'dir. `{"beats": 2, "div": 2}` yasaktır; doğrusu `{"beats": 1, "div": 1}`.

## 6. Zaman

### 6.1 Belgede kare yoktur

Belge zamanı **milisaniye** ve **vuruş** olarak tutar. Kare sayısı belgenin hiçbir yerinde geçmez.

- **Neden kare değil:**
  - Aynı belge farklı kare hızlarında çıkar: önizleme 30 fps, final 60 fps, sosyal varyant 30 fps.
  - Süre kare cinsinden yazılsaydı, kare hızı değişince film uzar ya da kısalırdı.
  - Kare render'ın birimidir. Çözücü anları kareye en sonda oturtur (§6.4).
- **Neden milisaniye (daha ince bir birim değil):**
  - 1000 fps'nin altındaki her kare hızında kareler arası süre 1 ms'den uzundur. Bir karenin anı ms'ye yuvarlanıp geri çevrildiğinde yuvarlama hatası en fazla 0,5 ms'dir; bu da kare aralığının yarısından kısadır. Sonuç: her kare tek bir tam sayı ms ile adreslenir. Örneğin 60 fps'te 3251. kare 54 183 ms'dir ve 54 183 ms yine 3251. kareye düşer.
  - İnsanlar ve modeller niyeti ms ile düşünür: "120 ms örtüşsün", "yay 0,5 sn".
- **Neden ayrıca vuruş:**
  - Müzikal süre kesin bir rasyoneldir: 90 BPM'de bir vuruş 2000/3 ms'dir (666,67 ms).
  - ms'ye çevrilse kesinlik kaybolurdu.
  - Vuruş cinsinden yazılan süre vuruş olarak kalır; tempo değişince kendiliğinden yeniden hizalanır.

### 6.2 `Time` türü

| Biçim | Anlamı | Aralık |
|---|---|---|
| `{"ms": n}` | n milisaniye | \|n\| ≤ 3 600 000 |
| `{"beats": n, "div": d}` | n/d vuruş | \|n\| ≤ 10 000; d ∈ {1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64}; en sade biçim |

- **Payda kümesi:** d, 192'nin 64'ü aşmayan bölenlerinden biridir. Bu küme ikilileri, üçlemeleri ve 1/64 vuruşa kadar bölümleri kapsar. Kümenin sabit olması zaman hesabını sınırlı tam sayılara indirir (§6.3).
- **Vuruşun ms karşılığı:** `n/d × 60 000 000 / bpm_milli` ms. Kesin bir rasyoneldir.
- **Tempo şartı:** Tempo haritası olmayan belgede vuruş cinsinden süre yasaktır (`tempo_missing`).
- **İşaret:** Negatif değer ancak alanın tanımı izin veriyorsa geçerlidir. Örneğin `offset.delta` negatif olabilir; `fixed.duration` olamaz.

### 6.3 Hesap: tam sayı tikler

Çözücü zamanı **kesin** hesaplar; kayan nokta yasaktır. Kesinlik genel rasyonel aritmetikle değil, sabit bir tam sayı birimiyle sağlanır.

- **Tik:** B, tempo varsa `bpm_milli`, yoksa 1 olsun. Bir tik `1 / (192 · B)` ms'dir.
- **Her zaman değeri tam sayı tiktir:**
  - `{"ms": n}` = `n · 192 · B` tik.
  - `{"beats": n, "div": d}` = `n · (192 / d) · 60 000 000` tik. d, 192'yi böler (§6.2).
  - Ölçü başı aralığı ve ızgara noktaları da tam sayı tiktir.
  - Okuma süresi (50 ms × karakter) de tam sayı tiktir.
- **Aralık:** Her çapanın çözülmüş değeri 0 ile 3 600 000 ms (1 saat) arasında olmalıdır. Aşan belge çözülemez (`time_range`, [03](03-kisit-dili.md) §7.6).
- **Sınır kanıtı:**
  - En büyük çapa değeri 3 600 000 · 192 · 400 000 ≈ 2,8·10¹⁴ tiktir (< 2⁴⁹). Çapa değerleri i64'e sığar.
  - Kare indeksi hesabındaki çarpım (§6.4) en fazla ≈ 6,6·10¹⁹'dur. Çelişki raporundaki yürüyüş toplamları ([03](03-kisit-dili.md) §7.3) en fazla köşe sayısı × 2⁴⁹ olur. İkisi de i128'e sığar.
  - Bu yüzden i128, şema 1'in ve şema 2'nin bütün ara hesapları için kanıtlanmış olarak yeterlidir. Hiçbir ev sahibi aynı belgeyi taşma yüzünden farklı yargılayamaz.
- **Raporlarda** zaman, tik değerinin sadeleştirilmiş rasyonel ms karşılığıyla yazılır: `{num, den}`.

### 6.4 Kareye niceleme

Kare hızı p/q (örneğin 60/1 ya da 30000/1001) olan bir render için, t ms'lik bir anın kare indeksi:

```
n(t) = ⌊ t · p / (1000 · q) + 1/2 ⌋
```

Yani en yakın kare; tam ortadaysa sonraki kare. Bu formül tiklerle (§6.3) tam sayı bölmesiyle hesaplanır.

- **Kare hızı sınırları:** p ≤ 240 000, q ∈ {1, 1001} ve p/q ≤ 240. Bu küme 23,976, 24, 25, 29,97, 30, 50, 59,94 ve 60 fps'yi kapsar.
- **Yalnızca anlar nicelenir, süreler nicelenmez.**
  - Bir düğüm `[n(start), n(end))` yarı açık aralığındaki karelerde görünür.
  - Böylece komşu aralıklar arasında boşluk ya da bindirme oluşmaz.
  - Sıralama korunur: a ≤ b ise n(a) ≤ n(b).
  - Eşitlikler karede de korunur: `exit.end = end` ise iki an aynı kareye düşer.
- **Süreler:** Bir hareketin kare sayısı, nicelenmiş bitiş ile başlangıç karesinin farkıdır.
  - Kare süresinin tam katı olan süre her başlangıçta aynı sayıda kare verir. Örnek: 30 fps'te 300 ms her zaman 9 kare, 60 fps'te 18 kare.
  - Tam katı olmayan süre başlangıca göre bir kare oynayabilir. Örnek: 24 fps'te 300 ms = 7,2 kare; bazen 7, bazen 8 kare olur.
  - `cekirdek-mimari.md` §8.1 süreleri kareye yuvarlamayı öngörüyordu. Şartname bunun yerine anları niceler. Süreleri ayrı ayrı yuvarlamak, eşitlik zincirlerini (`exit.end = end = ebeveyn.end`) karede bozardı.
- **Eğri değerlendirmesi:**
  - Bezier, üstel ve doğrusal eğriler, nicelenmiş başlangıç ve bitiş kareleri arasında ilerlemeyi 0'dan 1'e götürür; sonra son değerde durur. İki kare aynıysa hareket anlıktır.
  - Yay, nicelenmiş başlangıç karesinden itibaren fiziksel zamanla değerlendirilir. `end` çapası başlangıç + T'dir. Yayın kuyruğu ise düğüm bitene ya da aynı özelliği canlandıran sonraki hareket başlayana kadar sürer ([02](02-belge-modeli.md) §5).
- **Anahtar kare anları** da çapalar gibi nicelenir ([02](02-belge-modeli.md) §6).
- **Örnekler** (doğrulandı):

  | an | 24 fps | 25 fps | 30 fps | 29,97 fps | 60 fps | 59,94 fps |
  |---|---|---|---|---|---|---|
  | 120 ms | 3 | 3 | 4 | 4 | 7 | 7 |
  | 500 ms | 12 | 13 | 15 | 15 | 30 | 30 |
  | 10000/3 ms (90 BPM'de 5. vuruş) | 80 | 83 | 100 | 100 | 200 | 200 |
  | 54 183 ms | 1300 | 1355 | 1625 | 1624 | 3251 | 3248 |

  25 fps'te 500 ms tam 12,5 kareye düşer; eşitlik kuralı onu 13'e götürür.

### 6.5 Belirlenimcilik sözleşmesi

| Ne | Nasıl hesaplanır | Garanti |
|---|---|---|
| Çapaların zamanı ve kare indeksleri | Tam sayı tik aritmetiği (§6.3) | Her ev sahibinde, her platformda bit bit aynı |
| Özellik değerleri (yay, eğri, renk) | Kayan nokta | Aynı render arka ucunda bit bit aynı (`render-mimarisi.md` §0, kural 7) |

Ev sahipleri arasında piksel farkı algısal eşikle ölçülür (`cekirdek-mimari.md` §7). Ama **hangi şeyin hangi karede olduğu** her yerde aynıdır.

## 7. Kanonik bayt dizisi

Bir belgenin kanonik kodlaması şu kurallarla üretilen tek bayt dizisidir:

1. UTF-8; başta BOM yok, sonda satır sonu yok.
2. Değerlerin arasında boşluk yok. Ayırıcılar yalnızca `,` ve `:`.
3. Nesne üyeleri, anahtarın bayt dizisine göre artan sırada.
4. Dizi elemanları yazıldıkları sırada.
5. Tam sayılar §2'deki yazımla.
6. Metinler çift tırnak içinde. Yalnızca üç karakter kaçışlanır: `"` → `\"`, `\` → `\\`, U+000A → `\n`. Diğer her karakter olduğu gibi UTF-8 yazılır; `\u` kaçışı kullanılmaz.
7. Mantıksal değerler `true` ve `false`.

**JCS uyumu:** Şema 1'in ve şema 2'nin değer alanında bu kurallar, RFC 8785'in (JSON Canonicalization Scheme) çıktısıyla bayt bayt aynıdır:
- Anahtarlar ASCII olduğu için bayt sırası UTF-16 sırasıyla aynıdır.
- Tam sayılar 2⁵³'ün altındadır; JCS'nin sayı yazımıyla aynı basamakları verir.
- JCS'nin kaçışladığı diğer denetim karakterleri zaten yasaktır.

Bu yüzden herhangi bir JCS uygulaması, TypeScript tarafı dahil, bir kanonik kodlamayı bağımsız olarak doğrulayabilir.

**Örnek.** Şu parça:

```json
{
  "tokens": {
    "spring.smooth": { "source": "atelier.motion@1", "kind": "spring", "bounce_milli": 0, "duration_ms": 500 }
  },
  "text": { "text": "Zamanı \"kurallar\"\nbelirler" },
  "offset": { "ms": -120 }
}
```

tam olarak şu 179 bayta kodlanır:

```
{"offset":{"ms":-120},"text":{"text":"Zamanı \"kurallar\"\nbelirler"},"tokens":{"spring.smooth":{"bounce_milli":0,"duration_ms":500,"kind":"spring","source":"atelier.motion@1"}}}
```

(`ı` iki bayttır; üye sırası `offset` < `text` < `tokens` ve `bounce_milli` < `duration_ms` < `kind` < `source`.)

## 8. Ayrıştırma

Girdi JSON'u biçim olarak serbesttir:
- Boşluk ve üye sırası önemli değildir.
- Girdideki JSON kaçışları (`ı`, `\/`, `\t` …) RFC 8259'a göre çözülür. Bütün denetimler çözülmüş metin üzerinde yapılır: anahtar karşılaştırması, yinelenen anahtar, NFC, yasak karakter, kimlik dilbilgisi. `"ab"` ile `"ab"` aynı anahtardır.

Bunun dışında ayrıştırıcı katıdır ve şunları **reddeder**:

| Kod | Ne |
|---|---|
| `syntax` | Geçersiz JSON, geçersiz UTF-8, eşi olmayan vekil kaçışı (`\ud800`) ya da 64 düzeyden derin iç içe nesne ve dizi |
| `wrong_type` | Değer alanın beklediği türde değil: yanlış JSON türü (ör. `"schema": "1"`), tanımsız bir `kind`, `mode` ya da enum değeri, tam bir anahtarı olmayan ya da tanımsız anahtarlı tek anahtarlı birlik (`PropValue`), alanın izin vermediği bir `PropValue` türü (ör. anahtar karede `text`) |
| `duplicate_key` | Aynı nesnede aynı anahtar iki kez |
| `unknown_field` | Kayıtta şemada olmayan alan |
| `missing_field` | Zorunlu alan yok |
| `null` | `null` değer |
| `not_integer` | Kesirli ya da üslü sayı, `-0` |
| `int_range` | Tam sayı, güvenli aralığın (§2) dışında. Alanın kendi aralığı yapısal doğrulamadadır (`range`, [02](02-belge-modeli.md) §11) |
| `not_nfc` | NFC olmayan metin |
| `forbidden_char` | §3.1'deki yasak karakterler ya da Unicode 16.0.0'da atanmamış kod noktası |
| `syntax_id` | Kimlik ya da biçimli dizge dilbilgisine uymuyor (§3.2) |
| `not_reduced` | Rasyonel en sade biçimde değil |
| `schema_version` | `schema` değeri motorun bildiği bir sürüm değil (motor `1` ve `2`'yi bilir, [05](05-hash-ve-surumleme.md) §3.3); ya da `schema` değeri `1` olan bir belgede şema 2'nin bir yapısı ([02](02-belge-modeli.md) §0). Yapı tanınır ama o sürümde yoktur; ret o yapının yolundadır |

- **Derinlik:** Kök nesne 1. düzeydir; her iç içe nesne ya da dizi bir düzey ekler. Sınır, ayrıştırıcının hiçbir girdide çökmemesi içindir; şema 1'in ve şema 2'nin bir belgesi ya da kaydı bu sınıra ancak 25'ten fazla düzey iç içe `list` ile varır. Sınır kayıtlara da (günlük zarfı dahil) aynen uygulanır.
- **Uzunluk:** Metin uzunluğu (§3.1) bir alan aralığıdır; ihlali `range` ile reddedilir ([02](02-belge-modeli.md) §11).

**Gidiş-dönüş özelliği:** Her geçerli belge için `kodla(ayrıştır(b))`, b'nin üye sırası ve boşluğu ne olursa olsun aynı bayt dizisini verir. `ayrıştır(kodla(x)) = x` olur. A1.2 bunu özellik tabanlı testle ve bulanık girdiyle (fuzzing) doğrular. Bulanık girdi ayrıştırıcıyı çökertemez; sonuç ya kabul ya da kodlu bir rettir.
