# 03 · Kısıt Dili ve Çözüm

> Belge "neden"i saklar, çözücü "ne zaman"ı hesaplar (`cekirdek-mimari.md` §2). Bu bölüm çözücünün **sonucunu** tanımlar, algoritmasını değil. Aynı belge her uygulamada aynı sonucu vermelidir.
> Dil beş yapıdan oluşur: **sıralama**, **örtüşme** (sabit aralık), **en kısa süre** (okuma süresi dahil), **vuruşa yapıştırma** ve **elle sabitleme**. Hepsi iki an arasındaki farka sınır koyar: `b − a ≥ c` ya da `b − a = c`.
> Bu sınırlama bilinçlidir ve gerekçesi ADR [0018](../docs/adr/0018-kisit-dili-fark-kisitlari.md)'de: çözüm matematikle tanımlı ve tektir, kesin aritmetikle hesaplanır, çelişki her zaman en küçük bir açıklamayla raporlanır.

---

## 1. Çapalar

Çapa, çözücünün zamanını hesapladığı bir andır:

| Çapa | Anlamı |
|---|---|
| `<düğüm>.start`, `<düğüm>.end` | Düğümün görünür aralığı |
| `<düğüm>.<hareket>.start`, `<düğüm>.<hareket>.end` | Bir hareket niyetinin başı ve sonu |

- **Örnekler:** `film.end`, `s2.start`, `title.enter.end`, `s17_iris.close.start`.
- **Yazım:** Düğüm ve hareket adları nokta içermez ([01](01-kanonik-kodlama.md) §3.2), bu yüzden çapa yazımı tektir.
- **Değer:** Her çapanın çözülmüş değeri, film başından itibaren kesin bir zamandır. Tam sayı tik olarak hesaplanır, rasyonel ms olarak raporlanır ([01](01-kanonik-kodlama.md) §6.3). Kareye niceleme en sondadır ([01](01-kanonik-kodlama.md) §6.4).

## 2. Örtük kısıtlar

Belgenin yapısından kendiliğinden doğan kısıtlar. p ebeveyn, c çocuk, n düğüm, m hareket demektir.

| # | Kaynak | Kısıt |
|---|---|---|
| R1 | Kök | `film.start = 0` |
| R2 | Aralık | `n.end ≥ n.start` |
| R3 | Kapsama | `c.start ≥ p.start` ve `p.end ≥ c.end` |
| R4 | `fill` | `n.end = p.end` |
| R5 | `fixed` | `n.end = n.start + süre` |
| R6 | `sequence` | İlk çocuk c₁ için `c₁.start = p.start`. Ardışık a, b için `b.start = a.end − örtüşme(b)`. `örtüşme(b)`, b'nin `transition_in.overlap` değeridir; geçiş yoksa 0 |
| R7 | Hareketin kapsanması | `m.start ≥ n.start` ve `n.end ≥ m.end` |
| R8 | Hareket süresi | `m.end = m.start + D(m)`. D yayda T, diğerlerinde `duration` |
| R9 | Rol | `enter` için `m.start = n.start`; `exit` için `m.end = n.end` |
| R10 | Okuma süresi | Her okuma penceresi w için `w.end ≥ w.start + 50 ms × karakter` (§4) |
| R11 | Primitif | Primitifin bildirdiği, katmanın kendi çapaları arasındaki fark kısıtları ([02](02-belge-modeli.md) §10) |

R4–R6 "zaman için Auto Layout"un formülleridir ([02](02-belge-modeli.md) §2). R10, metnin içsel süresidir: Auto Layout'ta metnin içsel genişliği neyse, burada okuma süresi odur.

## 3. Açık kısıtlar

Kök haritadaki `constraints` girdileri. Hepsinin bir `kind`'ı ve boş olamayan bir `cause`'u vardır. Gerekçesi yazılamayan kısıt silinir; çelişki raporu bu gerekçeyi kullanıcıya gösterir.

### 3.1 `order`: sıralama

