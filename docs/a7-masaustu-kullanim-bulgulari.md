# A7 · Masaüstü kullanım ve erişilebilirlik bulguları

> İnceleme oturumu, 2026-10-24; kurucu onayı: "Bulguları onaylıyorum; belge A7.1'e gidebilir." (2026-10-25). Konu: A2.6'nın bıraktığı `apps/desktop` (taban `main` `a872a19`), A7.1'in uygulaması için. Bu oturum kod değiştirmedi; her sayı §3'teki ölçümlerden. Dayanaklar: [`tasarim-sistemi.md`](tasarim-sistemi.md) §8, §9, §12, §14.4; [ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md), [0043](adr/0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md), [0067](adr/0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md), [0068](adr/0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md); [`teknoloji-yigini.md`](teknoloji-yigini.md) §4.2; [`a2.6-goruntuleyici-raporu.md`](a2.6-goruntuleyici-raporu.md).

## 1. Kısa sonuç

23 bulgu: **2 engel, 12 kusur, 9 cila**. Ayrıca beş konu ADR ya da tasarım sistemi kararı istiyor (§5).

En önemli beşi:

1. **Pencere başlığından sürüklenmiyor (engel, P1).** Başlık çubuğunun yalnızca %44,7'si sürüklüyor: üstteki ve alttaki 8 pt'lik şeritler (yaklaşık 1,6 mm). Başlık yazısı ve "Aç…" ile ▶ arasındaki iki 410 pt'lik bölge ölü. Tek öznitelikle (`data-tauri-drag-region="deep"`) oran %93,9'a çıkıyor.
2. **Odak panele girince klavye ölüyor (engel, E2).** Odak bir paneldeyken ←, →, Home ve End komut göndermiyor (0/4). Tuvale ve zaman çizelgesine klavyeyle dönüş yok. Bu, §8'in "her eylem klavyeyle" kuralına aykırı.
3. **Yaprak basamaklı büyüyüp küçülüyor (kusur, ADR 0068 §2, S1).** Kurucunun boyutlandırmalarında 12 sıçrama oldu; 1190 pt genişliğin altında yaprağın alanı birden dörtte bire iniyor. Büyütülmüş pencerede 720p film, sürekli ölçeğin vereceği alanın %31'ini kullanıyor.
4. **Tuval ve zaman çizelgesi erişilebilirlik ağacında yok (kusur, E1).** Panelde `aria-hidden` delikler var, yüzeyde NSAccessibility yok. Oynatma konumu ekran okuyucuya yalnızca durum çubuğundaki "kare N" ile ulaşıyor.
5. **Sarma gecikmesi bütçenin iki katı (kusur, G1).** Kurucunun 1495 gerçek sürükleme adımında girdiden ekrana p50 30,7 ms, p95 46,1 ms; 16 ms'nin altında kalan adım 0.

## 2. Ortam

| | |
|---|---|
| Donanım | Apple M5 Pro (Mac17,8), 48 GB |
| Ekran | Dahili Liquid Retina XDR, 3456 × 2234 px, ölçek 2, 120 Hz. Görünür alan 1728 × 1117 pt; büyütülmüş pencere 1728 × 990 pt. Tek ekran olduğu için 1× ve çoklu ekran ölçülemedi |
| Sistem | macOS 27.0.1 (26A434), koyu görünüm. Başlık çubuğuna çift tıklama tercihi (`AppleActionOnDoubleClick`) varsayılanda |
| Uygulama | `main` `a872a19`, `cargo build --release`; Tauri 2.12.5; panel `dist/` (Vite üretim paketi) |
| Belge | `crates/atelier-engine/tests/frames/first-frame.json` + `sparkle.svg` (1280 × 720, 30 fps, 60 kare) |

## 3. Yöntem

