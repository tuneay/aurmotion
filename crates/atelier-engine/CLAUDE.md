# atelier-engine

Motorun API'si: belge, çözücü, değerlendirici, renderer ve kodlayıcı tek çağrıda; hash raporu ve kalite kapıları (A2.4). Bağlayıcı tanım [`docs/render-mimarisi.md`](../../docs/render-mimarisi.md) §12, [`spec/05`](../../spec/05-hash-ve-surumleme.md) §2. Kararlar: [ADR 0050](../../docs/adr/0050-kare-hashi-ve-hash-raporu.md) (kare hash'i, hash raporu), [ADR 0055](../../docs/adr/0055-cpu-referansi-ve-kenar-dogrulugu.md) (CPU referansı, kenar doğruluğu), [ADR 0056](../../docs/adr/0056-altin-kareler.md) (altın kareler), [ADR 0057](../../docs/adr/0057-kalite-kapilari-ilk-set.md) (kapıların ilk seti), [ADR 0069](../../docs/adr/0069-dither-ve-super-ornekleme.md) (dither, süper örnekleme), [ADR 0070](../../docs/adr/0070-hareket-bulanikligi.md) (hareket bulanıklığı), [ADR 0071](../../docs/adr/0071-shader-dugumu-abi.md) (shader düğümü).

## Yapı

| Modül | İş |
|---|---|
| `lib` | `render_frame` (ve obtüratörle `render_frame_with`), `render_still`, `hash_report`, `render_video`, `film_frames`; hepsi tek döngüden: bir kez çöz, her kareyi açığa çıkar (`exposure`), render et, hash'le |
| `exposure` | `frame_graph`: karenin grafiği; hareket eden katmanlar (yarım kare önce ya da sonra yeri ya da çizimi farklı) süper örneklenir; obtüratör açıksa (`Shutter`) hareket eden katmanın anları (`instants`, `STEP_PX` 1 px, `MAX_INSTANTS` 32). Obtüratör belge taşıyana kadar kapalı |
| `apply` | Kabul hattının kablolaması: `hooks` (yayımlanmış sözleşmeler ve çözücü), `birth` (bir kaydı boş duruma uygular, sonucu `Value` olarak verir). `bin/atelier-doc-apply` bunu stdin ve stdout'a bağlar ([ADR 0059](../../docs/adr/0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md)) |
| `report` | `HashReport`: belgenin durum hash'i, aralık, her karenin hash'i, render kaydı; `changed` iki raporun farkı |
| `reference` | CPU referans render'ı: aynı render grafiği, kendi analitik kapsamamız, f64. Ölçüttür, kapı değil |
| `gate` | Kapılar ve raporları (`Line`, `Gates`). `final_video` final videonun kapılarını koşar; `edge_line`, `flicker_line` motorun kapıları |
| `gate::edge` | Kare ile referans arasındaki hata, doğrusal ışıkta ve sRGB kodlarında |
| `gate::flicker` | Satır ışığı kareden kareye (`RowLight`) |
| `gate::flash` | WCAG 2.3.1, genel ve kırmızı flaş (`Flashes`) |
| `gate::banding` | Render edilmiş karede gradyan koşuları, çözülen karede bantlar |
| `gate::frames` | Düz ya da siyah kare (`Shown`), çözülen kareler (`DecodedFrames`), tempo (`cadence_break`) |
| `gate::brand` | Belgenin renk token'ları düz kartlarda, PNG kodları ve videonun renkleri |

## Kurallar

