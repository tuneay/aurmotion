# 02 · Belge Modeli: Tipler

> Belgede neler var: düğümler, özellikler, hareket niyetleri, elle sabitlenmiş anahtar kareler, token'lar, varlıklar, kilitler.
> Değerlerin yazımı ve birimleri [01](01-kanonik-kodlama.md)'de, zamanlamanın anlamı [03](03-kisit-dili.md)'te.
> Tablolarda "✓" zorunlu, "—" isteğe bağlı demektir. Varsayılan değer yoktur ([01](01-kanonik-kodlama.md) §4).

---

## 0. Kök

Belge tek bir kayıttır:

| Alan | Tür | Anlamı |
|---|---|---|
| `schema` | tam sayı ≥ 1 | Şema sürümü; bu şartname `3`, motor `1` ve `2`'yi de okur ([05](05-hash-ve-surumleme.md) §3) |
| `nodes` | harita `Id` → Node | Düğümler. Düz bir haritadır; ağaç yapısı `parent` alanıyla kurulur (§1) |
| `constraints` | harita `Id` → Constraint | Açık kısıtlar ([03](03-kisit-dili.md) §3) |
| `tokens` | harita `TokenId` → Token | Belgenin kullandığı token'ların değerleri (§7) |
| `assets` | harita `Id` → Asset | Varlık yuvaları ve içerik hash'leri (§8) |
| `locks` | harita `Id` → Lock | "Buna dokunma" kilitleri (§9) |

**Belge kendi kendine yeterlidir:**
- **Token'lar belgenin içindedir.** Belge, kullandığı token'ların değerlerinin kopyasını taşır; kaynağı `source` alanında yazar. Marka kiti değişirse belgeye kendiliğinden yansımaz. Yansıması bir operasyondur: geçmişte görünür, geri alınabilir, hash'te iz bırakır. Böylece "dokunulmayan piksel değişmez" sözü, belgenin dışında bir şey değişti diye kırılamaz.
- **Dış bağlantılar değişmezdir.** Primitiflere değişmez sürümle (`text@1`), varlıklara içerik hash'iyle bağlanılır (`veri-mimarisi.md` §0, ilke 3 ve 4).
- **Belge kendi kimliğini taşımaz.** `document_id` ve `branch_id` günlük kaydının zarfındadır ([04](04-operasyonlar.md) §1). Aynı içerikli iki belge aynı hash'i verir; varyantlar önbelleği paylaşabilir.
- **Çözülmüş anahtar kareler belgede değildir.** Onlar çözücünün çıktısıdır. Belgede yalnızca **elle sabitlenmiş** anahtar kareler vardır (§6).

**Şema 1 ve şema 2.** Şema 2, şema 1'in üstüne yalnızca ekler; hiçbir alanı kaldırmaz, yeniden adlandırmaz, anlamını değiştirmez ([ADR 0087](../docs/adr/0087-sema-2-icerik-ve-goc.md)). Şema 2'nin getirdikleri:

| Ne | Nerede |
|---|---|
| Obtüratör: `film.shutter` | §1.1 |
| Film geneli gren: `film.grain` | §1.1 |
| Tablo varlığı: `table` türü ve `atelier.table@1` biçimi | §8, §8.1 |
| Uzamsal fark kısıtları: `align` ve `gap` | [03](03-kisit-dili.md) §10 |

`schema` alanı `1` olan bir belge bunların hiçbirini taşıyamaz. Taşırsa okuyucu yapının yolunda `schema_version` ile reddeder: yapıyı tanır, ama o sürümde yoktur ([01](01-kanonik-kodlama.md) §8).

**Şema 3.** Şema 3, şema 2'nin üstüne yalnızca ekler ([ADR 0096](../docs/adr/0096-sema-3-film-kamerasi.md)):

| Ne | Nerede |
|---|---|
| Filmin kamerası: `film.camera` | §1.1 |
| Katmanın derinliği: `depth_milli` | §1.4 |

`schema` alanı `1` ya da `2` olan bir belge bunları taşıyamaz; taşırsa ret yine yapının yolunda `schema_version`'dır. Okuyucu bir belgenin bütün sonraki sürüm yapılarını yol sırasıyla dizer, ilkini bildirir.

## 1. Düğümler

Dört düğüm türü vardır: `film`, `scene`, `group`, `layer`.

- **Ağaç:** Kök dışındaki her düğümün bir `parent`'ı vardır. Ağaç döngüsüzdür.
- **Kardeş sırası:** `order` alanının bayt sırasıdır (kesirli indeks; dilbilgisi [01](01-kanonik-kodlama.md) §3.2).
  - `order` kardeşler arasında benzersizdir.
  - Son karakteri `0` olamaz. Böylece iki anahtarın arasına, 64 karakter sınırına varılmadıkça her zaman yeni bir anahtar sığar ve bir ekleme diğer kardeşleri yeniden numaralandırmaz (`veri-mimarisi.md` §3.2).
  - Sınıra varılırsa istemci, kardeşlerin anahtarlarını yeniden dağıtan bir `batch` gönderir. Bu `batch`, aynı sırayı koruyan `move_node`'lardan oluşur ([04](04-operasyonlar.md) §2).
- **Kimlik:** Düğüm kimliği okunur bir `Id`'dir (`title`, `s17_words`) ve oluşturulduktan sonra değişmez. Okunur kimlik, kısıtların ve yapay zekânın düğümlere adıyla başvurabilmesi içindir: `card.enter.start`.

### 1.1 `film`: kök

Kimliği her zaman `film`'dir. `parent` ve `order` alanı yoktur.

