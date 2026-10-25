# 0084. Kanalların anlamı ve render düğümleri: dönüşüm döndürmeyle, Gauss bulanıklığı vektör düğümünde, maske bir vektör düğümünün kapsamasıyla çarpım, kırpma bir grup karesi; hepsi CPU referansında aynı aritmetikle

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §2 ("Efekt", "Maske / matte"), §4, §7, §12; [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §3 (kanal türleri), [0030](0030-degerlendirici-ve-cozulmus-sahne.md) §5, [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md), [0063](0063-her-yol-birlesmis-gider.md), [0069](0069-dither-ve-super-ornekleme.md), [0070](0070-hareket-bulanikligi.md), [0071](0071-shader-dugumu-abi.md); `crates/atelier-eval/src/{channel,adjust,lib}.rs`, `crates/atelier-render/src/{graph,compositor,exact}.rs`, `crates/atelier-render/src/layers.wgsl`, `crates/atelier-engine/src/{reference,exposure}.rs`, `crates/atelier-engine/tests/frames/{primitives,golden}.rs`

## Bağlam

ADR 0030 yalnızca `opacity` kanalına anlam verdi; öbürleri `unsupported_channel` ile bekliyordu. ADR 0028 kanal türlerini sözleşmeye koydu: `translate`, `depth`, `scale`, `rotate`, `opacity`, `blur`, `color`, `mask`, `content`. A4.2'nin bulgusu (rapor §5, 11): beyin altı primitifin hepsini yazıyor, motor yalnızca opaklığı çiziyordu.

Kısıtlar:
- Vello yalnızca kapsama çizer; renk, karıştırma, bulanıklık ve maske kompozitörde, doğrusal ışıkta, f32'de ([0031](0031-render-grafigi-ve-dogrusal-kompozitor.md)).
- Her yeni düğüm CPU referansında da vardır ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md)); kenar, titreme ve bant kapıları ve altın kareler değişmez.
- CPU'da kareye platforma bağlı kayan nokta dokunmaz (`crates/atelier-render/CLAUDE.md`): `sin`, `cos`, `exp` kare yolunda kullanılamaz.
- `apps/desktop` grafiğin `Op`'unu üç kolla eşleştiriyor (`engine.rs`, A7.2'nin alanı): yeni bir `Op` kolu masaüstünü derlenmez kılar.
- Dokunulmayan piksel değişmez: kanal kullanmayan bütün kareler bit bit aynı kalmalı.

## Değerlendirilen seçenekler

**Kanalların bileşimi.**
- **Her primitif değerleri kendi yazar:** azaltılmış hareket (A3.5) neyin hareket ettiğini sözleşmeden okuyamaz.
- **Değer, yuvanın bildirdiği özellikten geçer; özelliğin kanalı bileşimi belirler** (seçildi): bir anlam yalnızca yuvasının (ya da enum sembolünün) bildirdiği özelliğe, bildirilen kanalda yazabilir; yazamazsa kodlu hata. Opaklık çarpılır, öteleme toplanır, ölçek çarpılır, döndürme toplanır, bulanıklığın varyansı toplanır (σ = √Σσ²), maske katman başına birdir.

**Bulanıklık.**
- **Ayrı bir efekt düğümü:** grafikte yeni bir `Op` kolu; masaüstü kırılır.
- **Vektör düğümünün kapsamasında** (seçildi): tek renkli bir katmanda kapsamayı bulanıklaştırmak ışığı bulanıklaştırmaktır. `Op::Vector`'a `blur` alanı.
- **Çekirdek:** kutu ya da binom yaklaşımları σ'yı kuantalar. Gauss σ'nın kendisinden, `r = ⌈3σ⌉`; ağırlıkların tek `exp`'i kendi yazdığımız IEEE-kesin fonksiyonla (`exact::exp`), sonra `w_k = w_(k−1) · q^(2k−1)`. Ağırlıklar f32'de gölgelendiricinin sırasında tam 1'e toplanır ([0069](0069-dither-ve-super-ornekleme.md)'un yolu); karenin kenarı tekrarlanır.

**Maske.**
- **Katman başına çarpım:** tek katmanda kesin.
- **Birden çok katmana bir maske (iris):** katman başına çarpmak yumuşak kenarda yanlış: iki katman için `m` yerine `m²` terimleri çıkar; metnin kenarı maskenin kenarında hale bırakır. **Grup karesi** (seçildi): katmanlar boş bir kareye çizilir, kare maskeyle çarpılıp alttakinin üstüne bindirilir (After Effects'in ön kompozisyonuna matte).
- **Grubun grafikteki yeri:** yeni `Op` kolları masaüstünü kırar. Grup açılışı ve birleşimi **`Op::Composite`'in `layering` alanıyla** taşınır (`Over`, `Open`, `Merge`); düğüm adları `<kırpan>/group`, `<kırpan>/merge`, masaüstünün sınır kodu bunları atlar. Kompozitin türü genişledi; okuyucuların üç kolu yerinde.
- **Maske geometrisi:** daire 32 kübik yayla (her yay daireden `10⁻⁹ r` içinde, düzleştirme toleransının çok altında), dikdörtgen dört çizgiyle; ikisi de vektör düğümüdür (`<katman>/mask`): Vello'dan kapsama, hareket ediyorsa 4×4 süper örnekleme, referansta aynı rasterleştirme. Bir katmanın kendi mürekkep sınırından kesilen maske (`Mask::Edges`, T17 ve T01'in maskesi) çizilen geometrinin sınırından dikdörtgene çözülür; `glyphs` ile kenarlar dizilmiş satırın glif sınırlarına oturur (0001'in T17'si: kenarlar içeri glif glif, birer karede sıçrar).

