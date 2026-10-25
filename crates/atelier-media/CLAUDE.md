# atelier-media

Render edilmiş karelerden video dosyası (A2.3). Bağlayıcı tanım [`docs/render-mimarisi.md`](../../docs/render-mimarisi.md) §3, §10, §12. Kararlar: [ADR 0040](../../docs/adr/0040-video-kodlama-ffmpeg-sureci.md) (FFmpeg süreci, codec'ler, ayarlar, belirlenimcilik, çözücüler, lisans ve patent), [ADR 0041](../../docs/adr/0041-video-renk-hatti.md) (renk hattı, etiketler, marka rengi eşikleri), [ADR 0057](../../docs/adr/0057-kalite-kapilari-ilk-set.md) (kalite kapılarının çözme ve ölçüm yardımcıları), [ADR 0069](../../docs/adr/0069-dither-ve-super-ornekleme.md) (8 bit dither).

## Yapı

| Modül | İş |
|---|---|
| `ycbcr` | 16 bit sRGB kodları → BT.709 Y'CbCr, sınırlı aralık; 4:2:0 8 bit ya da 4:2:2 10 bit; kroma `[1 2 1]/4` (× `[1 1]/2`); tamsayı, tek yuvarlama; `ycbcr_with` yuvarlamayı örnek başına bir eşikle yapar |
| `dither` | 8 bit dither (ADR 0069): 64×64 mavi gürültü sıra matrisi, tamsayı void-and-cluster (binom çekirdek) ile üretilir, dosyası yok; `Dither`: durağan, üç kod geniş, yalnızca kaynağın 5×5'te değiştiği yerde; `Rounding` (yarım kod, dithersiz) |
| `encode` | `Ffmpeg` (program ve sürüm), `Encoder` (FFmpeg süreci, düzlemler `pipe:0`'dan; ölçüm için `start_tuned` ürünün argümanlarına `-x264-params` ekler, kayıt hepsini yazar), `Codec`, `VideoFormat`, `VideoRecord`, etiketler (`TAGS`) |
| `decode` | Kapılar için geri okuma: `Ffmpeg::decode_strictly` (`-xerror -err_detect explode`), `Ffmpeg::probe` (`Probe`: akış, ilk kare, zaman damgaları), `Ffmpeg::decoder` (`Decoder`, kare kare ham düzlemler), `Ffmpeg::ffprobe` |
| `color` | Çözücünün tarafı: Y'CbCr'nin etiketlere göre anlamı (`rgb`), CIEDE2000, marka rengi eşikleri (`PRORES_DELTA_E`, `H264_DELTA_E`). Ölçümdür, kareye dokunmaz; `powf` burada serbest |
| `avfoundation` | Yalnızca macOS: Apple'ın çözücüsü (`apple_read`); `avfoundation.swift` ilk kullanımda `swiftc` ile derlenir, adı kaynağın özetini taşır |
| `lib` | `MediaError`, `MediaCode` |

Akış: `Encoder::start` → her kare için `push(frame.rgb16())` (8 bit dither'lı, 10 bit yuvarlanmış; ölçüm kendi düzlemlerini `push_planes` ile verir) → `finish` kaydı döner. Uçtan uca çağrı `atelier_engine::render_video`'dur: bir kez çözer, her kareyi değerlendirir, render eder ve kodlar; kaydı (`VideoRendered`: hash raporu ve kodlayıcının kaydı) döner. Film aralığı `atelier_engine::film_frames`. Final video ve kapıları `atelier_engine::gate::final_video` (`crates/atelier-engine/CLAUDE.md`).

## Kurallar

- **Renk bilimi bizde, FFmpeg yalnızca sıkıştırır ve kapsayıcıya yazar.** Dönüşümü swscale'e bırakma. Girişin ve çıkışın piksel biçimi aynı kalmalı; aksi halde FFmpeg araya sessizce ölçekleyici koyar. `tokens_decode_to_their_own_codes` çözülen örneklerin bizim düzlemlerimizle aynı olduğunu sınar.
- **Kayan nokta yok** (kare yolunda). `ycbcr` tamsayıdır; BT.709 katsayıları on binde birlik kesirlerdir. Kareye `powf` ya da float matris koyma.
- **Her ayar açık.** FFmpeg'in ya da kodlayıcının varsayılanına bırakılan ayar yok; bütün argümanlar kayda girer. Yeni bir ayar `arguments`'a, gerekçesi ADR 0040'a yazılır.
- **x264'ün iş parçacığı sayısı sabit** (`X264_THREADS`). Baytlar ona bağlıdır; varsayılanı makinenin çekirdeğine bağlıdır.
- **Hiçbir blok QP 13'ün üstüne çıkmaz, psy-trellis 0,25** (`-qmax 13 -psy-rd 1.0:0.25`, ADR 0078). AQ, sert bir kenarın geçtiği blokların QP'sini dither'ın yaşadığı sınırın üstüne çıkarıyor, çubuğun yanındaki gradyan bantlaşıyordu. Bedel bit hızı (metin filmi +%53, gren ×2,4); platform bit hızı tavanı gelince yeniden ölçülür.
- **Etiketler 1-13-1, sınırlı aralık, H.264'te kroma `left`.** Hem girişte (ham karelerin anlamı) hem çıkışta (akış ve `colr`) verilir. Aktarımı `bt709` yapma: Mac'te renkler açılır (ADR 0041'in ölçümü).
- **Dither yalnızca 8 bitte** (ADR 0069): durağan mavi gürültü, üç kod geniş, kaynağın değiştiği yerde. Düz alan yuvarlanmış kodunu korur (marka rengi, düz filmin bit hızı). Kare numarası ve belgenin içeriği tohuma girmez. 10 bit dither almaz (bant yok, bit hızı 7 kat). Dithersiz yol yarım kodluk eşiktir, A2'nin bitleri. Yöntemi, genişliği ya da maskeyi değiştirmek H.264 baytlarını değiştirir: `examples/dither_sweep` yeniden koşar, ADR ister. Kodlayıcı ayarı da öyle: `dither_sweep x264=<ayarlar>` (ADR 0078).
- **Ses yok.** Video sessizdir; multipleks A5'in işidir.
- **Apple'ın kimliğini taşıma:** ProRes satıcı alanını `apl0` yapma.
- **Çift boyut:** 4:2:0 çift genişlik ve yükseklik, 4:2:2 çift genişlik ister; tek boyut `MediaCode::Size` ile reddedilir.
- **Geri okuma ürünün ölçümüdür, testlerin değil.** FFmpeg ve AVFoundation yardımcılarını testlere yeniden yazma; `decode`, `color` ve `avfoundation`'ı kullan. Çözücünün reddi `MediaCode::Decoder`'dır.

## Testler

- **Birim:** BT.709 seviyeleri; tamsayı kodların f64 referansına ±0,5 uzaklığı; kromanın yeri ve süzgeci; reddedilen boyutlar; düzlem baytları; argümanlar (her ayar yazılı, anahtar kare 2 sn); mavi gürültü matrisi (her sıra bir kez, düşük frekansta güç beyaz gürültünün ~160'ta biri), eşiklerin aralığı ve ortalaması, dither'ın yalnızca değişen yere düşmesi.
- **`tests/video/`:** sentetik kareler (dört token bandı, kayan beyaz çubuk), GPU yok.
  - `ffmpeg`: `decode_strictly`, `probe` ve `Decoder` üzerinden: libavcodec ile `-xerror` çözme, kare sayısı, profil, etiketler (akışta ve karede), marka rengi (çözülen örnekler bizim düzlemlerimiz; ΔE2000 eşikleri), iki kodlamada aynı bayt, kayıt, kodlu hatalar. Ölçüm `target/tmp/brand-color.txt`.
  - `color`: 8 bit sınırı (Sharma'nın CIEDE2000 test çiftleri `src/color.rs`'in birim testinde); tam küp bir kez release'te ölçüldü (1,5532), test her 5. kodu tarar (`target/tmp/eight-bit-bound.txt`).
  - `avfoundation` (yalnızca macOS): `apple_read` ile, yardımcı `target/tmp/`'ye derlenir; Apple'ın çözücüsü bütün kareleri çözer, etiketleri okur, bantları renk yönetimli sRGB'de gösterir. macOS 27'de eskiyen `AVAssetReader` çağrıları bilerek kullanılıyor: CI'ın macOS 15 koşucusunda yenileri yok.
- **Uçtan uca:** `crates/atelier-engine/tests/frames/video.rs`, GPU'lu: `first-frame.json` filminin tamamı iki codec'e, libavcodec çözer; aynı belge iki kez aynı H.264 baytlarını verir.
- **Araç yoksa test başarısız olur**, atlanmaz: `ffmpeg`, `ffprobe`, macOS'ta `swiftc`. CI: Linux'ta apt, macOS işinde brew (`scripts/check.sh media`).
- **Komut satırı:** `atelier-render-worker <belge.json> <ilk..son | film> <çıktı.mp4 | çıktı.mov> [varlık…]`; kaydı `<çıktı>.render.json`, kapıların raporu `<çıktı>.gates.json`. Bir kapı geçemezse çalışma başarısız olur.