| Alan | Tür | | Anlamı | Kaynak |
|---|---|---|---|---|
| `kind` | `"film"` | ✓ | | |
| `genre` | `"feature"` \| `"brand"` | ✓ | Özellik filmi gerçek arayüzü, marka filmi metaforu gösterir | `mimari.md` §3.1 |
| `narrative_contract` | metin | ✓ | "Kullanıcı X yapar, ürün Y'yi değiştirir, Z olur." | FELSEFE ilke 11 |
| `language` | `Language` | ✓ | Filmdeki metnin dili ([01](01-kanonik-kodlama.md) §3.2). Şekillendirme yerel biçimleri (`locl`: Türkçede f+i, İ) buna göre seçer; büyük/küçük harf dönüşümü ve satır kırma da buna bağlanır | `render-mimarisi.md` §5, `tipografi-stratejisi.md` §5.9 |
| `canvas` | `{width_px, height_px}` | ✓ | Tasarım kanvası; her kenar 16–16 384 | |
| `fps` | `{num, den}` | ✓ | Ana kare hızı: final render'ın hızı. Önizleme başka hızda olabilir. num ≤ 240 000; den ∈ {1, 1001}; 1 ≤ num/den ≤ 240 ([01](01-kanonik-kodlama.md) §6.4) | HRK-22 |
| `background` | `TokenId` (color) | ✓ | Kanvasın zemini | GRS-07 |
| `tempo` | Tempo | — | Vuruş ızgarası ([03](03-kisit-dili.md) §5). Yoksa vuruş cinsinden süre ve `snap` yasaktır | |
| `shutter` | Shutter | — | Obtüratör (şema 2). Yoksa obtüratör kapalıdır: hareket bulanıklığı yok | `render-mimarisi.md` §7, ADR 0070 |
| `grain` | Grain | — | Film geneli gren (şema 2). Yoksa gren yok | `render-mimarisi.md` §8, ADR 0049, 0071 |
| `camera` | Camera | — | Filmin kamerası (şema 3). Yoksa kare tuvalin kendisidir | ADR 0096 |
| `timing` | `hug` \| `fixed` | ✓ | §2. `fill` kökte yasak | |
| `arrange` | `sequence` \| `parallel` | ✓ | §2 | |

**Tempo:**

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `bpm_milli` | tam sayı, 20 000–400 000 | ✓ | Tempo; 90 BPM = 90 000 |
| `origin_ms` | tam sayı, \|n\| ≤ 3 600 000 | ✓ | Bir ölçü başının film zamanı. Izgara bu andan iki yöne uzanır |
| `beats_per_bar` | tam sayı, 1–16 | ✓ | Ölçüdeki vuruş sayısı |

**Shutter** (şema 2):

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `angle_mdeg` | tam sayı, 1–360 000 | ✓ | Obtüratör açısı, derecenin binde biri. Kare süresinin `açı / 360°`'i boyunca obtüratör açıktır; açık aralık karenin anının çevresinde ortalanır. 180° = `180000` |

- Hareket bulanıklığı açık bir karardır; arayüz filmlerinde çoğu zaman kapalıdır (`render-mimarisi.md` §7). Bu yüzden alanın yokluğu "kapalı" demektir; motorun bir varsayılan açısı yoktur.
- Bulanıklığın nasıl hesaplandığı (anlar, an sayısı, katman başına biriktirme) motorundur ve render kaydında yazılır ([ADR 0070](../docs/adr/0070-hareket-bulanikligi.md)). Belge yalnızca açıyı taşır.

**Grain** (şema 2):

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `sigma_milli` | tam sayı, 1–3 800 | ✓ | Grenin şiddeti: orta griye (sRGB 0,5) düşen greni σ, 8 bit kodun binde biri. ADR 0049'un kaynak aralığı 0,70–3,8 kod, teslim sonrası hedefi 0,77 kod |
| `seed` | tam sayı, 0–4 294 967 295 | ✓ | Tohum. Grenin rastgeleliği yalnızca bundan ve kare numarasından gelir (§10, madde 6) |

- Gren bütün kareye, çıktı dönüşümünden önce uygulanır (`render-mimarisi.md` §1, §8).
- Grenin ölçülmüş modeli motorundur ve render kaydında yazılır: çıktı pikseli başına beyaz gren, her karede yeni çekim, ışığa yanıt (`L^0,58`), renk greninin luma'ya oranı 0,46 ([ADR 0049](../docs/adr/0049-gorunum-tokenlari.md)). Belge yalnızca filmin seçtiği şiddeti ve tohumu taşır.
- Gren bir katmanın alanında da olabilir (`grain_gradient@2`, [ADR 0071](../docs/adr/0071-shader-dugumu-abi.md)). Film geneli gren ondan bağımsızdır; ikisi birlikteyse ikisi de uygulanır.

**Camera** (şema 3, [ADR 0096](../docs/adr/0096-sema-3-film-kamerasi.md)):

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `keyframes` | harita `Id` → CameraKeyframe | ✓ | Çerçevelemenin elle sabitlenmiş anahtar kareleri. Boş harita dinlenen kameradır |

**CameraKeyframe:** bir katman anahtar karesinin alanları (§6), kameranın üç özelliğinde:

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `property` | `"x"` \| `"y"` \| `"zoom"` | ✓ | `x`, `y`: karenin ortasındaki tasarım noktası. `zoom`: tasarım düzleminin ne kadar büyük göründüğü, binde bir; 1000 tasarlandığı gibi |
| `at` | `{anchor, offset}` | ✓ | An: bir çapa + `Time` kayması (§6) |
| `value` | PropValue | ✓ | `x` ve `y` için `px` (±65 536), `zoom` için `milli` (1–1 000 000) |
| `from` | `Id` (kamera anahtar karesi) | — | Bu anahtara gelinen önceki anahtar; aynı özellikte olmalı |
| `curve` | `TokenId` (bezier, exp_in, linear) | `from` varsa ✓, yoksa yasak | `from` ile bu anahtar arasındaki eğri. Yay yasaktır (§6) |

