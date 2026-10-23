# P1 · Pencere kompozisyonu: ölçüm raporu

- **Tarih:** 2026-10-24
- **Soru ([ADR 0006](adr/0006-masaustu-tauri-react-yerli-yuzeyler.md)):** Bir Tauri 2 penceresi, wgpu ile çizen yerli bir Metal görünümünü ve bir React panelini yan yana, gözle görülür dikiş olmadan taşıyabilir mi?
- **Deney:** [`experiments/p1-window-composition/`](../experiments/p1-window-composition/README.md). Atılabilir; ürün koduna taşınmaz.
- **Karar:** [ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md)

## 1. Kısa sonuç

- Dikiş yalnızca bir yerde çıktı: Pencere **dikey** büyüyüp küçülürken, web panelinin altında bir şerit.
  - Kaynağı Metal değil, WKWebView'un süreç dışı yeniden düzenidir. Panel yüksekliği değişince web içeriği bir iki kare geç gelir.
  - Web görünümünü ekran yüksekliğinde sabit tutup pencereyle kırpmak bu şeridi tamamen kaldırdı. Gerçek sürüklemede 300 karede 0, programatik boyutlandırmada 927 karede 0.
- Metal tarafı, boyutlandırma Core Animation işlemi içinde eşzamanlı çizildiğinde hiçbir kayıtta boşluk bırakmadı.
- Katman sırasında bir kısıt var: HTML, tuvalin üstüne taşamaz. Panelin dışına çıkan HTML popover panel kenarında kesilir. Yerli menü ve yerli seçim penceresi ise iki yüzeyin de üstüne çıkar.
- Girdiden görüntüye gecikme 16 ms bütçesini karşılamıyor (p50 33 ms). Ama web görünümü gizli kontrol koşulunda da sonuç aynı. Bu, kabuktan bağımsız bir macOS pencere bileşimi özelliği.

## 2. Ortam

| | |
|---|---|
| Donanım | Apple M5 Pro, dahili Liquid Retina XDR, 3456×2234, ölçek 2, 120 Hz |
| Sistem | macOS 27.0.1, Xcode 27.1 |
| Yığın | Rust 1.99, Tauri 2.12.5 (wry 0.57.1, tao 0.37.2), wgpu 30.0.1 (Metal), objc2 0.6.5, React 19.3.1, Vite 8.3.5 |
| Pencere | 1200×760 pt, başlık çubuğu `Overlay`. Solda tuval, sağda 320 pt sabit genişlikte panel |

## 3. Yöntem

- **Tuval:** `CAMetalLayer` destekli bir `NSView`. wgpu drawable dokusuna çizer; deney drawable'ı kendisi alıp sunar. Bu yüzden `presentsWithTransaction` ve `MTLDrawable.presentedTime` kullanılabildi.
  - Çizim `CADisplayLink` ile 120 Hz'de yapılır.
  - **Sync modu:** `setFrameSize:` içinde yeni kare aynı Core Animation işleminde çizilir (commit → `waitUntilScheduled` → `present`).
- **Boşluk dedektörü:**
  - Pencere arka planı ve web görünümünün sayfa altı rengi eflatundur (`#FF00FF`). Hiçbir yüzey eflatun çizmez.
  - Ekran kaydında pencere içinde görülen her eflatun piksel, iki yüzeyin de çizmediği bir boşluktur.
  - Tuval katmanının `contentsGravity` değeri `topLeft`. Bayat bir kare esnemez, boşluk bırakır ve sayılır.
  - Kayıtlar ~57 kare/sn; `seam.py`, ffmpeg `colorkey` ile kare başına eflatun piksel sayar.
  - Doğrulama: Bir kareye eklenen 4×400 px eflatun çizgi tam 1.600 piksel olarak sayıldı. Dock (pembe simgeler) ve ekranda sabit duran başka bir pencere ayrıca ayıklandı.
- **Telemetri:** Her olay, `NSEvent.timestamp` ve `presentedTime` ile aynı saatte (`CACurrentMediaTime`) JSONL'e yazılır; `analyze.py` özetler.
- **Senaryolar:**
  - Elle protokol: kullanıcı canlı boyutlandırma, trackpad, odak ve katman testlerini yaptı.
  - Programatik boyutlandırma: 8 sn boyunca her vsync'te pencere çerçevesi değişti.
  - Sentetik gecikme: Her karede, son kare aralığına rastgele yerleştirilmiş sanal bir girdi.
  - Kontrol: `P1_NO_WEBVIEW=1`. Aynı pencere, web görünümü gizli.

## 4. Ölçümler

### 4.1 Boyutlandırmada dikiş (eflatun kare sayısı)

