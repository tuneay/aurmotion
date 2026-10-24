# 0067. `apps/desktop` iskeleti ve kabuk–motor köprüsü: Tauri 2 kabuğu macOS'ta, tek yüzey pencerenin tamamında, projeksiyon ve komutlar Rust'ta tanımlı ve TypeScript'e üretilir, motor kendi iş parçacığında

- **Durum:** Önerildi (A2.6 oturumu, 2026-10-24; kurucu onayı birleştirmede)
- **Tarih:** 2026-10-24
- **Kaynak:** [`teknoloji-yigini.md`](../teknoloji-yigini.md) §3.3 ve §3.6, [`tasarim-sistemi.md`](../tasarim-sistemi.md) §9 ve §12, [`a2.6-goruntuleyici-raporu.md`](../a2.6-goruntuleyici-raporu.md); [0006](0006-masaustu-tauri-react-yerli-yuzeyler.md), [0016](0016-rust-tiplerinden-json-schema-ve-typescript.md), [0019](0019-mac-kabugu-tauri-kalir.md), [0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md); `apps/desktop/`

## Bağlam

A2.6 uygulamayı ilk kez görünür kılar: Tauri 2 kabuğu, motorun çizdiği tuval ve zaman çizelgesi, `packages/ui` bileşenleriyle paneller; belge açma, oynatma ve sarma. [0019](0019-mac-kabugu-tauri-kalir.md)'un dört kuralı sabittir. Açık olan, kabuğun nasıl kurulacağıydı: yerli yüzeyle web görünümü pencereyi nasıl paylaşır, paneller motorla hangi sözleşmeyle konuşur, motor hangi iş parçacığında çalışır, crate Linux CI'ını nasıl etkilemez.

## Değerlendirilen seçenekler

- **Yüzey: iki `CAMetalLayer` (tuval ve zaman çizelgesi ayrı görünümler).** Her biri kendi dikdörtgeni; vuruş testi kolay. Ama §9'daki zaman çizelgesi pencerenin tüm genişliğinde, isim sütunu kenar çubuğunun altındadır; iki yüzey aynı işlemde iki ayrı drawable ister ve 0019'un birinci kuralı iki kez ölçülür.
- **Yüzey: tek `CAMetalLayer`, pencerenin tamamında, panellerin üstünde saydam.** Tuval ve zaman çizelgesi aynı karede ve aynı Core Animation işlemindedir; panellerin sütunlarında katman saydamdır ve web görünümü altından görünür; `hitTest:` o bölgelerde `nil` döner, olay web görünümüne geçer. Pencere büyüklüğü değişince tek bir drawable yeniden boyutlanır.
- **Web görünümü: pencereyle boyutlanır.** P1 bunun dikiş bıraktığını ölçtü.
- **Web görünümü: ekran yüksekliğinde, üste sabit, pencere kırpar** (0019 kural 2). Görünen yükseklik panele ayrıca bildirilmelidir.
- **Köprü tipleri: Tauri komutları ve olayları elle tiplenir.** `any` ve elle tip yasak.
- **Köprü tipleri: Rust'ta `Projection`, `Command` ve `Layout`, schemars ile JSON Schema, json-schema-to-typescript ile TypeScript** ([0016](0016-rust-tiplerinden-json-schema-ve-typescript.md)'nın hattı). Tek kaynak Rust; `check.sh types` tazeliği denetler.
- **Motor ana iş parçacığında.** 720p'de kare başına 5–15 ms, 4K'da 40–50 ms ana iş parçacığını bekletir; sarma sırasında girdi gecikir.
- **Motor kendi iş parçacığında.** `Renderer` orada kurulur, cihaz ve kuyruk ana iş parçacığına kopyalanır (wgpu'nun `Device` ve `Queue`'su `Clone + Send + Sync`); ana iş parçacığı istediği kareleri söyler, motor önce oynatma kafasındakini, sonra önündekileri çizer ve her kareyi kodlarıyla geri verir.
- **CI: crate workspace dışında** (P1'in deneyi gibi kendi workspace'i). Kilit dosyası ayrılır, sürümler iki yerde yaşar.
- **CI: crate workspace üyesi, macOS'a özgü bağımlılıklar `target.'cfg(target_os = "macos")'` altında.** Linux'ta crate köprü tipleri, zaman modeli, yerleşim, önbellek, motor iş parçacığı ve sunum hattı olarak derlenir ve test edilir; kabuk derlenmez. `atelier-desktop-schema` ikilisi her platformda çalışır.

## Karar

