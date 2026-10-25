# Örnek Belgeler

> Elle yazılmış sekiz niyet belgesi ve beklenen çözümleri: beşi şema 1, ikisi şema 2 (A1.5), biri şema 3 (3.3c). A1.2 bunları ayrıştırma, kanonik kodlama ve hash için; A1.3 çözücü için **altın test** olarak kullanır.
> Beklenen değerler, şartnamenin anlamını uygulayan geçici bir referans çözücüyle kesin rasyonel aritmetikle hesaplandı ve elle doğrulandı. Bu çözücü depoya girmedi; `atelier-solver` A1.3'te aynı sonuçları vermelidir.
> Dosyalar okunur bir alan sırasıyla yazıldı. Kanonik biçim, anahtarları sıralanmış ve boşlukları atılmış hâlleridir ([01](../01-kanonik-kodlama.md) §7).

| Dosya | Ne gösterir |
|---|---|
| [`01-tek-baslik.json`](01-tek-baslik.json) | En küçük geçerli belge. Okuma süresinin sert ve uyarı eşikleri; açık `order` ile en kısa süre |
| [`02-kart-basliktan-sonra.json`](02-kart-basliktan-sonra.json) | `cekirdek-mimari.md` §2'deki kurallar: 120 ms örtüşme (`offset`), `fill`, ölçü başına yapıştırma (`snap`), vuruş cinsinden süre, eşleşme kesmesi. Tempo ve metin değişince yeniden çözüm |
| [`03-m2-0001-54-67.json`](03-m2-0001-54-67.json) | **M2:** 0001'in 54–67 sn bölümünün zanaatı, kendi markamızla. Kelime takası, iris, nesne itişi, kenardan çöküş, kilit, kararma; 9 açık kısıt, kilit, hash'siz varlık yuvaları |
| [`04-celiski.json`](04-celiski.json) | `02`'nin tek satırlık değişikliği; çelişki döngüsü raporu ve öneriler |
| [`05-elle-sabitleme.json`](05-elle-sabitleme.json) | `pin` ile elle sabitlenmiş an, ona bağlanan bir çıkış ve çapaya binen elle sabitlenmiş anahtar kareler |
| [`06-veri-tablosu.json`](06-veri-tablosu.json) | **Şema 2:** içerik hash'li tablo varlığı ([02](../02-belge-modeli.md) §8.1) ve film geneli gren. Tablo, ADR 0069'un kendi ölçümüdür: [`tablolar/06-dither-bantlari.json`](tablolar/06-dither-bantlari.json) |
| [`07-uzamsal.json`](07-uzamsal.json) | **Şema 2:** uzamsal fark kısıtları ([03](../03-kisit-dili.md) §10): ortalama, yerleştirme, boşluk, güvenli alan; obtüratör. Çelişki çeşidi ve raporu |
| [`08-kamera.json`](08-kamera.json) | **Şema 3:** filmin kamerası ([02](../02-belge-modeli.md) §1.1): kesmeye hızlanan pan, varış ve kesme aynı anda, bekleme işareti, uzaklaşma; bir katmanın derinliği |

## Primitif sözleşmeleri

Örnekler başta aşağıdaki **taslak** sözleşmeleri varsaydı ([02](../02-belge-modeli.md) §10). A1.4 bunları yayımladı: bağlayıcı olan, [`crates/atelier-motion/primitives/`](../../crates/atelier-motion/primitives/) altındaki sözleşme dosyalarıdır (ADR [0028](../../docs/adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md)). Beklenen çözümlerin hiçbiri değişmedi; her örnek sözleşme denetiminden geçer.

Yayımlanan sözleşmenin taslağa eklediği kurallar (örneklerin hepsi zaten uyuyor):
- `word_swap@1`: en az 2 kelime; `palettes` kelimeler kadar; `bg_sync` bir `grain_gradient@1` katmanı.
- `mark@1`'in `push.target`'ı bir `text@1` katmanı; `size`, `scale` ve `to_size` ≥ 1, `split_after_word` ≥ 1.
- Canlandırılabilir parametreler: `mark@1`'de `scale`, `x`, `y`; `text@1` ve `word_swap@1`'de `x`, `y`.
- `text_role`: metin primitifleri `read` ya da `texture`, ötekiler yalnızca `none` alır.
- `text@1`, `word_swap@1` ve `mark@1` tanımlı (`defined`); `grain_gradient@1`, `iris@1` ve `solid@1` değerlendirmeleri gelene kadar taslak (`draft`, A3.3).