| Senaryo | Kare | Eflatunlu | Nerede |
|---|---|---|---|
| Durağan; tuval–panel sınırı | — | 0 | Piksel düzeyinde: tuvalin yeşil kenarı 1759. aygıt pikselinde, panelin sol çizgisi 1760'ta. Boşluk ya da üst üste binme yok |
| Canlı, ağırlıkla yatay (elle, sync açık) | 1.838 (4 boyutlandırma, ≈2,4 sn) | **0** | — |
| Canlı, dikey (elle, sync açık) | 229 | **71 (%31)** | Panelin altında, panel genişliğinde, en fazla ≈27 pt |
| Programatik, sync açık | 464 | 198 (%43) | Panelin altında, en fazla ≈5 pt |
| Programatik, sync kapalı | 465 | 205 (%44) | Panelin altında, en fazla ≈5 pt |
| **Önlem:** ekran yüksekliğinde web görünümü, programatik, sync açık / kapalı | 463 / 464 | **0 / 0** | — |
| **Önlem:** canlı, dikey (elle; 476–932 pt arası 299 farklı yükseklik) | 300 | **0** | — |
| Açılış | ilk ≈0,1 sn | 6 kare | Tüm pencere: ilk kare çizilmeden pencere görünüyor |

- Tuval tarafında, sync açıkken, hiçbir kayıtta eflatun görülmedi.
- Sync kapalı canlı boyutlandırma elle yapıldı ama kaydedilmedi. Kullanıcı bu sırada eflatun gördüğünü bildirdi; kaynağı görsel olarak ayrıştırılmadı.

### 4.2 Web düzeninin yerli boyutlandırmaya gecikmesi

Ölçülen süre: web tarafında yeni yükseklikteki ilk `requestAnimationFrame` ile yerli tarafta o yükseklikteki ilk render arasındaki fark. IPC süresi dahildir. WebKit `requestAnimationFrame`'i 120 Hz ekranda da ≈55–60 Hz'de çalışıyor.

| Senaryo | p50 | p95 |
|---|---|---|
| Programatik | 4,2 ms | 12,6 ms |
| Canlı, sync kapalı | 1,0 ms | 9,1 ms |
| Canlı, sync açık | 13,4 ms | 19,3 ms |

Sync modu, ana iş parçacığını `waitUntilScheduled` ile beklettiği için web düzenini geciktiriyor. Ekran yüksekliğinde web görünümü önleminde bu gecikme görsel boşluğa dönüşmüyor.

### 4.3 Girdiden görüntüye gecikme (bütçe 16 ms)

Ölçülen süre: `presentedTime − NSEvent.timestamp`. Panelin tepki süresi ve HID öncesi gecikme dahil değildir.

| Koşul | n | p50 | p95 | ≤16 ms |
|---|---|---|---|---|
| Gerçek girdi, tümü (fare, sürükleme, kaydırma, sıkıştırma) | 2.510 | 33,3 ms | 42,5 ms | %0 |
| Gerçek girdi, yalnız fare hareketi | 2.196 | 30,2 ms | 42,2 ms | %0 |
| Sentetik; vsync açık, 3 drawable | 480 | 35,6 ms | 39,4 ms | %0 |
| Sentetik; `displaySyncEnabled = NO`, 2 drawable | 480 | 28,1 ms | 31,9 ms | %0 |
| **Kontrol, web görünümü yok**; sentetik, vsync açık | 480 | 35,8 ms | 39,6 ms | %0 |

- **Sunum zamanı:** Render'dan ekrana süre, vsync açıkken 31,4 ms'dir; görüntü display-link hedefinden 3 kare sonra ekrana çıkar. `displaySyncEnabled = NO` ile süre 24 ms'ye, gecikme 2 kareye iner. Web görünümü gizliyken de aynı: 31,6 ms ve 3 kare.
- **Kare hızı:** Boşta 120 kare/sn, kare aralığı p50 8,33 ms.

### 4.4 Trackpad ve fare

- **Tuval:**
  - 85 kaydırma olayının hepsi hassas deltalı geldi.
  - Fırlatmada momentum evreleri (`began/changed/ended`) eksiksiz.
  - 153 sıkıştırma (`magnify`) olayı, evreleriyle birlikte.
  - İlk tıklama pasif pencerede de tuvale ulaşıyor (`acceptsFirstMouse`).
- **Panel:**
  - Liste kaydırmada 286 `wheel` olayı geldi.
  - Panel üstünde sıkıştırma hiçbir olay üretmedi: ne `gesture*` ne Ctrl'li `wheel`. Sayfa da yakınlaşmadı.

### 4.5 Odak ve klavye

