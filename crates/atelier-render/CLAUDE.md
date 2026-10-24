# atelier-render

Render grafiği, 2D vektör soyutlaması ve doğrusal float wgpu kompozitörü (A2.1). Bağlayıcı tanım [`docs/render-mimarisi.md`](../../docs/render-mimarisi.md). Kararlar: [ADR 0004](../../docs/adr/0004-vello-ve-renderer-soyutlamasi.md), [ADR 0031](../../docs/adr/0031-render-grafigi-ve-dogrusal-kompozitor.md), [ADR 0032](../../docs/adr/0032-png-cikti-ve-render-kaydi.md), [ADR 0033](../../docs/adr/0033-ci-gpu-testleri-yazilimsal-vulkan.md), kare hash'i [ADR 0050](../../docs/adr/0050-kare-hashi-ve-hash-raporu.md); metin [ADR 0036](../../docs/adr/0036-metin-sekillendirme-ve-text-1.md), [ADR 0037](../../docs/adr/0037-gama-dogru-kapsama-ve-kilcal-cizgi.md).

## Yapı

| Modül | İş |
|---|---|
| `graph` | Çözülmüş sahne (`atelier_eval::Scene`) → `RenderGraph`; düğüm kimlikleri ve önbellek anahtarları; `Assets` (hash'le adreslenen varlık baytları); metin katmanı `atelier-text` ile glif dolgularına; vektör düğümü kaynağı (`fills`, eğriler) ve çizileni (`drawn`, düzleşmiş ve birleşmiş) birlikte taşır; kullanılan fontlar (`FontUse`) |
| `vector` | Kendi yol tipimiz, `VectorBackend` trait'i, SVG silueti (`Shape::from_svg`) |
| `flatten` | Eğriler CPU'da kirişlere düzleşir (`TOLERANCE` 0,001 px, ADR 0060); yalnızca IEEE-kesin işlemler; `line_count` arka ucun tampon kontrolü için |
| `overlap` | `united`: bir yolun kirişlerinin birleşimi `i_overlay` ile, yolun kendi dolgu kuralında (ADR 0063); çıktı örtüşmesiz, delikler ters sarımlı, yalnızca çizgi; `UNION` kayıt dizgesi, `I_OVERLAY_VERSION`, `GRID_BITS` |
| `vello_backend` | `Vello`: trait'in uygulaması, yalnızca kapsama; düzleşmiş yolları verir, `VELLO_CAPACITY`'yi aşan düğümü adıyla reddeder; `with_flattening(None)` Vello'nun kendi düzleştirmesi, yalnızca ölçüm için |
| `compositor` | wgpu hesaplama geçişleri: source-over ve çıktı dönüşümü; geri okuma |
| `composite.wgsl`, `encode.wgsl` | Gölgelendiriciler |
| `color` | sRGB kod değeri → doğrusal f32 tablosu |
| `gpu` | Başsız cihaz; yalnızca Metal, Vulkan, DX12 |
| `frame_hash` | `Frame::hash` (`spec/05` §2), `FrameHash`, `FRAME_HASH_CONTEXT`; `os_build` (Metal'in sürücüsü işletim sistemidir) |
| `lib` | `Renderer`, `Frame` (16 bit niceleme, PNG), `RenderRecord`, hata kodları |

Akış: `atelier_eval::evaluate` → `compile` → `Renderer::render` → `Frame::png`; kayıt `Renderer::record(&graph)`. Uçtan uca çağrı `atelier_engine::render_frame`'dir; kareyi kaydıyla döner.

## Kurallar

- **Vello yalnızca kapsama çizer.** Beyaz şekil, saydam zemin; alfa kenar kapsamasıdır. Renk, opaklık ve karıştırma kompozitörde, f32'de ve doğrusal ışıkta yapılır. Vello'ya renk ya da kompozit görevi verme; 8 bitliği karıştırmaya taşınır.
- **Vello yalnızca çizgi görür** (ADR 0060). Eğriler `flatten` ile CPU'da, f64'te, 0,001 px içinde kirişlere düzleşir; Vello'nun kendi düzleştirmesi (sabit çeyrek piksel) kapıyı geçmiyordu. Toleransı değiştirmek altın kareleri değiştirir ve ADR ister. Düzleştirmede `hypot`, `powf` ya da başka libm çağrısı yok: kirişler her platformda aynı bit.
- **Tampon sınırı sessiz kalmaz.** Vello bir render'da en çok `VELLO_CAPACITY` (2²¹) çizgi ve karo parçası tutar; aşınca sahneyi boş çizer. Arka uç çizgi sayısını ve karo geçişlerini önceden sayar, aşan düğümü `BackendError` ile reddeder. Bir test sabiti Vello'nunkiyle karşılaştırır.
- **Trait'te Vello tipi yok.** `VectorBackend` kendi yol tipimizi alır, `wgpu::Texture` döner. Skia (Graphite) yedeği aynı yere oturabilmeli (A2.5).
- **CPU'da kareye platforma bağlı kayan nokta dokunmaz.** sRGB çözme bir tablodur; kodlama eğrisi GPU'dadır; niceleme yalnızca IEEE-kesin işlemlerle yapılır. `powf`, `exp` ya da `sin`'i kare yoluna koyma.
- **Kompozitörde her piksel bağımsızdır.** Atomik yok, gruplar arası indirgeme yok. Sonuç yalnızca girdilere ve arka uca bağlı kalmalı.
- **Yalnızca karenin gerektirdiği düğümler.** Yer tutucu düğüm yazma; yeni bir düğüm türü kendi adımında gelir. Opaklığı 0 olan katman düğüm üretmez.
- **Düğüm kimliği değerleri değil, katmanı ve işi adlandırır** (`<katman>/vector`). Değişen her değer önbellek anahtarına girer. Yeni bir alan anahtara eklenmezse önbellek bayat kare verir; `keys_hold_while_nothing_changes_and_move_when_a_value_does` bunu sınar.
- **Desteklenmeyen girdi adıyla reddedilir, sessizce düşürülmez:** SVG'de çizgi, maske, kırpma, filtre, opaklık; bilinmeyen varlık; dizilemeyen metin (`RenderCode::Text`, mesajında `atelier-text`'in kodu).
- **Metin, şekil gibi kapsamadır.** Glif konturları bir vektör düğümüne dolgu olur; renk kompozitörde. Kapsamaya gama, kontrast ya da kalınlaştırma eklenmez (ADR 0037).
- **Render kaydı karenin fontlarını taşır:** her dosyanın BLAKE3'ü ve eksen değerleri, şekillendiricinin sürümü. Kodlu katmanların değerlerini veren JS motoru da `code` alanındadır (ADR 0045). İşletim sisteminin derlemesi de kayıttadır (`os_build`): Metal sürücü sürümü vermez.
- **Kodlu primitifin yolları** (`Content::Vector`, ADR 0046) şekil gibi bir vektör düğümüdür; renk kompozitörde.
- **Kare hash'i kodlardandır** (`Frame::rgb16`), doğrusal ya da kodlanmış f32 tampondan değil: boyut, sonra kodlar, küçük uçlu. Girdiyi değiştiren her değişiklik yeni bir bağlam dizgesidir (`v2`) ve ADR ister.
- **Vello'nun `fine` gölgelendiricisi iki yerde yamalı** (`vendor/vello_shaders`, `fill_path`): kapsama alanı sabit noktada toplanır, karodaki parça sırası sonucu değiştirmez (ADR 0039); bir parçanın pikseldeki alanı parçalı ortalama olarak hesaplanır, dikey kenarda f32 kareler farkı 10⁻⁶'ya bölünmez (ADR 0060). Vello yükseltmesi ikisini de yeniden uygular; `a_full_sheet_of_text_is_bit_identical_across_five_renders` ilkinin, `axis_aligned_edges_hold_at_every_subpixel_offset` ikincisinin düştüğünü yakalar.
- **Her yol rasterleştiriciye birleşmiş gider** (ADR 0061, ADR 0063). Vello alt yolların işaretli alanını piksel başına toplar: aynı yönde sarılmış iki kontur bir pikseli birlikte kısmen örtüyorsa örtüşme iki kez sayılır, kendisiyle kesişen tek kontur da öyle. Grafik her yolun kirişlerini `i_overlay` ile birleştirir (`overlap::united`); fontun örtüşme bayrağını okumaz (Fraunces 698 glifinin hepsinde `false` der), sezgisel aday ölçütü yok. Metinde birleşim ayrı glif başına, glifin kendi orijininde yapılır ve ötelemeyle taşınır; bir katmanın glifleri tek yoldur (ayrı dolgular source-over ile birleşirdi, `a + b − ab`). Kodlu primitifin ve SVG şeklinin sıfır olmayan yolları da tek yola birleşir; çift-tek yollar ayrı kalır. Yeni bir içerik türü de `overlap_free`'den geçer.
- **Vektör düğümünün iki geometrisi var:** `fills` kaynak (eğriler, glifin kendi konturları): referans bunu rasterleştirir, önbellek anahtarı bunu hash'ler. `drawn` arka ucun çizdiği: düzleşmiş ve birleşmiş. Referansa `drawn`'ı verme; kenar kapısı o zaman düzleştirmeyi ve birleşimi ölçemez.
- **Sürümler iki yerde:** `VELLO_VERSION`, `WGPU_VERSION`, `I_OVERLAY_VERSION` ve kök `Cargo.toml`. Bir test ikisini karşılaştırır; yükseltme ikisini birlikte değiştirir ve determinizm kaydını yeniler. `i_overlay` yükseltmesi birleşimin çıktısını değiştirebilir: altın kareler yeniden ölçülür.

## Testler

- **Birim:** renk tablosu formüle karşı; SVG silueti ve retleri; niceleme; sürüm sabitleri; kare hash'inin girdisi; işletim sistemi derlemesi; birleşim (ayrık ve ters sarımlı konturlar olduğu gibi, örtüşen kareler tek dış çizgi, kendisiyle kesişen kontur, eğriler kirişlere).
- **Uçtan uca**, `crates/atelier-engine/tests/frames/` (motorun kapıları ve altın kareleri için `crates/atelier-engine/CLAUDE.md`):
  - Belge `first-frame.json` ve varlık `sparkle.svg`. Varlığı değiştirirsen belgedeki hash'i de değiştir; test ikisini karşılaştırır.
  - `graph`: GPU'suz. Yalnızca gereken düğümler, kararlı anahtarlar, işaretin yeri.
  - `render`: GPU'lu. Üç bağımsız render'ın bit eşitliği; piksellerin anlamı (doğrusal ışıkta source-over); token renginin 16 bit koda dönüşü; PNG başlığı. Son kare ve kayıt `target/tmp/`'ye yazılır.
  - `text`: belge `text-frame.json`, font Fraunces (depo dışında; belgedeki hash dosyanın BLAKE3'ü, test karşılaştırır). Grafik, üç render'ın bit eşitliği, glif başına alt piksel kayma, iki kutupta ışığın korunması (gama ölçümü `target/tmp/text-frame.gamma.txt`).
- **GPU testleri atlanmaz.** Adaptör yoksa başarısız olur. CI lavapipe kullanır (ADR 0033).
- **Komut satırı:** `cargo run -p atelier-render-worker -- <belge.json> <kare> <çıktı.png> [varlık…]`, kaydı `<çıktı.png>.render.json` olarak yazar. Aralık (`0..60`) ya da `film` video yazar; ayrıntı `crates/atelier-media/CLAUDE.md`.
- **Ölçüm düzeneği:** `cargo run --release -p atelier-engine --example flatten_gate -- [cpu=<px>] [count] [4k]` altın seti bir düzleştirme seçeneğiyle ölçer: kenar hatası, üç render'ın eşitliği, grafiğin derlenme süresi (şekillendirme ve birleşim) ile render süresi, Vello'nun çizgi ve parça sayaçları (`count`, `--features vello/debug_layers` ile). ADR 0060'ın ve 0063'ün tabloları buradan.
