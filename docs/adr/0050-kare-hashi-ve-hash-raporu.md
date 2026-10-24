# 0050. Kare hash'i karenin 16 bit kodlarından; hash raporu bir render'ın bütün kare hash'leri ve determinizm sabitleri; Metal'in sürücüsü işletim sisteminin derlemesi

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`spec/05`](../../spec/05-hash-ve-surumleme.md) §2 ("Kare hash'i"); [`render-mimarisi.md`](../render-mimarisi.md) §0 (kural 7), §12 ("Determinizm"); [`cekirdek-mimari.md`](../cekirdek-mimari.md) §7 ("Dürüst not"), §8.1; [0005](0005-ara-renderer-yok.md), [0032](0032-png-cikti-ve-render-kaydi.md), [0040](0040-video-kodlama-ffmpeg-sureci.md); `crates/atelier-render/src/frame_hash.rs`, `crates/atelier-engine/src/report.rs`

## Bağlam

Durum hash'i belgenin kimliğidir (`spec/05` §1); karelerin kimliği tanımsızdı. Üç şey ona dayanıyor:
- **Cerrahi düzenlemenin kanıtı** (FELSEFE ilke 7): kapsam dışı karelerin değişmediği, hash eşitliğiyle gösterilir.
- **Hash raporu** (M1, [0005](0005-ara-renderer-yok.md)): bir render'ın bütün kare hash'leri ve determinizm sabitleri.
- **Determinizm kapısı** (render-mimarisi §12): üç bağımsız render'ın kare hash'leri aynı.

Açık iki iş daha vardı:
- [0032](0032-png-cikti-ve-render-kaydi.md): Metal sürücü adı ve sürümü vermiyor; orada sürücü işletim sisteminin kendisi. Kayıtta boş kalıyordu.
- [0040](0040-video-kodlama-ffmpeg-sureci.md): kodlanmış dosyanın baytları kayda girmiyor; kare hash'leri girecekti.

## Değerlendirilen seçenekler

**Neyin hash'i:**
- **Doğrusal f32 kare:** Kompozitörün gerçeği. Ama nicelemenin altında kalan bir ulp farkı kimliği değiştirir; çıktı değişmediği hâlde "değişti" denir.
- **Kodlanmış f32 kare:** Aynı sorun, çıktı eğrisinden sonra.
- **16 bit kodlar:** Karenin motordan çıktığı hâli. PNG'nin örnekleri ve kodlayıcının girdisi bunlar; aynı hash, aynı PNG pikselleri ve aynı video karesi demek. Bağımsız doğrulanabilir: FFmpeg PNG'yi aynı baytlara çözer.
- **PNG dosyasının baytları:** Sıkıştırıcının sürümüne bağlı. Kimlik pikselin olmalı, kabın değil.

**Boyut:** Girdiye girmezse aynı örnekler başka boyutta aynı hash'i verir. Girer.

**Metal'in sürücüsü:**
- `sysctl` ya da `sw_vers` çalıştırmak: alt süreç.
- `/System/Library/CoreServices/SystemVersion.plist`'i okumak: dosya okuma; sürüm ve derleme numarası orada.

## Karar

**1. Kare hash'i** (`spec/05` §2'de tanımlı):
- BLAKE3 `derive_key`, bağlam dizgesi `atelier 2026-10-24 frame hash v1`.
- Girdi: genişlik ve yükseklik (`u32` küçük uçlu), ardından `Frame::rgb16`'nın kodları (`u16` küçük uçlu), satırlar yukarıdan aşağı.
- Hash'e girmeyenler: kare numarası, belgenin durum hash'i, render kaydı, dosya baytları.
- Kod: `atelier_render::Frame::hash`, `FrameHash`, `FRAME_HASH_CONTEXT` (`frame_hash.rs`, `atelier-render`'da ayrı bir modül).

**2. Hash raporu** (`atelier_engine::HashReport`):
- Belgenin durum hash'i, kare aralığı, kare hash'inin bağlam dizgesi, her karenin hash'i sırayla, render kaydı (bütün karelerin fontları birleşik).
- `HashReport::changed`: aynı aralığın iki raporu arasında hash'i değişen kareler. Düzenlemenin kapsamı budur.
- Video kaydı (`VideoRendered`) iki parçadır: hash raporu ve kodlayıcının kaydı. Dosyanın baytları rapora girmez.
- Üreten çağrılar: `hash_report` (yalnızca kareler), `render_still` (tek kare ve raporu), `render_video` (kareler, rapor ve video). Hepsi aynı döngüden geçer: bir kez çöz, her kareyi değerlendir, render et, hash'le.
- `atelier-render-worker` tek karede de raporu yazar (`<çıktı>.render.json`).

**3. İşletim sisteminin derlemesi kayda girer** (`RenderRecord::os_build`):
- macOS: `SystemVersion.plist`'ten ürün adı, sürüm ve derleme: `macOS 27.0.1 (26A434)`.
- Linux: `/proc/sys/kernel/osrelease`. Vulkan'da sürücünün kendi sürümü zaten `driver_info`'da (Mesa).
- Okunamazsa boş kalır; kare hash'ine girmez.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, macOS 27.0.1 (26A434), 2026-10-24):
  - FFmpeg'in PNG'den çözdüğü 16 bit örnekler, boyutla birlikte, motorun kare hash'ini veriyor (test).
  - `first-frame.json`'da kapanan katmanın (`fade`) renginin değişmesi: 60 karenin hash raporunda yalnızca 43–59 değişiyor. Kare 42'de katman opaklık 0'da, düğüm üretmiyor; 0–42'nin hash'leri aynı (test).
  - İlk film: üç bağımsız render'da 60 karenin 60'ı aynı hash (determinizm kapısı, [0057](0057-kalite-kapilari-ilk-set.md)).
- **Kazanç:**
  - FELSEFE ilke 7'nin kanıtı artık bir veri yapısı: hangi kareler değişti, hangileri aynı kaldı.
  - Hash bağımsız bir araçla doğrulanabilir (`spec/05` §2'deki komut).
  - Metal'de kayıt eksiksiz: sürücü işletim sistemidir ve derlemesi yazılıdır.
- **Bedel:**
  - Kare başına bir tam hash (1280 × 720'de 5,5 MB). Debug derlemede yavaş olduğu için `atelier-render` ve `blake3` test profilinde optimize derlenir ([0057](0057-kalite-kapilari-ilk-set.md)).
  - Hash arka uca bağlıdır; ev sahipleri arasında karşılaştırma algısal eşikle yapılır (`cekirdek-mimari.md` §7).
  - `b3sum` kurulu değil; `spec/05`'teki komut henüz elle koşulmadı, testte aynı baytlar crate'le hash'leniyor.
- **Yeniden açma koşulu:**
  - Çıktı 16 bit RGB'den başka bir biçime geçerse (alfa, 10/12 bit teslim, HDR): girdi ve bağlam dizgesi `v2` olur.
  - A3.1'in dither'ı kodları değiştirince hash'ler de değişir; tanım değişmez.