**Döndürme.** Değerlendiricinin `Transform`'una `rotate` (derece, tuvalde saat yönü). Sinüs ve kosinüs `exact::sin_cos_deg` ile: dereceyle çeyrek tura indirgeme (`%` kesin), 17. derece Taylor; kütüphaneyle 10⁻¹⁵ içinde, her platformda aynı bit. Döndürmesiz katman eskisinin aritmetiğini aynen kullanır. Ölçülmüş ilk kullanıcısı `cursor@1`'in `turn`'ü (0002: ok etiketinin çevresinde ~0,5 sn'de ~+90°); 0001'in imleci tıklarken dönmez. Bir çizimin metin parçası (imlecin etiketi) döndürmede düz kalır: çapası dönüşümle döner, yazı ve hap zemini dönmez.

**Renk kanalı.** İki token arasında, doğrusal ışıkta karışım (`Paint { from, to, mix }`): bir çapraz geçişin kendisi. Paletten gelmeyen renk yok (GRS-01): uçlar her zaman token.

## Karar

1. **Kanallar** `atelier-eval`'in `channel` modülünde, yuvanın bildirdiği özellikten geçerek; tablo yukarıda. Sahneye: `Layer::blur` (σ, tasarım pikseli), `Layer::mask`, `Transform::rotate`, `Scene::clips` (bir katman koşusunun maskesi), metnin `runs`'ı (karakter aralığı başına boya, opaklık, öteleme) ve `Content::Drawing` (bir dönüşüm altında birden çok mürekkep; metin parçası `Part::Text` düz çizilir, isteğe bağlı hap zemini `Backing` ile).
2. **Render grafiği** (`atelier-render`):
   - `Op::Vector::blur`: çözülmüş kapsama satır boyunca, sonra sütun boyunca Gauss'la.
   - `Op::Composite::mask`: kaynağın kapsaması maskenin kapsamasıyla çarpılır. Anahtar maskenin anahtarını yalnızca maskesi varsa okur.
   - `Op::Composite::layering`: `Open` boş bir kare açar, `Merge` onu maskesiyle alttakinin üstüne bindirir (`dst = g·m + dst·(1 − g.a·m)`).
   - Bir metnin birden çok koşusu ya da bir çizimin birden çok mürekkebi düğüm başına `@<n>` alır; tek parçalı katmanın adları değişmez.
   - Bulanık, maskeli ya da maske olan düğümler f32 tampona çözülür; `resolve`'un çarpanı 1 olan yolu dokudakiyle aynı biti verir.
3. **Kompozitör** (`layers.wgsl`): `blur`, `over_masked`, `merge`; her piksel bağımsız, toplamlar sabit sırada.
4. **CPU referansı** aynı dört işi f64'te yapar: aynı Gauss ağırlıkları (f64'te tam 1), aynı maske çarpımı, aynı grup yığını. Kenar pikseli: kapsaması (maskeyle çarpılmış) 0 da 1 de olmayan piksel.
5. **Hareket saptaması** ([0069](0069-dither-ve-super-ornekleme.md), [0070](0070-hareket-bulanikligi.md)): maskesi ya da bulanıklığı yarım kare önce ya da sonra farklı olan katman hareket ediyordur; maskesi değişen kırpmanın maskesi süper örneklenir. Birden çok parçalı ya da maskeli katman obtüratör anı almaz: hareket eden parçaları tek bir kapsama değil (obtüratör bugün kapalı).
6. **Deterministik matematik** `atelier_render::exact`: `sin_cos_deg`, `exp`, `gaussian`, `circle`; yalnızca `+ − × ÷`, `%`, `round`, `sqrt` ve üs bitleri.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal; `target/tmp/edge-accuracy.txt`, `target/tmp/glide-flicker.txt`, `target/tmp/a3.3/times.txt`): yedi eski altın kare **bit bit aynı**; on iki yeni kare (her teknik en az bir) kenar kapısını geçiyor, en büyük hata 0,00202 (imlecin ucu; kusursuz 8 bit kapsama aynı yerde 0,00157; eşik 0,00392), ortalama ≤ 0,00015; üç render bit bit aynı. Grup ve maske bir karenin süresine 1080p'de belirgin bir şey eklemiyor (iris 29 ms, kenar maskesi 38 ms; maskesiz bir metin karesi 30 ms); bulanık katmanlı odaklama 72 ms. Döndürülmüş metin, işaret ve imleç kenar kapısını geçiyor. Kayan satırın kılcal titremesi ve süreler raporda ([`a3.3-primitifler-raporu.md`](../a3.3-primitifler-raporu.md)).
- **Kazanç:** beş kanal çiziliyor ve referansla ölçülüyor; iris gibi bir kırpma yumuşak kenarında hale bırakmıyor; kanal kullanmayan kareler bit bit aynı; masaüstü değişmeden derleniyor.
- **Bedel:** bulanık ya da maskeli her düğüm tam karelik bir f32 tamponu ve iki geçiş daha; bir grup tam karelik bir RGBA f32 tamponu. Birden çok koşulu metin (T05'in oturan glifleri) koşu başına bir vektör düğümüdür: süper örneklenmiş düğüm sayısı artar. Masaüstünün sınır çerçevesi `@<n>`'li düğümleri görmez (A7.2'ye not).
- **Yeniden açma koşulu:**
  - Büyük σ'lı bir bulanıklık (σ > 30 px) süreyi taşırsa: aşağı örnekleyip bulanıklaştırmak ayrı bir karar.
  - Kodlu primitifin mantığı `rotate` ya da `blur` döndürmek isterse (P9'un morfu): `atelier-code`'un çıktısı bu kanalları ekler, anlamı buradaki.
  - Bir grup içinde obtüratör anı gerekirse.
