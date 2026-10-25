# 0095. Şema 2'nin motor okuyucuları: konum uzamsal çözümden tek noktadan, obtüratör belgeden açının kaba biriminde, film greni çıktı dönüşümünden önce P6'nın biriminde ve kendi akışında

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`spec/02`](../../spec/02-belge-modeli.md) §1.1 (`shutter`, `grain`), [`spec/03`](../../spec/03-kisit-dili.md) §10; [0087](0087-sema-2-icerik-ve-goc.md) §Karar 2–3 ve "Kim okur", [0088](0088-uzamsal-fark-kisitlari.md) "Kim okur", [0070](0070-hareket-bulanikligi.md) §4 ve yeniden açma koşulu, [0071](0071-shader-dugumu-abi.md) yeniden açma koşulu, [0049](0049-gorunum-tokenlari.md), [0048](0048-gorunum-olcumu-yontemi.md), [0086](0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md) §8; [`render-mimarisi.md`](../render-mimarisi.md) §1, §7, §8; rapor [`a3.3b-motor-sema-2-raporu.md`](../a3.3b-motor-sema-2-raporu.md)

## Bağlam

Şema 2 üç alanı belgeye koydu, okuyucularını yazmadı (0087 "Kim okur"):
- `align` ve `gap`: katmanın dinlenme konumu `Solution::px`'te.
- `film.shutter`: motor `Shutter::CLOSED` ile render ediyordu.
- `film.grain`: film geneli gren yoktu; gren yalnızca `grain_gradient@2`'nin alanındaydı, metnin üstüne yazılamıyordu.

Kısıtlar:
- Şema değişmez; alanı taşımayan belgeler bit bit aynı kalır (altın kareler).
- Motorun varsayılan açısı ve şiddeti yoktur (0087 §2).
- Masaüstü `Op`'u üç kolla eşleştiriyor (0084).
- Render kaydı açıyı, σ'yı ve tohumu yazar (0087 §3).

## Değerlendirilen seçenekler

**Konumu kim okur:**
- **Yalnızca `primitive`'in `translate`'i:** En küçük değişiklik. Ama konumu okuyan altı yer daha var: imleç, irisin merkezi, odağın noktası ve tutamaçları, köprünün kaynağı, çöküşün hedefi, kodlu primitifin mantığı. Bunlar yazılı parametreyi okurdu; belge "hizalı" der, kare başka yerde çizilirdi.
- **Değerlendirici belgeyi çözümle yeniden yazar:** Bütün okuyucular bedavaya gelir. Ama değerlendiricinin gördüğü belge kabul edilen belge olmaz; hash ve günlük başka şey söyler.
- **Tek yardımcı, her okuyucu ondan** (seçildi): `primitive::placed`.

**Obtüratörün anları.** 0070'in anları dereceyle yazılıydı: `num = açı · (2k + 1 − n)`, `den = 720 · n`. Belge açıyı derecenin binde biriyle taşıyor. Ölçüm bir şey gösterdi: aradaki bir anın sahnesi kesrin yazılışına bağlı. `Clock` anı `den` kat ince ızgarada okur, T70'in süzülmesinin başı da (`text::frame_at`) o ızgaraya yuvarlanır.
- **Kesri en küçük terimlere indirmek:** Aynı an tek yazılışla okunur. Ama A3.3'ün filmi 180°'de render edildiğinde 12 karenin biri (`typing 12`, T70) değişti. Ölçüldü.
- **Her açı 720 000'de:** Izgara 0070'inkinden bin kat ince olur. Ölçüldü: aynı kare yine değişti.
- **Açının kaba birimi** (seçildi): binde, yüzde, onda bir ya da tam derece. Tam derece 0070'in `açı / 720`'si olur. 180°'de 12 karenin 12'si bit bit aynı. Ölçüldü.

**Film greninin yeri:**
- **Yeni `Op` kolu:** Masaüstünün eşleşmesini kırar (0084).
- **Çıktı dönüşümü gölgelendiricisine bir koşul:** Her karenin kodlama boru hattı değişir. Metal hızlı matematikle derliyor; grensiz karelerin bitleri riske girer.
- **Grafiğin aşaması** (seçildi): `RenderGraph::grain`. Son düğümden sonra, çıktı dönüşümünden önce tek dispatch (`render-mimarisi.md` §1). Grensiz karede çalışmaz.

