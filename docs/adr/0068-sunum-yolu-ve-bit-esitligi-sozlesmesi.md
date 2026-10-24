# 0068. Sunum yolu ve bit eşitliği sözleşmesi: motorun karesi `Rgba16Uint` dokuya kodlarıyla yüklenir, tam sayı ölçekle çizilir, 8 bitlik drawable en yakın koda yuvarlar; doğrudan drawable'a render R2'nindir

- **Durum:** Önerildi (A2.6 oturumu, 2026-10-24; kurucu onayı birleştirmede)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §12, [`spec/05`](../../spec/05-hash-ve-surumleme.md) §2, [`tasarim-sistemi.md`](../tasarim-sistemi.md) §12, [`a2.6-goruntuleyici-raporu.md`](../a2.6-goruntuleyici-raporu.md) §4.1; [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0050](0050-kare-hashi-ve-hash-raporu.md), [0019](0019-mac-kabugu-tauri-kalir.md); `crates/atelier-render/src/gpu.rs`, `apps/desktop/src-tauri/src/{present.rs,present.wgsl,draw.rs}`, `apps/desktop/src-tauri/tests/presented.rs`

## Bağlam

FELSEFE'nin yedinci ilkesi karenin kimliğini hash'e bağlar ([0050](0050-kare-hashi-ve-hash-raporu.md)): kare, motorun 16 bit kodlarıdır. Görüntüleyici için soru, ekrandaki karenin o kare olduğunu nasıl kanıtlayacağımızdı. Kompozitör kareyi okuyup geri alır (`Frame`, f32 doğrusal ve kodlanmış); drawable 8 bitlik `BGRA8Unorm`'dur; yerli zaman çizelgesi aynı yüzeyde çizilmelidir ([0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md)). Önizleme için ayrı bir çizim yolu yasaktır.

## Değerlendirilen seçenekler

- **Kompozitör doğrudan drawable'a render eder.** Geri okuma yok, en düşük gecikme. Ama kompozitörün çıktısı f32 tamponlardır ve drawable'ın biçimine kodlama ayrı bir geçiştir; hash o geçişten önce alınır, ekrandaki kare bağımsız doğrulanamaz; kompozitör değişir. Gerçek zamanlı profilin işidir (R2).
- **Geri okunan kare `Rgba16Unorm` dokuya yüklenir.** Kodlar doğrudan; ama 16 bit norm biçimler wgpu'da isteğe bağlı bir cihaz özelliğidir (`TEXTURE_FORMAT_16BIT_NORM`); lavapipe'ta ve her adaptörde garanti değildir.
- **Geri okunan kare `Rgba16Uint` dokuya yüklenir.** Temel biçim, her arka uçta; doku kodların kendisini tam sayı olarak tutar; gölgelendirici `textureLoad` ile texel okur ve 65 535'e böler. Doku geri okununca `Frame::rgba16` çıkar, RGB'si `Frame::hash`'e hash'lenir: kanıt dokunun kendisidir.
- **Ölçek: ara ölçek (kesirli yeniden örnekleme).** Her piksel birkaç texelin karışımı; "ekrandaki piksel hangi texel" sorusunun cevabı yoktur.
- **Ölçek: tam sayı.** Texel başına `n × n` piksel (1:1 dahil) ya da piksel başına `n × n` texelin ortalaması. Kenardaki eksik texel ortalamaya girmez. 1:1'de her piksel bir texelin kodlarıdır.
- **Drawable biçimi: `RGBA16Float`.** 11 bit mantis; 16 bit unorm kodları tam tutmaz. **`BGR10A2`:** 10 bit, P1'in ölçtüğü yoldan farklı. **`BGRA8Unorm`:** P1'in ölçtüğü yol; 16 bit kod en yakın 8 bit koda yuvarlanır. 65 535 = 255 · 257 olduğundan hiçbir kod iki 8 bit kodun tam ortasına düşmez; yuvarlama belirsiz değildir.
- **Metin: Vello'ya sistem fontunun dosyası.** Dosya diskten okunur; [0024](0024-arayuz-yazisi-sistem-fontu.md) yerli yüzeyde NSFont ve CoreText der. **AppKit'le bitmap'e çizip örtü dokusu olarak sunmak:** fontu işletim sistemi çözer; satır ölçekte, tam piksele yerleşir; premultiplied RGBA örtü aynı geçişte karışır.

## Karar

