# Altın örnekler: emsal bölümlerinin elle yazımı, ölçümü ve boşlukları

> Motion designer gözüyle ikinci yöntem oturumu, 2026-10-25, dal `claude/adoring-burnell-5237b2` (yerel `main` `3916500`'den hızlı ileri). Ölçümler Apple M5 Pro, Metal, macOS 27.0.1, FFmpeg 9.0.2, Node 24.20. Kanıt düzeyleri: **[ölçüm]** kare kare okunmuş ya da çalıştırılmış; **[çıkarım]** ölçümden türetilmiş. Ücretli model çağrısı, indirme ya da kurulum yok; ADR yok.

## 1. Özet

- **İki bölüm elle yazıldı, ikisi de bugünkü SDK ve kütüphaneyle kuruluyor** **[ölçüm]**: [`0007-launch-titles.ts`](../packages/sdk/examples/golden/0007-launch-titles.ts) (0007'nin 5,800–15,933 sn'si, üç başlık kartı, 10,2 sn) ve [`0008-closing-lockup.ts`](../packages/sdk/examples/golden/0008-closing-lockup.ts) (0008'in 74,000–80,667 sn'si, slogan ve kilit, 6,7 sn). İkisi de kabul hattından ilk ya da ikinci denemede geçiyor, final videonun dokuz kapısından geçiyor, belge linter'ı temiz; telemetrinin beş HRK-16 uyarısı emsalin kendi hızında, gerekçesiyle bırakıldı (§2.4, §3.4).
- **Kopya, yazı, renk, işaret ve ritim ızgarası bizim; zanaat emsalin.** Marka aurmotion'ın kendisi: siyah zemin, Hanken Grotesk, `docs/marka/simge.svg`, kilit-yatay.svg'nin geometrisi (kilitte işaret–yazı aralığı 28 px, belgenin birimleriyle 28,5 px **[ölçüm]**). Kart başına ≤ 5 kelime (TYP-14 elle), "Introducing" kartı yok.
- **Emsale en yakın tuttuğu yerler** **[ölçüm]**: 0007'nin iki satırlı blok yükselmesi kare kare aynı (54 px, en hızlı karede 23'e 20 px, `ease.layout` 0007'nin eğrisi); 0008'in işaret kayması aynı hızda (tepe 1272 px/sn, ikisinde de); kesmeler 0007'nin vuruş ızgarasında (3, 7, 6 vuruş; emsalden +67, −33, +33 ms).
- **En büyük üç boşluk** (§5): (1) **markanın kendi işareti çizilemiyor**: `simge.svg` SVG maskesiyle kesilmiş, motor `UnsupportedVector: group has a mask` veriyor; render maskesiz bir türevle yapıldı. (2) **T70'in süzülmesi emsalden 1,9–2,9 kat sert sıçrıyor**: süzülmenin süresi yazımdan türüyor ve eğrinin 780 ms'lik tavanına takılıyor, ilk karesi yolun %46'sı. (3) **telemetri bu sıçramayı görmüyor**: 127 px/kare HRK-16'ya takılmıyor, anahtar karenin 20 px/karesi takılıyor.
- **Beyne veriliş önerisi** (§6): önce A4.4'ün altın setine ve katman 6'ya (emsal) çift olarak; zanaat sayıları direktif CI'ından; tam betik az-örnek olarak rol direktifine konmasın.

## 2. Bölüm A: 0007, 5,800–15,933 sn (açılış başlıkları)

### 2.1 Neden bu bölüm

0007 A çıtalı ve kütüphanenin hareket dili ondan ölçüldü (`ease.glide`, `ease.exit`, `ease.layout`, T69, T70). Bu bölüm o dilin saf hali: üç başlık, iki momentum takası, bir ölçek çıkışı, arayüz yok (uydurma arayüz riski yok). Önceki kart (GPT-5 model kartı) arayüz olduğu için bölüm ilk kesmede (5,800) başlıyor.

### 2.2 Çekim listesi: emsal ve bizim

Emsal sütunu `references/launch-film/0007-openai-introducing-gpt5/motion-measurements.json`'ın M02–M08'i ve bu oturumun kare kare mürekkep ölçümü (`_tools/inkbox.py`, 1920 genişliğe indirilmiş; 4K pikseli ½). 30 fps, kesmeler tek karede.

| # | Emsal (sn) | Emsalde | Bizde | Kelime |
|---|---|---|---|---|
| 1 | 5,800–7,633 (1,833) | "Introducing" bloğu 19 px sağdan 543 ms'de oturur (M02); 567 ms sonra "GPT-5" eşit 133 ms'de yazılır, satır 671 ms'de 164 px süzülür (M03); 7,25'ten üstel çıkış, τ 98 ms, 9 px (M04) | "Meet aurmotion": blok 19 px sağdan 543 ms (x anahtar karesi, `ease.glide`); `reveal` 767 ms; `accelerate_out` 300 ms; 3 vuruş | `text@1` `reveal`, `accelerate_out`; x anahtar karesi |
| 2 | 7,633–12,133 (4,500) | "Our smartest, fastest," bloğu 24 px sağdan 499 ms; +473 ms'de blok satır aralığının yarısı (54 px) yükselir, `ease.layout` 629 ms (M05); 2. satırın ilk glifi eğri ortasından 50 ms sonra (u = 0,574); "most useful" 33–133 ms/glif, "model"den önce 600 ms durak, "model" 133–200 ms/glif; 600 ms çıkış, τ 149 (M06) | "Describe it," + "change one word": iki katman; aynı yükselme iki katmana anahtar kareyle; 2. satır +834 ms'de, yükselmenin kalan %16,4'üyle (9 px, `ease.system_enter`); 7 vuruş | `text@1` ×2, x/y anahtar kareleri, `offset` kısıtı |
| 3 | 12,133–15,933 (3,800) | "Thinks deeply when you" 12 px sağdan 268 ms; "need it to" yazılır, satır 643 ms'de 238 px süzülür (M07); 15,5'ten yalnız ölçekle geri çekilme 1 → 0,989, τ 111 ms (M08) | "Every other pixel stays": 12 px sağdan 360 ms; `reveal` 780 ms; `accelerate_out` 400 ms; 6 vuruş | `text@1` |

Ritim: 0007'nin kesmeleri 94,04 BPM ızgarasına kilitli (34 olay, dairesel SS 66 ms, Rayleigh p 4·10⁻¹⁰). Bu bölümün dört kesmesi ızgaraya en çok ±51 ms uzakta ve aralarında 2,87 / 7,05 / 5,96 vuruş var **[ölçüm]**. Betik bunu sahne başına tam vuruş sayısıyla yazar (`s1.end.offset(s1.start, beats(3))`); ses olmadığı için ızgara, müziğin sonradan oturacağı ritimdir (§7).

### 2.3 Ölçüm: emsal ↔ motor

Hepsi **[ölçüm]**, ms kesmeden; bizim render'ımız `target/tmp/golden/0007/film.mp4`.

| Ne | Emsal | Bizde | Fark ve neden |
|---|---|---|---|
| Kesmeler | 1833, 4500, 3800 | 1900, 4467, 3833 | Tam vuruşa yuvarlandı (§2.2) |
| 1. bloğun girişi | 19 px, ilk adım 5 px/kare | 19 px, ilk adım 8 px/kare | Anahtar kare kesme karesinde başlıyor; emsalin eğrisi kesmeden yarım kare önce başlamış |
| 1. kartta ilk yazılan glif | 567 | 300 | `reveal`'ın blok → glif boşluğu sabit 333 ms (`GAP_MS`), sıkıştırmayla 273 |
| Glif aralığı | eşit 133 (ürün adı) | 33–67, ortalama 58 | Takvim sabit (67/133), 780 ms'ye sıkıştırıldı (k = 0,88) |
| 1. kartın süzülmesi | 164 px, 667 ms; adımlar 44, 33, 17, 12 px | 273 px, 467 ms; adımlar 127, 38, 25, 19 px | Süzülme yazımla aynı hareket: süresi `reveal`'ın süresi eksi ilk glif; `ease.glide`'ın tavanı 780 ms. Ayrıca motor süzülmeyi glifin karesinde 0'dan başlatıyor, ilk hareketli kare yolun %46'sı. Mesafe de büyük: "aurmotion" "GPT-5"ten uzun |
| 3. kartın süzülmesi | 238 px; adımlar 22, 64, 32, 22 px; glif karesinden bir kare önce başlar | 275 px; adımlar 122, 37, 25, 19 px; glif karesinden bir kare sonra | Mesafe %16 uzun, tepe adım 1,9 kat; ilk hareketli karede yolun %44'ü (emsal %27) |
| Blok yükselmesi | 54 px; 23. → 24. kare 23 px | 54 px; 20 px | Aynı eğri (`ease.layout` 0007'den); emsale en yakın an |
| 2. satırın ilk görünüşü | 833 | 833 | Aynı kare (kısıt) |
| 2. satırın yazımı | 15 glif tek tek, 833–2700; "model"den önce 600 ms | "change one" tek parça 833'te, "word" 1167–1367 | `reveal` her çok kelimeli satırda bir blok gösterir; vurgu durağı yok |
| 2. satırın hizası | ortalı, süzülmesiz | ortalı (mürekkep merkezi 960,5; 1. satır 962,5), süzülmesiz | `align: start` ve elle ölçülen `x = 535` (bir deneme render'ından) |
| Çıkışlar | 9 / 10 px sola, ölçek yok (M02–M06); M08 yalnız ölçek | 7 px sola + ölçek 0,993 her üçünde | `accelerate_out` öteleme ve ölçeği birlikte yazar |
| Okuma tutuşu (son glif → çıkış) | 1. kart 349 ms | 1. kart 833 ms | Okuma penceresi `enter.end`'den açılır (TYP-01, 833 ms); yazımın emsalden erken bitmesi gerekti |

Şeritler: `target/tmp/golden/strips/0007-s1.png`, `0007-s2.png`, `0007-s3.png` (üstte emsal, altta biz; kesmeden aynı uzaklıkta; döşeme 480 px).

### 2.4 Telemetri ve L1

- **Final kapıları** **[ölçüm]**: 9/9 (`target/tmp/golden/0007/film.mp4.gates.json`): üç render 306 karede bit bit aynı, boş kare yok, kadans, çözülme, renk etiketleri, bant yok, flaş yok, marka renkleri ΔE2000 0,000.
- **Belge linter'ı** (beynin WASM çekirdeği, `lint`): bulgu yok. Belge durum hash'i `9262498412090d6e…`.
- **Telemetri** (`atelier-telemetry`, 306 kare): her çekimin şartnamesi `target/tmp/golden/0007/telemetry.txt`. İki HRK-16 uyarısı: 2. bloğun girişi 10,9 px/kare ve yükselmenin orta karesi 19,9 px/kare. **Bırakıldı**: emsal aynı yükselmeyi 23 px/kare, kenarı keskin yapıyor (M02–M05: en hızlı karede kenar gradyanı değişmiyor) ve sıçrama tek kare; hareket bulanıklığı 0007'nin görünüşünü değiştirir. Uyarının metni eski (§5, Ö3).
- **Telemetrinin görmediği**: T70'in süzülmesi. 1. ve 3. kartın 127 ve 122 px/karelik ilk süzülme adımı hiçbir kurala takılmadı (§5, Ö1).

## 3. Bölüm B: 0008, 74,000–80,667 sn (kapanış imzası)

### 3.1 Neden bu bölüm ve neden 6,7 sn

0008'in tek arayüzsüz uzun bölümü kapanış: slogan, buluttan noktaya çöküş, noktadan kıvılcım, kıvılcımın kayışıyla açılan kelime işareti ve 2,4 sn sessiz kilit. Öncesi (67,4–74,0) gerçek Cowork arayüzü ve kamerayla dikey geçiş: arayüzü bizde uydurma olur (GRS-10), dikey geçiş film kamerası ister (3.3c). Bu yüzden bölüm 10 sn'nin altında; imzanın tamamı içinde.

### 3.2 Çekim listesi: emsal ölçümü

0008'in `motion-measurements.json`'ı yok; zamanlar bu oturumun kare kare ölçümü (`_tools/ink8.py`: 960 × 540'ta koyu mürekkep bantları ve mercan piksellerin sayısı ve kutusu; 24 fps) **[ölçüm]**. Piksel değerleri 1080p'ye çevrildi.

| Olay | Emsal (sn, kare) | 74,000'dan ms | Bizde (30 fps) |
|---|---|---|---|
| 1. satır | 74,042 (1777) soluk gelir; 0,5 sn'de 22 px yükselip oturur | 42 | kare 0, tam; 22 px, 540 ms `ease.glide` |
| 2. satır | 74,292 (1783) | 292 | kare 8 (267 ms) |
| Işık bulutu | 74,04'ten büyür (mercan 0 → 17,7 bin px, 75,2'de) | | yok (§3.3) |
| 1. satır gider | 76,667 son mürekkep, yukarı süzülerek | 2708 | kenardan kapanış 2233–2667, kare 81'de yok (2700) |
| 2. satır gider | 76,833 son mürekkep | 2875 | kenardan kapanış 2500–3133, kare 95'te yok (3167) |
| Bulut noktaya | 77,083 → 77,167 (17,7 → 4,4 bin px) | 3083–3167 | 2. satırın kapanışı noktaya varır |
| Kıvılcım | 77,250'de 64 px, 77,417'de 110 px | 3250 / 3417 | işaret 3200'de 51 px, 3300'de 81, ~3633'te 99 px (ölçek 1‰ → 1000‰, 360 ms) |
| Kayma | 77,667 → 77,958, merkez −209 px, tepe 53 px/kare @24 = 1272 px/sn | 3667–3958 | 3700–3900, −272 px, tepe 42 px/kare @30 = **1272 px/sn** |
| Kelime işareti | 77,875 ilk harf → 78,042 tam (harf/kare) | 3875–4042 | 3900 → 4233 (`bridge_from`, 360 ms) |
| Kilit | 78,25'te oturur, 80,667'ye kadar | | 4233; 6667 |
| Kilit ölçüsü | 554 px geniş, merkez 961 | | 646 px (638–1284), merkez 961; işaret 94 px, aralık 28 px |

### 3.3 Bizim yazımız ve kararları

- **Slogan:** "You direct." / "Every frame, measured." (5 kelime). 0008'in rol ayrımı (insan yönü verir, ajan sürdürür) bizim ürün gerçeğimizle: kullanıcı yönetir, aurmotion her kareyi ölçer (`atelier-perception`).
- **Giriş solmasız:** `text@1`'in solarak girişi yok. Zemin renginde bir `solid@1`'i üstte söndürmek denendi: iki satırı birden soldurur (250 ms kademe kaybolur) ve opak ilk karesi `empty_frames` kapısını düşürür **[ölçüm]** (`unexpected flat or black frames rendered: [0]`). Bu yüzden her satır kendi karesinde tam gelir ve 22 px oturur; kademe kısıtla (250 ms) korunur.
- **Çıkış ve çöküş:** emsalde satırlar söner, bulut halkaya ve noktaya çöker. Bizde satırlar kenarlarından işaretin noktasına kapanır (`collapse_edges`, T17); 2. satırın kapanışı emsalin noktaya varış karesinde (3167) biter. Işık bulutu (T74) yok: 0008'in kimliği; bizim Kutup ışığımız yalnızca simgenin sağ alt köşesinden doğar ve `grain_gradient`'in canlandırılabilir parametresi yok (büyüyemez, çökemez). Emin olunmayan eklenmedi.
- **İşaret:** `mark@1`'in giriş yuvası yok: noktadan büyüme ölçek anahtar karesiyle (1‰ → 1000‰). Dönme yok: 0008'in kıvılcımı dönüyor, bizim işaretimiz bir anahtar biçimi; dönmesi anlamsız (ve `mark@1`'de dönme kanalı yok).
- **Kayma eğrisi:** önce `ease.glide` (542 ms) yazıldı: tepe 130 px/kare, emsalin 2,5 katı **[ölçüm]**. Emsalin profili ortada hızlanan bir in-out (adımlar 0,5 / 8 / 18 / 26,5 / 25,5 / 11,5 / 8,5 yarım piksel); `ease.system_standard` 375 ms aynı tepe hızı verdi.
- **Kelime işareti:** tek kelime `reveal`'da tamamı bloktur, harf harf yazılamaz; emsalin harf/kare yazımı yerine işaretin içinden açılış (`bridge_from`, T01). Yazı Hanken Grotesk 700, −35 milli em; kelime işaretinin elle aralığı (r→m −18, o→t −6, t→i +10) metinde yok: aynı işaret boyunda yazı 520 px, resmi dış hat 526 px (−%1,1; `kilit-yatay.svg`'nin Quick Look render'ından) **[ölçüm]**.
- **Kare hızı:** emsal 24 fps; HRK-22 (standart) en az 30 istiyor, 24 fps'lik belge `error` aldı **[ölçüm]**. 30 fps yazıldı.

Şeritler: `target/tmp/golden/strips/0008-slogan.png`, `0008-lockup.png` (0008'in 24 fps karesi bizim 30 fps karemizin üstünde, 74,000'dan aynı uzaklıkta).

### 3.4 Telemetri ve L1

- **Final kapıları** **[ölçüm]**: 9/9; 200 kare üç render'da aynı; marka renkleri 2/2.
- **Belge linter'ı:** bulgu yok (30 fps'le). Belge durum hash'i `15734600d0cb9934…` (resmi işaretin hash'iyle; render belgesi türevin hash'iyle, §5 E1).
- **Telemetri:** üç HRK-16 uyarısı: işaretin büyümesi 25 px/kare, kayması 42 px/kare, kelime işaretinin köprüsü 41 px/kare. **Bırakıldı**: kayma emsalle aynı hızda (1272 px/sn) ve emsal grensiz, keskin; büyüme ve köprü 1–3 kare. Şartname metni kenar maskelerini (iki `collapse_edges`, `bridge_from`'un açılışı) hareket olarak listelemiyor (§5, Ö2).

## 4. Şeritler ve çıktıların yeri

Hepsi git dışında, `target/tmp/golden/` altında; depoya PNG ya da video eklenmedi.

| Dosya | Ne | Boyut |
|---|---|---|
| `strips/0007-s1.png` · `0007-s2.png` · `0007-s3.png` | 0007'nin üç kartı, 6 / 8 / 6 an | 48 / 101 / 72 KB |
| `strips/0008-slogan.png` · `0008-lockup.png` | 0008'in slogan ve kilit anları, 6 + 6 | 848 / 55 KB |
| `0007/film.mp4`, `0008/film.mp4` | final render, H.264, kapı raporlarıyla | 0,91 / 0,33 MB |
| `<bölüm>/telemetry.txt`, `lint.txt` | şartname metni ve linter bulguları | |

## 5. Boşluk listesi (sıralı)

Sıra: filme etkisi (L1/L5) × ne sık karşılaşılacağı. Sınıflar görevin beşi ve bir ek: **ölçüm** (telemetri ve linter'ın kendisi).

| # | Sınıf | Boşluk | Kanıt | Önerilen yer |
|---|---|---|---|---|
| E1 | eksik kelime/kanal (motor) | **SVG maskesi çizilmiyor: markanın resmi işareti render'a giremiyor** | `docs/marka/simge.svg` → `UnsupportedVector: layer close_mark: group has a mask` **[ölçüm]**. Render, kıvılcımı ters yönlü alt yol olarak kesen bir türevle yapıldı (`_tools/render.sh`; 0,8 birimlik uç yuvarlaması yok); betik resmi hash'i yazar | Motor (`atelier-render`'ın vektör içe aktarımı); yoksa marka tarafında maskesiz bir resmi çizim (A6.4'ün üreticisi) |
| Z1 | zamanlama dili | **T70'in süzülmesi yazıma bağlı ve sert**: süre = `reveal` süresi − ilk glif, tavan 780 ms (emsal 600–671); süzülme glifin karesinde 0'dan başlıyor | 1. kart tepe adımı 127 px (emsal 44), 3. kart 122 px (emsal 64); ilk hareketli karede yolun %44–46'sı, emsalin iki süzülmesinde de %27 **[ölçüm]** | A3.4 ya da T70'in bir sürümü: süzülme kendi süresiyle (medyan 600 ms), ilk glifin kesin anından |
| Ö1 | ölçüm | **Telemetri T70'in süzülmesini görmüyor** (süzülme render'ın yerleşimi, `Glide`) | 127 px/kare HRK-16'ya takılmadı; aynı filmde 20 px/karelik anahtar kare takıldı **[ölçüm]** | A3.2'nin izi: örnekleyici `Glide`'ı dizilmiş satırdan okumalı |
| K1 | eksik kelime/kanal | **Metnin solarak girişi yok** (`text@1/@2` yalnız `reveal` ve `bridge_from`) | 0008'in satırları ~0,25–0,33 sn'de soluktan tama, 250 ms kademeli; örtü hilesi `empty_frames`'i düşürüyor **[ölçüm]** | `text@3` ya da `text@1`'e yeni enum sembolü (yayımlanmış dosya değişmez kuralına göre yeni sürüm) |
| Z2 | zamanlama dili | **`reveal`'ın ritmi yazılamıyor**: blok → glif 333 ms sabit, glif 67/133 sabit; ürün adının eşit ve yavaş yazımı (133 ms), vurgulu kelimeden önce 600 ms durak, vurgulu kelimede 133–200 ms/glif | Emsalin 2. satırı 1867 ms, bizimki 534 ms; 1. kartın ilk glifi 567'ye 300 ms **[ölçüm]** | `text`'in bir sürümü: vurgu ve özel ad için parametre (A3.3 §7'de "ikinci ritim ailesi"); A3.4'ün kör karşılaştırması hangi ailenin nerede doğru olduğunu söyler |
| Z3 | zamanlama dili | **`reveal` her çok kelimeli satırda blokla başlar**: ilk glifinden harf harf yazılan satır yok | "change one" tek parça göründü; emsalin "most useful model"ü 15 glif tek tek **[ölçüm]** | Z2 ile aynı sürüm |
| S1 | SDK ergonomisi | **SDK'da altı kurucu var, A3.3'ünkiler yok**: `text@2`, `cursor@1`, `focus@1`, `grain_gradient@2`, `burst@1` | `packages/sdk/src/primitives.ts` `tables`; T05'in vurgusu, imleç, odak betikten yazılamaz | SDK'nın bir adımı (`src/`'e bu oturum dokunmadı); `contracts.test.ts` onları da karşılaştırmalı |
| S2 | SDK ergonomisi | **SDK ve beyin şema 1 yazıyor**: zarf `schema_ver: 1` (`examples/index.ts`, `services/api-brain/src/pipeline.ts:71`); obtüratör, film greni, `align`/`gap` reddediliyor; `align`/`gap` için çapa aritmetiği yok | `film.shutter` şema 1 zarfla `schema_version` reddi, şema 2 zarfla kabul **[ölçüm]** | SDK + beyin; HRK-16'nın "belge taşıyamıyor" metni bu yüzden beynin yolunda hâlâ doğru |
| K2 | eksik kelime/kanal | **`text@1`'de T69'un giriş yarısı yok** (yalnız `word_swap@1`'in `swap_in`'inde) | Üç kartın momentum girişi elle x anahtar karesiyle (19, 24, 12 px) | `text`'in bir sürümü: `enter`'a giriş ofseti ya da yönü |
| K3 | eksik kelime/kanal | **Yalnız ölçekle geri çekilen çıkış yok**; `accelerate_out` öteleme ve ölçeği birlikte yazıyor | 0007 M08: 1 → 0,989, öteleme yok; M02–M06'nın konum çıkışlarında ölçek ölçülmemiş; bizde her çıkış 7 px + 0,993 **[ölçüm]** | `text`'in bir sürümü; T69'un ölçeğinin konum takasına eklenmesi yeniden ölçülmeli (V2) |
| K4 | eksik kelime/kanal | **Grup hareket taşımıyor**: birlikte hareket eden satırlar ayrı ayrı anahtar karelenir | 0007'nin yükselmesi ve 0008'in oturması her satıra ayrı yazıldı; 2. satırın yükselmenin ortasından katılması için eğrinin kalanı elle hesaplandı (u = 0,574 → %83,6) | Şema (grup dönüşümü) ya da 3.3c'nin kamerası |
| Z4 | zamanlama dili | **Okuma penceresi `enter.end`'den açılıyor**: yazılırken okunan başlığın tutuşu emsalden uzun olmak zorunda | 0007'nin 1. kartı son glif → çıkış 349 ms, toplam görünürlük 1,83 sn; bizde 833 ms zorunlu **[ölçüm]** | Kurucu/A3.4: TYP-01 aşamalı görünen metinde nereden sayılır? |
| Z5 | zamanlama dili | **HRK-22 24 fps'i hata sayıyor**; A çıtalı 0008 24 fps | `24/1 frames a second; at least 30` (`error`, `standard`) **[ölçüm]** | Kurucu: sinema 24 fps standart mı, kural mı yanlış? |
| K5 | eksik kelime/kanal | **`mark@1`'in giriş yuvası ve dönme kanalı yok** | Noktadan büyüme ölçek anahtar karesiyle (1‰'den); dönme yazılamaz | P9 (imza hareketleri) ya da `mark@2` |
| K6 | eksik kelime/kanal | **Tek kelime harf harf yazılamıyor** (`reveal`'da tek kelime tamamen blok) | 0008'in kelime işareti harf/kare (167 ms); bizde maskeyle açılış 360 ms | Z2 ile aynı sürüm |
| S3 | SDK ergonomisi | **Metnin genişliği betikte bilinmiyor**: ortalı ama süzülmesiz bir satır için sol kenar elle ölçüldü | `x = 565` → render → mürekkep merkezi 990 → `x = 535` → 960,5 **[ölçüm]** | `align: center`'lı ve süzülmesiz bir yazım (Z3) bunu gereksiz kılar |
| S4 | SDK ergonomisi | **Anahtar kare çiftleri uzun**: her parça iki çağrı (`from` + bitiş) | 0007'de 5 parça için 10 çağrı, 0008'de 6 parça için 12 | Tarif kütüphanesi (`packages/recipes`) ya da SDK'da bir parça yardımcısı (anlam eklemeden iki anahtar kare yazar) |
| S5 | SDK ergonomisi | **Varlık hash'ini hesaplayacak araç yok** (BLAKE3; `b3sum` kurulu değil) | Hash'ler `atelier-telemetry`'nin `its BLAKE3 is …` hatasından okundu | Node ev sahibine `assetFile(path)` ya da bir `scripts/` aracı |
| V1 | varsayılan | `ease.glide`'ın alt sınırı (360 ms) 0007'nin kısa oturuşundan uzun | M06'nın girişi 268 ms; 360'a yuvarlandı | Kütüphanenin `@2`'si ölçüm aralığını genişletirse |
| V2 | varsayılan | **`CHUNK_WORDS` = 3, kaynağı 4 kelimelik blok gösteriyor** | `text.rs`: "M07 22/33" = "Thinks deeply when you" (4 kelime); kural 3'te kesiyor | A3.4 |
| Ö2 | ölçüm | **Telemetri maskeyi hareket olarak listelemiyor** (`collapse_edges`, `bridge_from`) | 0008'in şartname metninde iki kapanış ve açılış yok **[ölçüm]** | A3.2'nin izi (A3.3 §7 de not etti) |
| Ö3 | ölçüm | **HRK-16'nın metni eski**: "the document cannot carry it yet (roadmap 1.5)"; şema 2 obtüratörü taşıyor (3.3b), taşıyamayan zarf (S2) | `crates/atelier-perception/src/rules.rs:464` | A3.2'nin izi, S2 ile birlikte |
| Ö4 | ölçüm | **HRK-16 iki A emsalinin kendi hızını uyarıyor** (öneri düzeyi kural ↔ ölçülmüş emsal) | 0007 23 px/kare, 0008 53 px/kare (24 fps), ikisi de keskin | Kalibrasyon (A4.4): kural emsalle tartılmalı |
| Ö5 | ölçüm | **TYP-14 (kart başına ≤ 5 kelime) linter'da yok** | Elle uyuldu | A3.2'nin izi |
| C1 | eksik kamera | 0008'in kapanışa girişi (72,6–74,0) kamerayla dikey geçiş | Bölüm bu yüzden 74,000'da başlıyor | 3.3c |
| K7 | eksik kelime/kanal | Işık alanı canlandırılamıyor (`grain_gradient`'in canlandırılabilir parametresi yok; yarım ton T74 yok) | 0008'in bulutu büyür ve çöker | P6/P9 |

## 6. Beyne nasıl verilmeli

Seçenekler: direktif tarifi (katman 2–3), az örnek (bir betik isteme konur), A4.4'ün altın seti. Öneri, sırasıyla:

1. **A4.4'ün altın seti ve katman 6, şimdi.** Her bölüm bir çift olarak girer: emsalin bölümü (kaynak, kareler) ↔ bizim belgemiz, render'ı ve ölçülmüş şartnamesi (`telemetry.json`). İki işi var:
   - **Cırcır:** aynı brief'le beynin yazdığı film bu çiftin şartnamesine `diff` ile karşılaştırılır (kesmeler, giriş/çıkış mesafeleri, glif ritmi, tutuşlar); beyin bu altın örneği yenemiyorsa çıkmaz. Brief örneği, 0007 için: "aurmotion'ın açılışı, üç başlık, ürün adı ve iki iddia, siyah zemin, Hanken Grotesk, 94 BPM"; 0008 için: "kapanış: iki satırlık rol ayrımı sloganı ve kilit".
   - **Hakem kalibrasyonu:** emsal ↔ bizim render kör çifti, eleştirmenin "emsale yakın mı" yargısını insan sıralamasıyla tartar (Ö4'ün kuralları da burada tartılır).
   - **Katman 6:** yönetmen 0007'yi ya da 0008'i emsal seçtiğinde, kırılımın yanına bu betik "emsal bizim dilimizde" olarak girer (betik 8,8 ve 6,4 KB, yaklaşık 2,2 ve 1,6 bin token **[çıkarım]**, proje boyunca önbellekte).
2. **Direktif tarifi, Z1 düzeldikten sonra ve direktif CI'ından geçerek.** Genelleşen sayılar `directives/craft/motion.md`'ye: kesmeler tam vuruş sayısıyla; momentum girişi kanvas yüksekliğinin %1,1–2,2'si, `ease.glide` 360–543 ms; iki satırlı blokta 2. satır yükselmenin u ≈ 0,57'sinde; kilitte kayma `ease.system_standard` ~375 ms. Bugün bir tarif daha gerekir: "yazılan kalanı bloktan kısa tut" (Z1'in yarattığı sıçramayı sınırlar) ve kaldırılması Z1'e bağlanır.
3. **Tam betik az-örnek olarak rol direktifine konmasın.** Her filmde aynı iki betik ev slop'unu besler (FELSEFE 13: iki markanın filmi birbirine benzerse slop bizimdir); kopyası, yazısı ve rengi aurmotion'ındır. Az örnek gerekirse kimliksiz bir parça (bir momentum takası) yeter.
4. **Tarif koda terfi eder, kazanınca** (ADR 0066): adaylar `momentumIn(layer, px, ms)` (K2'nin anahtar kareleri), `blockRise(lines, px, ms)` (K4) ve `lockUp(mark, wordmark)` (kilit-yatay geometrisi). A4.3'ün turnuvası karar verir.

## 7. Bilinçli yapılmayanlar

- **Üçüncü bölüm** (0007'nin 81,0–89,4'ü: uzun süzülme, özel adın tek blok gelişi, kelime işaretinin sağdan silinip logoya açılması) yazılmadı: Z1, Z2 ve K6'yı yeniden gösterir, silmenin tek yönlü maskesi ve logonun morfu (P9) yok.
- **Ses yok.** Motorda ses izi yok (A5); iki film sessiz master. 0007'nin vuruş ızgarası belgede, müzik ona oturur. 0008'in 0,7 sn boşluğu ve 2,4 sn dijital sessizliği imzanın parçası, bugün yazılamaz. SES-14 ("ses kararı verilmemiş video") bu filmlerin kullanıcıya gitmesini engeller; bunlar ölçüm örneğidir.
- **Obtüratör yok.** HRK-16 uyarıları emsalin keskin görünüşü için bırakıldı (§2.4, §3.4); şema 2 gerektirir (S2).
- **Kör karşılaştırma** (ADR 0053) koşturulmadı: A3.4'ün ve A4.4'ün işi; şeritler hazır.
- **`crates/`, `spec/`, `apps/`, `services/`, `directives/`, `packages/sdk/src`'ye dokunulmadı.** Önerilerin hepsi bu raporda.
- **Resmi işaretin maskesiz türevi depoya girmedi**: yalnızca `target/` altında, render için; marka varlığı değildir.

## 8. Yeniden üretme

```bash
cargo build --release --locked -p atelier-engine --bin atelier-doc-apply
cargo build --release --locked -p atelier-render-worker
cargo build --release --locked -p atelier-perception --features eval --bin atelier-telemetry
pnpm --filter @atelier/api-brain build:engine
ATELIER_FONTS=<fonts klasörü> docs/altin-ornekler/_tools/render.sh 0007 packages/sdk/examples/golden/0007-launch-titles.ts
ATELIER_FONTS=<fonts klasörü> docs/altin-ornekler/_tools/render.sh 0008 packages/sdk/examples/golden/0008-closing-lockup.ts
ATELIER_REFERENCES=<references klasörü> docs/altin-ornekler/_tools/strips.sh
python3 -I docs/altin-ornekler/_tools/inkbox.py <video> <ilk kare> <sayı> > ink.txt   # mürekkep kutuları
python3 -I docs/altin-ornekler/_tools/events.py ink.txt 30 <kesme kareleri…>           # glif ve hareket olayları
```

Betiklerin batch'leri `packages/sdk/examples/out/golden/`'da commit'li; `pnpm --filter @atelier/sdk test` (`golden.test.ts`) bayatlığı yakalar, `pnpm --filter @atelier/sdk build` yeniler.