Taslak tablo:

| Primitif | Hareket yuvaları (rol): yuva parametreleri | Örtük kısıtlar ve okuma | Parametreler |
|---|---|---|---|
| `text@1` | `enter` (enter): `style` = `reveal` (`cekirdek-mimari.md` §8.1 "Belirme" ailesi) ya da `bridge_from` (T01; ayrıca `source` düğümü). `exit` (exit): `style` = `accelerate_out` (T69 çıkışı) ya da `collapse_edges` (T17; ayrıca `into` düğümü) | Okuma penceresi: `enter` varsa onun bitişinden, yoksa düğümün başından; `exit` varsa onun başlangıcına, yoksa düğümün bitişine kadar | `text`, `style`, `color`, `align`, `x`, `y` |
| `word_swap@1` | `swap_out`, `swap_in` (standard): parametresiz | n kelime için `end ≥ start + n·every`. Çapalar ilk takası gösterir: `swap_out.end = start + every`, `swap_in.start = start + every`. k. kelime `start + k·every` anında görünür; kesme, takas çıkışının en hızlı karesindedir (T69, T71). Okuma: her kelimenin penceresi `every`'dir; `every` en uzun kelimenin sert okuma süresinden kısa olamaz | `words`, `every`, `palettes`, `bg_sync`, `style`, `color`, `align`, `x`, `y` |
| `grain_gradient@1` | yok | | `palette`, `grain`, `flow` |
| `iris@1` | `close` (exit): parametresiz | | `x`, `y`, `end_size` |
| `mark@1` | `push` (standard): `target`, `split_after_word`, `to_size`. `cover` (standard): `to_size` | | `shape`, `color`, `size`, `scale` (canlandırılabilir), `x`, `y` |
| `solid@1` | `enter` (enter), `exit` (exit): parametresiz | | `color` |

Taslak sözleşmelerde **bütün parametreler zorunludur**; isteğe bağlı parametre yoktur. Varsayılan değer olmaması kuralı ([02](../02-belge-modeli.md) §0) primitif parametrelerine de uygulanır.

**Altın değerler** (A1.2, 2026-10-24; [05](../05-hash-ve-surumleme.md) §1): her belgenin kanonik bayt dizisi `crates/atelier-doc/tests/golden/` altında sabit. Her belge, boş durumdan tek bir doğuş `batch`'iyle aynı baytlara kurulur ([04](../04-operasyonlar.md) §8).

| Belge | Durum hash'i |
|---|---|
| `01-tek-baslik` | `46c3adfa046a1903aa735b28e1d897f3a761bd4f80a83e8f3871765692c6e60d` |
| `02-kart-basliktan-sonra` | `fc959ba571e97c0a77898e3b50e62a99e599db060f25d559229a22dd53e54a9e` |
| `03-m2-0001-54-67` | `6fb370bd07261235938e931cd2124d6c823c1031900b241a2895fdbbd1038b67` |
| `04-celiski` | `5b3b9e657fa592c2139a0ec9905d0b875c2259afc7551705b78544c24a7815bf` |
| `05-elle-sabitleme` | `54294d4ef9b580d68408227c8768dedc41b43462b58b02795e7f34610813bfcf` |

**Şema 2'nin altın değerleri** (A1.5, 2026-10-25; [05](../05-hash-ve-surumleme.md) §1): 06 ve 07 doğuş `batch`'iyle `schema_ver` 2'de kurulur. Beş şema 1 örneği `migrate_schema` kaydıyla şema 2'ye göçer; baytlarında değişen tek şey `"schema":2`'dir ve çözümleri aynı kalır.

| Belge | Durum hash'i |
|---|---|
| `06-veri-tablosu` | `6f6dcd66a19908c0972de60e23091158dbb8eef60a033f2953539fb2bc44dd19` |
| `07-uzamsal` | `527c65e72ac505b92e7fe66468fffc0fa827f091eac192c8485852e22b86d2aa` |