1. **Sunum yolu:** motorun `Renderer::render` ile verdiği `Frame`, `Gpu::texture_rgba16` ile `Rgba16Uint` dokuya kodlarıyla yüklenir (`Frame::rgba16`: RGB kodları ve dolu alfa); doku `Rgba16Uint`'tir çünkü temel biçimdir ve kodları tam sayı olarak taşır. `Renderer::gpu` cihazı paylaşır; görüntüleyici aynı cihazda sunar. Bu `atelier-render`'ın tek ekidir; kompozitör ve kapsama değişmez.
2. **Tek geçiş, tek pipeline** (`present.wgsl`): yuvarlak köşeli düz dörtgenler (zemin, yaprağın kenarı, zaman çizelgesinin düzlemi, çentikler, vuruş ızgarası, oynatma kafası), filmin karesi (`textureLoad`, tam sayı ölçek), metin örtüleri (premultiplied `Rgba8Unorm`). Renkler `atelier-tokens`'tan, sRGB kodlanmış ve premultiplied; karışım premultiplied alfa. Kare 1:1'de her piksel bir texelin `vec3f(kod) / 65535` değeridir; `n:1`'de her texel `n × n` piksel; `1:n`'de her piksel kare içinde kalan `n × n` texelin ortalaması. Yaprağın köşeleri `radius.l` ile maskelenir; maske tam piksellerde tam 1'dir.
3. **Bit eşitliği sözleşmesi:** (a) tuvalin yüklediği dokunun geri okunan texelleri `Frame::rgba16`'dır ve RGB'si `Frame::hash`'e hash'lenir; (b) 1:1 çizimde drawable'ın her pikseli texelinin en yakın 8 bit kodudur (`present::to_8bit`), başka hiçbir şey. `apps/desktop/src-tauri/tests/presented.rs` bunu `first-frame.json` (60 kare), `text-frame.json` (150) ve `polygon-frame.json`'un (60) her karesinde sınar; `atelier-render`'ın birim testi yükleme ve geri okumayı sentetik karede sınar. Test kalır; CI'da lavapipe'ta da koşar.
4. **Zaman çizelgesi ve metin:** §12.2'nin zaman kodu, cetveli ve etiketleri, vuruş ızgarası (çözücünün vuruşları: tempo, `TICKS_PER_BEAT`, kare kuantizasyonu) ve oynatma kafasıyla etiketi aynı geçişte, değerleri `atelier-tokens`'tan. Metin AppKit'le sistem fontundan (`NSFont`, `NSAttributedString`, ekranın ölçeğinde `NSBitmapImageRep`) çizilir, örtü dokusu olarak sunulur ve metne, stile, renge ve ölçeğe göre önbelleklenir.
5. **Oynatma kafası** `motion.drag` yayını izler (`time::Follower`: `packages/tokens/src/spring.ts`'in kapalı formu); klavye adımları ve azaltılmış hareket anlık. Oynatma saati filmin kesirli hızında, `CADisplayLink`'in `targetTimestamp`'ine göre kareyi seçer ve döngüler.
6. **Önbellek:** çizilen kareler kodlarıyla (`Frame::rgba16`) 1 GiB bütçeye kadar tutulur; oynatma kafasından en uzak kare önce düşer. Önbellek motorun karesidir; başka bir çizim yolu yoktur.
7. **R2'ye devredilen:** kompozitörün doğrudan drawable'a render etmesi (geri okumasız yol), 10 bit drawable, 4K gerçek zamanlı oynatma. Hepsi bu adımda ölçüldü, kurulmadı (rapor §4.3).

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, macOS 27.0.1, 2026-10-24; [`a2.6-goruntuleyici-raporu.md`](../a2.6-goruntuleyici-raporu.md)): 270 karenin 270'inde doku hash'i karenin hash'i ve 1:1 çizim en yakın 8 bit kod (test, `presented.rs`); uygulamada durum çubuğundaki hash altın hash'in aynısı. 720p'de yükleme p50 1,5–1,8 ms, çizim 0,2–0,3 ms, `nextDrawable` 0,03 ms; sunum aralığı 24/30/60 fps'te tam nominal. 4K'da yükleme 6,5–9,5 ms, motor 37–40 ms/kare: gerçek zamanlı değil, R2'ye devredildi. Sentetik sarma p50 45,4 ms.
- **Kazanç:**
  - Ekrandaki kare için bir kanıt yolu: doku okunur, hash'lenir, motorunkine eşittir.
  - Zaman çizelgesi ve tuval aynı karede ve aynı işlemde; dikiş yok.
  - Ara ölçek yoktur; "bu piksel hangi texel" her zaman cevaplıdır.
- **Bedel:**
  - Kare bir kez GPU'dan okunur, bir kez geri yüklenir (720p'de kare başına birkaç ms, raporda).
  - 8 bit drawable 16 bit kodları yuvarlar; kanıt dokudadır, ekranda ölçülen piksel 8 bittir.
  - Yaprağın yuvarlak köşeleri filmin köşe piksellerini ekranda örter (`radius.l`); doku tamdır.
  - Metin AppKit'in bitmap'inden gelir; motorun vektör yolu değildir. A7.1 Vello'yla çizilen klipleri aynı geçişe ekler; metin yolu kalır.
- **Yeniden açma koşulu:**
  - R2 doğrudan drawable yolunu kurunca bu sözleşme "drawable'daki piksel = kodun 8 bit yuvarlaması" olarak aynı testle korunur; geçemezse sunum yolu geri okumalı kalır.
  - 10 bit ya da HDR drawable gelince `to_8bit` o biçimin yuvarlamasıyla değişir, test yeniden ölçer.
  - Çıktı 16 bit RGB'den başka bir biçime geçerse ([0050](0050-kare-hashi-ve-hash-raporu.md)'nin koşulu) doku biçimi ve test onunla değişir.

> **Değişti (2026-10-25):** §2'nin "tam sayı ölçek" kuralı [0072](0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md) §7 ile sürekli ölçeğe döndü: tam sayı büyütme kodları olduğu gibi gösterir, başka her ölçek doğrusal ışıkta alan ortalamasıdır; %100 bir film pikseli bir noktadır. §3'ün bit eşitliği sözleşmesi değişmedi.