- **Geçemeyen kapı bir satırdır, hata değil.** Çalışıp geçemeyen kapı raporda bir satırdır; çalışamayan aşama (render, FFmpeg) bir `EngineError`'dır. Satır ölçüleni, eşiği ve sonucu taşır.
- **Her eşik kaynağıyla.** Sabit `gate`'te, belgesi ADR'de: standart (WCAG), öneri (8 bit kapsamanın sınırı) ya da ev kuralı (bant platosu). Bir eşiği testi geçirmek için gevşetme.
- **Referans kareye dokunmaz.** `powf` serbesttir çünkü referans yalnızca karşılaştırılır. Referansa bir hızlandırma eklersen yakınsama testini (`256` ile `1024` alt satır) koru.
- **Altın kareler bilinçli yenilenir.** `ATELIER_BLESS=1 cargo test -p atelier-engine --test frames golden_frames` yalnızca bu arka ucun satırlarını yeniden yazar; nedeni commit'e yazılır. Arka uç başına anahtar: arka uç ve adaptör.
- **Kenar ve titreme kapısı cırcırdır** (ADR 0060, ADR 0063). Testler ölçümün doğruluğunu (referans yakınsar, kusursuz 8 bit kapsama geçer) ve render'ın bugünkü düzeyini sınar: yedi altın kare, kayan kareler, örtüşen kareler ve `burst@1`'in üç karesi kenar kapısını geçer, kayan metin titreme kapısını geçer. Birleşimin ızgarası ölçülür (`glyph-union.txt`): hiçbir köşe kendi ızgarasının sınırını aşmaz. Test gevşemez, sıkılaşır.
- **Referans kaynağı rasterleştirir.** `reference` vektör düğümünün `fills`'ini (eğriler) alır, `drawn`'ı değil; düzleştirme ve birleşim böylece kapının ölçtüğü şeyin içinde kalır.
- **CRF nöbeti H.264 içindir** (ADR 0064). `encoded_edges_are_measured_against_the_reference` H.264'ün kenar piksellerindeki ortalama luma hatasının bir 8 bit kodun altında kalmasını ister ve rasterleştiricininkini yazar; ProRes 422 HQ'nun satırı ölçülür ve yazılır, teslim formatı kurucu kararı. Taramanın düzeneği `examples/crf_sweep`.
- **Kare grafiği `exposure::frame_graph`'tır.** Ürünün her yolu (kare, video, kapılar) ve altın kareler oradan geçer; `compile`'ı doğrudan çağıran bir test hareket eden katmanın süper örneklemesini görmez.
- **CRF nöbeti kodlayıcıya giden düzlemlere karşı ölçer:** H.264'te bunlar dither'lıdır (ADR 0069). Yuvarlanmış düzlemlere karşı fark rapora yazılır.
- **Test profilinde optimize.** Kök `Cargo.toml` `atelier-engine`, `atelier-render` ve `blake3`'ü debug'da da optimize derler; ilk filmin kapıları 115 sn yerine 18 sn.

## Testler