**Şema 3'ün altın değeri** (3.3c, 2026-10-25; [05](../05-hash-ve-surumleme.md) §1): 08 doğuş `batch`'iyle `schema_ver` 3'te kurulur. Yedi şema 2 belgesi `migrate_schema` 2 → 3 kaydıyla göçer; baytlarında değişen tek şey `"schema":3`'tür, çözümleri aynı kalır.

| Belge | Durum hash'i |
|---|---|
| `08-kamera` | `22cd909879cd4aebb409fe871cd192acc49be93848ad9f165a8ae5e71d419c9b` |

Tablolarda zamanlar film başından ms'dir. Rasyonel değerler kesirle birlikte verilir; kareler [01](../01-kanonik-kodlama.md) §6.4'e göre nicelenmiştir.

---

## 01 · Tek başlık

Bir sahne, bir cümle: "Dokunulmayan piksel değişmez" (28 karakter).

| Çapa | ms | 60 fps | 30 fps |
|---|---|---|---|
| `title.start`, `title.enter.start` | 0 | 0 | 0 |
| `title.enter.end` | 500 | 30 | 15 |
| `title.exit.start` | 2200 | 132 | 66 |
| `title.exit.end` = `title.end` = `s1.end` = `film.end` | 2500 | 150 | 75 |

**Okuma süresi:**

| Eşik | Değer |
|---|---|
| Sert | 28 × 50 = 1400 ms |
| Uyarı | max(833,33; 28/17 sn) = 1647,06 ms |
| Açık `title_hold` | 1700 ms |

`title_hold` olmasaydı en erken çözüm pencereyi sert eşikte, 1400 ms'de bırakırdı ve linter uyarı verirdi. Açık kısıt bu yüzden var: tutuşu uzatmak bir tasarım kararıdır, yazılır.

## 02 · Kart başlıktan sonra

Tempo 120 BPM, 4/4: bir vuruş 500 ms, bir ölçü 2000 ms.

| Çapa | ms | 60 fps | 30 fps |
|---|---|---|---|
| `title.start` | 0 | 0 | 0 |
| `card.start` = `card.enter.start` (= `title.enter.end` − 120) | 380 | 23 | 11 |
| `title.enter.end` | 500 | 30 | 15 |
| `card.enter.end` | 880 | 53 | 26 |
| `title.exit.start`, `card.exit.start` | 3700 | 222 | 111 |
| `s1.end` = `s2.start` | 4000 | 240 | 120 |
| `closing.enter.end` | 4600 | 276 | 138 |
| `closing.exit.start` | 7700 | 462 | 231 |
| `s2.end` = `film.end` | 8000 | 480 | 240 |

- **Yapıştırma:** Sahne 1'in içeriği 2730 ms'de biter. Burada en uzun zincir kartındır: 380 + 500 (`spring.snappy`) + 1550 (31 karakter) + 300. `cut_on_downbeat`, sahne 2'yi bir sonraki ölçü başına, 4000 ms'ye iter. `fill` olan başlık ve kart kesmeye kadar uzar; tutuşları büyür.
- **Okuma pencereleri:**

  | Katman | Pencere | Uyarı eşiği |
  |---|---|---|
  | `title` | 3200 ms | 1411,76 ms |
  | `card` | 2820 ms | 1823,53 ms |
  | `closing` | 3100 ms | 1529,41 ms |

  Hepsi uyarı eşiğinin üstünde.
- **Yeniden çözüm:**
  - **Tempo 100 BPM olursa** (ölçü 2400 ms): `s2.start` = 4800, `film.end` = 9600. Sahne 2 sekiz vuruş olarak kalır: 4800 ms.
  - **Kartın metni uzarsa:** Metin "Anahtar kareler artık çözücüden geliyor ve her şey yeniden akar" (63 karakter) olunca içerik 4330 ms'de biter. `s2.start` 6000'e, `film.end` 10 000'e kayar. Bu metin kopya kuralını (kart başına ≤ 5 kelime) çiğner; yalnızca dalga etkisini göstermek için.

## 03 · M2: 0001'in 54–67 sn bölümü

M2 kilometre taşı ([`yol-haritasi.md`](../../docs/yol-haritasi.md) §1) bu bölümü yapay zekâ olmadan, elle yazılmış belgeyle yeniden üretir. Bu dosya o belgenin ilk hâlidir.

