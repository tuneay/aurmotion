# apps/desktop

Masaüstü uygulaması (A2.6 görüntüleyicisi, A7.1'in zaman çizelgesi ve tuvali): Tauri 2 kabuğu, motorun tek Metal yüzeyde çizdiği tuval ve zaman çizelgesi, token'larla çizilen yerli alt pencereler, `packages/ui` bileşenleriyle React paneller; düzenleme operasyon günlüğünden; hesap (A8.2) AuthKit ile. Kararlar: [ADR 0067](../../docs/adr/0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md) (iskelet, köprü, CI), [ADR 0068](../../docs/adr/0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md) (sunum yolu, bit eşitliği), [ADR 0072](../../docs/adr/0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md) (yerli çizim, alt pencereler, girdiden görüntüye), [ADR 0073](../../docs/adr/0073-masaustunde-duzenleme-gunluk-ve-kanit.md) (düzenleme, kanıt, öneriler), [ADR 0079](../../docs/adr/0079-kimlik-akisi-ve-belirtec-saklama.md) (giriş, belirteçler, anahtar zinciri), [ADR 0090](../../docs/adr/0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md) (proje paketi), [ADR 0091](../../docs/adr/0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) (eşitleme, K3, K4, boşta görüntü bağı); kurallar [ADR 0019](../../docs/adr/0019-mac-kabugu-tauri-kalir.md). Ölçümler [`docs/a2.6-goruntuleyici-raporu.md`](../../docs/a2.6-goruntuleyici-raporu.md), [`docs/a7.1-zaman-cizelgesi-ve-tuval-raporu.md`](../../docs/a7.1-zaman-cizelgesi-ve-tuval-raporu.md), [`docs/a7.2-proje-paketi-raporu.md`](../../docs/a7.2-proje-paketi-raporu.md).

## Yapı

| Yer | İş |
|---|---|
| `src-tauri/src/bridge.rs` | Köprünün tipleri: `Projection` (belge, oynatma, kare ve kanıtı, seçim ve geçmiş, tuval durumu, bulgular), `Command` (oynatma, düzenleme, geri al, palet, görünüm, gecikme sondası), `Layout`; JSON Schema. `packages/types/src/desktop.ts` bundan üretilir |
| `src-tauri/src/edit.rs` | Açık belgenin dalı: tipli `set` kayıtları kabul hattından, geri al ters kayıt, sürükleme koşusu tek girdi (ADR 0073); kayıttan sonraki durum hash'leri, geçmişin değişen ilk konumu, paketten yeniden başlama (`Editor::resume`) |
| `src-tauri/src/package.rs` | Proje paketi (ADR 0090): `manifest.json`, `project.sqlite` (kayıtlar, anlık görüntüler, sürümler, geçmiş; ayarlar sabit), `assets/ab/cd/<BLAKE3>`, `cache/frames.sqlite` (kare hash'leri, derleme ve render kaydı anahtarıyla); oluştur, aç (denetimli yeniden oynatma), yaz, sürüm, kopya |
| `src-tauri/src/proof.rs` | Kanıt: durum başına kare hash'leri, değişen, aynı kalan ve kapsam dışında değişen kareler; kapsam çözücünün çapalarından |
| `src-tauri/src/session.rs` | Açık film (pencere dışı): dal, durum, çözüm, izler, seçim, kanıt, işaretler (linter bulguları ve eleştiriler), yönetmen anının beş adımı; paketi varsa her kabul edilen kaydı yazar, kare hash'lerini önbelleğe koyar ve oradan doldurur, paket olarak kaydeder |
| `src-tauri/src/tracks.rs` | Zaman çizelgesinin modeli: iz başına rol, kareler, anahtar kareler, giriş eğrisi (`atelier_solver::Curve`) |
| `src-tauri/src/engine.rs` | Motor iş parçacığı: belge ya da paket açma (varlıklar BLAKE3 ile eşlenir; paketinkiler deposundan; verilmeyenler belgenin yanında ve üst klasörlerdeki `fonts/` altında hash'le aranır, pakete kopyalanır), her cevaptan sonra ana iş parçacığını uyandırma, derlemenin kimliği (yürütülebilir dosyanın BLAKE3'ü), karşılaştırılan durumların belgeleri, istenen kareler `render_frame` ile (önce katman sınırları, sonra hedef, ileri pencere, kanıtın kareleri), küçük resimler |
| `src-tauri/src/cache.rs` | Kare önbelleği: durum ve kare anahtarlı kodlar, hash, kayıt; 1 GiB bütçe, önce başka durumların kareleri düşer |
| `src-tauri/src/time.rs` | Zaman kodları, oynatma saati, `motion.drag` izleyicisi, vuruş kareleri, arayüz hareket token'larının süresi ve eğrisi |
| `src-tauri/src/layout.rs` | Pencere bölgeleri (§9), yaprağın sürekli ölçeği (`Scale`: tam sayı büyütme, küçültme, oran) ve yakınlaştırma basamakları, zaman çizelgesi geometrisi (§12.2) |
| `src-tauri/src/draw.rs` | Görüntü listesi (dörtgenler, kare, metin, ikon; kırpmalarıyla) ve hedefler: §12'nin her öğesi |
| `src-tauri/src/present.rs`, `present.wgsl` | Tek pipeline: düz ve halka dörtgenler, kare (`Rgba16Uint`, `textureLoad`; tam sayı büyütmede kodlar, başka ölçekte doğrusal ışıkta alan ortalaması), örtüler, Oklab gradyanı, gölge, çizgi parçası, karo, dama, gradyanlı ikon; parti başına kırpma |
| `src-tauri/src/icons.rs` | `packages/ui/icons.json`'un SVG yolları (yay dahil) |
| `src-tauri/src/compose.rs` | Görüntü listesinden partiler: metin ve ikon rasterleri (macOS) |
| `src-tauri/src/glyph.rs` | İkonlar CoreGraphics'le örtü dokusuna; alt pencereler için `NSBezierPath` (macOS) |
| `src-tauri/src/chrome.rs` | Alt pencereler: ipucu, öneri kartı, palet (gerçek `NSTextField`) ve perdesi, zemin menüsü; kenarlıksız `NSPanel`, token'la çizilen görünüm, kabuğun tick'inde yaylar (macOS) |
| `src-tauri/src/view.rs` | `SurfaceView`: `CAMetalLayer`, `CADisplayLink` (boşta durur), `presentsWithTransaction`, girdi, `hitTest:`, erişilebilirlik öğeleri, etkileşimde eşitlemesiz sunum (macOS) |
| `src-tauri/src/text.rs` | Sistem fontuyla metin: AppKit bitmap'i → örtü dokusu, önbellekli; ölçüm (macOS) |
| `src-tauri/src/shell.rs`, `shell/input.rs`, `shell/paint.rs`, `shell/menu.rs` | Tauri penceresi, kurulum, komutlar, projeksiyon, motorla eşgüdüm, tick, ölçüm betiği, klavyenin tuval ile panel arasında gidişi, çıkışta bırakma; girdi, palet komutları, alt pencerelerin istekleri; çizim ve sunum, erişilebilirlik verisi; Türkçe menü (macOS) |
| `src-tauri/src/snapshot.rs` | Ekran dışı anlık görüntüler: yüzey ve alt pencereler, pencere açmadan (macOS) |
| `src-tauri/src/dialog.rs` | `NSOpenPanel` (paket klasörü de seçilir) ve `NSSavePanel` (macOS) |
| `src-tauri/src/telemetry.rs` | JSONL ölçüm günlüğü (`ATELIER_DESKTOP_LOG`) |
| `src-tauri/src/account.rs`, `account/` | Hesap (ADR 0079): PKCE, yetki adresi, WorkOS'la takas ve yenileme, `/me`, çıkış, çevrimdışı (saf, Linux'ta da testli); `callback.rs` loopback dinleyicisi; `http.rs` `NSURLSession`, `keychain.rs` Security.framework, `worker.rs` hesabın iş parçacığı (macOS); `fake.rs` testlerin WorkOS'u ve API'si |
| `src/` | Panel: `app.tsx` (başlık çubuğu ve hesap denetimi, sahneler, düzenlenebilir özellikler, durum çubuğunda kanıt, hata ve çevrimdışı), `account.ts` (rol adları, kişi rengi; saf, testli), `bridge.ts` (olaylar ve komutlar, sınırlı hata bildirimi), `keys.ts` (odağa göre tuşlar, Tab sırası, sürükleme bölgesi; saf, testli), `latency.ts` (§14.4'ün "ui" sondası), `app.css` (yerleşim, yalnızca token) |
| `examples/first-frame.critiques.json` | Örnek eleştiri (A4.1 şeması): ilk-kare belgesi için, kartı ve yönetmen anını sınar |
| `measure/analyze.py` | Bir koşu günlüğünü özetler |
| `src-tauri/tests/presented.rs` | Bit eşitliği: üç belgenin her karesi |
| `src-tauri/tests/package.rs` | Çökme sonrası kurtarma: yazan alt süreç SIGKILL ile öldürülür, WAL kesilir, her açılış doğru hash'te; kurtarılan durumun kareleri bit bit aynı (GPU). `measure` (`--ignored`): yazma, açılış ve N'nin ölçümü |
| `src-tauri/tests/snapshot.rs` | Ana iş parçacığında (kendi `main`'i): yüzey ve alt pencereler iki temada, yönetmen anı gerçek kare hash'leriyle; `ATELIER_SNAPSHOT_DIR` PNG'leri yazar |

## Komutlar

```bash
pnpm --filter @atelier/desktop build                     # paneli dist/ altına derler; cargo bunu gömer
cargo run -p atelier-desktop -- <belge.json|paket.aurmotion> [varlık…] [eleştiriler.critiques.json]   # uygulamayı açar (macOS)
cargo test -p atelier-desktop                            # saf parçalar ve bit eşitliği (GPU gerekir)
apps/desktop/measure/run.sh play|scrub|seam|exit|idle <çıktı dizini> <belge> [varlık…]   # ölçüm koşuları ve çıkış nöbeti, --release ikilisiyle
cargo test --release -p atelier-desktop --test package -- --ignored --nocapture   # paketin yazma ve açılış ölçümü
python3 -I apps/desktop/measure/analyze.py run.jsonl     # bir günlüğü özetler
```

Hesap (ortam değişkenleri): `WORKOS_CLIENT_ID` ve `ATELIER_API_URL` verilirse başlık çubuğunda giriş görünür; `ATELIER_AUTH_URL` WorkOS API'sini (testlerde sahtesi), `ATELIER_AUTH_PORT` loopback portunu (varsayılan boş port; WorkOS ortamı yalnızca sabit portu kabul ederse) değiştirir. Uygulama hiçbir zaman WorkOS API anahtarı okumaz.

Ölçüm düğmeleri (ortam değişkenleri): `ATELIER_DESKTOP_LOG=<dosya>` JSONL günlüğü; `ATELIER_DESKTOP_RUN=wait:2,play:8,scrub:4,stress:8,fullscreen,quit` betikli koşu (`close` pencereyi kişi gibi kapatır; `idle:N` görüntü bağının durmasına izin verir, `edit` bir düzenleme yapar, `save:<yol>` paket olarak kaydeder); `ATELIER_DESKTOP_IDLE=0` görüntü bağını boşta da çalıştırır (karşılaştırma); `ATELIER_DESKTOP_EVENT_RENDER=0` girdiyi tick'te çizer (karşılaştırma için), `ATELIER_DESKTOP_SYNC=0` drawable'ı hep eşitlemesiz sunar; `ATELIER_DESKTOP_SEAM=1` pencere zemini ve web görünümünün sayfa altı eflatun, arkada siyah zemin penceresi (ekran kaydında dikiş sayımı, P1'in `seam.py`'si; `=window` yalnızca pencere zemini); `ATELIER_DESKTOP_DRAWABLES=2` drawable sayısı. Kabuktan başlatılan uygulama kendini öne alır: örtülü bir pencerenin katmanı bileştirilmez ve `presentedTime` vermez; `env` olayı pencerenin görünürlüğünü yazar, `analyze.py` sayar.

`cargo run` paneli bulamazsa (`dist/` yok) önce paneli derle. Geliştirme sunucusu (`pnpm --filter @atelier/desktop dev`, 3300) yalnızca paneli tarayıcıda görmek içindir; köprü olmadan boş projeksiyonu gösterir.

## Kurallar

- **Varlıklar hash'le bulunur, adla değil.** Verilen dosya belgedeki bir hash'e eşleşmezse adıyla reddedilir; verilmeyen varlık belgenin klasöründe ve üst klasörlerdeki `fonts/` altında (üç kat derin, gizli girdiler ve 64 MB üstü atlanır) hash'le aranır; bulunamayan sözle söylenir ve seçiciden açılan belge için seçici yeniden açılır. Tahmin yok.
- **Karenin tek kaynağı motordur.** Tuvaldeki kare `atelier_engine::render_frame`'in verdiği karedir; önbellek de odur. Önizleme için ayrı çizim yolu yazma. Bit eşitliği testi (`presented.rs`) cırcırdır.
- **Dört kural** (ADR 0019, ADR 0067): boyutlandırmada yüzey aynı Core Animation işleminde çizer; web görünümü ekran boyutunda ve sol üste sabit, iki eksende de boyutlanmaz, görünen boyut `layout` olayıyla panele gider ve panel `--visible-width`/`--visible-height`'a göre yerleşir; pencere ilk kare sunulup panel `ready` diyene kadar gizli; tuvalin üstüne HTML çıkmaz (yüzey panellerin üstündedir ve onların sütunlarında saydamdır).
- **Yeniden giren AppKit çağrıları:** kabuğun durumu borçken `with` atlar. Pencereyi kabuğun içinden boyutlandırma (betikli stres) `pending_frame` ile tick'in dışında yapılır; yoksa boyutlandırmanın eşzamanlı sunumu kabuğa ulaşmaz ve kare bayat kalır (ilk dikiş kaydı bunu gösterdi).
- **Her sayı bir token'dan.** Yerleşim, yarıçap, boşluk, tip ölçeği `atelier-tokens`'tan; panelde `tokens.css`. `test/rules.test.ts` panelin CSS'inde ham değer bırakmaz. Çerçevenin varsayılan yayı yok: oynatma kafası `motion.drag`'tir.
- **Köprü tipleri Rust'ta.** Yeni alan `bridge.rs`'e girer; `scripts/check.sh types` TypeScript'i yeniler ve bayatsa kırmızı olur. Panelde elle tip yok, `any` yok.
- **Paneller `packages/ui` bileşenleriyle.** Yeni bir bileşen gerekirse `packages/ui`'ye, aynı kurallarla. Arayüz yazısı sistem fontu; büyük harf yok; renk yalnızca durumda.
- **Yüzeyde metin sistem fontundan**, AppKit ve CoreText üzerinden; font dosyası pakete girmez (ADR 0024). Filmin fontları belgenin varlıklarıdır.
- **Ana iş parçacığı.** Kabuğun durumu `shell::with` ile alınır; meşgulken (AppKit'in yeniden giren çağrısı) atlanır. Tauri komutları `run_on_main_thread` ile gelir.
- **Çıkışta thread-local'da AppKit nesnesi kalmaz:** betiğin `quit`'i ve Tauri'nin `RunEvent::Exit`'i `shell::teardown`'u çağırır; kabuk, alt pencereler ve arka perde süreç bitmeden ana iş parçacığında bırakılır. Thread-local yıkıcısında panik süreci abort eder (A2.6'nın ara derlemesindeki çökme). `run.sh exit` iki çıkışı da denetler: çıkış kodu 0, yeni çökme kaydı yok, bir `teardown` olayı; her koşu da aynı denetimden geçer.
- **`unsafe` yalnızca AppKit, Core Animation ve Metal sınırında**, `// SAFETY:` yorumuyla; `lib.rs` izni yalnızca macOS'ta verir.
- **Ölçüm değişmez sayılar koymaz:** süreler ve sayımlar `telemetry`'ye yazılır, `analyze.py` özetler, rapor sayıları oradan alır.
- **Düzenleme yalnızca kabul hattından** (ADR 0073): her yazma `edit::Editor`'dan geçen bir kayıttır; kabuk belgeyi elle değiştirmez. Geri al ters kayıttır, günlük kısalmaz.
- **Paket yalnızca kabul edileni yazar** (ADR 0090): `Session::take` kaydı her şeyden önce `Package::commit` ile tek işlemde yazar (kayıtlar, durum hash'leri, geçmişin değişen kısmı, zamanı gelmişse anlık görüntü). Başarısız yazma paketi olduğu gibi bırakır, sözle söylenir, sonraki yazma eksikleri yazar. Paketin ayarları (`PRAGMAS`) ve biçimi (`FORMAT`, `SCHEMA`) testle sabittir; biçim değişirse `FORMAT` artar.
- **Kayıt kimliği** dalın kimliğinden, izlenen `seq`'ten ve son kabulden beri deneme sayısından türetilir; bir sayaçtan değil. Yeniden açılan dal tuttuğu kimliğe ilk sonucunu döner: çakışan kimlik bir düzenlemeyi sessizce düşürürdü.
- **Paket dosyasını tutar** (`locking_mode = exclusive`): aynı paket yeniden açılmadan (varlık eklerken de) açık film önce bırakılır (`Shell::open`); ikinci pencere sözle reddedilir.
- **Kare hash önbelleği ölçümdür:** anahtarı derlemenin kimliği ve render kaydının fontsuz hâlidir (`package::render_key`); başka anahtarın satırı okunmaz, eksik kare render edilir.
- **Boşta görüntü bağı durur** (ADR 0091 §5): `Shell::idle` doğruysa tick sonunda `CADisplayLink` duraklar. Kabuğa her giriş `with` üzerinden bağlantıyı en az bir tick çalıştırır; alt pencereler `chrome::with`, motor her cevaptan sonra `shell::wake` ile. Yeni bir giriş yolu bunlardan birinden girer; yoksa ekran bir sonraki girişe kadar güncellenmez.
- **Kanıt ölçülür, tahmin edilmez:** değişen ve aynı kalan kareler iki durumun bütün karelerinin hash'idir; kapsam yalnızca sızıntıyı adlandırır. Kapsam dışında değişen kare kanıtı düşürür ve sözle söylenir.
- **Yüzeyin her öğesi `draw.rs`'in listesinden:** yeni bir öğe listeye bir öğe ve bir hedef olarak girer; vuruş testi, ipucu ve erişilebilirlik aynı hedefi okur. Değerler token'dır; çizim testi geometriyi ve rengi denetler.
- **Alt pencere `NSPanel`'dir, `NSPopover` değil;** içerik `chrome.rs`'in görünümünde token'larla çizilir, gölgeyi görünüm çizer, hareket kabuğun tick'inde token yaylarıyla. Kart ve palet `packages/ui`'deki karşılıklarıyla aynı sözü ve klavyeyi taşır.
- **Yaprak sürekli ölçekte; bit eşitliği tam sayı büyütmede** (ADR 0072 §7): `Scale::Up(n)` kodları olduğu gibi gösterir ve `presented.rs`'in sözleşmesidir; `Down(n)` ve `Ratio(k)` doğrusal ışıkta alan ortalamasıdır. %100 bir film pikseli bir noktadır (`Scale::hundred`); kodları denetleyen bir test ölçeği açıkça `Up(1)`'e ya da %100'e alır, sığdırmaya güvenmez.
- **Klavye tuvale Tab'la girer, esc'le döner** (ADR 0072 §8): panelin tuş kuralı `keys.ts`'tedir ve testlidir; yüzey Tab'ı `focus` olayıyla panele geri verir. Menü öğelerinin kimlikleri paletin komutlarıdır (`shell/input.rs::run`); yazan bir tuş menü kısayolu olmaz.
- **Hata bir cümledir, ayrıntı arkasında** (`ProblemView`): ne olduğu ve ne yapılacağı Türkçe; yolu, kodu ve motorun sözü `detail`'de, ipucunda ve kopyada. Durum çubuğuna çıkan HTML açılır pencere zaman çizelgesinin altında kalır (kural 4): ayrıntı ipucunda ya da yerli bir alt penceredir.
- **Girdi geldiği anda çizilir; sürüklerken drawable tazelemeyi beklemez, oynatmada bekler** (ADR 0072). Bu politikayı değiştiren, oynatmanın sunum aralığını ve gerçek girdiyle gecikmeyi yeniden ölçer.
- **Belirteç yalnızca anahtar zincirinde ve bellekte** (ADR 0079): yenileme belirteci `com.aurmotion.desktop` / `workos-refresh-token` öğesinde, erişim belirteci bellekte; projeksiyona, günlüğe, hata ayrıntısına girmez (test). Giriş zorunlu değil; giriş yokken ya da çevrimdışıyken uygulama açılır ve çalışır.
- **Kurucunun ekranında ölçüm önce sorulur:** betikli koşular pencereyi öne alır ve odağı çeker; ekran kaydı ya da görüntü yalnızca uygulamanın penceresi önde ve perde açıkken alınır.

## Bilinçli sınırlar

- A7.3: tuvalde sürükleyerek taşıma ve tutamaklarla boyutlandırma; araç hapında metin, şekil, kalem; sürüm ağacının arayüzü (paketin sürümleri ve `state_at` hazır), önce/sonra, hash raporu; panelleri gizleme (K3, ADR 0091 §3); düz `.json`'da kapanışta kaydedilmemiş düzenlemeleri sorma.
- 7.5: yüksek kontrast ve arayüz ölçeği (K4, ADR 0091 §4). 7.6: uygulama paketi ve `.aurmotion` paket türü; o zamana kadar paket Finder'da klasördür.
- Kare hash önbelleği ve anlık görüntüler budanmaz.
- A7.4: yönetmenin önerisi eleştiri dosyasından gelir (`<belge>.critiques.json` ya da komut satırında); "Dal olarak dene" ve "Yönetmene sor" yok.
- Hesap (A8.2): organizasyon değiştirme yok (ilk organizasyona kapsanır); çevrimdışıyken ad gösterilmez (profil önbelleklenmez); operasyon günlüğünün `actor`'u hâlâ `local` (`edit.rs`; giriş yapan kişinin `users.id`'si A7.2'nin kalıcı günlüğüyle bağlanır).
- Ses katmanı belge modelinde yok (A5): dalga formunun çizimi testli, gösterilecek analiz yok.
- Tek tık ve tuşun girdiden görüntüye gecikmesi 16 ms'yi geçmiyor (A7.1 raporu §4.4); kabul edildi, deney A7.3'ün ilk işi (ADR 0091 §2); doğrudan drawable'a render ve 10 bit drawable R2'nin.