`tests/sdk/` (GPU'suz): `packages/sdk/examples/out/` altındaki commit'li batch'ler kabul hattından geçer; 01, 02, 03 ve 05 `atelier-doc`'un altın baytlarını bit bit verir, 04'ün sonucu commit'li redle bayt bayt aynıdır (ADR 0059). Bayatsa yenileme komutları `packages/sdk/CLAUDE.md`'de.

`tests/frames/` (GPU'lu; adaptör yoksa başarısız olur, ADR 0033):
- `gates`: ilk film iki codec'te bütün final kapılarından geçer (rapor `target/tmp/gated-film-*.gates.json`); sentetik koyu rampa dither'la 8 bit H.264'te ve ProRes'te bantlaşmaz, dithersiz kontrol bantlaşır (`target/tmp/banding.txt`); iki açık çubuğun kestiği beş rampa (koyu 3 ve 60 kare, çubuklar kaydırılmış, gri, mavi) 8 bit H.264'te bantlaşmaz, kodlayıcının eski ayarıyla kontrol bantlaşır (ADR 0078; `target/tmp/barred-banding.txt`).
- `blur`: obtüratör kapalıyken ya da durağan karede bitler aynı; 180°'de kayan kenarın rampası `v/2` px, kenar kapısından geçer, üç render aynı (`target/tmp/motion-blur.txt`).
- `shader`: `grain_gradient@2` uçtan uca (`grain-frame.json`): palet köşegende, iki bağımsız render aynı, gren her kare yeni ve kapalıyken kareler aynı, gren σ'sı her ışıkta `grain` kod, gren açık ve kapalı H.264'te bant yok (`target/tmp/shader-grain.txt`); görünüm metrikleri render'ı P6 gibi okur: σ = 0,909 `grain` sınırlı aralık luma kodu, grensiz gradyan plastik (ADR 0083, `target/tmp/look-grain.txt`).
- `primitives`: A3.3'ün teknikleri (`primitives-film.json`, sahne başına bir teknik, Fraunces ve `sparkle.svg`): belge kabul ediliyor; her tekniğin düğümleri (koşular, maske, grup, bulanıklık, imlecin dört mürekkebi); her kare üç render'da bit bit aynı; döndürülmüş katmanlar kenar kapısını geçer; gren P6'nın biriminde ölçülür, `grain_gradient@1`'in 500‰'i 1,9 luma kodu, T04'ün zemini 0,77 (`target/tmp/a3.3-grain.txt`) (ADR 0084–0086). On iki karesi altın sette.
- `telemetry` (GPU'suz): telemetrinin sınırları render grafiğinin çizdiği geometriyle aynı: işaret, metin, kodlu primitifin ışınları (ADR 0081, `target/tmp/telemetry-bounds.txt`).
- `golden`: altın kare hash'leri (`golden.txt`, A3.3'ün on iki karesi dahil); kenar doğruluğu (`target/tmp/edge-accuracy.txt`; shader zemini iki yandan da çıkarılır, ADR 0071); kılcal titreme (`target/tmp/hairline-flicker.txt`) ve T70'in süzülen satırınınki (`target/tmp/glide-flicker.txt`); kodlanmış kenarlar ve CRF nöbeti (`target/tmp/encoded-edges.txt`); kayan kareler, dikey kenarların her alt piksel konumunda doğruluğu (`slide-frame.json`, `target/tmp/sliding-squares.txt`); örtüşen alt yolların birleşimi (ADR 0063; `target/tmp/glyph-union.txt`); kodlu primitifin yolları (`target/tmp/burst-edges.txt`). `polygon.svg` düz kenarlı kontrol şeklidir.
- `examples/flatten_gate`: A2.5'in ölçüm düzeneği (`crates/atelier-render/CLAUDE.md`); `examples/crf_sweep`: CRF nöbetinin taraması, H.264 CRF 6–14 ve iki ProRes profili (ADR 0064); `examples/dither_sweep`: dither'ın sekiz biçimi, rampalar, marka kafesi, filmler, ProRes (ADR 0069); `x264=<ayarlar>` kipi ürünün dither'ıyla kodlayıcı ayarlarını tarar: beş çubuklu rampa, düz rampalar, marka kafesi, ilk film, metin ve gren filmlerinin bit hızı, CRF nöbeti (ADR 0078); `examples/supersample_sweep`: süper örneklemenin çarpanı ve süzgeci (ADR 0069); `examples/leak_probe`: Vello'nun kapsaması örnek örnek, aynı kirişlerin referansına karşı; ince parçaya dönüşen kiriş sınıfları; tek çokgen ve tek karonun CPU taklidi (ADR 0077); `examples/primitive_strips`: A3.3'ün kanıtı, teknik başına emsal klibinin dört anı motorun dört karesinin üstünde (`target/tmp/a3.3/<kod>.png`; videolar depo dışında, ana kopyanın `references/`'ı ya da `ATELIER_REFERENCES`) ve her tekniğin karesinin 720p, 1080p ve 4K süresi (`times.txt`).
- `report`: kare hash'i PNG'nin örnekleridir (FFmpeg çözer); bir düzenleme yalnızca kapsamındaki kareleri değiştirir.
- `graph`, `render`, `text`, `video`: A2.1–A2.3 (`crates/atelier-render/CLAUDE.md`, `crates/atelier-media/CLAUDE.md`).
