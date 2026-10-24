# 0030. Değerlendirici `atelier-eval`'de; çözülmüş sahne, çizim sırası ve ilk primitif anlamları

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §4 ("Değerlendirici"); [`render-mimarisi.md`](../render-mimarisi.md) §1; [`spec/01`](../../spec/01-kanonik-kodlama.md) §6.4–§6.5; [`spec/02`](../../spec/02-belge-modeli.md) §1, §5, §6; `crates/atelier-eval`

## Bağlam

Değerlendirici belgeyi, çözümü ve bir kareyi çözülmüş sahneye çevirir. Render grafiği bu sahneden derlenir. Hareket telemetrisi ve linter'lar da (`atelier-perception`, A3.2) aynı değerleri render'sız okuyacak (`cekirdek-mimari.md` §8).

A2.1'in vermesi gereken kararlar:
- Değerlendiricinin yeri.
- Katmanların çizim sırası. Şartname bunu söylemiyor: `order` yalnızca kardeş sırasıdır ve `sequence` düzeninde zamanı belirler.
- İlk karenin primitiflerinin en küçük anlamı. `solid@1` taslak, `mark@1` tanımlı ama ölçüleri yazılı değil; anlam A3.3'te kesinleşir.
- Metin katmanlarına ne olacağı. Glifler A2.2'nin işi.

## Değerlendirilen seçenekler

**Yer:**
- **`atelier-engine`:** Motorun bileşim crate'i. Ama `atelier-engine` zaten `atelier-perception`'a bağlı; telemetri değerlendiriciyi okumak isteyince döngü oluşur.
- **`atelier-render`:** Render belgeyi ve çözücüyü tanımak zorunda kalır. Telemetri render'a bağlanır.
- **Yeni crate `atelier-eval`:** `cekirdek-mimari.md` §4'teki ayrı modülün karşılığı. `atelier-doc`, `atelier-motion` ve `atelier-solver`'a bağlıdır. Render ve algı ona bağlanır; döngü yoktur.

**Çizim sırası:**
- **Ağaçta derinlik öncelikli, kardeşler `order` sırasıyla; sonraki kardeş üstte.** Figma'nın katman listesiyle aynı. Grup ve sahne, çocuklarını bulunduğu yere çizer.
- **Ayrı bir `z` alanı:** Şema değişikliği ister; şimdilik gereği yok.

## Karar

**1. Değerlendirici `crates/atelier-eval`'dedir.** `evaluate(belge, çözüm, kare) → Scene`.

**2. Çözülmüş sahne:**
- Kanvas boyutu, kare, zemin rengi (`film.background`).
- Görünür katmanlar, çizim sırasıyla (alttan üste). Her katman şunları taşır: kimlik, primitif, dönüşüm (öteleme ve tekdüze ölçek), opaklık, içerik ve her hareketin bu karedeki ilerlemesi.
- Değerler `f64`'tür. Hangi şeyin hangi karede olduğu tam sayıdır ve çözümden gelir (`spec/01` §6.5).

**3. Görünürlük ve zaman:**
- Katman `[n(start), n(end))` karelerinde görünür (`spec/01` §6.4).
- Hareketin ilerlemesi `atelier_solver::Curve`'den gelir; eğri yeniden yazılmaz.
- Yayın kuyruğu, aynı özelliği canlandıran sonraki hareketin ilk karesinde o değerde durur (`spec/02` §5). Ötekiler kendi bitişlerinde 1'de durur.
- Elle anahtar kareler özelliği düğümün bütün aralığı boyunca alır (`spec/02` §6). Aynı kareye düşen iki anahtarda sonraki geçerlidir. `px`, `milli` ve `mdeg` değerleri sayısal olarak ara değerlenir.

**4. Çizim sırası:** derinlik öncelikli, kardeşler `order`'ın bayt sırasıyla, sonraki kardeş üstte. Şartnamede yazılı değildi; bu kayıt kuralı koyar. Şartnameye geçmesi kullanıcının kararıdır.

**5. Kanallar:** Bu adımda yalnızca `opacity` kanalının anlamı var:
- `enter` yuvasında opaklık ilerlemeyle çarpılır.
- `exit` yuvasında (1 − ilerleme) ile çarpılır.
- Sonuç [0, 1]'e kırpılır; zıplayan bir yay opaklığı 1'in üstüne taşıyamaz.

Başka bir kanal (`scale`, `translate`…) ya da `standard` rolde opaklık kodlu bir hatadır: `unsupported_channel`. Anlamları A3.3'te gelir.

**6. İlk primitiflerin en küçük anlamı** (kullanıcı onayı, 2026-10-24):
- `solid@1`: bütün kanvas `color` renginde.
- `mark@1`:
  - `shape` vektör varlığı `color` ile doldurulur; SVG'nin kendi renkleri yok sayılır.
  - Geometrinin sınır kutusunun büyük kenarı `size` px'tir.
  - Merkezi (`x`, `y`)'dedir, kanvasın sol üst köşesinden ölçülür.
  - `scale` ‰ ile ölçeklenir.
  - `x`, `y` ve `scale` anahtar kareyle canlandırılabilir.
  - `push` ve `cover` yuvaları `scale` kanalını canlandırır; bu adımda kodlu hatadır.
  - Görüntü (`image`) türündeki şekil, görüntü düğümüyle gelir.

**7. Kodlu hatalar; kısmi kare yok:**
- `frame_range`: kare filmin dışında.
- `unsupported_primitive`: motorun henüz anlamını bilmediği primitif. Metin katmanı (`text@1`, `word_swap@1`) A2.2'ye kadar bu hatayı verir (kullanıcı kararı). Kod destekli primitif de P5'e kadar bunu verir.
- `unsupported_channel`: yukarıda.
- `asset_not_provided`: hash'siz varlık; render kapısı kapalıdır (`spec/02` §8).
- `inconsistent`: çözüm belgeye ait değil ya da belge doğrulanmamış.

## Sonuçlar

- **Kazanç:**
  - Telemetri ve render aynı değerleri okur; döngü yok.
  - Metinsiz bir kare "eksik film" olarak çıkamaz.
  - Her değerin kaynağı belli: çözüm, eğri, anahtar kare ya da prop.
- **Bedel:**
  - Primitif anlamları değerlendiricide Rust kodudur (`"behavior": "data"`). Yeni bir veri primitifinin anlamı buraya yazılır.
  - Çizim sırası şartnamede değil, bu kayıttadır.
- **Yeniden açma koşulu:**
  - A3.3 taslak primitiflerin anlamını kesinleştirince.
  - Bir film, ağaç sırasından bağımsız bir derinlik isterse (3D düzlem, P7–P8): `z` alanı şema değişikliğidir.
