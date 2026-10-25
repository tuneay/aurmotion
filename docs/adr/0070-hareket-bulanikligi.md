# 0070. Hareket bulanıklığı: hareket eden katman obtüratör açıkken anlarının ortalamasıdır; an sayısı kaymadan, bir pikselde bir; anlar çözümün ızgarasında, değerlendirici kesirli kareyi okur; belge obtüratör taşıyana kadar obtüratör kapalı

- **Durum:** Kabul edildi (2026-10-25, kullanıcı onayı). Belgedeki alan şema 2'de: `film.shutter` ([0087](0087-sema-2-icerik-ve-goc.md)); motorun okuması A3.3/A3.5'te
- **Tarih:** 2026-10-25
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §1, §7, §9; [0030](0030-degerlendirici-ve-cozulmus-sahne.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0069](0069-dither-ve-super-ornekleme.md); `crates/atelier-eval/src/clock.rs`, `crates/atelier-engine/src/exposure.rs`, `crates/atelier-render/src/{graph,compositor}.rs`, `crates/atelier-render/src/resolve.wgsl`, `crates/atelier-engine/tests/frames/blur.rs`

## Bağlam

render-mimarisi §7: hareket bulanıklığı gerçektir. Bir obtüratör açısı boyunca (varsayılan 180°, öneri) alt karelerde render edilip biriktirilir. An sayısı katmanın analitik hızından gelir: durağan 1, yavaş 4, hızlı 16–32. Final profilde en çok 32 (§9). Bulanıklık açık bir karardır; arayüz filmlerinde çoğu zaman düşük ya da kapalıdır.

Üç engel vardı:
- **Değerlendirici yalnızca tam kare okuyor.** Çözücü (DOKUNMA) eğriyi tam karelerle hesaplıyor: `Curve::at(start, end, frame, fps)`.
- **Belgede obtüratör alanı yok.** Şema `atelier-doc`'ta; bu adımda ona dokunulmaz.
- **Biriktirmenin yeri:** bütün karede mi, katman başına mı?

## Değerlendirilen seçenekler

**Kesirli zaman:**
- **Çözücüye kesirli kare eklemek:** DOKUNMA.
- **Çapaları gerçek zamanda yeniden çözmek:** Kare `n`'nin kendi anı tam karedeki değerle aynı çıkmaz; ilke 7'yi bozar.
- **Daha ince bir ızgara** (seçildi): `n + num/den` anı, `den` kat ince bir ızgarada okunur. Çapaların karesi, kare `n` ve kare hızı `den` ile çarpılır. Eğriler aynı rasyonel oranları görür:
  - Bezier için `u = (N·Δ)/(N·L)`.
  - Yayda `t_ms = N·Δ·1000·den / (N·num)`.
  - Tam sayılar 2⁵³'ün altında olduğu için f64'te aynı bölmedir. `num = 0`'da sahne kare `n`'nin kendisidir, bit bit (test, `den` 1'den 23 040'a).

**Biriktirme:**
- **Bütün karede:** Her an bütün kareyi çizer; durağan katmanlar da an sayısı kadar çizilir.
- **Katman başına** (seçildi): Hareket eden katmanın kapsaması anlarının ağırlıklı ortalamasıdır; kompozitör onu tek bir kapsama gibi bindirir. Durağan zemin üzerinde tek katman için bu, bütün karenin ortalamasıyla aynıdır: `ort(src) + dst·(1 − ort(src.a))`. İki hareketli katman üst üste binerse yaklaşıktır; After Effects'in katman başına bulanıklığı da böyledir.

**An sayısı:**
- **§7'nin kovaları (1/4/16–32):** Eşikleri verilmemiş.
- **Kaymadan** (seçildi): Kenar, obtüratör açıkken `D` px kayar. Bir piksel arayla iki anın alan kapsamaları toplanınca, düz bir kenarın sürekli obtüratördeki doğrusal rampası arasında plato kalmadan çıkar. Bu yüzden `n = ⌈D / 1 px⌉`, en az 1, en çok 32.