**Grenin birimi:**
- **@2'nin `grain`'i** (kanal başına tam aralık kod, 0071): Shader'ın kendi birimi. Ama spec/02 σ'yı ADR 0049'un kaynak aralığıyla (0,70–3,8) ve teslim hedefiyle (0,77) tanımlıyor. 0049'un değerleri teslim edilen 8 bit luma kodudur.
- **P6'nın birimi** (seçildi): ADR 0048'in teslim edilen 8 bit luma kodu, sınırlı aralık. `grain_gradient@1`'in birimiyle aynı (0086 §8). Motor kanal başına koda `÷ 0,9084` ile çevirir.

**Katman greniyle ilişki.** Spec/02 §1.1 ikisinin birlikte uygulanmasını istiyor. Açık soru, iki grenin ilintisi.
- **Aynı akış** (tohum ve kare aynı karışımla): Aynı tohumlu bir zeminde iki gren piksel piksel çakışıyor. Ölçüldü: ilinti 1,00000, σ 1,5385 = a + b. Eşit iki gren √2 değil 2 kat görünür.
- **Film greni varken katman grenini bastırmak:** Katmanın parametresinin anlamı sessizce değişir; spec/02'ye aykırı.
- **Filmin kendi akışı** (seçildi): Aynı tohumlu katmanınkinden başka gren çekilir. Ölçüldü: ilinti 0,00027, σ 1,0884; √(a² + b²) = 1,0882.

## Karar