- **Canlı girdi kurucunun elinden.** Bu oturumun süreci erişilebilirlik iznine sahip değil (`AXIsProcessTrusted` = false): fare ve klavye olayı üretemez, AX ağacını okuyamaz. Kurucu adımları sırayla yaptı. Her adım üç kayıtla eşlendi:
  - pencere çerçevesi (`CGWindowListCopyWindowInfo`, yaklaşık 0,35 sn aralıkla) ve her yeni çerçevede pencere görüntüsü (`screencapture -l`);
  - uygulamanın kendi JSONL günlüğü (`ATELIER_DESKTOP_LOG`): `layout`, `live_resize`, her `present` satırındaki ölçek (`scale`) ve görünüm boyutu (`view`), girdiden sunuma geçen süre;
  - görünüm, kontrast ve hareket tercihi değişince pencere görüntüsü (bu tetiklenmedi, §6).
- **Panel tarayıcıda, sahte köprüyle.** Üretim paketi Claude'un tarayıcı bölmesinde (Chromium) açıldı. Tauri IPC'sinin yerine paketten önce yüklenen bir taklit kondu; projeksiyon ve `layout` olayları elle verildi (1200 × 760, `first-frame.json`'un değerleri). Buradan ölçülenler:
  - sürükleme haritası: başlık çubuğunun her noktasında `elementFromPoint` ve Tauri 2.12.5 `drag.js`'in `isDragRegion` mantığı;
  - erişilebilirlik ağacı, Tab sırası, odak halkası ve tuşların hangi odakta komut gönderdiği;
  - panel gecikmesi, §14.4'ün yöntemiyle (Event Timing, gerçek tıklamalar).

  Bu sayfadaki flex yerleşimi WebKit'te ve Chromium'da aynıdır. AX ağacının WebKit'teki hâli ölçülmedi (§6).
- **Yaprak ölçeği.** Uygulama her sunumda ölçeği (`1:1`, `1:2`…) ve görünüm boyutunu günlüğe yazar; basamaklar oradan sayıldı. Ek senaryolar `layout::sheet`'in satır satır bir kopyasıyla hesaplandı. Kopya, kurucunun üç oturumundaki 4128 sunumun 4128'inde uygulamanın kendi ölçeğiyle aynı sonucu verdi.
- **Kod okuma.** Her bulgunun nedeni kaynakta gösterildi; dosya ve satır, öneri sütununda.
- **Süreç notları:**
  - İlk turda uygulama bu Claude oturumunun alt süreciydi. Claude 23:10'da yeniden başlayınca uygulama da kapandı; kullanıcıya çökme gibi göründü. Sonra uygulama ayrık başlatıldı: `setsid`, üst süreç launchd, günlük dosyaya. Betikli ölçüm koşuları ayrı süreçte ve kurucu uygulamayı kullanmıyorken yapıldı. Uygulamanın kendi başlatma yolu (paket, çift tıklama) bu durumu A7'de zaten çözer.
  - Kurucunun açık örneği 23:51:37'de çökme kaydı bırakmadan sonlandı. 8 sn sonra başka bir süreçte betikli boyutlandırma koşusu başladı. Ölçüm koşuları başka örnekleri kapatmamalı; örneğin `pkill atelier-desktop` yerine yalnızca koşunun kendi süreci kapatılmalı.
  - `DiagnosticReports`'taki tek atelier-desktop çökme kaydı (2026-10-24 21:20:53, SIGABRT, `Shell::script` → `process::exit` → TLS yıkıcısında panik) A2.6'nın ilk commit'inden (`e8cb18c`, 21:28) önceki bir ara derlemeye ait. `main`'de `ATELIER_DESKTOP_RUN=wait:1,quit` 3 denemenin 3'ünde çıkış kodu 0 verdi ve yeni çökme kaydı bırakmadı.

## 4. Bulgular

Önem: **engel** işi durdurur ya da bağlayıcı bir kuralı çiğner; **kusur** yanlış ya da eksik ama işi durdurmaz; **cila** görünüş ve ayrıntıdır. "Koddan" yazan satırlar canlı denenmedi; neden kaynakta gösterildi.

### 4.1 Pencere

| # | Denendi → oldu | Önem | Olmalı · dayanak | Öneri · katman | Adım · ADR |
|---|---|---|---|---|---|
| P1 | Kurucu üç noktadan sürükledi: yalnızca "küçük bir alan"dan taşındı. Haritada başlık çubuğunun (ışıkların sağı, 1131 × 44 pt) %44,7'si sürüklüyor: y 0–7 ve 36–43'te tam genişlik, y 8–35'te yalnızca 30–309 pt. Ölü alanlar: iki `.d-titlebar-side` (410 × 28 pt) ve başlık yazısı (278 × 16 pt). Neden: öznitelik değersiz (`data-tauri-drag-region`), Tauri bunu "yalnızca öğenin kendisi" sayar | engel | Mac'te başlık çubuğunun düğme olmayan her yeri pencereyi taşır (HIG, pencereler) | `apps/desktop/src/app.tsx:81`: `data-tauri-drag-region="deep"`. Düğmeler `drag.js`'in tıklanabilir kuralıyla dışarıda kalır; harita %93,9'a çıkıyor. Sürükleme haritası için panel testi | A7.1 |
| P2 | Çift tıklama yalnızca P1'in haritasındaki sürükleme alanında çalışır; başlık yazısının üstünde çalışmaz (harita). Kurucunun denemesinde pencere bir kez 1728 × 990'a büyüyüp geri döndü (çift tıklama mı yeşil düğme mi, kayıt ayırmıyor). Tauri'nin betiği her zaman büyütür; sistemin "çift tıklayınca: büyüt / küçült / hiçbiri" tercihini okumaz (`drag.js`, `internal_toggle_maximize`) | cila | Çift tıklama sistem tercihine uyar | P1 ile birlikte. Tercih kabukta okunur (`NSUserDefaults` `AppleActionOnDoubleClick` → `zoom:` ya da `miniaturize:`, `shell.rs`) | A7.1 |
| P3 | Kurucu pencereyi 245, 166 noktasına taşıyıp 1235 × 760'a getirdi. Yeniden açılınca pencere 264, 91 noktasında ve 1200 × 760 açıldı. Kodda `frameAutosaveName` ya da pencere durumu saklama yok | kusur | Mac uygulaması pencere konumunu ve boyutunu hatırlar (HIG, pencereler) | Kurulumda `NSWindow.setFrameAutosaveName` (`shell.rs`); yeni bağımlılık gerekmez. Ekran değişince görünür alana sığdırma | A7.1 |
| P4 | Menü çubuğunda uygulama adı "atelier-desktop" görünüyor. Menüler Tauri'nin İngilizce varsayılanı: File, Edit, View, Window, Help. File'da "Aç…" yok; Edit'te işlevsiz Undo/Redo var; View'da yalnızca tam ekran. Arayüzün geri kalanı Türkçe | kusur | Görünen ad aurmotion (ADR 0067 §8; kod adı kullanıcıya çıkmaz, ADR 0012). Her komut menüde ve kısayoluyla (§8, HIG menüler) | Varsayılan menüyü kapatıp kendi menüsünü kur: `Builder::enable_macos_default_menu(false)` + `Menu`, Türkçe; Aç… ⌘O, Görüntü: yakınlaştır / uzaklaştır / %100 / sığdır, Oynat ␣ (`shell.rs`). Ad: paketlenmiş uygulamada `CFBundleName`; `cargo run`'da süreç adı | A7.1 (ad A7 paketleme) |
| P5 | En küçük pencere 720 × 480 (`tauri.conf.json`). Bu boyutta tuval 220 × 182 pt'ye iner; 720p yaprak 1:4, 160 × 90 pt olur. Paneller sabit kalır (232 + 268 pt), zaman çizelgesi 224 pt. Hesap; kurucu bu boyuta inmedi | cila | Küçük pencerede tuval öncelikli (§9 düzeni; karar §5 K3) | Kenar çubuğu ve özellikleri gizleme kısayolları (`app.css` sütunları, `layout.rs` bölgeleri) ya da en küçük boyutun yükseltilmesi | sonrası · K3 |

### 4.2 Boyutlandırma ve ölçek

| # | Denendi → oldu | Önem | Olmalı · dayanak | Öneri · katman | Adım · ADR |
|---|---|---|---|---|---|
| S1 | Kurucu pencereyi üç oturumda kenarından boyutlandırdı. Canlı boyutlandırmadaki 631 sunumda **12 sıçrama** oldu (6, 4 ve 2). 760 pt yükseklikte 1:1 için ≥ 1190 pt, 1:2 için 870–1189, 1:3 için 764–869, 1:4 için 720–763 pt genişlik gerekiyor. 1192 → 1186 pt'de yaprak 1280 × 720 px'ten 640 × 360 px'e iniyor, alan %25'e düşüyor. Büyütülmüş pencerede (1728 × 990) 720p film 1:1'de kalıyor: 640 × 360 pt, sürekli sığdırmanın (1141 × 642 pt) %31'i. Aynı pencerede 1080p ve 4K %71. 1× ekranda 1920 × 1050 pencerede 720p %26 (hesap) | kusur | Kurucu sürekli ölçek istiyor; §12.1 araç hapı yakınlaştırmayı "%62" gibi kesirli gösterir. ADR 0068 §2 ara ölçeği yasaklıyor; ikisi çelişiyor | §5 K1: ekranda filtreli ara ölçek, kanıt kipi 1:1 ve tam sayı katlarda korunur (`present.wgsl`, `layout.rs::sheet`, `draw.rs`) | A7.1 · **ADR 0068 §2'yi yeniden açar** |
| S2 | Yakınlaştırma yok. Yüzey yalnızca ␣, ←, →, Home, End ve ⌘O'yu karşılıyor (`shell.rs:901`); panel de aynı tuşları (`app.tsx:27`). ⌘+, ⌘−, ⌘0, sığdır yok; web görünümünün yakınlaştırma kısayolları kapalı (Tauri `zoomHotkeysEnabled` varsayılanı false) | kusur | §12.1: araç hapında yakınlaştırma ve değeri; `teknoloji-yigini.md` §4.2: tam kısayol haritası | Yüzeyde ⌘+ / ⌘− / ⌘0 (%100) / ⌘9 ya da ⇧1 (sığdır) ve araç hapındaki değer; menüde de (P4). Ölçek modeli K1 ve K2'ye bağlı | A7.1 · K1, K2 |
| S3 | Retina'da "1:1" bir film pikselini bir aygıt pikseline koyuyor: 1280 × 720 film 640 × 360 pt görünüyor. After Effects ve Figma'da %100 = 1 film pikseli = 1 pt | kusur | Kullanıcının "%100"ü ile kanıt ölçeği aynı adı taşımamalı | §5 K2. Not: Retina'da 1 pt = 2 × 2 aygıt pikseli tam sayı ölçektir; kanıt korunur | A7.1 · K2 (ADR 0068) |

Doğru çalışanlar: yaprak tuvalde tam piksele ortalanıyor (`layout.rs:208`); canlı boyutlandırma eşzamanlı sunuma geçiyor (`live_resize` → `presentsWithTransaction`, A2.6 §4.2). Dikiş sayımı bu oturumda yapılmadı (§6).

### 4.3 Erişilebilirlik

| # | Denendi → oldu | Önem | Olmalı · dayanak | Öneri · katman | Adım · ADR |
|---|---|---|---|---|---|
| E1 | Tuval ve zaman çizelgesi erişilebilirlik ağacında yok. Panel tarafında delikler `aria-hidden` (`app.tsx:62`, `:64`). Yüzeyde `accessibilityRole`, `accessibilityChildren` ya da başka NSAccessibility yöntemi yok (`view.rs`). Zaman kodu, cetvel ve oynatma kafası yalnızca piksel. Ekran okuyucu oynatma konumunu yalnızca durum çubuğundan ("kare 27 · 98fd…") alabiliyor. VoiceOver canlı denenmedi (§6) | kusur | §12: motorun çizdiği denetimler NSAccessibility öğeleridir, adları panellerdekiyle aynı (A7) | `SurfaceView` bir `NSAccessibilityElement` ağacı verir: tuval (yaprak, boyutu ve ölçeği), zaman çizelgesi (konum: zaman kodu, değer ayarlanabilir öğe, ←→ ile adım). Klipler ve işaretler geldikçe çocuk öğe (`view.rs`, `shell.rs`) | A7.1 (prompt §5'te var) |
| E2 | Tarayıcıda odak "Oynat" düğmesindeyken ← → Home End gönderildi: **0 komut**. Odak gövdedeyken aynı tuşlar 4/4 komut gönderdi. Neden: `useKeys` odak gövdede değilse çıkıyor (`app.tsx:30`). Tab sırası Aç… → Oynat → Sahneler → Katmanlar, sonra başa dönüyor. Tuval ve zaman çizelgesi bu sırada yok; esc odağı tuvale döndürmüyor. Canlı uygulamada tuvale tıklayınca 23 tuş adımı oynatma kafasını yürüttü (yüzey `keyDown:`). Yani dönüş yalnızca fareyle | engel | §8: her eylem klavyeyle yapılabilir; odak halkası her zaman görünür | Taşıma tuşları bir metin alanı odakta değilse her yerde çalışsın; listede ↑↓ listenin kalsın, ←→ Home End ␣ oynatmanın olsun. Yüzey Tab döngüsüne girsin (`canBecomeKeyView`, `nextKeyView`); esc odağı tuvale versin (`app.tsx`, `view.rs`) | A7.1 |
| E3 | Yüzey ilk yanıtlayıcı olunca odak göstergesi yok. Panelde halka var: 2 px, `ring` token'ı, koyu temada hesapla yaklaşık 6,2:1 | cila | §8: odak halkası her zaman görünür | Yüzey odaktayken tuvalin ya da zaman çizelgesinin çevresine `ring` (`draw.rs`) | A7.1 |
| E4 | Koddan: yüzey azaltılmış hareket tercihini açılışta ve görünüm değişince okuyor (`shell.rs:534`, `:559`). Uygulama açıkken tercih değişirse sonraki görünüm değişimine kadar fark etmiyor; `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification` dinlenmiyor. Panel CSS ile anında uyuyor (`ui.css`, `prefers-reduced-motion`) | cila | §3.2: azaltılmış harekette yalnızca solma | Bildirimi dinle; tercihi orada yenile (`shell.rs`) | A7.1 |
| E5 | Koddan: artırılmış kontrast hiçbir yerde karşılanmıyor. `tokens.css` ve `ui.css`'te `prefers-contrast` yok; yüzeyin `palette()`'i yüksek kontrastlı görünümü düz koyu ya da açığa eşliyor (`shell.rs:522`) | kusur | Sistem kontrast tercihine uyum (HIG, erişilebilirlik). §8 yalnızca 4,5:1 ve 3:1 tabanını tanımlıyor | Token setine yüksek kontrast varyantı (çizgi, kenar, ikincil metin), panelde `prefers-contrast: more`, yüzeyde `accessibilityDisplayShouldIncreaseContrast` | sonrası · K4 |
| E6 | Metin büyütme yolu yok. Panel yazıları 11–13 px sabit (ölçüm: 11 px kısayol, 12 px küçük, 13 px gövde); yüzey metni token boyutunda (zaman kodu 13, cetvel ve oynatma kafası 11 pt); web görünümü yakınlaştırması kapalı (S2) | kusur | Az gören kullanıcı arayüzü büyütebilmeli (HIG, erişilebilirlik) | Arayüz ölçeği kararı (K4): web görünümü yakınlaştırması ile yüzey metninin ölçeği birlikte, yerleşim token'larıyla | sonrası · K4 |
| E7 | `StatusItem`'da `warn` ve `error` aynı ikonu (uyarı) taşıyor, yalnızca renkle ayrılıyor (`packages/ui/src/status-bar.tsx:66`). `ok` durumu yalnızca ✓ ikonu, ekran okuyucuya sözle gitmiyor. Uygulama bugün yalnızca `ok` ve `error` kullanıyor | cila | §8 ve §5.2: renk tek başına bilgi taşımaz | `error` için ayrı ikon; ikonlara erişilebilir ad ("doğrulandı", "uyarı", "hata"), `packages/ui` | A7.1 |
| E8 | AX ağacında adsız üç `region` (özellikler bölümleri, `<section>`) ve panel başlıkları `banner` olarak çıkıyor (Chromium) | cila | Bölgelerin adı olur, başlık yer imi tek olur | `section`'lara `aria-labelledby` (başlıkları zaten var), `.d-head` için `header` yerine `div` (`app.tsx`) | A7.1 |

Doğru çalışanlar: hedefler en az 28 pt (Oynat 28 × 28, satırlar 28 pt; §12.2'nin 24 px hedefinin üstünde); "⌘O" ekran okuyucuda "komut o" diye okunuyor; listeler `listbox`/`option`, düğmeler adlı; panel azaltılmış harekete uyuyor.

### 4.4 Gecikme ve his

| # | Denendi → oldu | Önem | Olmalı · dayanak | Öneri · katman | Adım · ADR |
|---|---|---|---|---|---|
| G1 | Kurucunun gerçek girdisi, üç oturum (`NSEvent.timestamp` → `presentedTime`). Cetvelde sürükleme, 1495 adım: p50 30,7 ms (oturumlarda 30,2–36,4), p95 46,1 ms, en kötü 63,2 ms; ≤ 16 ms adım 0. Tuş adımı, 30 adım: p50 30,6 ms, en kötü 62,1 ms. A2.6'nın demosunda sürükleme p50 29,0 ms ölçülmüştü | kusur | Tuvalde girdiden görüntüye bir kare, 16 ms (`teknoloji-yigini.md` §4.2; ADR 0019 açık kalan) | A2.6 §4.4'ün yolları: olay anında render, doğrudan sunum, drawable sayısı. Ölçüm `present.input_ts` → `presented` | A7.1 (kapısı) |
| G2 | Hata metinleri kısmen ham ya da jargon. `çözülemedi: {:?}` ve `belge okunamadı: {e:?}` Rust'ın hata yapısını olduğu gibi yazıyor (`engine.rs:326`, `:364`); "belgede bu hash'li bir varlık yok" (`engine.rs:346`); eksik varlık metni belgenin iç notunu da taşıyor ("dosya depo dışında (ADR 0020)"). Eksik varlık metni (tek varlıkla 790 px) 1200 pt'de tam, 900 pt'de %79'u, 720 pt'de %62'si görünüyor. İpucu ya da kopyalama yolu yok | kusur | Hata ne olduğunu ve ne yapılacağını söyler; kullanıcı tam metne ulaşır (A2.6 demosunun 1. bulgusunun devamı) | Her hata için Türkçe cümle + eylem; ham hata yalnızca günlükte. Durum çubuğundaki hata tıklanınca tam metin (`StatusItem` eylemi ya da `Notice`) (`engine.rs`, `shell.rs`, `app.tsx`) | A7.1 |
| G3 | Panel köprüye ulaşamayınca kendini besleyen bir hata döngüsüne giriyor: `reportErrors` (`bridge.ts:23`) her reddi `send` ile bildiriyor; `send` de reddedilince yeni bir `unhandledrejection` doğuyor. Panel tarayıcıda köprüsüz açılınca bölme yanıt vermez oldu. Gerçek uygulamada köprü bir çağrıyı reddederse aynı yol | kusur | Hata bildirimi kendi hatasını yutar; döngü yok | `send`'in sözü `catch` ile kapanır; `report` yeniden girişe kapalı (bayrak) ve oran sınırlı (`apps/desktop/src/bridge.ts`); köprüsüz geliştirme sunucusu için test | A7.1 |
| G4 | Durum çubuğu geliştirici kaydını gösteriyor: "Metal · Apple M5 Pro · macOS 27.0.1 (26A434)" ve "atelier-render 0.0.0 · vello 0.11.0 · 5,473 ms". Kod adı kullanıcıya çıkıyor | kusur | §9: durum çubuğunda kanıt (değişen ve aynı kalan kareler, hash), kalite kapısı, kredi, kayıt durumu. Kod adı kullanıcıya çıkmaz (ADR 0012) | Render kaydı kanıtın ayrıntısına (`Proof` bileşeninin açılır kısmı); durum çubuğunda §9'un dört öğesi (`app.tsx`) | A7.1 |
| G5 | Boşta, örtülü pencerede süreç %1,3–1,6 CPU kullanıyor (`top`, 2 sn aralıklı 5 örnek). Boşta sunum yok (boşta geçen 39 sn'de 0 sunum), ama `CADisplayLink` 120 Hz'de sürekli çalışıyor | cila | Boştaki uygulama uyanmaz | Oynatma, sarma ya da animasyon yokken bağlantıyı duraklat (`view.rs`, `shell.rs::tick`) | A7.1 |
| G6 | Cetvelin son etiketi ("0:02") pencerenin sağ kenarına değiyor: etiket son çentikte ortalı, çentik kenardan `space.m` içeride (`layout.rs:247`, `draw.rs`) | cila | Etiket tuvalin ya da pencerenin kenarında kesilmez | Son etiketi çentiğin soluna hizala, ya da şeridin sağına etiket payı bırak | A7.1 |

Doğru çalışanlar: panel tıklamaları boyamaya 16–24 ms (Chromium, üretim paketi, n = 7; §14.4'ün 100 ms bütçesi); pencere kurulumdan 145–177 ms sonra, ilk kare ve panel hazırken gösteriliyor (n = 6); boşta yüzey sunmuyor; Dock'ta saydam aurmotion simgesi.

### 4.5 Görsel dil

| # | Denendi → oldu | Önem | Olmalı · dayanak | Öneri · katman | Adım · ADR |
|---|---|---|---|---|---|
| V1 | Pencere başlığı gizli (`hiddenTitle`). Belge adı yalnızca HTML başlıkta. Pencere menüsünde ve Mission Control'de pencere "aurmotion" adını taşıyor, belgenin adını değil. Temsil edilen dosya (`representedURL`: ⌘-tıkla yol menüsü, başlıktaki belge ikonu) yok | cila | Mac'te belge penceresi belgenin adını taşır (HIG, pencereler) | Pencere başlığı belge adı (gizli kalsa da menüde ve Mission Control'de görünür); `representedURL` (`shell.rs`) | A7.1 |

Doğru çalışanlar: büyük harf yok (`ui.css` ve `app.css`'te `uppercase` yok); yazı sistem fontu (`-apple-system` 11–13 px, değerler `ui-monospace`); renk yalnızca durumda (✓ yeşil, hata kırmızı); panel açık temaya geçiyor (tarayıcıda `prefers-color-scheme: light` ile ölçüldü); yerleşim, boşluk ve yarıçap token'dan (`test/rules.test.ts`); Dock simgesi saydam zeminde ve çalışma noktası doğru.

## 5. Açık kararlar

ADR ya da tasarım sistemi kararı isteyenler. Öneriler bu oturumundur; karar kurucunundur.

**K1. Sürekli ölçek (ADR 0068 §2'yi yeniden açar).** Seçenekler:

- **(a) Tam sayı ölçek kalır (bugün).** Her ekran pikseli bir texelin kodudur ya da tam bir bloğun ortalamasıdır. Bedeli S1'deki alan kaybı: %25–31.
- **(b) Ekranda filtreli ara ölçek; kanıt kipi korunur.** "Sığdır" kesirli bir k ile çizer. %100 ve tam sayı katlar bugünkü yoldan geçer; ADR 0068 §3'ün (b) maddesi zaten yalnızca 1:1'i bağlar, (a) maddesi dokudur ve değişmez. Filtre:
  - küçültmede alan ortalaması: bugünkü 1:n ortalamasının kesirli genellemesi, piksel başına yaklaşık (⌈1/k⌉ + 1)² texel;
  - büyütmede bilineer (4 `textureLoad`) ya da Mitchell–Netravali (16);
  - `Rgba16Uint` örnekleyiciyle filtrelenemez, filtre `present.wgsl`'de elle yazılır;
  - ortalamanın doğrusal ışıkta mı kodlanmış değerde mi yapılacağı da kararın parçası (bugünkü 1:n kodlanmış değerde ortalıyor).

  Bedel A7.1'de ölçülür (A2.6'da çizim p50 0,16–0,27 ms). Motor yeniden render etmez, doku aynı kalır. Dört kurala etkisi: kural 1'de boyutlandırma işlemi yalnızca çizimi yeniler, kare zaten dokudadır; kural 2–4 bu karardan etkilenmez. Yaprağın kenarı tam piksele oturur, örnekleme kesirlidir. Durum çubuğu ölçeği yazar ("sığdır · %178 · ekranda filtreli"); %100'e tek tuş.
- **(c) Motoru görünüm çözünürlüğünde yeniden render etmek.** Ekrandaki kare filmin karesi olmaz, hash değişir; "önizleme için ayrı çizim yolu yok" kuralını çiğner. Önerilmez.

Öneri (b). Bu, §12.1'deki "%62" gösterimiyle ADR 0068 arasındaki çelişkiyi de kapatır.

**K2. "%100"ün anlamı (ADR 0068).** Bugün 1:1 bir aygıt pikselidir: Retina'da 1280 × 720 film 640 × 360 pt görünür. Öneri: kullanıcının %100'ü 1 film pikseli = 1 pt olsun; Retina'da bu 2:1'dir, yani tam sayı ölçek, ve kanıt korunur. Aygıt pikseli 1:1 ayrı bir kip ("piksel piksel") olarak kalsın.

**K3. Küçük pencerede paneller (tasarım sistemi §9).** 720 × 480'de tuval 220 × 182 pt'ye iniyor. Seçenekler: kenar çubuğunu ve özellikleri kısayolla gizlemek; belirli bir genişliğin altında birini kendiliğinden kapatmak; ya da en küçük boyutu yükseltmek. Belge kararı; ADR gerekmez.

> Karar (A7.2, kurucu devri, 2026-10-25): kısayolla gizlemek; kendiliğinden kapanma yok, en küçük boyut aynı (`tasarim-sistemi.md` §9, gerekçesi [ADR 0091](adr/0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §3). Kod A7.3'te.

**K4. Yüksek kontrast ve arayüz ölçeği (tasarım sistemi §8, ADR 0026'nın token hattı).** §8 bugün kontrast tabanını ve azaltılmış hareketi tanımlıyor; artırılmış kontrast ve metin boyutu tanımlı değil. Token setine yüksek kontrast varyantı ve bir arayüz ölçeği (web görünümü yakınlaştırması ile yüzey metni birlikte) için karar gerekiyor. ADR.

> Karar (A7.2, kurucu devri, 2026-10-25): [ADR 0091](adr/0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §4; uygulaması yol haritasında 7.5.

**K5. Kendi menü ağacı (ADR 0067'ye ek).** Tauri'nin varsayılan menüsü kapatılır, menü Türkçe ve uygulamanın komutlarıyla kurulur (P4). Küçük bir karar; ADR 0067'nin "görünen ad" maddesine ek olarak yazılabilir.

## 6. Ölçülmeyenler

- **Tam ekran ve VoiceOver canlı denenmedi.** Kurucu ikinci turun bu adımlarına geçmedi. Koddan beklenen: tam ekranda trafik ışıkları gizlenir, ama panel ışıkların genişliğini (`lights_width`, 69 pt) yine ayırırsa "Aç…" düğmesinin solunda 81 pt boşluk kalır. Bunu A7.1 tam ekranda doğrulamalı.
- **Açık tema ve artırılmış kontrastta yüzey.** Panelin açık teması tarayıcıda ölçüldü; yüzeyin açık paleti koddan (`palette()`). İkisinin aynı anda geçtiği canlı doğrulanmadı.
- **1× ekran, çoklu ekran, ekranlar arası taşıma.** Tek ekran vardı. Kodda ölçek değişimi `viewDidChangeBackingProperties` → `update_scale` ile karşılanıyor; S1'in 1× sayıları hesaptır.
- **Panel gecikmesi WKWebView'da ve projeksiyon yükü altında.** Release'te web denetçisi yok; tarayıcı ölçümü projeksiyonun oynatmadaki 30/sn olaylarını içermiyor. Tarayıcı bölmesi gizlenince Event Timing değerleri yaklaşık 1000 ms'ye çıktı (arka plan kısması); o örnekler atıldı.
- **Dikiş sayımı.** Canlı boyutlandırmada eflatun sayımı bu oturumda yapılmadı; A7.1'in kapısıdır (`measure/run.sh seam`).
- **En küçük pencere görüntüsü.** P5'in sayıları `layout::sheet` hesabıdır; kurucu pencereyi en fazla 888 pt genişliğe indirdi.
