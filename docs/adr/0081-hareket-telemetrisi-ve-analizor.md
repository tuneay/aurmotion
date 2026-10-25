# 0081. Hareket telemetrisi ve analizör: render'sız örnekleme, pencereyle ölçülen hareket, eğrinin yeniden oynatılması, ölçülemeyenin adı

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`docs/mimari.md`](../mimari.md) §3.5; [`docs/cozumler.md`](../cozumler.md) Y1.1–Y1.3; [ADR 0066](0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md) §1 (hareket şartnamesi tek tip); [ADR 0070](0070-hareket-bulanikligi.md) §1 (`evaluate_at`); [ADR 0074](0074-wasm-koprusu-ve-beyin-ici-kabul-hatti.md) "Açık konu"; `crates/atelier-perception/CLAUDE.md`

## Bağlam

Kalitenin asıl motoru algı katmanıdır: Claude hareketi resimden değil veriden okur (`mimari.md` §3.5). Telemetri her eleman ve her kare için konum, ölçek, opaklık, ekran sınır kutusu, görünürlük ve z-sırasını render etmeden vermeli; analizör hız, ivme, sarsıntı, easing sınıfı ve koreografiyi çıkarmalı; ölçülen hareket şartnamesi (`MotionSpec`, `kind: measurement`) yönetmenin planıyla aynı şemayı doldurmalı ki `diff(plan, ölçüm)` bir kusur listesi versin.

Kısıtlar:
- Motor beynin filmlerini henüz çizemiyor (A3.3): `reveal`, `accelerate_out`, `word_swap@1`, `iris@1`, `grain_gradient@1`. Telemetri bugün değerlendirilebileni ölçer, ölçemediğini adıyla söyler; sessizce 0 yazmaz.
- Kodlu primitifin hareketi de görünmeli (`burst@1`).
- Değerlendirici bir katman değerlendirilemezse bütün kareyi durdurur (render için doğru: kısmi kare yok).
- Ekran sınır kutusu render'ınkiyle aynı olmalı; metnin sınırı şekillendirme ister.
- Belirlenimcilik: aynı belge, aynı arka uçta aynı bit.

## Değerlendirilen seçenekler

**Örnekleyicinin yeri:**
- **`atelier-engine`:** Değerlendirici, metin ve render orada. Ama motor `wgpu`'ya bağlı; telemetri GPU'ya bağımlı bir ikiliye girer.
- **Yeni crate:** Temiz ama erken açma; tipler ve kurallar yine algıda olurdu.
- **`atelier-perception`, `eval` özelliğinin arkasında:** Tipler, analizör ve kurallar saf kalır, her yerde derlenir; örnekleyici değerlendiriciyi ve `atelier-text`'i yalnızca özellik açıkken alır. Beynin WASM çekirdeği (`atelier-core`) algıyı özelliksiz alır. **Seçildi.**

**Ölçülen hareketin penceresi:**
- **Değişimden saptama:** Değer kıpırdadığı sürece hareket. Bezier'de pencereyle aynı kareleri verir; ama yayın kuyruğu (`spec/02` §5) T'den sonra da sürer, plan ise T'yi yazar: her yay her farkta "kaydı" der.
- **Çözümün penceresi, değeri telemetriden:** Hareket yuvasının ve anahtar kare parçasının çapaları kesin milisaniyedir; değerler, eğri sınıfı ve tepe telemetriden okunur. Pencere açıklamayan bir değişim (kodlu primitifin kendi hareketi) koşusuyla ölçülür. **Seçildi.**

**Eğri sınıfı:**
- **Uydurma (en küçük kareler):** Her aileye en yakın parametreleri arar; motorun kendi eğrisinde tam eşitlik vermez, `diff` eğriyi tam eşitlikle karşılaştırır.
- **Yeniden oynatma:** Pencerenin kendi eğrisi aynı karelerde değerlendirilir; her örnek, hareketin genliğinin 10⁻⁹'u içinde tutarsa sınıf o token'dır; hız sabitse `linear`; değilse `unclassified`. Tahmin yoktur. **Seçildi.**

**Ölçülemeyen:**
- **0 yazmak ya da atlamak:** Telemetri yalan söyler, plan farkı "hareket yok" der.
- **Adıyla:** Değerlendiricinin kodu (`unsupported_channel`), yolu ve sözü; şartnamede `unmeasured` eleştirisi (bilgi); `diff` o elemanın plan olayını "henüz ölçülemiyor" diye okur. **Seçildi.**

## Karar