**Alınan ve alınmayan:**
- **Alınan:** Zanaat; yani yapı, ritim, teknik sırası (T13 → T14 → T15 → T17 → T01 kitap ayracı) ve zamanlama.
- **Alınmayan:** Kimlik; yani "II" logosu, gradyan küre, nokta küresi, lavanta vurgu, squircle ızgara ve ElevenLabs'in metinleri (FELSEFE ilke 8, `CLAUDE.md` "Kimlik kopyalama yok").

**Referansın ölçümleri:**
- Takaslar 54,18 · 54,83 · 55,50 · 56,17 · 56,83 sn'de, yani ~0,66 sn aralıklarla.
- 59,50 sn'deki geçişte nefes → vuruş deseni var (−27,7 dB çukur).

**Tempo (çıkarım):** 90 BPM (vuruş 2000/3 ms) ve 54,18 sn'yi ölçü başı sayan bir ızgara, ölçülen bütün takasları ±20 ms içinde, 59,50'yi 13 ms içinde yakalar. Müziğin gerçek temposu bilinmiyor; bu bir çıkarımdır. Film zamanı 0, referansın 54,18 sn'sidir.

| Olay | Çapa | ms | 60 fps | Referans karşılığı | Referans |
|---|---|---|---|---|---|
| İlk kelime "ProRes" | `s17_words.start` | 0 | 0 | 54,18 | 54,18 (ölçüldü) |
| 2. kelime | `s17_words.swap_out.end` (start + 1 vuruş) | 2000/3 ≈ 666,67 | 40 | 54,85 | 54,83 (ölçüldü) |
| 3., 4., 5. kelime | start + 2, 3, 4 vuruş | 1333,33 · 2000 · 2666,67 | 80 · 120 · 160 | 55,51 · 56,18 · 56,85 | 55,50 · 56,17 · 56,83 (ölçüldü) |
| İris kapanmaya başlar | `s17_iris.close.start` | 10000/3 ≈ 3333,33 | 200 | 57,51 | |
| Sahne 18, kesme | `s18.start` | 10810/3 ≈ 3603,33 | 216 | 57,78 | ~57,7 (kontak föyü) |
| İşaret kelimeleri iter | `s18_mark.push.start` | 11890/3 ≈ 3963,33 | 238 | 58,14 | |
| İşaret kadrajı örter | `s18_mark.cover.start` | 15100/3 ≈ 5033,33 | 302 | 59,21 | |
| Sahne 19, ölçü başı | `s19.start` | 16000/3 ≈ 5333,33 | 320 | 59,51 | 59,50 (ölçüldü) |
| Cümle kenarlardan çöker | `s19_line.exit.start` | 24650/3 ≈ 8216,67 | 493 | 62,40 | |
| Sahne 20, kilit | `s20.start` | 26000/3 ≈ 8666,67 | 520 | 62,85 | ~63,0 |
| Kararma başlar | `s20_blackout.start` | 10 000 | 600 | 64,18 | ~64 |
| Film sonu | `film.end` | 13 000 | 780 | 67,18 | 67,2 |

**Yapıştırmalar** (işlem sırasıyla, [03](../03-kisit-dili.md) §5):

| Kısıt | Yapıştırmadan önce | Sonra |
|---|---|---|
| `words_on_beat` | 0 | 0 |
| `iris_on_beat` | 3333,33 | 3333,33 (zaten vuruşta) |
| `prove_on_downbeat` | 15490/3 ≈ 5163,33 | 5333,33 |
| `blackout_on_beat` | 29600/3 ≈ 9866,67 | 10 000 |

Sahne 18'in içeriği ölçü başından 170 ms önce biter. Yapıştırma bu farkı, `fill` olan cümlenin tutuşuna verir.

**Okuma pencereleri:**

| Katman | Metin | n | Pencere | Sert | Uyarı |
|---|---|---|---|---|---|
| `s17_label` | Export to | 9 | 3603,33 | 450 | 833,33 ✓ |
| `s17_words` | en uzun: ProRes, Lottie | 6 | her kelime 666,67 | 300 ✓ | 833,33 **uyarı** |
| `s18_line` | Measure each frame | 18 | 1070 | 900 | 1058,82 ✓ |
| `s19_line` | Prove every untouched pixel | 27 | 2283,33 | 1350 | 1588,24 ✓ |
| `s20_wordmark` | aurmotion | 9 | 3733,33 | 450 | 833,33 ✓ |