- **Başlangıç:** İlk odak web görünümündedir; ilk tuş web'e gider.
- **Tuvale tıklama:**
  - Tuval aynı milisaniyede ilk yanıtlayıcı olur ve tuşlar yerli tarafa gider.
  - Web sayfası bu anda `window blur` alır; panele dönünce `window focus` gelir.
  - Panel kodu bu yüzden pencere blur'unu uygulama blur'u saymamalı.
- **Metin kutusuna tıklama:** `focusin` gelir ve tuşlar web'e gider.
- **Panelden tuvale odak:** "Focus canvas" (`invoke` → `makeFirstResponder`) çalıştı; sonraki tuşlar yerli tarafa gitti.
- **⌘A ⌘C ⌘V:** Metin kutusunda çalıştı (kullanıcı doğruladı). Bunları uygulamanın Edit menüsü karşılıyor; JavaScript yalnızca `Meta` keydown'ını görüyor.

### 4.6 Katman sırası

| Öğe | Sonuç |
|---|---|
| Tuvalde yerli sağ tık menüsü | Tuvalin ve panelin üstüne çıkıyor (kullanıcı doğruladı) |
| Paneldeki `<select>` (WebKit yerli açılır pencere) | Tuvalin üstüne taşabiliyor (kullanıcı doğruladı) |
| Paneldeki 460 px HTML popover | **Panel kenarında kesiliyor** (pencere görüntüsünde ölçüldü) |
| Pencere düğmeleri (`Overlay` başlık çubuğu) | Tuvalin üstünde görünüyor |

### 4.7 HiDPI

- Drawable boyutu, sınırların tam 2 katı (880×760 pt → 1760×1520 px). Web tarafında `devicePixelRatio = 2`.
- Tuval ile panel sınırı aygıt pikseline oturuyor (§4.1).
- 1× bir ekrana geçiş **ölçülmedi**: harici ekran yoktu.

## 5. Ölçüm dışı kalanlar ve uyarılar

- **`presentedTime` güvenilir değil:** Boyutlandırma sırasında sunumların çoğu `presentedTime = 0` döndü. Bu, sync açık ve kapalıda, web görünümüyle ve web görünümü olmadan aynıydı. Kayıtta ise tuval tarafında boşluk yok. Bu yüzden boyutlandırma sırasında kare telemetrisi yalnızca ekran kaydından okunmalı.
- **Ölçülmeyenler:**
  - Klavyeyle (`Tab`) tuval ile panel arasında gezinme
  - 1×–2× ekran geçişi
  - VoiceOver
  - Tuvalin üstüne yerleştirilmiş saydam ikinci bir web görünümü (HTML popover için olası çözüm)
  - Ekran yüksekliğindeki web görünümünde alta sabitlenmiş panel içeriğinin gecikmesi
  - "İlk kare çizilene kadar pencereyi gösterme" düzeltmesi
- **Kontrol koşulunun sınırı:** Web görünümü gizli bir Tauri penceresiydi, gerçek bir SwiftUI uygulaması değildi. "Gecikme kabuktan bağımsız" sonucu bu kontrole dayanır.
- **Programatik boyutlandırma:** Gerçek canlı boyutlandırma değildir (`inLiveResize` yanlış). Elle yapılan sürüklemeler bu yüzden ayrıca kaydedildi.
- **Sentetik girdi engeli:** Pencereyi sürüklemek için sentetik fare olayı gönderilemedi. Bu yüzden canlı boyutlandırma ölçümleri kullanıcının elle yaptığı sürüklemelerdir.

## 6. Sonuç olarak kabuk için anlamı

- **Tauri yolu:** Kapıyı dört kuralla geçiyor.
  1. Tuval, boyutlandırmayı aynı Core Animation işleminde eşzamanlı çizer.
  2. Web panelleri pencereyle dikey olarak yeniden boyutlanmaz; ekran yüksekliğinde sabit tutulur ve pencereyle kırpılır.
  3. Pencere ilk kare çizilene kadar gösterilmez.
  4. Tuvalin üstüne yalnızca yerli öğe (menü, popover) çıkar.
- **SwiftUI + AppKit yolu:** Panelleri süreç içinde eşzamanlı çizer, 2. kurala ihtiyaç duymaz. Ama gecikme ve sunum davranışı kontrol koşulunda aynı çıktığı için bu yolun ölçülen bir üstünlüğü yalnızca katman sırasıdır: panel içeriği tuvalin üstüne çıkabilir.
- **Gecikme bütçesi:** 16 ms, pencere içinde ve bu sunum yoluyla iki yol için de ulaşılamaz görünüyor. En iyi sonuç sentetik p50 28 ms. Bütçe, A7'de tam ekran doğrudan sunum ve olay anında render ile yeniden ölçülmeli.