1. **`apps/desktop` açılır:** `src-tauri` crate'i `atelier-desktop` (kütüphane, `atelier-desktop` ve `atelier-desktop-schema` ikilileri) ve React paneli `@atelier/desktop` (Vite, `packages/ui`, `packages/tokens`, `packages/types`). Panel `dist/` olarak ikiliye gömülür (`custom-protocol`); bu yüzden macOS'ta `scripts/check.sh rust` Rust denetimlerinden önce paneli derler.
2. **Tek yüzey:** `SurfaceView`, pencerenin tamamını kaplayan, `CAMetalLayer` destekli bir `NSView`; tuval bölgesi ve zaman çizelgesi şeridi opak, panellerin sütunları saydam; `hitTest:` saydam bölgede `nil`. Boyutlandırmada yeni kare aynı Core Animation işleminde çizilir (`presentsWithTransaction`, commit, `waitUntilScheduled`, `present`; kural 1). **Web görünümü iki eksende de boyutlanmaz:** ekran boyutunda, pencerenin sol üst köşesine sabit (`ViewMinYMargin`), pencere kırpar; görünen genişlik ve yükseklik, ölçek ve pencere düğmelerinin genişliği `layout` olayıyla panele gider, panel kendini ona göre yerleştirir (kural 2; P1 yalnızca dikeyi sabitlemişti, tam genişlikteki paneller yatayda da şerit bıraktı, rapor §4.2). Pencere ilk kare sunulup panel `ready` diyene kadar gizlidir; komut satırında belge varsa ilk karesi de beklenir (ikisi de en çok 3 sn; kural 3). Tuvalin üstüne bu adımda hiçbir şey çıkmaz (kural 4).
3. **Köprü:** `apps/desktop/src-tauri/src/bridge.rs` tek kaynaktır. `Projection` (açık belge: film, sahneler, katmanlar ve özellikleri salt okunur, varlıklar; oynatma; gösterilen karenin numarası, hash'i ve render kaydı; önbellek; son hata) `projection` olayıyla her değişiminde bütün olarak yayımlanır. `Command` (`open_dialog`, `open`, `add_assets_dialog`, `play`, `pause`, `toggle_play`, `go_to`, `step`, `home`, `end`, `report`) `command` çağrısıyla gelir ve ana iş parçacığında işlenir. `Layout` `layout` olayıdır. `atelier-desktop-schema` JSON Schema'yı yazar; `packages/types/src/desktop.ts` ondan üretilir; `scripts/check.sh types` üçüncü çift olarak denetler. Panel belgeyi kopyalamaz; kendi durumu yalnızca seçili katmandır.
4. **Motor iş parçacığı:** `engine::Engine` `Renderer`'ı kendi iş parçacığında kurar; istenen kareler (hedef, sonra bir saniyelik ileri pencere) `atelier_engine::render_frame` ile çizilir ve `Frame::rgba16` kodları, `Frame::hash` ve render kaydıyla geri döner; sahne küçük resimleri en düşük öncelikle gelir. Belge açma render işçisinin kuralıyladır: dosyalar BLAKE3 ile belgedeki hash'lere eşlenir, eşleşmeyen adıyla reddedilir; verilmeyen varlık belgenin yanında ve üst klasörlerdeki `fonts/` altında (üç kat derin) hash'le aranır, bulunamayan sözle söylenir ve seçiciden açılan belge için seçici yeniden açılır. Tahmin yok: yalnızca belgedeki hash'e eşleşen dosya alınır.
5. **Paneller:** §14'ün editör kompozisyonundan başlık çubuğu, sahneler, özellikler ve durum çubuğu, yalnızca `packages/ui` bileşenleriyle; tuval ve zaman çizelgesi deliği yüzeyin altındadır. Durum çubuğundaki kanıt projeksiyondan gelir: karenin hash'i, arka uç, adaptör, işletim sistemi derlemesi, render kaydı. Yerleşim `--visible-height`'a göredir; web görünümü boyutlanmaz. Arayüz yazısı sistem fontudur ([0024](0024-arayuz-yazisi-sistem-fontu.md)); büyük harf yok; renk yalnızca durumda.
6. **CI:** crate workspace üyesidir; `tauri`, `tauri-build`, `objc2` ailesi ve `block2` yalnızca `cfg(target_os = "macos")` altındadır. Linux işleri saf parçaları derler ve test eder (sunum hattının GPU testleri lavapipe'ta koşar, [0033](0033-ci-gpu-testleri-yazilimsal-vulkan.md)); `types` işi şema ikilisini çalıştırır.
7. **Bağımlılıklar** (kurucu onayı 2026-10-24; sürümler P1 raporuyla aynı, hepsi tam sabit): tauri 2.12.5 ve tauri-build 2.7.4 (Apache-2.0 OR MIT; geçişli wry 0.57.1, tao 0.37.2 Apache-2.0), objc2 0.6.5 ve objc2-foundation 0.3.2 (MIT), objc2-app-kit, objc2-quartz-core, objc2-metal, objc2-core-graphics 0.3.2 (Zlib OR Apache-2.0 OR MIT), block2 0.6.2 (MIT); npm'de @tauri-apps/api 2.12.4 (Apache-2.0 OR MIT). wgpu workspace'inkidir (30.0.1). Tauri CLI ve dialog eklentisi kurulmaz: `cargo run` ve `vite build` yeter, açma paneli doğrudan `NSOpenPanel`'dir.
8. **Görünen ad ve kimlik:** `tauri.conf.json`'da `productName` "aurmotion", `identifier` `com.aurmotion.desktop` (kurucu kararı); kod adı `atelier` kalır ([0012](0012-kod-adi-ve-dil-kurallari.md)).

Belirleyici gerekçe: tek yüzey dört kuralı tek bir drawable ile sağlar ve §9'un tam genişlikteki zaman çizelgesini mümkün kılar; Rust'ta tanımlı köprü [0016](0016-rust-tiplerinden-json-schema-ve-typescript.md)'nın hattını değiştirmeden paneli tipli tutar; motor iş parçacığı sarma ve oynatmayı render süresinden bağımsız kılar; hedefe bağlı bağımlılıklar Linux işlerini olduğu gibi bırakır.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, macOS 27.0.1, 2026-10-24; [`a2.6-goruntuleyici-raporu.md`](../a2.6-goruntuleyici-raporu.md) §4): sekiz saniyelik programatik boyutlandırmada pencere içinde 0 eflatun piksel, 957 sunumun 957'si işlemin içinde; panelin yerleşim gecikmesi p50 13,4 ms, p95 30,4 ms; pencere kurulumdan 146–151 ms sonra, ilk kare ve panel hazırken gösterildi; 720p'de 24/30/60 fps'te sunum aralığı tam nominal, saatin gerisinde kare yok; 4K'da motor 37–40 ms/kare (R2); sentetik sarma p50 45,4 ms (16 ms kapısı A7'nin); RSS 720p'de 590–676 MB, 4K'da 2,1 GB; projeksiyon olayı oynatmada 30/sn, 3–7 KB.
- **Kazanç:**
  - Uygulama görünür: belge açılır, oynatılır, sarılır; tuval motorun karesidir.
  - Paneller elle tip olmadan, tek kaynaktan tiplenir; yeni bir alan Rust'ta eklenir ve `check.sh types` TypeScript'i bayat bulur.
  - Linux CI dokunulmadı; sunum hattının bit eşitliği testi orada da koşar.
- **Bedel:**
  - macOS'ta `check.sh rust` paneli derlemek için pnpm'e bağlıdır (Tauri paneli gömer); `rust` hedefi orada pnpm ister. Linux işi etkilenmez: `tauri`, `objc2` ve `block2` o hedefin bağımlılık grafiğinde yoktur (`cargo tree --target x86_64-unknown-linux-gnu`), crate köprü tipleri, zaman modeli, yerleşim, önbellek, motor iş parçacığı ve sunum hattı olarak derlenir, 21 birim testi ve bit eşitliği testi orada koşar; `build.rs` orada boştur.
  - Geçişli bağımlılıklar: kilit dosyasına 288 yeni crate ve 18 ek sürüm girdi (Tauri'nin ağacı); lisansları `cargo metadata` ile sayıldı: MIT ve/veya Apache-2.0 ağırlıklı, 18 Unicode-3.0, 11 Zlib/Apache/MIT, 5 MPL-2.0 (dosya düzeyinde; bağımlılık olarak sorunsuz), BSD-3-Clause, ISC, CC0; LGPL yalnızca "OR" seçeneği olarak bir crate'te. Kısıtlayıcı tek lisans yok.
  - Panel, pencereden önce boyanmazsa pencere onu bekler (en çok 3 sn): açılış panelin ilk boyamasına bağlıdır (ölçülen 146–151 ms).
  - Ana iş parçacığındaki durum `RefCell` içindedir; AppKit'in yeniden giren çağrıları (`setFrameSize:` içinden sunum) meşgul bulunca atlanır, sonraki tick telafi eder.
  - Projeksiyon her değişimde bütün olarak gider: oynatmada saniyede film hızı kadar olay. Ölçüldü, raporda.
  - Yüzey pencerenin tamamını kapladığı için panellerin üstüne gelen her yerli öğe (menü, ipucu) A7'de yüzeyin değil alt pencerenin işidir ([0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md)).
- **Yeniden açma koşulu:**
  - Kayıtta dört kurala rağmen bir dikiş.
  - Projeksiyonun olay yükü panel gecikmesini §14.4'ün 100 ms bütçesinin üstüne çıkarırsa: oynatma durumu ayrı, seyrek bir olay olur.
  - Windows ya da web kabuğu gelince köprü aynı kalır, yüzey o platformun yoludur.