Kelime takası, referansın kendisi gibi uyarı eşiğinin altında, sert eşiğin üstünde ([03](../03-kisit-dili.md) §4). Bu bilinçli bir sadakattir. Hangisinin daha iyi olduğuna M2'nin kör testi karar verir.

**Bilinçli sapmalar:**
- **İris:** 270 ms, `ease.exit`'in alt sınırı. Referansta ~0,2 sn görünüyor, ama sınır 1 fps'lik kontak föyünden; ölçülmedi.
- **Sahne 19:** Bizim içerik daha kısa: tek cümle, ardından işarete çöküş. Kilit 62,85'te geliyor, referansta ~63,0'te.
- **Ses:** Belgede yok (şema 1). Tempo haritası müziğin yerine geçer.

**Yer tutucular** (onay ya da sonraki adım gerekiyor):

| Ne | Durum | Kim, ne zaman |
|---|---|---|
| Kopya | "Export to — ProRes / H.264 / WebM / GIF / Lottie", "Measure each frame", "Prove every untouched pixel" | Kullanıcı onayı (bu durak) |
| Renkler | `color.paper`, `color.ink` ve beş takas paleti seçilmiş değil, yer tutucu. Mor-mavi varsayılan gradyandan bilinçli olarak uzak | Kullanıcı; marka kimliği A6.1 |
| İşaret | `logo_mark` varlığının hash'i yok; render kapısı bağlanana kadar kapalı | A6.1 (logo yönü). M2'den önce geçici bir işaret gerekiyorsa kullanıcı kararı |
| Font | `font_display` varlığının hash'i yok | P2 |
| Müzik | Lisanslı, vuruş ızgarası çıkarılmış bir parça | A5.3; tempo haritası ona göre yeniden yazılır |
| Primitifler | Sözleşmeler yayımlandı (A1.4); değerlendirme ve tasarımcı imzası | A3.3 |

## 04 · Çelişki

`02`'den tek farkı: sahne 2, 8 yerine 4 vuruşa (2000 ms) sabit. Kapanış cümlesi şunları ister:
- 600 ms giriş
- 1300 ms okuma (26 × 50)
- 300 ms çıkış

Toplam 2200 ms eder. Kayıt reddedilir.

**Rapor** ([03](../03-kisit-dili.md) §7.4):
- `code`: `infeasible`
- `excess_ms`: `{num: 200, den: 1}`

| # | from | to | bound_ms | sources |
|---|---|---|---|---|
| 1 | `closing.end` | `s2.end` | 0 | `timing:closing`, `containment:closing` |
| 2 | `s2.end` | `s2.start` | −2000 | `timing:s2` |
| 3 | `s2.start` | `closing.start` | 0 | `containment:closing` |
| 4 | `closing.start` | `closing.enter.start` | 0 | `motion_role:closing.enter`, `containment:closing.enter` |
| 5 | `closing.enter.start` | `closing.enter.end` | 600 | `motion_duration:closing.enter` |
| 6 | `closing.enter.end` | `closing.exit.start` | 1300 | `reading:closing` |
| 7 | `closing.exit.start` | `closing.exit.end` | 300 | `motion_duration:closing.exit` |
| 8 | `closing.exit.end` | `closing.end` | 0 | `motion_role:closing.exit`, `containment:closing.exit` |

Döngü 8 kenarlıdır; daha kısa bir pozitif döngü yoktur. Ağırlıklar toplamı +200'dür. Döngü, bayt sırasıyla en küçük çapadan (`closing.end`) başlar.

**Öneriler:**

| Kenar | Öneri |
|---|---|
| 2 | `nodes/s2/timing`: 5 vuruş ya da en az 2200 ms |
| 5 | `nodes/closing/motions/enter`: süre ≤ 400 ms (`ease.glide` aralığı 360–780) |
| 6 | `nodes/closing/props/text`: metni en az 4 karakter kısalt (26 → ≤ 22) |

- 1, 3, 4 ve 8 numaralı kenarlar yapısaldır; içlerinde kapsama kuralı var.
- 7 numaralı kenar önerilmez: çıkışı 200 ms kısaltmak 100 ms eder; `ease.exit`'in 270 ms alt sınırının altındadır.