1. **Katman katman değerlendirme.** `atelier_eval::evaluate_layers` her katmanı ayrı sonuçla verir; `evaluate_at` onu toplar ve çizim sırasındaki ilk hatada durur: sahnesi ve hatası öncekiyle aynıdır (test). Render'ın bitleri değişmez.
2. **Telemetri tipleri** (`atelier_perception::telemetry`): film (tuval, kare hızı, kareler, zemin, sahneler) ve her katman için eleman: ebeveyn, grup, sahne, `text_role`, aralık, sözleşmenin okuma penceresi, metin (karakter, boy, ağırlık), hareket pencereleri (yuva ya da anahtar kare parçası; ölçülen özellikleri, kareleri, kesin milisaniyesi, eğrisi ve token sınıfı) ve kare başına örnek: z-sırası, `x`, `y`, ölçek, opaklık, çizim türü, mürekkep rengi, sınır kutusu, içeriğin parmak izi. Örnek yoksa neden (`Unmeasured`: kod, yol, söz, kare); sınır okunamadıysa nedeni ayrıca.
3. **Örnekleyici** (`sample`, `eval` özelliği): her kare `evaluate_layers`; GPU yok, kodlayıcı yok.
   - Metnin sınırı `atelier_text::set` ile, render'ın ayarıyla (optik boy ölçekle); glif konturlarının **eğrilerinin uç noktaları** kesin bulunur (kontrol noktaları değil).
   - İşaretin sınırı SVG'nin `usvg` sınırından, render'ın merkezlemesiyle.
   - Kodlu primitifin sınırı kendi yollarından.
   - Dolgu ve shader bütün tuval.
   - Varlık baytları BLAKE3 ile adlandırılır; baytı verilmeyen font ya da şekil `asset_bytes` diye adlandırılır.
   - **Ölçüldü:** sınırlar render grafiğinin çizdiği (düzleşmiş, birleşmiş) geometrinin sınırlarıyla en kötü 1,2·10⁻⁷ px farkla aynı: işaret 0, metin 2,5·10⁻⁸, `burst@1`'in ışınları 1,2·10⁻⁷ **[ölçüm, test, `target/tmp/telemetry-bounds.txt`]**.
4. **Analizör** (`analyze`):
   - Hız, ivme ve sarsıntı birinci farklardır, kare başına; ekran hızı sınır kutusunun en çok kayan kenarıdır (ADR 0070'in `D`'si gibi).
   - Ölçülen hareket: bir elemanın bir özelliği bir pencerede (yukarıdaki seçim). Yayın hareketi değer durana ya da özelliğin sonraki penceresi başlayana kadar sürer; penceresi T'dir.
   - Eğri sınıfı yeniden oynatmayla; `ROUND_OFF` = 10⁻⁹ (motorun `v0 + (v1 − v0)·p`'sinin yuvarlama hatası 10⁻¹²'nin altında; test türetir).
   - Tepe: pencerede en büyük merkezi fark, kare üstünde.
   - Görünürlük: opaklık > 0 ve çizilen bir şey.
5. **Ölçülen şartname** (`spec::measure`): çekimin her elemanının her ölçülen hareketi bir olay (belgenin özellik adları `x`, `y`, `scale`, `opacity`; birimler px ve binde), her elemanın `visible` olayı (ilk görünen kareden sonuncudan sonraki kareye); aynı anda başlayan elemanlar bir grup, ilişkiler gruplar arası; çekimin eleştirileri (ADR 0083). `by` `atelier-perception@0`.
6. **Metin** (`spec::text`): her şartname (plan, ölçüm, eleştiri) Y1.3'ün satırlarıyla okunur: "0.00–0.60 s: card x 400→1000 px, bezier (0.000, 0.250, 0.000, 0.950), peak speed at 0.03 s." Ardından "birlikte başlar" grupları, ilişkiler ve eleştiriler (`⚠ warning … [measured …; expected …]`). Dil İngilizce: ajanlar direktifleri İngilizce okur (ADR 0065).
7. **Fark:** `diff` değişmedi; yalnızca plan olayının elemanı ölçümde `unmeasured` diye adlandırılmışsa eleştiri "henüz ölçülemiyor: <neden>" der, "hareket yok" demez.

## Sonuçlar

- **Kazanç:**
  - Telemetri render'sız ve belirlenimci: iki örnekleme bit bit aynı (test, `Debug` metni f64'ün gidiş-dönüş biçimidir).
  - Bilinen hız (20 px/kare), bilinen eğri (`ease.glide`'ın bezier'i, `spring.smooth`), kodlu primitifin açılan ışınları ve sönmesi testlerle ölçülüyor.
  - Plan ile ölçüm aynı sözcüklerle konuşuyor; karşılanan plan boş fark, kayan plan `spec_diff` veriyor (test).
  - Ölçülemeyen her şey kodu ve yoluyla geliyor: beynin filmi bugün baştan sona ölçülemez ve telemetri bunu kanal kanal söylüyor (A3.3'ün listesi).
- **Bedel:**
  - Telemetri her karede bütün katmanları değerlendirir; kodlu katmanlar QuickJS çağrısı ister (ölçüm ADR 0082'de).
  - Ölçülen olayın penceresi çözümünkidir: değer penceresinden önce ya da sonra kıpırdarsa (kodlu primitif) bu, ayrı bir koşu olarak görünür, pencereye karışmaz.
  - `content` (kelime, kodlu primitifin yolları) şartnamede olay değildir; değişimi sınır kutusunda ve ekran hızında görünür.
- **Yeniden açma koşulu:**
  - A3.3 yeni kanallar (blur, translate, mask) getirdiğinde ölçülen özellikler genişler (`Property`); şartnamede yeni özellik adı plan ile birlikte konuşulur.
  - Plan olaylarının ölçümle sık sık yalnızca yuvarlamada ayrıldığı görülürse olay değerlerinin tamsayıya yuvarlanması yeniden ele alınır.
