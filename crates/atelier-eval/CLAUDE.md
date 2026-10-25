# atelier-eval

Değerlendirici (A2.1): belge + çözüm + kare → çözülmüş sahne. Bağlayıcı tanım [`spec/01`](../../spec/01-kanonik-kodlama.md) §6.4–§6.5 ve [`spec/02`](../../spec/02-belge-modeli.md) §1, §5, §6; kod ile şartname ayrışırsa hata koddadır. Kararlar: [ADR 0030](../../docs/adr/0030-degerlendirici-ve-cozulmus-sahne.md); `text@1`'in anlamı [ADR 0036](../../docs/adr/0036-metin-sekillendirme-ve-text-1.md); kareler arası anlar [ADR 0070](../../docs/adr/0070-hareket-bulanikligi.md); shader katmanı [ADR 0071](../../docs/adr/0071-shader-dugumu-abi.md); kanallar [ADR 0084](../../docs/adr/0084-kanallar-ve-render-dugumleri.md), metin hareket modeli [ADR 0085](../../docs/adr/0085-metin-hareket-modeli.md), primitiflerin anlamı [ADR 0086](../../docs/adr/0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md); şema 2'nin okunuşu (konum, film greni) [ADR 0095](../../docs/adr/0095-sema-2nin-motor-okuyuculari.md); filmin kamerası [ADR 0096](../../docs/adr/0096-sema-3-film-kamerasi.md), `focus@1`'in kameranın görüşüyle itişi [ADR 0097](../../docs/adr/0097-focus-1-kameranin-kisayolu.md).

## Yapı