**Varsayılan açı:**
- **180° (§7'nin önerisi):** Bugün bulanık olmayan her film bulanır; bitler değişir.
- **Kapalı** (seçildi): Belge açıyı taşıyamadığı sürece motor kapalı render eder. 180° `Shutter::HALF` token'ıdır; açmak motorun ayarıdır (`render_frame_with`). Belgedeki alan şema 2'nin işidir.

## Karar

**1. Değerlendirici kesirli anı okur** (`atelier_eval::evaluate_at`):
- Girdi: `(belge, çözüm, kare, Offset { num, den })`, `|num| ≤ den / 2`.
- İç işleyiş `Clock` üstünden yürür: çapalar, anahtar kareler ve hız `den` ile çarpılır; an `n·den + num`'dır.
- Görünürlük karenin kendisinindir: kare `n`'de görünmeyen bir katman obtüratörle komşu kareye çizilmez. §7 hareketi bulandırır, kesmeyi değil.
- Kodlu primitifin mantığı da filmi bu ince ızgarada görür: karesi, hızı ve yuva kareleri birlikte ölçeklenir.

**2. Motor kareyi açığa çıkarır** (`atelier_engine::exposure::frame_graph`):
- **Hareket eden katman:** yerleşimi ya da çizimi yarım kare önce ya da sonra farklı olan. Opaklık tek başına hareket değildir. Hareket eden katman süper örneklenir (ADR 0069).
- **Obtüratör açıksa:**
  - Katmanın geometrisi, obtüratörün açılış ve kapanış anlarında katman tek başına derlenerek bulunur.
  - Sınırlarının en büyük kayması `D` px'tir; analitik, değerlendiriciden.
  - An sayısı `n = ⌈D / STEP_PX⌉`; `STEP_PX` = 1, `MAX_INSTANTS` = 32 (final profil, §9).
  - Anlar açık zamanın `n` eşit diliminin merkezleridir: `num = açı · (2k + 1 − n)`, `den = 720 · n`.
  - Her anın ağırlığı `1/n` × (o andaki opaklık / karenin opaklığı); kompozit karenin opaklığını taşır.
- `n = 1` ise an yoktur; kare obtüratör kapalıykenki karedir, bit bit.

**3. Render grafiği anları vektör düğümünde taşır** (`Op::Vector::moments`, `Moment { weight, fills, drawn }`):
- Kompozitör her anı (süper örnekleriyle, şerit şerit) çizer.
- İndirgemenin sütun geçişi anın payını f32 kapsamaya ekler: ilki yazar, sonrakiler toplar, sırayla.
- CPU referansı aynı anları aynı ağırlıklarla toplar; kenar kapısı bulanık kareyi de ölçer.
- Önbellek anahtarı anları ve ağırlıklarını okur.

**4. Obtüratör belge onu taşıyana kadar kapalıdır** (`Shutter::CLOSED`):
- `render_frame`, video ve final kapılar bugün böyle render eder.
- `Shutter::HALF` (180°) ölçüm, test ve `render_frame_with` içindir.
- Belgede alan (`film.shutter` ya da bir görünüm token'ı) şema değişikliğidir; kurucuya soruldu, yol haritasında adım.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal; `target/tmp/motion-blur.txt`). Kayan iki kare: 30 karede 400 ve 1 200 px, 180°.

  | Hız | An | Rampa (eğimden) | Beklenen `v · 180/360` | Kenar hatası ort. / en büyük |
  |---|---|---|---|---|
  | 13,33 px/kare | 7 | 6,60 px | 6,67 px | 0,00001 / 0,00068 |
  | 40 px/kare | 20 | 20,00 px | 20,00 px | 0,00002 / 0,00068 |

  - Üç render bit bit aynı.
  - Obtüratör kapalıyken, ve durağan karede açıkken, kare ve grafik eskisinin aynısı (test).
  - İlk filmin işareti hiç kıpırdamıyor: üç altın karesi açık obtüratörde de aynı.
- **Süre** (release, 40 px/kare, 20 an, 2×2): grafik 0,2 ms, render 30,0 ms; kapalı obtüratörde 7,5 ms.
- **Kazanç:**
  - Bulanıklık hızla tutarlı ve referansa karşı kenar kapısından geçiyor.
  - Durağan katman hiçbir şey ödemiyor.
  - Kapalı obtüratörde bitler değişmiyor (cırcır).
- **Bedel:**
  - Hareket eden katman obtüratör açıkken `n` kez derlenir ve çizilir. Metin katmanı için bu `n` şekillendirmedir; çünkü ölçek değişince `opsz` de değişebilir.
  - Kare başına iki değerlendirme hareketi saptamak içindir.
  - Üst üste binen iki hareketli katmanın bulanıklığı katman başınadır.
  - Kodlu primitifin mantığı kesirli anı ölçeklenmiş kare olarak görür. Kareye bağlı rastgelelik kullanan bir mantık, anlarda farklı tohum görür (bugün böyle bir primitif yok).
- **Yeniden açma koşulu:**
  - Şema 2 obtüratörü belgeye koyduğunda: varsayılan belgeden okunur.
  - 32 anın yetmediği bir hız (adım > 1 px) görünür basamak bırakırsa: `master` profilinin 64'ü ya da hız vektörü yaklaşımı.
  - Üst üste binen hareketli katmanlar görünür hata verirse: bütün kare biriktirme.
  - Önizleme (`draft`) gelince: §7'nin hız vektörü yaklaşımı ayrı bir karar.