**İnsan dilinde:** "Sahne 2 sekiz değil dört vuruş (2000 ms). Ama içindeki kapanış cümlesi en az 2200 ms istiyor: 600 ms giriş, 26 karakterlik okuma için 1300 ms, 300 ms çıkış. 200 ms eksik. Sahneyi 5 vuruşa (ya da 2200 ms'ye) çıkar, girişi 400 ms'ye indir ya da metni 4 karakter kısalt."

## 05 · Elle sabitleme

| Çapa | ms | 60 fps |
|---|---|---|
| `title.enter.end` | 500 | 30 |
| `title.exit.start` | 1700 | 102 |
| `title.exit.end` = `hero.start` (`pin`: 2000) | 2000 | 120 |
| `scale_to` anahtar karesi (`hero.start` + 400) | 2400 | 144 |
| `hero.end` = `s1.end` = `film.end` (`fixed` 1500) | 3500 | 210 |

- **Sabitleme:** `hero_lands`, işaretin inişini 2000 ms'ye sabitler. `title_clears_for_hero`, cümlenin çıkışını o ana bağlar. Sabitleme olmasaydı en erken çözüm cümleyi 1350 ms'de bitirirdi (500 + 550 + 300); sabitleme onun tutuşunu 1200 ms'ye uzatır. Okuma: 11 karakter, sert 550, uyarı 833,33 ✓.
- **Anahtar kareler:** Elle kontrol `scale`'i bütün düğüm boyunca alır ([02](../02-belge-modeli.md) §6). Değer 2000–2400 ms arasında 900‰'den 1000‰'e `ease.glide` ile çıkar; 400 ms, token'ın 360–780 aralığında. 2400'den sonra son anahtarın değeri, 1000‰ tutulur. `scale` parametresinin statik değeri belgede kalır ama bu düğümde geçersizdir; anahtar kareler silinirse yeniden geçerli olur. İşaret başka bir ana sabitlenirse anahtar kareler onunla kayar.
- **Sabitlemenin sınırı:** `at_ms` 1300 olursa cümlenin okuma penceresi 500 ms'ye iner; sert eşik 550 ms'dir. Rapor 8 kenarlı bir döngü ve 50 ms eksik verir. Döngü şudur: `film.start` → sahne → cümlenin girişi (500) → okuma (550) → çıkışı (300) → `title_clears_for_hero` → `hero_lands` (−1300) → `film.start`.

## 06 · Veri tablosu (şema 2)

Bir özellik filmi çekimi: "8 bit H.264'te görünür bant" sorusu ve üç satırlık cevabı. Sayılar uydurma değildir; ADR 0069'un kendi ölçüm tablosundan, 640×64×3 rampanın sütunundan alındı.

**Tablo varlığı** (`assets/dither_bands`, tür `table`):

| `method` (metin) | `bands` (sayı, `scale` 0) | `delta_e` (sayı, `scale` 2) |
|---|---|---|
| Yuvarlama | 4992 | 89 → 0,89 |
| Mavi gürültü, her kare yeni | 142 | 194 → 1,94 |
| Mavi gürültü, durağan | 0 | 89 → 0,89 |

- Dosya [`tablolar/06-dither-bantlari.json`](tablolar/06-dither-bantlari.json), kanonik baytlarıyla (263 bayt). Biome bu klasörü biçimlendirmez: biçimlendirmek baytları ve hash'i değiştirirdi.
- Hash `62d9288be2fb97d410b5b678ab09f88a219395032502ee84cadb651dd02fbf03`; `verify_table` baytları yuvaya karşı doğrular.
- **Tabloyu okuyan primitif henüz yok.** Satırlar bugün `text@1` katmanlarıdır ve sayılarını metin olarak taşır. Tabloyu bir parametreyle alan veri primitifi (çubuk, sayaç) A3.3'ün ya da P9'un işidir ([ADR 0089](../../docs/adr/0089-tablo-varligi-ve-bicimi.md)); o gelince GRS-16 linter'ı satırların sayısını tabloyla karşılaştırır (A3.2).
- **Gren:** `sigma_milli` 770: ADR 0049'un teslim sonrası hedefi, 0,77 kod. Kaynaktaki son değer T04'ün kör testiyle seçilecek.