```json
{ "kind": "order", "from": "title.enter.end", "to": "title.exit.start", "min_gap": { "ms": 1700 }, "cause": "…" }
```

`to ≥ from + min_gap` demektir. Üç kullanımı vardır:
- **Sıralama:** `min_gap` = 0 ise "`to`, `from`'dan önce olamaz".
- **En kısa süre:** İki çapa aynı elemanınsa `min_gap` en kısa süredir.
- **Üst sınır:** `min_gap` negatif olabilir. `order(b → a, −c)`, `a ≥ b − c`, yani `b ≤ a + c` demektir: "b, a'dan en fazla c sonra". Şema 1'de üst sınır ayrı bir tür değildir; bu biçimle yazılır.

### 3.2 `offset`: örtüşme ve sabit aralık

```json
{ "kind": "offset", "from": "title.enter.end", "to": "card.enter.start", "delta": { "ms": -120 }, "cause": "…" }
```

`to = from + delta` demektir. Negatif `delta` örtüşmedir. Örnekteki kısıt, "kart, başlık oturmadan 120 ms önce girer" kuralıdır (`cekirdek-mimari.md` §2).

### 3.3 `snap`: vuruşa yapıştırma

```json
{ "kind": "snap", "anchor": "s2.start", "grid": "bar", "shift": { "ms": 0 }, "cause": "…" }
```