- **Yokluk anlamdır:** `camera` yoksa kare tuvalin kendisidir. Anahtarı olmayan özellik dinlenir: `x` tuvalin yatay ortası, `y` dikey ortası, `zoom` 1000. Dinlenen kamera kareye dokunmaz: kare, kamerasız belgeninkiyle bit bit aynıdır. Motorun varsayılan bir kamera hareketi yoktur.
- **Değer** §6'daki gibidir: ilk anahtardan önce ilkinin değeri; `from`'lu anahtara eğriyle gelinir, `from`'suz anahtarda sıçranır. Anahtar karelerin anı kareye nicelenir; kamera yolu çözücünün çapalarına biner, çapa kayınca kayar.
- **Görüntü:** Kamera `x`, `y`'ye bakar ve `zoom` kat yakındır: tasarım düzleminin `q` noktası karede `merkez + zoom · (q − (x, y))`'dedir. Kamera bütün katmanlara uygulanır: yerleşime, bulanıklığa, maskelere ve kırpmalara. Shader zemini de kameranın görüşüyle çizilir ([ADR 0096](../docs/adr/0096-sema-3-film-kamerasi.md)); tek renkli dolgu (`solid@1`) her yerleşimde karenin tamamıdır.
- **Kesme:** `from`'suz bir anahtar, özelliğin ondan önce tuttuğu değeri değiştiriyorsa **kesmedir**: çerçeveleme tek karede değişir. Aynı değeri tutan `from`'suz anahtar bir bekleme işaretidir, kesme değildir.
  - Hareket hâlindeki kamera kesilirken iki anahtar aynı ana düşer: önceki yolun `from`'lu **varış** anahtarı ve `from`'suz **kesme** anahtarı. O anda varış önce, kesme sonra gelir; sonraki anahtar kesmeden yola çıkar (`from`'u kesmedir). Aynı özellikte aynı ana başka bir anahtar düşemez ([03](03-kisit-dili.md) §7.6).
  - Varışın değeri hiç görünmez: kesme karesinde kesmenin değeri geçerlidir. Varış, kesmeye hızlanan yolun bittiği yeri ve eğrisini söyler; kamera kesmede durmaz (`mimari.md` §3.2).
- **Obtüratör:** Kamera hareketi obtüratörle bulanır (Shutter). Kesme bulanmaz: kesme karesinin obtüratör anları kesmeden sonraki çerçevelemeyi görür.
- **Derinlik:** Bir katmanın `depth_milli`'si (§1.4) onu tasarım düzleminin arkasındaki bir düzleme koyar. İğne delikli bir kamera dinlenirken her düzlemi tasarlandığı gibi görür; hareket edince uzak düzlem daha az hareket eder (paralaks): `d = depth_milli / 1000` için tasarım düzlemindeki `Δ` kaydırma o düzlemde `Δ / (1 + d)`'dir, `zoom` ise o düzlemi `zoom · (1 + d) / (1 + d · zoom)` kat gösterir (kamera uzaklığının `1 / zoom`'una gelmiştir).
- **Alan derinliği** (merceğin bulanıklığı, odak) kamerada yoktur: P7'nin fiziksel kamerasıdır (`render-mimarisi.md` §8.1). Bugünkü derinlik bulanıklığı `focus@1`'in `depth`'idir ([ADR 0097](../docs/adr/0097-focus-1-kameranin-kisayolu.md)).
- Bir sahnenin kendi kamerası yoktur: sahne düzeyindeki çerçeveleme, sahnenin çapalarına binen film anahtarlarıyla yazılır (`s2.start`).

### 1.2 `scene`: çekim

| Alan | Tür | | Anlamı | Kaynak |
|---|---|---|---|---|
| `kind` | `"scene"` | ✓ | | |
| `parent`, `order` | | ✓ | Ebeveyn `film` ya da `group` olabilir. Bir sahnenin hiçbir atası sahne olamaz | |
| `intent` | metin | ✓ | Çekimin neden var olduğu | `mimari.md` §2 |
| `product_truth` | metin | ✓ | Çekimin gösterdiği ürün gerçeği. Jenerik çekimi yakalar | GRS-10 |
| `ui_source` | `Id` (varlık) | — | Arayüz gösteren çekimde arayüzün kaynağı: bir ekran görüntüsü ya da Figma karesi. Arayüz primitifi kullanan sahnede yoksa linter hatası verir | GRS-10 |
| `transition_in` | Transition | — | Önceki kardeşten bu sahneye geçiş (§3) | SRK-01 |
| `timing`, `arrange` | | ✓ | §2 | |

### 1.3 `group`

Zaman ve düzen kabıdır. Şema 1'de görseli ve hareketi yoktur.

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `kind` | `"group"` | ✓ | |
| `parent`, `order` | | ✓ | Ebeveyn `film`, `scene` ya da `group` |
| `timing`, `arrange` | | ✓ | §2 |

### 1.4 `layer`: katman

Bir primitifin örneğidir. Çocuğu olmaz.

| Alan | Tür | | Anlamı | Kaynak |
|---|---|---|---|---|
| `kind` | `"layer"` | ✓ | | |
| `parent`, `order` | | ✓ | Ebeveyn `film`, `scene` ya da `group` | |
| `use` | `PrimitiveRef` | ✓ | `text@1`, `word_swap@1`. Sürüm değişmez | `veri-mimarisi.md` §0 |
| `text_role` | `"read"` \| `"texture"` \| `"none"` | ✓ | `read`: okunması beklenen metin, okuma süresine tabidir. `texture`: akan yanıt, durum şeridi, kod gibi doku metni; okuma süresine tabi değildir ama odağa konmaz. `none`: metinsiz | TYP-01 |
| `timing` | Timing | ✓ | §2 | |
| `props` | harita `Id` → PropValue | ✓ | Primitifin parametreleri (§4) | |
| `motions` | harita `Id` → Motion | ✓ | Hareket niyetleri; anahtar, primitifin hareket yuvasının adıdır (§5) | |
| `keyframes` | harita `Id` → Keyframe | ✓ | Elle sabitlenmiş anahtar kareler (§6) | |
| `depth_milli` | tam sayı, 0–1 000 000 | — | Tasarım düzleminin arkasındaki uzaklığı, kameranın dinlenmedeki uzaklığının binde biri (şema 3). Yoksa tasarım düzlemindedir. Yalnızca filmin kamerası okur (§1.1): uzak düzlem kamerayla daha az kayar ve büyür | ADR 0096 |

## 2. Zaman boyutu ve düzen

Bu ikisi "zaman için Auto Layout"un kendisidir (`cekirdek-mimari.md` §2).

**Zaman boyutu (`timing`):**

| Yazım | Ad | Anlamı |
|---|---|---|
| `{"mode": "hug"}` | sar | Süre içerikten ve kısıtlardan gelir. En erken çözümde bitişi, içeriğinin ve kısıtlarının izin verdiği en erken andır. Kısıtlar bitişi geciktirirse süre uzar; başlangıç yine kendi en erken anındadır |
| `{"mode": "fill"}` | doldur | Bitiş, ebeveynin bitişine eşittir; başlangıç serbesttir. Kökte ve `sequence` düzenli ebeveynin çocuğunda yasak |
| `{"mode": "fixed", "duration": Time}` | sabit | Bitiş = başlangıç + süre. Süre ≥ 0 |

**Düzen (`arrange`), kap düğümlerinde (`film`, `scene`, `group`):**

| Değer | Anlamı |
|---|---|
| `sequence` | Çocuklar `order` sırasıyla art arda gelir. İlki ebeveynle birlikte başlar; her sonraki, öncekinin bitişinde başlar. Sahneler arası geçişin örtüşmesi bu bitişten düşülür (§3) |
| `parallel` | Çocuklar yalnızca ebeveynin aralığı içinde kalır; zamanlarını kısıtlar belirler |

**Auto Layout karşılıkları:**

| Figma Auto Layout | Niyet belgesi |
|---|---|
| Hug contents | `hug` |
| Fill container | `fill` |
| Fixed | `fixed` |
| Yatay ya da dikey yığın | `sequence` |
| Mutlak konumlu çocuk | `parallel` + açık kısıt |
| Metnin içsel genişliği | Metnin içsel süresi: okuma süresi ([03](03-kisit-dili.md) §4) |

Bunların formül karşılıkları [03](03-kisit-dili.md) §2'dedir.

## 3. Geçiş (`transition_in`)

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `bond` | `"persistent_element"` \| `"match_cut"` \| `"camera_move"` \| `"none"` | ✓ | Bağ türü: kalıcı eleman, eşleşme kesmesi, kamera hareketi (FELSEFE ilke 5) |
| `via` | `Id` (düğüm) | `bond` ≠ `none` ise ✓; `none` ise yasak | Bağı taşıyan eleman. Bu sahnenin torunudur |
| `overlap` | Time ≥ 0 | ✓ | Önceki kardeşle örtüşme. `{"ms": 0}` sert kesmedir |
| `cause` | metin | ✓ | Geçişin gerekçesi |

- `transition_in` yalnızca `sequence` düzenli bir ebeveynin **ilk olmayan** çocuğu olan bir sahnede bulunabilir.
- Geçişin görsel etkisi (iris, morf, solma) elemanların hareketleriyle yapılır. Geçiş kaydı yalnızca yapıyı (örtüşme) ve anlamı (bağ) taşır.
- `none` bağsız geçiştir. Şema izin verir, linter yakalar (SRK-01): belge taslak halini dürüstçe gösterebilmelidir.

## 4. Özellik değerleri (`PropValue`)

Katman parametreleri, hareket parametreleri ve anahtar kare değerleri **kendini tanımlayan** değerlerdir: tek anahtarlı bir nesne, anahtar da türün adı. Böylece bir araç, primitifin şemasını bilmeden belgedeki bütün token, varlık ve düğüm başvurularını bulabilir. Bir düğüm silinirken başvuru bütünlüğü buna dayanır.

| Biçim | Anlamı | Not |
|---|---|---|
| `{"text": "…"}` | Kullanıcıya görünen metin | NFC; 1–500 skaler değer; U+000A serbest |
| `{"int": n}` | Birimsiz sayaç | |
| `{"bool": b}` | Mantıksal | |
| `{"enum": "…"}` | Primitifin bildirdiği bir sembol | `Id` |
| `{"px": n}` | Uzunluk ya da konum | Tasarım pikseli |
| `{"milli": n}` | Oran | ‰ |
| `{"mdeg": n}` | Açı | Derecenin binde biri |
| `{"time": Time}` | Süre ya da zaman farkı | [01](01-kanonik-kodlama.md) §6.2 |
| `{"token": "…"}` | Token başvurusu | `TokenId` |
| `{"asset": "…"}` | Varlık başvurusu | `Id` |
| `{"node": "…"}` | Düğüm başvurusu | `Id` |
| `{"list": [PropValue, …]}` | Sıralı liste | En fazla 256 eleman |

- **Literal renk yoktur.** Renk her zaman bir `color` ya da `palette` token'ıdır. Paletten gelmeyen renk belgeye yazılamaz (GRS-01).
- Hangi parametrenin hangi türü alacağını, aralığını ve zorunluluğunu primitif bildirir (§10).

## 5. Hareket niyeti (`Motion`)

| Alan | Tür | | Anlamı | Kaynak |
|---|---|---|---|---|
| `role` | `"enter"` \| `"exit"` \| `"standard"` | ✓ | Giriş, çıkış ya da yerinde hareket | `mimari.md` §2 |
| `curve` | `TokenId` (spring, bezier, exp_in, linear) | ✓ | Hareketin tek eğri kaynağı. Token'sız hareket yoktur | HRK-10 |
| `duration` | Time | token türüne göre | `spring`: **yasak**; süre token'ın T değeridir. `bezier`, `exp_in`, `linear`: **zorunlu**, token'ın `[min_ms, max_ms]` aralığında | |
| `cause` | metin | ✓ | Hareketin gerekçesi: dikkat yönlendirme, ilişki, durum değişimi ya da dünya içi bir kaynak | HRK-20, FELSEFE ilke 5 |
| `props` | harita `Id` → PropValue | ✓ | Primitifin bu hareket yuvası için parametreleri | |

- Haritadaki anahtar, primitifin bildirdiği bir **hareket yuvasının** adıdır (`enter`, `exit`, `swap_in`, `push`). Rolün o yuvada izinli olması gerekir.
- Bir katmanda en fazla bir `enter` ve en fazla bir `exit` vardır.
- **Zamanlama:** `enter` düğümün başlangıcında başlar; `exit` düğümün bitişinde biter; süre token'dan ya da `duration`'dan gelir. Formüller [03](03-kisit-dili.md) §2'de.
- **Yayın kuyruğu:** Bir yay hareketinin `end` çapası, başlangıç + T'dir. Yay bu andan sonra da yerleşmeye devam edebilir. Örneğin b = 0 bir yay T anında yolun yaklaşık %98,6'sındadır.
  - Değerlendirme kuyruğu kesmez, sürdürür: düğüm bitene ya da aynı özelliği canlandıran sonraki hareket başlayana kadar ([01](01-kanonik-kodlama.md) §6.4).
  - Çapa yalnızca zamanlamanın referansıdır.

## 6. Elle sabitlenmiş anahtar kareler (`Keyframe`)

Uzmanın kaçış kapısıdır (ADR 0002): her canlandırılabilir özellik elle anahtar kareye sabitlenebilir.

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `property` | `Id` | ✓ | Primitifin canlandırılabilir bir parametresi |
| `at` | `{anchor, offset}` | ✓ | An: bir çapa + `Time` kayması. Mutlak an için `film.start` kullanılır |
| `value` | PropValue | ✓ | `px`, `milli`, `mdeg` ya da `token` (renk) |
| `from` | `Id` (anahtar kare) | — | Bu anahtara gelinen önceki anahtar; aynı özellikte olmalı |
| `curve` | `TokenId` (bezier, exp_in, linear) | `from` varsa ✓, yoksa yasak | `from` ile bu anahtar arasındaki eğri. Yay yasaktır: yayın süresi kendinden gelir, iki anahtarın arasına sığdırılamaz |

- **Zaman:** Anahtar kareler çözücünün değişkeni değildir; bir çapaya **biner**. Çapa kayınca anahtar kare de kayar; film yeniden çözüldüğünde elle yapılan ayar bozulmaz. Anahtar karenin anı da çapalar gibi kareye nicelenir ([01](01-kanonik-kodlama.md) §6.4).
- **Elle kontrol özelliği bütünüyle alır.** Bir özelliğin en az bir anahtar karesi varsa, o özellik bu düğümde **bütün aralık boyunca** anahtar karelerle yönetilir:
  - İlk anahtardan önce ilk anahtarın değeri, son anahtardan sonra son anahtarın değeri tutulur. Tek bir anahtar, özelliği düğüm boyunca o değerde sabitler.
  - Hareketlerin o özellik üzerindeki etkisi ve özelliğin statik parametre değeri bu düğümde geçersizdir. Statik değer belgede kalır; anahtar kareler silinirse yeniden geçerli olur.
  - Bu, After Effects'teki anahtar kare davranışıdır; uzman bunu bekler. Linter, bir hareketin canlandırdığı bir özelliğin anahtar karelerle yönetildiğini bilgi olarak bildirir.
- **Ardışık iki anahtar** (zamanca sıralı) k₁ ve k₂ için:
  - k₂.`from` = k₁ ise değer `curve` ile k₁'den k₂'ye geçer. Eğri, iki anahtarın nicelenmiş kareleri arasında değerlendirilir.
  - k₂'de `from` yoksa değer k₂'ye kadar k₁'de durur ve k₂'de sıçrar.
  - İki anahtar farklı anlarda olup aynı kareye düşerse, o karede zamanca sonraki anahtarın değeri geçerlidir; linter uyarır.
- **Çözüm sonrası denetimler** ([03](03-kisit-dili.md) §7.6):
  - Aynı özellikte iki anahtar tam olarak aynı ana düşemez (`keyframe_collision`). Denetim kare hızından bağımsızdır, kesin anlar üzerinde yapılır.
  - Anahtar, düğümün `[start, end]` aralığının dışına düşemez (`keyframe_outside_span`).
  - `from`, zamanca hemen önceki anahtar olmalıdır (`keyframe_order`).
- **Linter:** Anahtarlar arası süre, eğri token'ının aralığı dışındaysa uyarı verir.

## 7. Token'lar

Her token'ın bir `kind`'ı ve bir `source`'u vardır. `source` token'ın nereden kopyalandığını söyler:
- `atelier.motion@1`: motorun hareket kütüphanesi
- `brand:<kit>@<sürüm>`: marka kiti
- `document`: bu belgede tanımlandı

| `kind` | Alanlar | Aralıklar | Anlamı |
|---|---|---|---|
| `spring` | `duration_ms`, `bounce_milli` | T: 1–5000; b: 0–999 | Apple algısal modeli: k = (2π/T)², c = (1 − b)·4π/T, m = 1 (`cekirdek-mimari.md` §8.1) |
| `bezier` | `x1_milli`, `y1_milli`, `x2_milli`, `y2_milli`, `min_ms`, `max_ms` | x: 0–1000; y: −1000–2000; 1 ≤ min ≤ max ≤ 10 000 | Kübik bezier ve izinli süre aralığı |
| `exp_in` | `tau_ms`, `min_ms`, `max_ms` | τ: 1–5000 | Üstel hızlanma: p(u) = (e^(uD/τ) − 1)/(e^(D/τ) − 1), D hareketin süresi; hiç yavaşlamaz |
| `linear` | `min_ms`, `max_ms` | | Yalnızca bilinçli seçimle (ör. maske önleri, T72) |
| `color` | `srgb` | `Srgb` | Tek renk |
| `palette` | `srgb`: dizi | 1–16 eleman, sıralı | Renk sırası (ör. gradyan durakları) |
| `type` | `font` (varlık, `font` türü), `size_px`, `weight`, `tracking_milli_em`, `line_height_milli` | boyut 1–2000; ağırlık 1–1000; tracking −200–200; satır yüksekliği 500–3000 | Yazı stili |

**Motorun hareket kütüphanesi** (`atelier.motion@2`; `@1` A1.4'te yayımlandı, `@2` onun bütün token'larını aynı değerlerle taşır ve film kamerasının üç ölçülmüş eğrisini ekler, 3.3c, [ADR 0096](../docs/adr/0096-sema-3-film-kamerasi.md)). Bu tablo, `docs/mimari.md` §3.2'deki token'ların tam sayı karşılığıdır:

| Token | `kind` | Değerler | Kaynak |
|---|---|---|---|
| `spring.smooth` | spring | T 500, b 0 | Varsayılan giriş; motorun yayı (HRK-10) |
| `spring.calm` | spring | T 550, b 0 | |
| `spring.snappy` | spring | T 500, b 150 | |
| `spring.momentum` | spring | T 300, b 200 | |
| `spring.bouncy` | spring | T 500, b 300 | Sahne başına ≤ 1 |
| `spring.interactive` | spring | T 150, b 140 | |
| `ease.glide` | bezier | (0, 250, 0, 950); 360–780 ms | 0007 ölçümü: medyan 600 ms |
| `ease.exit` | exp_in | τ 125; 270–700 ms | 0007 ölçümü: τ 86–149 ms, görünür süre 270–700 ms |
| `ease.layout` | bezier | (920, 30, 60, 980); 586–700 ms | 0007 ölçümü: M05 629 ms (görünür 633), M09 586 ms (görünür 700); ADR 0028 |
| `ease.system_enter` | bezier | (0, 0, 580, 1000); 100–500 ms | Apple `easeOut`, giriş. Süre: arayüz hareketi bandı |
| `ease.system_exit` | bezier | (420, 0, 1000, 1000); 100–500 ms | Apple `easeIn`, çıkış |
| `ease.system_standard` | bezier | (420, 0, 580, 1000); 100–500 ms | Apple `easeInEaseOut`, yerinde |
| `ease.into_cut` | bezier | (998, -21, 838, 808); 384–416 ms | `@2`. 0001 ölçümü (T18): kesmeye hızlanan pan, kare 1048–1072, 400 ms; aralık ± bir kaynak karesi |
| `ease.from_cut` | bezier | (61, 22, 0, 915); 564–597 ms | `@2`. 0001 ölçümü (T18): kesmeden çıkan yavaşlayan pan, kare 1072'den, 580 ms |
| `ease.pull_out` | exp_in | τ 49; 256–289 ms | `@2`. 0001 ölçümü (T18): tıklamadan sonra 0,724×'e uzaklaşma, τ 49 ms, 272,5 ms |

Kütüphanenin verisi `crates/atelier-motion/library/atelier.motion@<N>.json`'dadır; bir test bu tabloyu ve `docs/mimari.md` §3.2'yi en yeni sürümle karşılaştırır, bir başkası `@2`'nin `@1`'in her token'ını aynı değerle taşıdığını denetler (ADR 0028, 0096).

**Linter:** `source` değeri `atelier.motion@N` olan bir token'ın değerleri, kütüphanenin N. sürümündekiyle aynı olmalıdır. Aksi halde biri `spring.smooth` adıyla zıplayan bir yay yazmış demektir.

## 8. Varlıklar (`Asset`)

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `kind` | `"font"` \| `"image"` \| `"video"` \| `"audio"` \| `"vector"` \| `"table"` | ✓ | `table` şema 2'dedir (§8.1) |
| `hash` | `Hash` | — | İçeriğin BLAKE3 hash'i ([05](05-hash-ve-surumleme.md) §2). Yoksa varlık **istenmiş ama henüz sağlanmamıştır** |
| `note` | metin | ✓ | Ne olduğu ve nereden geldiği, ör. Figma karesinin adresi |

- **Hash'siz varlık belgeyi geçersiz kılmaz.** Belge çözülür ve düzenlenir; ama render ve dışa aktarım kapısı (L0) varlık bağlanana kadar kapalıdır. Böylece eksik bir ekran ya da logo uydurulmaz, kullanıcıdan istenir (GRS-10).
- **Lisans kaydı** belgenin değil, varlık kaydının (`assets` tablosu, hash'le) parçasıdır (`veri-mimarisi.md` §5; TYP-10, SES-17).

### 8.1 Tablo varlığı (`table`, şema 2)

Veriye bağlı grafiğin kaynağıdır ([ADR 0052](../docs/adr/0052-kodlu-primitif-ciktilari.md) §2, [ADR 0089](../docs/adr/0089-tablo-varligi-ve-bicimi.md)). Belge tabloyu içinde taşımaz; öbür varlıklar gibi içerik hash'iyle bağlanır. Böylece hash sayıları sabitler: tablo değişirse hash değişir, belge sessizce başka bir grafik çizmez.

**Biçim: `atelier.table@1`.** Tablonun dosyası, belgenin kanonik kodlamasıyla ([01](01-kanonik-kodlama.md) §7) yazılmış tek bir JSON nesnesidir:

```json
{"columns":[{"id":"quarter","kind":"text"},{"id":"revenue","kind":"number","scale":1}],"format":"atelier.table@1","rows":[["Ç1",125],["Ç2",180]]}
```

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `format` | `"atelier.table@1"` | ✓ | Biçimin adı ve sürümü |
| `columns` | dizi, 1–64 sütun | ✓ | Sütunlar, sırayla |
| `rows` | dizi, 1–65 536 satır | ✓ | Satırlar, sırayla. Her satır, sütun sayısı kadar hücreli bir dizidir |

**Sütun:**

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `id` | `Id` | ✓ | Sütunun adı; tabloda benzersiz. Primitif sütuna bu adla başvurur |
| `kind` | `"text"` \| `"number"` | ✓ | Hücrelerin türü |
| `scale` | tam sayı, 0–9 | `number` ise ✓, `text` ise yasak | Ondalık basamak sayısı. Hücredeki n tam sayısı n · 10⁻ˢᶜᵃˡᵉ değerindedir: `scale` 1 iken `125` = 12,5 |

**Hücre:** `text` sütununda kullanıcıya görünen metin (`{"text": …}`'in kuralları: NFC, 1–500 skaler değer, [01](01-kanonik-kodlama.md) §3.1). `number` sütununda tam sayı ([01](01-kanonik-kodlama.md) §2). Boş hücre yoktur; `null` yasaktır.

**Kurallar:**
- **Bayt sayılır.** Dosya kanonik bayt dizisi değilse reddedilir (`not_canonical`): aynı tablo tek bir bayt dizisine, dolayısıyla tek bir hash'e karşılık gelir. Ayrıştırma kuralları belgeninkilerdir ([01](01-kanonik-kodlama.md) §8).
- **Kesir tam sayıdır.** Kayan nokta yoktur; ondalık değer `scale` ile kesin yazılır. Grafikteki geometri veriyle kesin karşılaştırılabilir: veri doğruluğu (GRS-16) bir yuvarlama payına değil sayının kendisine bakar.
- **Hash:** varlığın `hash`'i, bu baytların düz BLAKE3'üdür ([05](05-hash-ve-surumleme.md) §2).
- **Ret kodları:** ayrıştırma kodları ([01](01-kanonik-kodlama.md) §8); biçim sürümü bilinmiyorsa `schema_version`; aralık dışı sütun, satır, `scale` ya da sütun sayısından farklı uzunlukta satır `range`; yinelenen sütun adı `duplicate_id`; sütunun türüne uymayan hücre `wrong_type`; kanonik olmayan bayt `not_canonical`; hash'i tutmayan bayt `dangling_reference`.

**Primitife nasıl gelir:** Tablo okuyan bir primitif, onu `{"asset": {"kinds": ["table"]}}` türünde bir parametreyle alır (§10). Kodlu primitifin mantık modülü tabloyu çözülmüş hâliyle, bu bölümdeki biçimde ve hash'iyle alır ([ADR 0046](../docs/adr/0046-mantik-modulu-api-ve-yazim-aninda-derleme.md), 0089). Belgenin denetimi yalnızca varlığın türüne bakar; tablonun baytları kabul hattına girmez, varlığı sağlayan (editör, beyin, varlık deposu) ve okuyan (değerlendirici, linter) denetler.

**CSV neden değil:** CSV'nin tip sistemi yoktur (sayı mı metin mi), ondalık ayırıcısı yerele bağlıdır (Türkçede `1.234,5`), satır sonu, tırnak ve BOM yazımları çoktur: aynı tablo birçok bayt dizisine ve hash'e karşılık gelir. Elektronik tablodan gelen CSV, girişte bu biçime çevrilir; belirsiz ondalık ayırıcı kullanıcıya sorulur. Çeviri editörün ve beynin işidir, NFC normalleştirmesi gibi ([01](01-kanonik-kodlama.md) §3.1).

## 9. Kilitler (`Lock`)

| Alan | Tür | | Anlamı |
|---|---|---|---|
| `path` | `Path` | ✓ | Kilitli yol ya da yol öneki ([04](04-operasyonlar.md) §3) |
| `cause` | metin | ✓ | Neden kilitli (ör. "Müşteri onaylı metin") |

Kilidin etkisi [04](04-operasyonlar.md) §5'te: yapay zekâ ajanlarının kayıtları kilitli yola dokunamaz.

## 10. Primitif sözleşmesi (A1.4'e)

Primitif biçimi A1.4'ün işidir. Ama şartname bir primitiften şunları bekler; A1.4 bunları karşılamadan bir primitif belgeye giremez:

1. **Parametre şeması:** Her parametrenin adı, izinli PropValue türleri, aralığı ve zorunluluğu.
2. **Hareket yuvaları:** Ad, izinli roller, yuvanın parametre şeması, canlandırdığı özellikler. Tekrarlanan bir yuvada çapaların hangi tekrarı gösterdiği de bildirilir.
3. **Canlandırılabilir özellikler:** Elle anahtar kareye açık olanlar.
4. **Okuma pencereleri:** `text_role` = `read` iken hangi metnin hangi çapa çifti arasında okunduğu. Pencere sabit süreliyse (ör. kelime başına `every`) o süre.
5. **Örtük zaman kısıtları:** Yalnızca katmanın kendi çapaları arasında fark kısıtları ([03](03-kisit-dili.md) §2, R11). Sabitler parametrelerden ve tempodan kesin hesaplanır.
6. **Belirlenimcilik:** Değerlendirme kare-saftır; rastgelelik yalnızca tohumla ve tohum bir parametredir.

Örnek belgeler bu sözleşmenin taslak hallerini kullanır; varsayımlar [`ornekler/README.md`](ornekler/README.md)'de açıkça yazılı.

**Şema 2'nin iki bağı** (sözleşmenin biçimi değişmez):
- **Konum:** Bir primitif konumunu `x` ve `y` adlı `px` parametreleriyle taşıyorsa (kanvasın sol üst köşesinden tasarım pikseli), o konum uzamsal kısıtlara açıktır ([03](03-kisit-dili.md) §10). `x` ve `y`'nin katmanın hangi noktası olduğunu primitif söyler: `text@1`'de satırın hizalama noktası ve büyük harf–taban kutusunun ortası, `mark@1`'de şeklin merkezi. Bugün konumlanan her primitif (`text@1`, `word_swap@1`, `mark@1`, `iris@1`, `burst@1`) bu adları kullanır.
- **Tablo:** Tablo okuyan primitif onu `table` türünde bir varlık parametresiyle alır (§8.1).

## 11. Doğrulama

Bir belge, ayrıştırma kurallarından ([01](01-kanonik-kodlama.md) §8) sonra şu yapısal kurallara uymalıdır. Çözücüye bağlı denetimler [03](03-kisit-dili.md) §7'de.

| Kod | Kural |
|---|---|
| `root` | `film` kimlikli tek bir düğüm var; türü `film`, `parent`'ı yok. Başka hiçbir düğümün `parent`'ı eksik değil |
| `tree_cycle` | Ebeveyn zinciri döngüsüz ve köke varıyor. Var olmayan bir ebeveyne başvuru `dangling_reference`'tır |
| `kind_parent` | Ebeveyn türü §1'deki tablolara uygun. Bir sahnenin atası sahne değil. Katmanın çocuğu yok |
| `duplicate_order` | Kardeşler arasında `order` benzersiz |
| `fill_not_allowed` | `fill` kökte ya da `sequence` düzenli ebeveynin çocuğunda |
| `transition_position` | `transition_in` yalnızca `sequence` ebeveynin ilk olmayan çocuğu olan sahnede |
| `via_scope` | `transition_in.via` bu sahnenin torunu; `bond` = `none` ise `via` yok, `bond` ≠ `none` ise `via` var |
| `dangling_reference` | Her başvuru var ve doğru türde: token (`curve` hareket token'ı, `background` renk, `font` font varlığı), varlık, düğüm (`parent` dahil), çapa, `from` anahtarı (aynı katmanda ve aynı özellikte) |
| `unknown_primitive`, `unknown_slot`, `prop_schema` | Primitif, hareket yuvası ve parametre şeması A1.4 sözleşmesine uygun |
| `role_duplicate` | Katmanda birden fazla `enter` ya da `exit` |
| `duration_rule` | Yay hareketinde `duration` var ya da diğerlerinde yok |
| `duration_range` | Hareket süresi token aralığı dışında |
| `keyframe_curve` | `from` ve `curve` birlikte değil; ya da `curve` bir yay |
| `tempo_missing` | Vuruş cinsinden süre ya da `snap` var ama `tempo` yok |
| `range` | Bir değer alanının aralığı dışında; metin uzunluğu ([01](01-kanonik-kodlama.md) §3.1) dahil |
| `reading_window` | Sabit süreli bir okuma penceresi, metnin sert okuma süresinden kısa ([03](03-kisit-dili.md) §4) |

Şema 2'nin uzamsal kısıtları için ([03](03-kisit-dili.md) §10):

| Kod | Kural |
|---|---|
| `dangling_reference` | Uzamsal çapa var olan bir şeyi gösteriyor: `<katman>.x` ve `<katman>.y` için düğüm bir katman ve o adda bir `px` parametresi var; `film.<çizgi>` için çizgi [03](03-kisit-dili.md) §10.1'in tablosunda |
| `space_axis` | Bir uzamsal kısıtın iki ucu aynı eksende değil |
| `space_keyframed` | Uzamsal çapanın konumu elle anahtar karelerle yönetiliyor (§6): konumu ya anahtar kareler ya kısıtlar verir |
| `space_placement` | Bir `align`'ın `to`'su bir film çizgisi; ya da bir konum hiçbir köke bağlanmıyor: yalnızca birbirini yerleştiren `align`'lardan oluşan, ne bir film çizgisine ne yerleştirilmemiş bir konuma varan öbek ([03](03-kisit-dili.md) §10.5) |
| `range` | `delta_px` ya da `min_px` ±65 536'nın dışında |

Şema 3'ün kamerası ve derinliği için (§1.1, §1.4):

| Kod | Kural |
|---|---|
| `wrong_type` | Kamera anahtarının `property`'si `x`, `y`, `zoom` değil; ya da değeri özelliğinin türünde değil: `x` ve `y` `px`, `zoom` `milli` |
| `range` | Kameranın `x` ya da `y`'si ±65 536'nın, `zoom`'u 1–1 000 000'in, bir katmanın `depth_milli`'si 0–1 000 000'in dışında |
| `dangling_reference` | Kamera anahtarının çapası, `from`'u (kamerada ve aynı özellikte) ya da eğrisi |
| `keyframe_curve` | Kamera anahtarında `from` ve `curve` birlikte değil; ya da `curve` bir yay |
| `schema_version` | Şema 1 ya da 2 belgesinde `film.camera` ya da bir katmanın `depth_milli`'si |

Kameranın anahtar kare denetimleri (filmin aralığı, çarpışma, sıra) çözücünündür ([03](03-kisit-dili.md) §7.6).