**Zamanlar:**

| Çapa | ms | 60 fps |
|---|---|---|
| `title.enter.start` | 0 | 0 |
| `row1.enter.start` (başlığın girişi + 240) | 240 | 14 |
| `row2.enter.start` (+ 120 kademe) | 360 | 22 |
| `row3.enter.start` (+ 120 kademe) | 480 | 29 |
| `title.enter.end` | 500 | 30 |
| `row3.enter.end` | 980 | 59 |
| Bütün `exit.start`'lar | 3060 | 184 |
| `title.end` = `s1.end` = `film.end` | 3360 | 202 |

- **Kademe:** 120 ms, kare hızında 7,2 kare; anlar nicelendiği için 14 → 22 → 29 (8 ve 7 kare). Süreler değil anlar nicelenir ([01](../01-kanonik-kodlama.md) §6.4).
- **Ortak çıkış:** satırlar başlıkla aynı anda çıkar (`row*_exits_with_title`). O anı en uzun satırın tutuşu belirler: `row2` (37 karakter) 860'ta oturur, `longest_row_hold` onu 2200 ms tutar: 3060.
- **Okuma pencereleri:**

  | Katman | n | Pencere | Sert | Uyarı |
  |---|---|---|---|---|
  | `title` | 27 | 2560 | 1350 | 1588,24 ✓ |
  | `row1` | 21 | 2320 | 1050 | 1235,29 ✓ |
  | `row2` | 37 | 2200 | 1850 | 2176,47 ✓ |
  | `row3` | 29 | 2080 | 1450 | 1705,88 ✓ |

  Tutuş olmasaydı `row2`'nin penceresi sert eşikte, 1850 ms'de kalırdı ve linter uyarı verirdi; 01'deki gibi, uzun tutuş yazılı bir karardır.

## 07 · Uzamsal (şema 2)

Tek çekim, dört katman: başlık, alt başlık, güvenli alanın sol üstünde bir etiket, sağ altında işaret. Konumların hiçbiri elle hesaplanmadı; kısıtlar yazıldı, çözücü konumu verdi ([03](../03-kisit-dili.md) §10). Kanvas 1920×1080: `film.safe_left` = 96, `film.safe_right` = 1824, `film.safe_top` = 54, `film.safe_bottom` = 1026, merkez (960, 540). Obtüratör 180°.

**Konumlar** (tasarım pikseli):

| Konum | Yazılı | Çözüm | Neden |
|---|---|---|---|
| `title.x` | 200 | 960 | `title_centered` yerleştirir: `film.center_x` |
| `title.y` | 200 | 480 | `title_above_center` yerleştirir: `film.center_y` − 60 |
| `subtitle.x` | 200 | 960 | `subtitle_under_title` yerleştirir: `title.x` |
| `subtitle.y` | 560 | 600 | `subtitle_below` iter: `title.y` + 120 > 560 |
| `label.x` | 40 | 96 | `label_safe_left` iter: güvenli alanın solu |
| `label.y` | 120 | 120 | Yazıldığı yerde; güvenli alanın üstü (54) zaten aşılmıyor |
| `mark.x` | 960 | 1744 | `mark_safe_right` yerleştirir: 1824 − 80 |
| `mark.y` | 540 | 946 | `mark_safe_bottom` yerleştirir: 1026 − 80 |

- **Yerleştirilen konumun yazılı değeri geçersizdir** ama belgede kalır: başlığın 200'leri kısıt kaldırılınca yeniden geçerli olur. Anahtar karenin statik değeri geçersiz kılması gibi ([02](../02-belge-modeli.md) §6).
- **Blok ortada:** başlık ile alt başlık 480 ve 600'de; ikisinin ortası kanvasın ortası, 540. Orta bir oran olduğu için çözücü onu yazmaz; yazar 60'ı hesaplayıp `align`'a koydu (§10.7).
- **Zaman:** uzamsal kısıtlar zamana dokunmaz. Başlığın okuma süresi (20 karakter, 1000 ms) sahneyi ve filmi 1000 ms'de bitirir (60 fps'te kare 60); öbür katmanlar `fill`'dir.
- **Kanvas değişince:** aynı belge 1080×1920'de (dikey) yeniden çözülür: başlık (540, 900), alt başlık y 1020, işaret (946, 1744), etiket (54, 120). Hiçbir konum elle düzeltilmez.
- **Kesirli güvenli alan:** 1366 px genişliğinde `film.safe_left` 68,3 px'tir; etiket 683/10 px'e itilir. Çözücü kesin rasyonel konum verir.