Çapa, ızgaranın bir noktasına `shift` eklenmiş bir ana düşer. `grid` ya `beat` (vuruş) ya da `bar` (ölçü başı) olur.
- Negatif `shift`, bilinçli olarak vuruştan hemen önce kesmektir (SES-10'un "%20–30" payı). 0007'deki ~87 ms öngörü de bu yolla yazılabilir.
- Yapıştırma **yalnızca ileri** doğrudur; tanımı §5'te.

### 3.4 `pin`: elle sabitleme

```json
{ "kind": "pin", "anchor": "hero.start", "at_ms": 2000, "cause": "…" }
```

`anchor = at_ms` demektir; at_ms film başından ms'dir, 0 ≤ at_ms ≤ 3 600 000.
- Matematik olarak `offset(film.start → anchor)` ile aynıdır. Ama niyet farklıdır: sabitleme kaçış kapısıdır. Arayüz onu iğneyle gösterir, tek tıkla kaldırılır, çelişki raporunda ayrı türden bir öneri alır.
- Bir değeri (konum, ölçek) elle sabitlemek kısıt değil, anahtar karedir ([02](02-belge-modeli.md) §6).

### 3.5 En kısa süre

İki yolla yazılır:
- **Örtük:** Okunacak her metin için okuma süresi (§4).
- **Açık:** `order` ile, aynı elemanın iki çapası arasında.

Bir çelişki ancak bir döngü üst sınır taşıdığında oluşur. Üst sınırı şunlar getirir: eşitlikler (`offset`, `pin`, `fixed`, `fill`, `sequence`, hareket süreleri, roller) ve negatif `min_gap`'li `order`. Yalnızca alt sınırlardan oluşan bir belge her zaman çözülebilir.

## 4. Okuma süresi: metnin içsel süresi

Bir katmanın `text_role` değeri `read` ise, primitifin bildirdiği her **okuma penceresi** (w.start, w.end) için:

| Eşik | Kural | Kim uygular | Kaynak |
|---|---|---|---|
| **Sert** | `w.end − w.start ≥ 50 ms × n` (saniyede 20 karakter) | Çözücü: R10 kısıtı | TYP-01 hata eşiği |
| **Uyarı** | `w.end − w.start ≥ max(5/6 sn, n/17 sn)` | Linter | TYP-01 uyarı eşiği |

- **n:** Metnin NFC biçimindeki Unicode skaler değer sayısı. Boşluk ve satır sonu dahildir.
  - Grafem kümesi değil skaler değer sayılır, çünkü grafem sayımı Unicode sürümüne bağlı bir tabloya ihtiyaç duyar. Türkçe ve İngilizce metinde NFC'de ikisi aynı sayıyı verir. Emoji zaten yasak (TYP-18).
- **Pencere:** Pencereyi primitif bildirir. `text@1` sözleşmesinde pencere, `enter` varsa onun bitişinden, yoksa düğümün başından; `exit` varsa onun başlangıcına, yoksa düğümün bitişine kadardır. "Metin tam girip %90 opaklığa ulaştıktan sonraki tutuş" tanımı (TYP-01) buna karşılık gelir.
- **Neden çözücü uyarı eşiğini zorlamıyor:**
  - 0001'in kendi kelime takası (her kelime 0,667 sn) uyarı eşiğinin altında, hata eşiğinin üstünde.
  - A çıtalı bir emsali çözülemez ilan eden bir dil yanlış olurdu.
  - Uyarı eşiğini kör test ve insan paneli kalibre eder (FELSEFE ilke 3). Tasarımcı ya da yapay zekâ daha uzun tutuşu açık bir `order` ile yazar ([`ornekler/01`](ornekler/README.md)).
- **Kaçış yok:** `texture` ve `none` metinler bu kurala tabi değildir. Ama okunacak bir metni `texture` yapmak kuralı aşmanın yolu değildir. Doku metni odakta olamaz; linter bunu ayrıca denetler.

## 5. Tempo ve vuruşa yapıştırma

**Izgara.** Tempo `bpm_milli`, `origin_ms`, `beats_per_bar` ([02](02-belge-modeli.md) §1.1) ile:

```
P_beat = 60 000 000 / bpm_milli   ms (kesin rasyonel; 90 BPM'de 2000/3)
P_bar  = beats_per_bar × P_beat
G(grid, shift) = { origin_ms + k · P_grid + shift  |  k tam sayı }
```

`origin_ms` bir ölçü başıdır. Izgara iki yöne sonsuz uzanır.

**Yapıştırma işlemi.** Sonuç şu işlemle tanımlanır:

1. `snap` dışındaki bütün kısıtlarla en erken çözümü (§6) hesapla.
2. Bekleyen `snap` kısıtları arasından, güncel çözümde çapası en erken olanı seç. Eşitlikte kısıt kimliğinin bayt sırası belirler.
3. t, çapanın güncel değeri olsun. v = G'nin t'ye eşit ya da t'den büyük ilk noktası.
4. `çapa = v` eşitliğini ekle ve en erken çözümü yeniden hesapla. Çözüm yoksa `snap_blocked` raporu verilir (§7).
5. Bekleyen `snap` kalmayana kadar 2. adıma dön.

**Neden yalnızca ileri:**
- En erken çözümde her çapa alabileceği en küçük değerdedir. Onu daha erkene çekmek bir kısıtı bozar.
- "En yakın vuruşa" yapışmak ancak içerik kısalırsa mümkündür. Bu bir tasarım kararıdır, çözücünün değil.
- Yapıştırma içeriği **uzatır**: `fill` elemanlar yeni bitişe kadar uzar, tutuşlar büyür ([`ornekler/02`](ornekler/README.md)'de sahne 2730 ms'den 4000 ms'ye, ölçü başına uzar).
- Uzatma yarım ölçüyü geçerse bu, ritmin içeriğe uymadığının işaretidir. Linter'a aday kural: A3.2.

**Bilinen sınır:** İşlem açgözlüdür, çapaları zaman sırasıyla tek tek yerleştirir. Yapıştırılmış iki çapa negatif bir aralıkla birbirine bağlıysa, sonradan yerleşen önceki yerleşmiş olanı itmek zorunda kalabilir. Bu durumda daha geç bir ızgara noktasında bir çözüm olsa bile `snap_blocked` raporlanabilir. Rapor, iten ve itilen kısıtı gösterir; bu yüzden düzeltilebilir. Bu sınır, tanımın her uygulamada aynı sonucu vermesinin bedelidir.

## 6. Çözüm

Bir belgenin çözümü şu adımlarla tanımlanır:

1. **Doğrulama:** Ayrıştırma ([01](01-kanonik-kodlama.md) §8) ve yapısal kurallar ([02](02-belge-modeli.md) §11).
2. **Kısıt grafiği:** Her çapa bir köşedir. `b ≥ a + c` biçimindeki her kısıt, a'dan b'ye ağırlığı c olan bir kenardır. Eşitlik iki kenardır: `b = a + c`, hem `b ≥ a + c` hem `a ≥ b − c` demektir. Bütün süreler tam sayı tike çevrilir ([01](01-kanonik-kodlama.md) §6.3).
3. **En erken çözüm:** Her çapanın değeri, `film.start`'tan o çapaya giden **en uzun yolun** ağırlığıdır.
   - **Varlık:** Grafikte toplam ağırlığı pozitif bir döngü yoksa en erken çözüm vardır. Her çapa R3 ve R7 zincirleriyle `film.start`'a bağlıdır, dolayısıyla ≥ 0'dır ve alttan sınırlıdır.
   - **Teklik:** Fark kısıtlarının olurlu çözümleri, bileşen bazında minimum altında kapalıdır. x ve y olurluysa, min(x, y) de olurludur: `min(x_b, y_b) − min(x_a, y_a) ≥ c`, çünkü küçük olan b değeri kendi a değerinden en az c büyüktür. Bu yüzden her çapayı aynı anda en küçük değerine götüren tek bir çözüm vardır.
   - **Anlamı:** Her şey olabildiği kadar erken olur. Bu, Auto Layout'taki "hug"ın zamandaki karşılığıdır. Daha uzun bir tutuş istenirse açıkça yazılır.
   - **Aralık:** Bir çapanın değeri 3 600 000 ms'yi aşarsa belge çözülemez (`time_range`).
4. **Vuruşa yapıştırma** (§5).
5. **Anahtar kare denetimleri** ([02](02-belge-modeli.md) §6; kodlar §7.6).
6. **Kareye niceleme:** Her çapa, istenen kare hızında bir kare indeksine düşer ([01](01-kanonik-kodlama.md) §6.4).

**Sonuç:** Her çapa için kesin bir zaman ve her kare hızı için bir kare indeksi.

**Uygulama serbestliği:** Aynı sonucu veren her algoritma geçerlidir: Bellman–Ford, artımlı en uzun yol, değişen alt grafiği yeniden hesaplama. Hedef, bir kısıt değişikliğinden sonra yeniden çözümün 100 ms'nin altında kalmasıdır (`cekirdek-mimari.md` §8). Sonuç kayan noktaya, harita yineleme sırasına ya da iş parçacığı sayısına bağlı olamaz. Tanımda sıraya bağlı tek yer §5'in 2. adımıdır ve o da kesin bir sırayla tanımlıdır.

**Yeniden çözüm:** Metin uzunluğu, tempo, kare hızı ya da bir kısıt değişince çözüm baştan tanımlanır. Örnekler:
- [`ornekler/02`](ornekler/README.md)'de tempo 120'den 100 BPM'e inince ikinci sahne kendiliğinden 4000 ms'den 4800 ms'ye kayar.
- Aynı örnekte kartın metni 63 karaktere uzayınca ikinci sahne bir sonraki ölçü başına, 6000 ms'ye taşınır.

## 7. Çelişki ve döngü raporu

### 7.1 Çelişki nedir

Kısıt grafiğinde ağırlıkları toplamı pozitif olan bir döngü, bu kısıtların birlikte zamanın kendisinden fazlasını istediği anlamına gelir. Toplam, **eksik süredir** (`excess`).

- **Sıfır ağırlıklı döngü çelişki değildir.** Çapaları birbirine eşitler. Örneğin karşılıklı iki `order`, ikisi de 0 boşlukla.
- **"Döngüsel kısıt" ne demek:** `veri-mimarisi.md` §3.2'deki "döngüsel kısıt" bu şartnamede **karşılanamayan döngü** demektir. Döngünün kendisi hata değildir; her eşitlik zaten iki köşeli bir döngüdür.

**Neden döngü doğru açıklamadır:** Basit, pozitif bir döngü indirgenemez bir çelişkidir. Döngüdeki herhangi bir kısıt kaldırılırsa kalanlar birlikte karşılanabilir, çünkü geriye bir yol kalır. Yani kullanıcıya gösterilen her kısıt suçun gerçek bir parçasıdır; masum bir kısıt gösterilmez.

### 7.2 Kenarların kaynağı

Her kenar, onu doğuran kural ya da kısıtla etiketlenir. Aynı iki çapa arasında birden çok kural aynı yönde kenar doğurabilir. O zaman yalnızca en büyük ağırlıklı (en sıkı) kenar grafikte kalır; o ağırlığı veren **bütün** kaynaklar raporda listelenir.

| Öncelik | Etiket | Kaynak |
|---|---|---|
| 1 | `constraint:<kimlik>` | Açık kısıt: `order`, `offset`, `pin`; ya da bir `snap`'in eşitliği, yerleşmiş ya da denenmekte olan (§5, 4. adım) |
| 2 | `timing:<düğüm>` | R4 (`fill`) ya da R5 (`fixed`) |
| 3 | `sequence:<ebeveyn>:<çocuk>` | R6 |
| 4 | `motion_duration:<düğüm>.<hareket>` | R8 |
| 5 | `motion_role:<düğüm>.<hareket>` | R9 |
| 6 | `reading:<düğüm>` | R10 |
| 7 | `primitive:<düğüm>:<kural>` | R11 |
| 8 | `containment:<düğüm>` ya da `containment:<düğüm>.<hareket>` | R3, R7 |
| 9 | `span:<düğüm>` | R2 |
| 10 | `root` | R1 |

Kaynak listesi bu öncelik sırasıyla, eşitlikte etiketin bayt sırasıyla yazılır. Bir kenarın **anahtarı**, listenin ilk kaynağıdır: `(öncelik, etiket)`.

### 7.3 Hangi döngü raporlanır

Birden çok pozitif döngü olabilir. Raporlanan döngü, aşağıdaki işlemin çıktısı olarak tanımlanır. Bu işlem, aynı grafik için her uygulamada aynı döngüyü verir.

1. **Sıralar:** Köşeler (çapalar) bayt sırasıyla dizilir. Kenarlar `(öncelik, etiket, from, to)` sırasıyla dizilir; öncelik ve etiket kenarın anahtarıdır (§7.2).
2. **Yürüyüş ağırlıkları:** Her köşe s ve k = 1, 2, … için, s'den başlayan tam k kenarlı yürüyüşlerin en büyük ağırlığı hesaplanır:
   ```
   W₀(s, s) = 0;  W₀(s, v) = −∞  (v ≠ s)
   W_k(s, v) = max { W_{k−1}(s, u) + w  |  u → v kenarı, ağırlık w }
   ```
   Her (s, k, v) için **seçilen kenar**, maksimumu veren kenarlardan kenar sırasında ilk olandır.
3. **Döngü uzunluğu:** k*, herhangi bir s için W_k(s, s) > 0 olan en küçük k'dir. En kısa pozitif kapalı yürüyüş basit bir döngüdür; değilse daha kısa bir pozitif döngü içerirdi.
4. **Başlangıç:** s*, W_{k*}(s, s) değeri en büyük olan köşedir. Eşitlikte bayt sırasıyla en küçüğü seçilir.
5. **Geri izleme:** v = s* ve k = k*'dan başlanır. Her adımda (s*, k, v) için seçilen kenar alınır, v o kenarın `from`'u olur, k bir azalır; k = 0 olana kadar sürer.
6. **Yazım:** Döngü, içindeki bayt sırasıyla en küçük çapadan başlayarak, kenar yönünde yazılır.

Maliyet O(V²·E)'dir ve yalnızca çelişki olduğunda ödenir. Sonuç sezgisel olarak da tanımlıdır: en az kenarlı çelişki, eşitlikte eksik süresi en büyük olan.

### 7.4 Rapor

Raporun Rust tipi A1.3'te tanımlanır ve TypeScript'e üretilir. Bağlayıcı içeriği şudur:

| Alan | Tür | Anlamı |
|---|---|---|
| `code` | `"infeasible"` \| `"snap_blocked"` | Çelişki türü |
| `excess_ms` | rasyonel `{num, den}` | Eksik süre |
| `cycle` | kenar dizisi | Her kenarda `from`, `to`, `bound_ms` (rasyonel) ve `sources` (etiket listesi). Kenar, `to ≥ from + bound_ms` demektir |
| `snap` | `{constraint, natural_ms, candidate_ms}` | Yalnızca `snap_blocked`'da: hangi yapıştırma, çapanın yapıştırmadan önceki değeri ve denenen ızgara noktası |
| `remedies` | öneri dizisi | Bu döngüyü tek başına kıran değişiklikler (§7.5) |

Arayüz bu raporu insan diliyle yazar; yapay zekâ ajanı ise yapılandırılmış hâliyle alır. Yamasının neden reddedildiğini zaman, eleman ve ölçümle öğrenir (FELSEFE ilke 10).

### 7.5 Öneriler

Bir kenar ancak listelenen **bütün** kaynakları gevşetilebiliyorsa gevşetilebilir. Bir öneri yalnızca şu durumda yazılır: tek bir değişiklik o kenarın sınırını en az `excess` kadar gevşetiyor ve alanları kendi aralıklarında bırakıyor.

| Kaynak | Öneri |
|---|---|
| `order` | `min_gap`'i en az `excess` kadar azalt ya da kısıtı kaldır |
| `offset` | `delta`'yı kenar yönüne göre `excess` kadar değiştir ya da kısıtı kaldır |
| `pin` | `at_ms`'i taşı ya da sabitlemeyi kaldır |
| `snap` (`snap_blocked`'da) | Kaldır, `shift`'i değiştir ya da `bar` yerine `beat` kullan |
| `fixed` | Süreyi en az `excess` kadar uzat (ya da kısalt). Süre vuruş cinsindeyse iki seçenek verilir: gereken değeri karşılayan en küçük tam vuruş sayısı (`div` = 1) ve gereken kesin süre (ms) |
| `fill` | `fill` yerine `hug` |
| `sequence` | Geçiş örtüşmesini değiştir. Örtüşme ≥ 0 kalmalı |
| `motion_duration` | Token aralığı izin veriyorsa süreyi değiştir. Yayda süre T'dir; gereken T'yi söyle, başka bir token seçilir |
| `reading` | Metni en az ⌈excess / 50 ms⌉ karakter kısalt ya da pencereyi uzat |
| `primitive` | Primitifin bildirdiği gevşetme: sınırın zaman parametresi, döngüdeki bütün kenarlarına etkisiyle birlikte en az `excess` kadar (ADR 0028) |
| `containment`, `span`, `motion_role`, `root` | Yapısal; öneri yok |

Bir döngüyü kırmak başka bir döngüyü açığa çıkarabilir. Öneri uygulanınca çözüm baştan yapılır.

### 7.6 Diğer çözücü hataları

| Kod | Ne |
|---|---|
| `keyframe_collision` | Aynı özellikte iki anahtar kare tam olarak aynı ana düştü |
| `keyframe_outside_span` | Anahtar kare, düğümün `[start, end]` aralığının dışında |
| `keyframe_order` | Bir anahtarın `from`'u, zamanca hemen önceki anahtar değil |
| `time_range` | Bir çapanın değeri 3 600 000 ms'yi aşıyor ([01](01-kanonik-kodlama.md) §6.3) |

### 7.7 Rapor ne zaman verilir

- Her günlük kaydı kabul edilmeden önce çözülür ([04](04-operasyonlar.md) §4). Çelişki üreten kayıt reddedilir ve rapor gönderene döner (`veri-mimarisi.md` §3.2).
- **Değişmez kural:** Kabul edilmiş her belge durumu çözülebilirdir. Render'a, hash'e ve yapay zekâya giden belge hiçbir zaman "yarı çözülmüş" değildir.
- Editör, kullanıcı yazarken çelişkiyi canlı gösterir ve kaydı göndermeden önce önerileri sunar. Bu arayüz işidir (A7).

### 7.8 Örnek

[`ornekler/04-celiski.json`](ornekler/04-celiski.json), `ornekler/02`'nin aynısıdır; tek farkı ikinci sahnenin 8 yerine 4 vuruşa (2000 ms) sabitlenmesidir. Kapanış cümlesi şunları ister:
- 600 ms giriş (`ease.glide`)
- 1300 ms okuma (26 karakter × 50 ms)
- 300 ms çıkış (`ease.exit`)

Toplam 2200 ms eder. Rapor 8 kenarlı bir döngü ve **200 ms eksik** verir. Öneriler:
- Girişi en çok 400 ms yap.
- Metni en az 4 karakter kısalt.
- Sahneyi 5 vuruş ya da en az 2200 ms yap.

Çıkış önerilmez: 300 ms'den 200 ms düşmek, `ease.exit`'in 270 ms alt sınırının altına iner. Raporun tamamı [`ornekler/README.md`](ornekler/README.md)'de.

## 8. Neden fark kısıtları ve sınırları

**Kazanç** (ayrıntı ADR 0018'de):
- Sonuç bir algoritmanın değil, matematiğin tanımıdır. Masaüstü, senkron sunucusu ve render işçisi aynı zamanları hesaplar.
- Kayan noktalı bir simpleks (Cassowary) aynı kod yolunda belirlenimci olabilir, ama eşit güçlü çözümler arasındaki seçim uygulamaya bırakılır. Ayrıca ε toleransı ister.
- Çelişkinin açıklaması bedavadır: bir döngü.

**Bu dilde yazılamayanlar ve yerine yapılanlar:**

| Yazılamaz | Neden | Yerine |
|---|---|---|
| Oranlı ilişki: "iki anın ortası", "filmi %80'e sıkıştır" | Fark kısıtı değil | Ortayı editör ya da yapay zekâ hesaplar ve `offset` yazar. Süre varyantı ayrı bir dal ve yeniden çözümdür |
| Yumuşak tercih ve güç: "mümkünse 1,5 sn" | Tek çözüm tanımını bozar; çelişkiyi gizler | Tutuşu açıkça yaz; çelişirse rapor gelir |
| "En yakın vuruş" | En erken çözümde geriye gidilemez (§5) | İçeriği kısalt ya da `shift` kullan |

**Yeniden açma koşulu:** Bu sınırlardan biri A1.3–A4 boyunca gerçek filmlerde tekrar tekrar engel olursa (ADR 0018).

## 9. `cekirdek-mimari.md` §2'deki örneğin karşılığı

| Çekirdek mimarideki satır | Bu dilde |
|---|---|
| `kart.giriş.başlangıç = başlık.oturma.bitiş − 120ms` | `offset`: `from` = `title.enter.end`, `to` = `card.enter.start`, `delta` = `{"ms": -120}` |
| `kart.giriş.easing = @marka.premium` | Kısıt değil; hareketin `curve` alanı (bir token) |
| `sahne_4.kesme = en_yakın(müzik.ölçü_başı, sahne_3.bitiş)` | `snap`: `anchor` = `s4.start`, `grid` = `bar`. Sahne 3'ün içeriği bitince gelen ilk ölçü başı (§5) |
| `başlık.süre ≥ okuma_süresi(başlık.metin)` | Örtük (R10); yazmaya gerek yok |
| `kart.konum = ızgara.merkez + parallax(kamera, z=2)` | Uzamsal; şema 1'de primitif parametresi |

`ornekler/02` bu dört zamanlama satırının çalışan hâlidir.