| Modül | İş |
|---|---|
| `lib` | `evaluate`, `evaluate_at` (kareden `Offset` kadar uzakta bir an), `Scene` (`clips` ve filmin greni `grain` dahil), `Grain`, `Layer` (`blur`, `mask`), `Transform` (`rotate` dahil), `Mask`, `Clip`, `Content` (`Shader`, `Drawing` dahil), `Run`, `Glide`, `Parting`, `Paint`, `Part`, `ShaderValue`, `TypeSpec`, `Align`; çizim sırası; sırayla: bağlar, katmanlar, ayar katmanları, filmin kamerası |
| `clock` | `Clock`: çözümün bir anda okunuşu; `Offset { num, den }` anı `den` kat ince ızgarada okur (çapalar, anahtar kareler ve hız ölçeklenir); tekrarlanan yuvanın anları (`frame_of_ticks`) |
| `channel` | Kanalların bileşimi (`Effects`) ve yazıcısı (`Writer`): bir anlam yalnızca yuvasının bildirdiği özelliğe, bildirilen kanalda yazar (ADR 0084) |
| `motion` | Hareket ilerlemesi (`Timed`), tekrarlanan yuvanın tekrarları (`occurrence`), yay kuyruğu |
| `primitive` | Konumun tek okuma noktası `placed` (uzamsal çözüm, ADR 0088); veri primitiflerinin anlamı: dinlenme hali, sonra her hareket kanallarından (`solid@1`, `mark@1`, `text@1`, `text@2`, `word_swap@1`, `iris@1`, `focus@1`, `cursor@1`; `grain_gradient@1` `code`'da) |
| `text` | Metin hareketleri (ADR 0085): T70'in takvimi (`schedule`, `Reveal`), T05'in oturması (`settle`), T69 (`momentum_out`, `momentum_in`), T17 ve T01'in kenar maskesi, `word_swap@1`'in kelimesi ve kesmesi (`swap`, `peak`) |
| `links` | Başka katmanı değiştiren katmanlar (katmanlar çözülmeden önce): kelime takasının zemin paleti, işaretin itişiyle cümlenin aralığı |
| `adjust` | Önceki katmanlara etki eden katmanlar (katmanlar çözüldükten sonra): `iris@1`'in kırpması, `focus@1`'in itişi (kameranın `View`'u) |
| `camera` | Filmin kamerası (şema 3): anahtar karelerden çerçeveleme (`x`, `y`, `zoom`), kesmede kıstırma, derinliğe göre görüş (`View`, iğne delikli paralaks), son adım olarak bütün katmanlara ve kırpmalara; `cuts` (telemetrinin kesmeleri) |
| `cursor` | `cursor@1`: okun çizimi, etiketi, hareketi ve basışı |
| `code` | Kodlu primitifler: girdiyi kurar, `atelier-code`'da çalıştırır; `Content::Vector` ya da `Content::Nothing` (ADR 0046); yalnızca shader'dan oluşan primitif `Content::Shader` (değerler ad sırasıyla, kare tohumu, saniye; ADR 0071); `grain_gradient@1`'i `@2`'nin shader'ıyla çizer, greni P6'nın biriminden (8 bit luma, sınırlı aralık) @2'ninkine çevirerek (× 3,8 / 0,9084; ADR 0086) |
| `keyframe` | Elle anahtar kareler; değerlendirmenin çekirdeği (`Key`, `at`) kameranınkilerle ortak |
| `error` | Kodlu hatalar |

Kim okur: `atelier-render` (render grafiği), `atelier-perception` (render'sız telemetri, A3.2).

## Kurallar

- **Eğri yeniden yazılmaz.** İlerleme `atelier_solver::Curve::at`'ten, kareler çözümden gelir.
- **Kısmi kare yok.** Anlamı yazılmamış primitif, kanal ya da sağlanmamış varlık kodlu hatadır, sessizce atlanmaz.
- **Kodlu primitifin anlamı kendi kodudur.** Yuva ilerlemesi burada hesaplanır ama kanal anlamı uygulanmaz; değerleri mantık verir. Ret `code_rejected`'tır, mesajı `atelier-code`'un kodunu taşır.
- **Primitif anlamı bu crate'te Rust kodudur** (`"behavior": "data"`). Yeni bir veri primitifinin anlamı `primitive`'e (metin hareketleri `text`'e) yazılır ve ADR'ye bağlanır. Taslakların anlamı A3.3'te kesinleşti (ADR 0086).
- **Her hareket kanaldan geçer** (ADR 0084). Bir anlam değerini `Writer` ile, yuvasının (ya da enum sembolünün) bildirdiği özelliğe yazar; özellik bildirilmemişse ya da kanalı başkaysa kodlu hata. Glif başına yazan anlam (metnin koşuları) önce `declares` ile sorar. Azaltılmış hareket (A3.5) bu kanalları okur: kanalı atlayan bir yazım onu kör eder.
- **Konum tek noktadan okunur** (ADR 0088, 0095). Bir katmanın `x`/`y`'sini okuyan her yer `primitive::placed`'den geçer: uzamsal kısıt konumu adlandırıyorsa çözümün kesin değeri, yoksa yazılı parametre; anahtar kare ondan önce gelir, hareketin `translate`'i üstüne eklenir. Yeni bir konum okuyucusu (3.3c'nin kamerası dahil) parametreyi doğrudan okumaz.
- **Filmin greni sahnenin bir alanıdır** (`Scene::grain`, ADR 0095): σ P6'nın biriminden (`sigma_milli / 1000` luma kodu) kanal başına koda `luma_per_grain_code` ile çevrilir, karenin tohumu `frame_seed`'den. `Layers` onu taşımaz: telemetri greni görmez.
- **Yerleşim render'ındır.** Konumu dizilmiş satıra bağlı bir hareket (T70'in süzülmesi `Glide`, T15'in aralığı `Parting`, T17 ve T01'in kenar maskesi `Mask::Edges`) sahneye niyetini yazar; mesafeyi renderer çıkarır.
- **Filmin kamerası son adımdır** (ADR 0096): bağlardan, katmanlardan ve ayar katmanlarından sonra, `resolve_all`'da. Yerleşimi, bulanıklığı (dünyada), maskeyi, `Parting`'i ve kırpmaların maskesini taşır; dolgunun yalnızca maskesini. Dinlenen kamera (bakış tuvalin ortası, `zoom` 1) hiçbir şeye dokunmaz: kare kamerasız belgeninkiyle bit bit aynı. Kesme karesinin, kesmeden önceki anı kesmeye kıstırılır (`Clock::film_frame`): obtüratör kesmeyi bulandırmaz.
- **Başka katmana etki iki yerden olur:** katmanlar çözülmeden önce `links` (bir katmanın değerini değiştirir), çözüldükten sonra `adjust` (ebeveynindeki önceki katmanlara etki eden ayar katmanları). Yeni bir bağ bu ikisinden birine yazılır.
- **Ölçülmüş sabitler kaynağıyla yazılır.** T70 ve T69'un sayıları 0007'nin, T05, T06, T14, T17 ve T01'inkiler 0001'in ölçümünden; her sabitin yorumunda kaynağı ve medyan/aralığı.
- **Çizim sırası** derinlik önceliklidir, kardeşler `order`'ın bayt sırasıyla, sonraki kardeş üstte (ADR 0030). Şartnamede değildir.
- **Anlar ince ızgaradadır** (ADR 0070). `evaluate_at` eğriyi yeniden yazmaz: çapaların karesini, kareyi ve hızı `den` ile çarpar; eğriler aynı oranları görür. `Offset::ZERO`'da sahne `evaluate`'inkidir, bit bit (test). Görünürlük karenin kendisinindir. Değerlendiriciye yeni bir zaman okuması eklersen `Clock`'tan geçir.
- **Değerler `f64`; sıra ve kareler tam sayı.** Sırasız koleksiyon kullanma.
- **Metin burada dizilmez.** `text@1` sözcüklere, filmin diline, `type` token'ına (fontun hash'iyle) ve çapaya çözülür. Şekillendirme, fontun baytlarının olduğu yerde, `atelier-render`'da `atelier-text` ile yapılır.

## Testler

- `tests/eval/`: görünürlük, çizim sırası, hareketler (doğrusal, bezier, çıkış, yay kuyruğu), anahtar kareler, kareler arası anlar (`instants`), shader katmanı (`shader`), her kodlu hata. Belgeler `common`'daki küçük filmle kurulur.
- `tests/eval/space.rs`: şema 2'nin konumu: `align` yerleştirir, `gap` iter; 1366 px'te 68,3 px kesin; T69'un çıkışı çözülen konumun üstüne, literal ikiziyle her karede aynı sahne; köprünün kaynağı ve irisin merkezi çözülen konum.
- `tests/eval/camera.rs`: dinlenen kamera kamerasız belgeyle bit bit aynı; pan ve yakınlaşmada uzak düzlem daha az; kesme tek karede, kesme karesinin anları kesmeden sonrasını görür, değeri koruyan anahtar kesme değil; shader zemini görüşle yerleşir, greni kameralı filmde reddedilir; `focus@1`'in itişinin sonu kameranın görüşüyle bit bit aynı; tutamaçlar kamerayla ölçeklenir (12 → 8,1 px).
- `tests/eval/primitives.rs`: A3.3'ün anlamları 1920 × 1080, 60 fps bir filmde: T70'in yazımı ve süzülmesi, T05'in oturması, T69'un çıkışı, T17 ve T01'in maskesi, kelime takası ve zemini, irisin kırpması ve kapalı kalışı, işaretin örtmesi ve itişi, `grain_gradient@1`'in halefiyle çizilişi.
- `text`'in birim testleri: takvimin ölçülmüş ritmi, tek kelime, sıkıştırma.