1. **Konum tek noktadan okunur.** `atelier_eval::primitive::placed(clock, id, "x" | "y")` dinlenme konumunu verir:
   - Bir uzamsal kısıt konumu adlandırıyorsa: çözümün değeri, kesin rasyonel px (`num / den`).
   - Yoksa: yazılı parametre.
   - Konumu okuyan her yer buradan geçer: `primitive` (işaret, metin, kelime takası), `cursor`, `adjust` (iris, odak ve tutamaçları), `text::anchor` (köprünün kaynağı, çöküşün hedefi), `code` (mantığın ve shader'ın girdisi).
   - Anahtar kare konumu ya sürer ya da kısıt yerleştirir (`space_keyframed`), ikisi birden olmaz. Hareketin `translate`'i dinlenme konumunun üstüne eklenir.
   - 3.3c'nin kamera dönüşümü bu noktanın sonrasına girer.
2. **Obtüratör belgeden okunur.**
   - `exposure::frame_graph` `Shutter::of(doc)`'u okur: `film.shutter.angle_mdeg`, yoksa kapalı.
   - `frame_graph_with` ve `render_frame_with` alanı taşımayan bir filmi ölçmek içindir (0070'in testleri).
   - Anların kesri açının kaba biriminde yazılır (`turn`). An sayısı ve profiller 0070'inki, değişmedi.
3. **Film greni, grafiğin son aşamasıdır.**
   - Değerlendirici `film.grain`'i `Scene::grain`'e çözer: σ, tohum, kanal başına kod, karenin tohumu (0071'in `frame_seed`'i).
   - Derleyici `RenderGraph::grain`'e taşır; kompozitör bütün kareye, çıktı dönüşümünden önce uygular (`grain.wgsl`).
   - Model 0049'unki, `grain_gradient@2`'nin shader'ıyla aynı: piksel başına beyaz gren, her kare yeni çekim, doğrusalda `σ ∝ L^0,58`, renk greni lumanın 0,46'sı.
   - σ P6'nın biriminde: `sigma_milli / 1000` teslim edilen luma kodu, orta griye.
   - Akış filmindir: karenin tohumu `FILM_STREAM` ile bir kez daha karıştırılır.
   - Gren dither'dan da önce gelir: dither 8 bit kodlayıcının girişindedir (0069).
4. **Render kaydı** iki alan kazanır:
   - `shutter`: `closed` ya da `180.000°, centered on the frame`.
   - `grain`: `none` ya da `σ 0.770 … seed 7: <model>` (`GRAIN_MODEL`).
   - Sayılar tam sayıdan kesin ondalığa yazılır. `RenderGraph` obtüratörün açısını (`shutter_mdeg`) ve greni taşır; kayıt onlardan okunur.
5. **Telemetri** konumu aynı noktadan okur (`evaluate_layers`). Obtüratör ve gren render'sız telemetriye girmez: `Layers` ikisini de taşımaz.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal; `crates/atelier-engine/tests/frames/schema2.rs`, `target/tmp/schema2-*.txt`):

  | Ne | Ölçüm |
  |---|---|
  | A3.3'ün filmi ve `burst@1`; her konum `align` ile, parametresi 0 | 648 ve 45 karenin sahnesi aynı; 12 altın karenin hash'i aynı |
  | `space-frame.json` ile aynı düzeni literalle yazan ikizi | 60 karenin sahnesi ve iki karenin hash'i aynı |
  | 180°'de A3.3'ün 12 karesi, eski ve yeni anlar | 12'si de bit bit aynı (en küçük terimlerle de 720 000'de de 11) |
  | 180 000 mdeg'li belge, alansız belgenin `Shutter::HALF`'i | Bit bit aynı |
  | 172,8°, kare başına 40 px | 20 an; rampa 19,20 px (beklenen 19,20); kenar hatası ort. 0,00000, en büyük 0,00002 |
  | Film greni 770‰ / 3 800‰, orta gri | σ 0,7695 / 3,8083 luma kodu (sınırlı aralık) |
  | Koyu ve açık gri, 770‰ | σ 0,7773 / 0,7667: kodlu uzayda sabit |
  | Görünüm metrikleri, gradyan, 770‰ | 0,7698 (ADR 0083), plastik 0 |
  | Katman (@2 848) ve film (770), aynı tohum | İlinti 0,00027; σ 1,0884, √(a² + b²) = 1,0882 |
  | Koyu rampa, film greni 770‰, 8 bit H.264 | Görünür bant 0 (A2.4'ün kapısı) |

  - Altın sete dört kare girdi: `space 0`, `space 55`, `shutter 12`, `grain 0`. Eski 19 kare değişmedi.
  - Çözülen düzenin telemetrisi ve L1 eleştirileri literal ikizininkiyle aynı; obtüratör ve gren eklenince de aynı.
  - Masaüstünün `presented` testi geçiyor.
- **Kazanç:**
  - Hizalama, obtüratör ve gren belgeden render'a ulaşıyor.
  - Metnin üstünde gren yazılabiliyor (0071'in açığı).
  - Alansız belgenin her biti aynı (cırcır).
  - Belgenin 180°'si 0070'in ölçümlerini aynen taşıyor.
- **Bedel:**
  - Grenli kare CPU referansıyla ölçülmez: kenar kapısı greni iki yandan da çıkarır, shader zemini gibi. `Frame::linear` greni içerir.
  - Gren her kare yeni: bit hızı artar. 0078'in yeniden açma koşulu ve film-1'in bulgusu.
  - `RenderGraph`'ın eşitliği artık açıyı da sayar. 0070'in "açık obtüratörde durağan kare aynı" testi düğümleri karşılaştırır.
  - Masaüstünün kare önbelleği anahtarı (`render_key`) kayıtla değişti: önbellek bir kez yeniden dolar. `RecordView` iki yeni alanı göstermez (A7'ye not). `cache.rs`'in test kaydı iki satır aldı.
  - Marka kapısının düz kartlarında gren yok: kart kodlayıcının taşıdığı rengi ölçer.
  - Aradaki bir anın sahnesi kesrinin yazılışına bağlı (`text::frame_at`). Kaba birim bunu tam derecede etkisiz kılıyor, ama 172,8°'nin anları kendi ızgarasında okunur.
- **Yeniden açma koşulu:**
  - P7'nin T04 kör testi σ'yı seçince: değer belgeye ve marka kitine yazılır, motor değişmez.
  - Çıktı tuvalden başka bir çözünürlükte teslim edilirse (`render-mimarisi.md` §10): gren çıktı pikselinin boyundadır (0049); aşama teslimin çözünürlüğünde çalışır.
  - Aradaki anların kanonik yazılışı gerekirse (3.3c'nin kamera hareketi ya da A3.5): `frame_at` anın değerine bağlanır, 180° altın kareler yeniden ölçülür.
  - Kör testte katman ve film greninin birlikte kullanımı slop olarak işaretlenirse: yönetmen kuralı (direktifler), motor değil.