**Çelişki çeşidi:** etiketin `x`'i 1900 yazılırsa `label_safe_right` (etiket, güvenli alanın sağ çizgisini geçmez) tutmaz. En erken çözüm bir konumu geri çekemez (§10.3); rapor gelir.

- Kod `space_infeasible`; rapor reddin `space_conflict` alanında, `excess_px` = 76.

| # | from | to | bound_px | sources |
|---|---|---|---|---|
| 1 | `film.left` | `label.x` | 1900 | `position:label.x` |
| 2 | `label.x` | `film.safe_right` | 0 | `constraint:label_safe_right` |
| 3 | `film.safe_right` | `film.left` | −1824 | `canvas:safe_right` |

- **Öneriler:**

  | Kenar | Öneri |
  |---|---|
  | 1 | `nodes/label/props/x`: en çok 1824 |
  | 2 | `constraints/label_safe_right/min_px`: en çok −76 (76 px taşmaya izin ver) ya da kısıtı kaldır |

  3 numaralı kenar kanvastır, yapısaldır.
- **İnsan dilinde:** "Etiket 1900 px'te yazılı, ama güvenli alanın sağ çizgisi 1824 px'te. 76 px taşıyor. Etiketi en çok 1824'e al ya da sınırı kaldır."

## 08 · Kamera (şema 3)

Tek çekim, 3000 ms, 60 fps. Adımları söyleyen cümle ortada, onay düğmesinin yazısı kadrajın altında (y 1380, ilk çerçevelemenin dışında), bir doku satırı derinlikte (`depth_milli` 3000). Kamera 0001'in T18'inin dilini kendi içeriğimizle yazar ([ADR 0096](../../docs/adr/0096-sema-3-film-kamerasi.md)).

**Kameranın anahtar kareleri** (`s1.start`'tan; 60 fps'te kare):

| Anahtar | Özellik | An | Değer | Nasıl gelinir |
|---|---|---|---|---|
| `x_hold`, `y_hold` | `x`, `y` | 1100 ms, kare 66 | 960, 540 | İlk anahtar: o ana kadar kamera dinlenir |
| `x_into`, `y_into` | `x`, `y` | 1500 ms, kare 90 | 1020, 600 | `ease.into_cut` ile: kesmeye hızlanan pan (varış) |
| `x_cut`, `y_cut` | `x`, `y` | 1500 ms, kare 90 | 1140, 1380 | `from` yok: **kesme**; varışın değeri hiç görünmez |
| `zoom_hold` | `zoom` | 2400 ms, kare 144 | 1000 | İlk anahtar |
| `zoom_out` | `zoom` | 2683 ms, kare 161 | 724 | `ease.pull_out` ile: 0,724×'e uzaklaşma |

- **Kesme karesi 90:** çerçeveleme tek karede düğmeye geçer. Kare 89 varışın yolundadır (24 karelik yolun 23'ü; `ease.into_cut`'ın ilerlemesiyle), kare 90 kesmenin değerindedir. Telemetri kesmeyi okur (`cuts` = [90]); obtüratör açık olsaydı kare 90'ın anları kesmeden sonraki çerçevelemeyi görürdü.
- **Çözücünün denetimleri:** varış ile kesme aynı ana düşebilir; iki varış ya da iki kesme düşemez (`keyframe_collision`). Kesmeden sonra gelen bir anahtar kesmeden yola çıkar (`keyframe_order`). Kamera anahtarı filmin aralığının dışına düşemez (`keyframe_outside_span`).
- **Derinlik:** `far` katmanı tasarım düzleminin üç kamera uzaklığı arkasında: pan onu `1 / 4`'ü kadar kaydırır, 0,724× uzaklaşma onu `0,724 · 4 / (1 + 3 · 0,724)` = 0,914 kat gösterir.
- **Süreler** token aralıklarında: 400 ms (`ease.into_cut`, 384–416), 283 ms (`ease.pull_out`, 256–289).
