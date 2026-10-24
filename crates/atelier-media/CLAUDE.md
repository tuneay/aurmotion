# atelier-media

Render edilmiş karelerden video dosyası (A2.3). Bağlayıcı tanım [`docs/render-mimarisi.md`](../../docs/render-mimarisi.md) §3, §10, §12. Kararlar: [ADR 0040](../../docs/adr/0040-video-kodlama-ffmpeg-sureci.md) (FFmpeg süreci, codec'ler, ayarlar, belirlenimcilik, çözücüler, lisans ve patent), [ADR 0041](../../docs/adr/0041-video-renk-hatti.md) (renk hattı, etiketler, marka rengi eşikleri).

## Yapı

| Modül | İş |
|---|---|
| `ycbcr` | 16 bit sRGB kodları → BT.709 Y'CbCr, sınırlı aralık; 4:2:0 8 bit ya da 4:2:2 10 bit; kroma `[1 2 1]/4` (× `[1 1]/2`); tamsayı, tek yuvarlama |
| `encode` | `Ffmpeg` (program ve sürüm), `Encoder` (FFmpeg süreci, düzlemler `pipe:0`'dan), `Codec`, `VideoFormat`, `VideoRecord`, etiketler (`TAGS`) |
| `lib` | `MediaError`, `MediaCode` |

Akış: `Encoder::start` → her kare için `push(frame.rgb16())` → `finish` kaydı döner. Uçtan uca çağrı `atelier_engine::render_video`'dur: bir kez çözer, her kareyi değerlendirir, render eder ve kodlar; kaydı (`VideoRendered`) render kaydıyla birlikte döner. Film aralığı `atelier_engine::film_frames`.

## Kurallar

- **Renk bilimi bizde, FFmpeg yalnızca sıkıştırır ve kapsayıcıya yazar.** Dönüşümü swscale'e bırakma. Girişin ve çıkışın piksel biçimi aynı kalmalı; aksi halde FFmpeg araya sessizce ölçekleyici koyar. `tokens_decode_to_their_own_codes` çözülen örneklerin bizim düzlemlerimizle aynı olduğunu sınar.
- **Kayan nokta yok.** `ycbcr` tamsayıdır; BT.709 katsayıları on binde birlik kesirlerdir. Kareye `powf` ya da float matris koyma.
- **Her ayar açık.** FFmpeg'in ya da kodlayıcının varsayılanına bırakılan ayar yok; bütün argümanlar kayda girer. Yeni bir ayar `arguments`'a, gerekçesi ADR 0040'a yazılır.
- **x264'ün iş parçacığı sayısı sabit** (`X264_THREADS`). Baytlar ona bağlıdır; varsayılanı makinenin çekirdeğine bağlıdır.
- **Etiketler 1-13-1, sınırlı aralık, H.264'te kroma `left`.** Hem girişte (ham karelerin anlamı) hem çıkışta (akış ve `colr`) verilir. Aktarımı `bt709` yapma: Mac'te renkler açılır (ADR 0041'in ölçümü).
- **Dither yok** (A3.1). Kayıt `dither: none (A3.1)` der; dither gelince bu alan ve 8 bit ölçümleri değişir.
- **Ses yok.** Video sessizdir; multipleks A5'in işidir.
- **Apple'ın kimliğini taşıma:** ProRes satıcı alanını `apl0` yapma.
- **Çift boyut:** 4:2:0 çift genişlik ve yükseklik, 4:2:2 çift genişlik ister; tek boyut `MediaCode::Size` ile reddedilir.

## Testler

- **Birim:** BT.709 seviyeleri; tamsayı kodların f64 referansına ±0,5 uzaklığı; kromanın yeri ve süzgeci; reddedilen boyutlar; düzlem baytları; argümanlar (her ayar yazılı, anahtar kare 2 sn).
- **`tests/video/`:** sentetik kareler (dört token bandı, kayan beyaz çubuk), GPU yok.
  - `ffmpeg`: libavcodec ile `-xerror` çözme, kare sayısı, profil, etiketler (akışta ve karede), marka rengi (çözülen örnekler bizim düzlemlerimiz; ΔE2000 eşikleri), iki kodlamada aynı bayt, kayıt, kodlu hatalar. Ölçüm `target/tmp/brand-color.txt`.
  - `color`: CIEDE2000 (Sharma'nın test çiftleri) ve 8 bit sınırı; tam küp bir kez release'te ölçüldü (1,5532), test her 5. kodu tarar (`target/tmp/eight-bit-bound.txt`).
  - `avfoundation` (yalnızca macOS): `avfoundation.swift`'i `swiftc` ile derler; Apple'ın çözücüsü bütün kareleri çözer, etiketleri okur, bantları renk yönetimli sRGB'de gösterir. macOS 27'de eskiyen `AVAssetReader` çağrıları bilerek kullanılıyor: CI'ın macOS 15 koşucusunda yenileri yok.
- **Uçtan uca:** `crates/atelier-engine/tests/frames/video.rs`, GPU'lu: `first-frame.json` filminin tamamı iki codec'e, libavcodec çözer; aynı belge iki kez aynı H.264 baytlarını verir.
- **Araç yoksa test başarısız olur**, atlanmaz: `ffmpeg`, `ffprobe`, macOS'ta `swiftc`. CI: Linux'ta apt, macOS işinde brew (`scripts/check.sh media`).
- **Komut satırı:** `atelier-render-worker <belge.json> <ilk..son | film> <çıktı.mp4 | çıktı.mov> [varlık…]`; kaydı `<çıktı>.render.json`.
