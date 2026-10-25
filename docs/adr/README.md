# Mimari Karar Kayıtları (ADR)

Her mimari karar burada, kısa [MADR](https://adr.github.io/madr/) biçiminde bir kayıt olarak tutulur (`docs/yol-haritasi.md` §0.5). Kayıt kararı ve gerekçesini sabitler; ayrıntı ilgili belgede kalır, kayıt ona bağlantı verir.

## Kurallar

- **Ne zaman:** Geri dönmesi pahalı olan her seçim bir ADR'dir: dil, çatı, veri formatı, protokol, üçüncü taraf hizmet, lint ve araç zinciri, lisans politikası. Bir adımın "bitti" tanımı bir karar içeriyorsa (ör. A2.5, P1), adım ADR'siyle kapanır.
- **Biçim:** [`sablon.md`](sablon.md). Bir sayfayı geçmez. Belgeler Türkçe, kod adları İngilizce.
- **Numara:** Dört haneli, sırayla, asla yeniden kullanılmaz. Dosya adı `NNNN-kisa-baslik.md` (ASCII).
- **Değişiklik:** Kabul edilmiş bir kararın özü değişmez; yeni bir ADR yazılır, eskisinin durumu "Yerini aldı: NNNN" olur. Yazım düzeltmesi ve bağlantı güncellemesi serbesttir.
- **Sıra:** Bir karar değişirse önce ilgili belge, sonra ADR, en son `docs/yol-haritasi.md` güncellenir.

## Dizin

| # | Karar | Durum |
|---|---|---|
| [0001](0001-motor-cekirdegi-rust.md) | Motor çekirdeği Rust; tipler Rust'ta tek kaynak | Kabul edildi |
| [0002](0002-niyet-belgesi.md) | Niyet belgesi: belge niyet ve kısıt saklar, anahtar kare çözücünün çıktısıdır | Kabul edildi |
| [0003](0003-semaya-bagli-operasyon-gunlugu.md) | Şemaya bağlı, olay kaynaklı operasyon günlüğü (CRDT değil) | Kabul edildi |
| [0004](0004-vello-ve-renderer-soyutlamasi.md) | 2D vektör: Vello, renderer soyutlamasının arkasında; Skia yedeği | Kabul edildi · kapı A2.5'te |
| [0005](0005-ara-renderer-yok.md) | Ara renderer yok; gerçek motor başsız başlar | Kabul edildi |
| [0006](0006-masaustu-tauri-react-yerli-yuzeyler.md) | Masaüstü: Tauri 2 + React paneller + yerli GPU yüzeyleri; karar kapısı | Kabul edildi · P1 kapısı geçti ([0019](0019-mac-kabugu-tauri-kalir.md)) |
| [0007](0007-once-macos.md) | Önce macOS | Kabul edildi |
| [0008](0008-beyin-bulutta-eller-masaustunde.md) | Yapay zekâ beyni bulutta, motor masaüstünde; çevrimdışı YZ yok | Kabul edildi |
| [0009](0009-aws-bulut-yigini.md) | Bulut: AWS (`eu-central-1`) yığını | Kabul edildi |
| [0010](0010-kredi-tabanli-fiyat.md) | Kredi tabanlı fiyat; kredi defteri bizde | Kabul edildi |
| [0011](0011-serif-odakli-ofl-font-stratejisi.md) | Serif odaklı OFL font kütüphanesi; SF Pro yok | Kabul edildi |
| [0012](0012-kod-adi-ve-dil-kurallari.md) | Kod adı `atelier`; dil kuralları | Kabul edildi |
| [0013](0013-typescript-bicimlendirme-ve-lint-biome.md) | TypeScript biçimlendirme ve lint: Biome | Kabul edildi |
| [0014](0014-referans-videolari-depo-disinda.md) | Referans videoları depo dışında, özetleri depoda | Kabul edildi |
| [0015](0015-urun-adi-aurmotion.md) | Ürün adı aurmotion; proje paketi uzantısı `.aurmotion` | Kabul edildi |
| [0016](0016-rust-tiplerinden-typescript-ve-json-schema.md) | Rust tiplerinden JSON Schema ve TypeScript: schemars + json-schema-to-typescript | Kabul edildi |
| [0017](0017-kanonik-kodlama-ve-zaman.md) | Kanonik kodlama: tam sayılı kanonik JSON; zaman milisaniye ve vuruş | Kabul edildi |
| [0018](0018-kisit-dili-fark-kisitlari.md) | Kısıt dili: fark kısıtları ve en erken çözüm | Kabul edildi |
| [0019](0019-mac-kabugu-tauri-kalir.md) | Mac kabuğu Tauri 2 olarak kalır; dört kompozisyon kuralı (P1) | Kabul edildi |
| [0020](0020-font-dosyalari-depo-disinda.md) | Font dosyaları depo dışında; manifest, lisans ve kartlar depoda | Kabul edildi |
| [0021](0021-ses-cozme-ve-kendi-dsp.md) | Ses çözme symphonia ile; loudness, gerçek tepe ve tempo kendi DSP'mizle | Kabul edildi |
| [0022](0022-niyet-belgesi-ayristiricisi.md) | Niyet belgesi ayrıştırıcısı: kendi katı JSON okuyucumuz, serde yalnızca tipleme; Unicode 16.0.0 tabloları sabit | Kabul edildi |
| [0023](0023-logo-anahtar.md) | Logo: Anahtar simgesi, Kutup gradyanı, Hanken Grotesk kelime işareti | Kabul edildi |
| [0024](0024-arayuz-yazisi-sistem-fontu.md) | Arayüz yazısı: macOS sistem fontu (SF Pro, SF Mono) yalnızca işletim sistemi üzerinden; filmde ve logoda yok | Kabul edildi |
| [0025](0025-arayuz-gorsel-dili.md) | Arayüz görsel dili: tek nötr düzlem, dört renk anlamı, büyük harf yok, kendi hareket token'larımız | Kabul edildi |
| [0026](0026-tasarim-tokenlari-tek-kaynak.md) | Tasarım token'ları: tek kaynak `packages/tokens/tokens.json`; TypeScript, CSS ve Rust üretilir | Kabul edildi |
| [0027](0027-zaman-cozucusu.md) | Zaman çözücüsü: artımlı en uzun yol, çelişki raporu tipi `atelier-doc`'ta, öneriler yazılabilir yollarda | Kabul edildi |
| [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) | Primitif sözleşmesi ve hareket kütüphanesi veri dosyaları `atelier-motion`'da; linter `atelier-perception`'da | Kabul edildi |
| [0029](0029-kodlu-primitifler-birinci-sinif.md) | Kodlu primitifler birinci sınıf: Claude her filme özel kod yazar, motorun sözleşmeleri içinde; P5 ve A4.3 | Kabul edildi |
| [0030](0030-degerlendirici-ve-cozulmus-sahne.md) | Değerlendirici `atelier-eval`'de; çözülmüş sahne, çizim sırası (sonraki kardeş üstte), `solid@1` ve `mark@1`'in en küçük anlamı | Kabul edildi |
| [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md) | Render grafiği ve kompozitör: Vello yalnızca kapsama çizer; R0 çalışma uzayı doğrusal Rec.709, f32; vektör varlık SVG silueti | Kabul edildi |
| [0032](0032-png-cikti-ve-render-kaydi.md) | PNG çıktı: 16 bit RGB, sRGB; kodlama GPU'da, niceleme CPU'da; render kaydı | Kabul edildi |
| [0033](0033-ci-gpu-testleri-yazilimsal-vulkan.md) | CI'da GPU testleri yazılımsal Vulkan'da (Mesa lavapipe) koşar; asla atlanmaz | Kabul edildi |
| [0034](0034-varlik-ustalastirma.md) | Varlık ustalaştırma: yüklenen her şey canlandırılabilir bileşene dönüşür; sadakat kapısı, köken, uydurma yok (P10) | Kabul edildi |
| [0035](0035-film-dili-sema-1e.md) | Filmin dili: `film.language` zorunlu alanı, şema 1'e yayından önce eklendi; altın hash'ler bir kez yenilendi | Kabul edildi |
| [0036](0036-metin-sekillendirme-ve-text-1.md) | Metin: HarfRust ile şekillendirme, skrifa ile hinting'siz kontur, `atelier-text`; `text@1`'in en küçük anlamı; testlerde font `check.sh` ile getirilir | Kabul edildi |
| [0037](0037-gama-dogru-kapsama-ve-kilcal-cizgi.md) | Gama-doğru kapsama: doğrusal ışıkta karışım, kapsamaya hile yok; kılcal çizgi konturdan, em cinsinden ölçülür | Kabul edildi |
| [0038](0038-tanitim-sitesi.md) | Tanıtım sitesi `apps/site`: statik Next.js ve Motion; yaylar token'lardan, yazı işletim sisteminden, uydurma ekran ve sayı yok | Kabul edildi |
| [0039](0039-vello-kapsama-toplami-sabit-noktada.md) | Vello'nun kapsama toplamı sabit noktada: `vello_shaders` 0.11.0 yamalı olarak `vendor/`'da; karo parçalarının sırası bitleri değiştirmez | Kabul edildi |
| [0040](0040-video-kodlama-ffmpeg-sureci.md) | Video kodlama: FFmpeg ayrı bir süreç; H.264 libx264, ProRes prores_ks; her ayar açık; çözücüler libavcodec ve AVFoundation | Kabul edildi |
| [0041](0041-video-renk-hatti.md) | Video renk hattı: kodlar sRGB, matris BT.709, sınırlı aralık, etiketler 1-13-1; dönüşüm tamsayıyla; H.264'te marka rengi 8 bitin ölçülmüş sınırında | Kabul edildi |
| [0042](0042-bilesen-kutuphanesi-packages-ui.md) | Bileşen kütüphanesi `packages/ui`: React Aria Components, düz CSS ve token değişkenleri, yaylar CSS `linear()` ile | Kabul edildi |
| [0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md) | Tuval ve zaman çizelgesi üstündeki öğeler: içeriğe bağlı olanı motor çizer, taşanı alt pencere taşır; NSPopover yok | Kabul edildi |
| 0044 | Kullanılmadı: paralel oturumlara numara dağıtılırken boş kaldı; hiçbir kayda verilmedi, yeniden kullanılmaz | Boş |
| [0045](0045-js-motoru-quickjs-ve-kum-havuzu.md) | JS motoru QuickJS-ng (rquickjs 0.14.0); her çağrı taze çalışma zamanı, belirlenimci yakıt, zehirli adlar, kodlu retler; NDEBUG | Kabul edildi |
| [0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md) | Mantık modülü API'si; TypeScript yazım anında derlenir, sözleşmede `compiled`; `content` kanalında vektör çizim; `burst@1` | Kabul edildi |
| [0047](0047-wgsl-modulleri-naga-ile-dogrulanir.md) | WGSL modülleri naga ile doğrulanır; yürütme A3.1'in shader düğümünde | Kabul edildi |
| [0048](0048-gorunum-olcumu-yontemi.md) | Görünüm ölçümü: motorun çıktı dönüşümünün tersiyle doğrusal ışık; codec ayrımı (sınır anlamı, sınıflama, I kare sondası, sentetik kalibrasyon); kanıt düzeyleri | Kabul edildi |
| [0049](0049-gorunum-tokenlari.md) | Görünüm token'ları önerisi `atelier.look@1`: gren, vurgu, beyaz, arka plan bulanıklığı; T04 testi | Kabul edildi |
| [0050](0050-kare-hashi-ve-hash-raporu.md) | Kare hash'i karenin 16 bit kodlarından; hash raporu bir render'ın bütün kare hash'leri ve determinizm sabitleri; Metal'in sürücüsü işletim sisteminin derlemesi | Kabul edildi |
| [0051](0051-film-yazim-sdk.md) | Film yazım SDK'sı: Claude filmi `packages/types`'tan üretilmiş TypeScript SDK'sıyla yazar; betik operasyona derlenir, köken olarak saklanır; belge tek gerçek; çelişki raporu betik satırına bağlı; iddialar proje kuralı; motor çekirdeği beyinde WASM | Kabul edildi |
| [0052](0052-kodlu-primitif-ciktilari.md) | Kodlu primitifin çıktı türleri: `content` kanalının üstüne veri varlığından geometri, deterministik benzetim, uzamsal düzen; film başına kod projeyle taşınır; şema 2 adayları | Kabul edildi |
| [0053](0053-hakem-protokolu.md) | Hakem protokolü: kör, iki sıralı, yazarı görmeyen, çapraz aileli, kalibrasyon kapılı, Bradley–Terry; istatistiksel güç önceden yazılır | Kabul edildi |
| [0054](0054-iraksama-kapisi.md) | Iraksama kapısı: tipiklik tahminli rotalar, ürün takası sert kapı, portföy benzersizlik bekçisi, ikinci derece varsayılan sayacı | Kabul edildi |
| [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md) | CPU referans render'ı kendi analitik kapsamamız, f64; kenar doğruluğu doğrusal ışıkta, eşik 8 bit kapsamanın sınırı; Vello eğrilerde geçmiyor; CRF 10 kalır | Kabul edildi |
| [0056](0056-altin-kareler.md) | Altın kareler: yedi kare, arka uç başına hash olarak; yenileme bilinçli bir işlem | Kabul edildi |
| [0057](0057-kalite-kapilari-ilk-set.md) | Kalite kapılarının ilk seti `atelier-engine`'in `gate` modülünde; çözme ve renk ölçümü `atelier-media`'da | Kabul edildi |
| [0058](0058-film-yazim-sdk-bicimi.md) | Film yazım SDK'sının biçimi: `@atelier/sdk`, belgenin sözcükleriyle ince kurucular, `because` tek çeviri, türetilen tek şey kardeş sırası, altı primitif kurucusu sözleşmeye karşı testli, yol → satır kaynak haritası | Kabul edildi |
| [0059](0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md) | Kabul hattının kablolaması `atelier_engine::apply`'da; `atelier-doc-apply` ikilisi; SDK yuvarlak yolculuğu commit'li ara ürünlerle iki yarımda denetlenir (TypeScript betik → batch, Rust batch → altın) | Kabul edildi |
| [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md) | Vello kalır: eğriler CPU'da 0,001 px içinde düzleşir, `fine` gölgelendiricisinin dikey kenarı onarılır; Skia ölçülmez; işaret, çokgen ve kayan metin kapıları geçer | Kabul edildi |
| [0061](0061-ortusen-konturlar-cpu-da-birlesir.md) | Örtüşen konturlar: Vello işaretli alanı toplar, örtüşmeyi çift sayar; birleşim CPU'da, ayrı glif başına ve önbellekli; bağımlılık kurucu kararı | Kabul edildi |
| [0062](0062-sdk-esigi-olcume-gore-duzeltildi.md) | SDK'nın eşiği ölçüme göre düzeltildi: SDK birincil kalır; hacim cırcırla korunur (okunur ≥ 2,2× bayt / 1,9× token, sıkışık ≥ 1,2× / 1,5×, testli); asıl ölçüt A4.2'nin düzeltme döngüsü deneyi; gerçek tokenizer A4.2'de | Kabul edildi |
| [0063](0063-her-yol-birlesmis-gider.md) | Her yol rasterleştiriciye birleşmiş gider: kirişlerin birleşimi `i_overlay` 9.1.0 ile CPU'da, metinde ayrı glif başına; fontun örtüşme bayrağı okunmaz (Fraunces'te hepsi `false`); bir katmanın glifleri tek yol; vektör düğümü kaynağı ve çizileni ayrı taşır; yedi altın kare kenar kapısını geçer | Kabul edildi |
| [0064](0064-crf-10-kalir-nobet-dirsege-bagli.md) | CRF 10 kalır: nöbet ölçümle yeniden tanımlandı (H.264 kenar hatası ortalama < 1 kod, en kötü ≤ 12; dirsek 11–12 arasında); ProRes 4444 ölçüldü (luma hatası 422 HQ'nun 2,9'da biri, %27 fazla bit), format kararı kurucuda | Kabul edildi |
| [0065](0065-direktif-bicimi-ve-surumleme.md) | Direktif biçimi, dili ve sürümleme: ön maddeli Markdown, İngilizce talimat (film kendi dilinde), `rol@sürüm` kimliği rol dosyasının sürümü, alt katmanlara taze pinler, sayılar kaynaklı, anayasa FELSEFE'den testle türetilir | Kabul edildi |
| [0066](0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md) | Ajan çıktı şemaları `atelier-perception`'dan üretilir (hareket şartnamesi tek tip, `diff`, rotalar, iddialar, yargıç görünümü); direktif CI'ı ve hakem kalibrasyon düzeneği `directives/` paketinde; tarif kütüphanesi `packages/recipes`; koşturma A4.4 | Kabul edildi |
| [0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md) | `apps/desktop` iskeleti ve kabuk–motor köprüsü: Tauri 2 kabuğu macOS'ta, tek yüzey pencerenin tamamında, projeksiyon ve komutlar Rust'ta tanımlı ve TypeScript'e üretilir, motor kendi iş parçacığında | Kabul edildi |
| [0068](0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md) | Sunum yolu ve bit eşitliği sözleşmesi: motorun karesi `Rgba16Uint` dokuya kodlarıyla yüklenir, tam sayı ölçekle çizilir, 8 bit drawable en yakın koda yuvarlar; doğrudan drawable R2'nin | Kabul edildi |
| [0069](0069-dither-ve-super-ornekleme.md) | Dither ve süper örnekleme: 8 bit H.264'te durağan mavi gürültü, değişen yerde, üç kod geniş (sentetik rampa 0 bant, marka rengi aynı); 10 bit dithersiz; metin ve hareket eden katmanlar 2×2 örnekle, doğrusal ışıkta Mitchell–Netravali (titreme 0,0774 → 0,0262); 4×4 Vello'nun bir sızıntısı yüzünden kurucu kararı; Vello'nun karo sınırı şeritlerle aşılır | Kabul edildi |
| [0070](0070-hareket-bulanikligi.md) | Hareket bulanıklığı: hareket eden katman obtüratör açıkken anlarının ortalaması; an sayısı kaymadan, bir pikselde bir, en çok 32; anlar çözümün ızgarasında, değerlendirici kesirli kareyi okur; belge taşıyana kadar obtüratör kapalı | Kabul edildi |
| [0071](0071-shader-dugumu-abi.md) | Shader düğümü: kodlu primitifin WGSL modülü render grafiğinde çalışır; ABI piksel, tuval, zaman, kare tohumu ve 32 değer yuvası; motor girişini ekler, birlikte doğrular; ilk primitif `grain_gradient@2`, gren doğrusal ışıkta ve ışığa bağlı (ADR 0049) | Kabul edildi |
| [0072](0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md) | Yerli zaman çizelgesi, tuval ve alt pencereler: sunum hattı yeni çizim türleriyle büyür (Oklab gradyanı, gölge, çizgi, karo, dama, halka), ikonlar ve metin AppKit örtüsü, taşanlar token'la çizilen `NSPanel`; girdi geldiği anda çizilir, sürüklerken drawable tazelemeyi beklemez; yaprak sürekli ölçekte, doğrusal ışıkta alan ortalaması, %100 bir film pikseli bir nokta (0068 §2'yi değiştirir); klavye tuvale Tab'la girer; menü uygulamanın | Kabul edildi |
| [0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md) | Masaüstünde düzenleme operasyon günlüğünden: açık belge bir dal, düzenleme tipli `set` kaydı, geri al ters kayıt; kanıt iki durumun bütün karelerinin hash'inden, kapsam çözücünün çapalarından; yönetmenin önerisi A4.1'in eleştiri şemasıyla | Kabul edildi |
| [0074](0074-wasm-koprusu-ve-beyin-ici-kabul-hatti.md) | WASM köprüsü ve beyin içi kabul hattı: `atelier-core` tek kablolama, ham JSON ABI; film betiği QuickJS sürecinde, konumları V8'inki; `atelier-eval`'in beyne girişi A3.2'ye açık konu | Kabul edildi |
| [0075](0075-arac-yuzeyi-ve-onbellek-duzeni.md) | Beynin araç yüzeyi ve önbellek düzeni: her rolde Opus 5.5 (kurucu kararı), rol başına effort, dönüşler araç, katmanlar önbellekte (anahtar rol ve şema başına), her çıktı iki kez tutulur, ürün takası kapısı | Kabul edildi |
| [0076](0076-duzeltme-dongusu-deneyi-ve-0051in-akibeti.md) | Düzeltme döngüsü deneyi: ilk ölçümde SDK denemeyi düşürmedi (44'e 38); araç düzeltilince 22'ye 23, doğruluk 20/20'ye 18/20; 0051 kalır, SDK birincil arayüz; 0062'nin koşulu kapandı | Kabul edildi |
| [0077](0077-vello-sizintisi-fine-alani-solda-tam-bir.md) | Vello'nun sızıntısı: `path_tiling`'in 1e-3 px kıskacı karo kenarındaki dikey kirişi ince bir parçaya çeviriyor, Metal'in hızlı matematiği `fine`'da parçanın solundaki pikselin alanını 1 ± 0,006 yapıyor; üçüncü yama: solda tam 1, sağda tam 0; final 4×4 (föy 0,0053 → 0,0017, titreme 0,0262 → 0,0077) | Kabul edildi |
| [0078](0078-kenarli-gradyan-x264-qpmax.md) | Kenarlı gradyan: x264'ün AQ'su kenar bloklarının QP'sini yükseltip dither'ı siliyor; `psy-rd=1.0,0.25:qpmax=13` her çubuklu rampada 0 bant, marka aynı, CRF nöbeti iyileşiyor; bedeli bit hızı (metin +%53, gren ×2,4); bantlaşma testi çubuklu rampayı ister; platform bit hızı tavanı gelince yeniden ölçülür | Kabul edildi |
| [0079](0079-kimlik-akisi-ve-belirtec-saklama.md) | Kimlik akışı ve belirteç saklama: masaüstü AuthKit'in sayfasını sistem tarayıcısında PKCE (S256) ile açar, cevabı `127.0.0.1` loopback'te bekler, kodu doğrudan WorkOS'a götürür; yenileme belirteci yalnızca anahtar zincirinde, erişim belirteci bellekte; API belirteci JWKS ile kendisi doğrular, çıkışta oturumu kendi kaydında bitirir ve WorkOS'ta iptal eder; aktör `users.id`; web AuthKit'in barındırılan sayfalarıyla | Kabul edildi |
| [0080](0080-api-yeri-kimlik-veri-modeli-ve-migrasyonlar.md) | API'nin yeri, kimlik veri modeli ve migrasyonlar: API `services/api-brain`'in içinde, ayrı giriş noktası; `organizations`, `users`, `memberships` WorkOS'un yansıması (roller `owner`, `editor`, `commenter`), `sessions` ve `workos_events`, mezar taşlı; satır düzeyinde güvenlik `atelier_app` ile; davetsiz kişiye kendi organizasyonu; düz SQL, SHA-256'yla sabitlenen migrasyonlar, küçük koşturucu; `postgres` 3.4.9; testler gerçek Postgres'te (yerelde geçici küme, CI'da servis konteyneri) | Kabul edildi |
| [0081](0081-hareket-telemetrisi-ve-analizor.md) | Hareket telemetrisi ve analizör: render'sız, katman katman örnekleme (`evaluate_layers`); sınırlar render'ın çizdiğiyle aynı (en kötü 1,2·10⁻⁷ px); ölçülen hareket çözümün penceresinde, eğri yeniden oynatılarak sınıflanır; ölçülemeyen adıyla (`unmeasured`), `diff` onu okur; ölçülen şartname ve metni | Kabul edildi |
| [0082](0082-telemetri-beyinde-yerli-surecte.md) | `atelier-eval` beyne yerli süreçle girer (`atelier-telemetry`): wasm32'nin libm'i eğri değerlerinin %2,7'sinde başka bit veriyor, yalnızca render'ın derlemesi bit eşitliğini kuruluştan sağlar; süreç 3,5 ms, 864 karelik film 11 ms, beş kodlu katmanla 147 ms; WASM çekirdek değerlendiricisiz kalır (0051 §8'i değiştirir) | Kabul edildi |
| [0083](0083-l1-linter-paketi-ve-gorunum-metrikleri.md) | L1 linter paketi: belge kuralları (HRK-22, HRK-20, TYP-06, GRS-16, SRK-01), teslim ve lisans çağrıları (H.264 marka rengi, TYP-10), telemetri kuralları (TYP-01, TYP-07 WCAG ve APCA, GRS-12, GRS-14, TYP-08, HRK-01, HRK-04, HRK-06, HRK-14, HRK-16, çarpışma); görünüm metrikleri P6'nın biriminde; `grain_gradient@2`'nin 0,77'si P6'da 0,70; HRK-01 > 3 hata (FELSEFE), HRK-06 `linear` uyarı | Kabul edildi |
| [0087](0087-sema-2-icerik-ve-goc.md) | Şema 2 yalnızca ekler: obtüratör (`film.shutter`) ve film geneli gren (`film.grain`) `film`'de, tablo varlığı ve uzamsal kısıtlarla birlikte; yokluk "kapalı"; şema 1 belgesinde şema 2 yapısı `schema_version`; göç tek bayt, iki sürüm okunur; `transition_in` yol tablosunda; `camera` ve `simulate` yok | Kabul edildi |
| [0088](0088-uzamsal-fark-kisitlari.md) | Uzamsal fark kısıtları: `<katman>.x/y` ve on kanvas çizgisi (güvenli alan %5), `align` (yerleştirir) ve `gap`; yazılı konum alt sınır; eksen başına en erken çözüm, 1/20 px; `space_conflict` raporu; kutu kenarı yok, GRS-12'nin kutusu linter'da; A4.2'de 82 konumun hepsi literal, %14,6'sı anahtar kareyle | Kabul edildi |
| [0089](0089-tablo-varligi-ve-bicimi.md) | Tablo varlığı `atelier.table@1`: kanonik JSON (CSV değil), tipli sütunlar, `scale`'li tam sayı ondalık, boş hücre yok; düz BLAKE3 ile içerik hash'li; `verify_table`; mantık modülüne `LogicInput.tables` | Kabul edildi |
| [0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md) | Proje paketi (D0): klasör, WAL'lı SQLite'ta günlük (kayıt başına durum hash'i), her 128 kayıtta anlık görüntü, sürümler ve geri al geçmişi; açılış hash'i denetler, bozuk anlık görüntüyü adıyla geçer; varlıklar BLAKE3'le; kare hash'leri `cache/`'te derleme ve render kaydı anahtarıyla; rusqlite 0.40.2, gömülü SQLite 3.53.2 | Kabul edildi |
| [0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) | A7.1'den devreden masaüstü kararları: sürüklerken eşitlemesiz sunum varsayılan; tek tık ve tuşun açığı kabul, deney A7.3'te; paneller kullanıcının elinde (K3); yüksek kontrast ve arayüz ölçeği token hattında (K4); boşta görüntü bağı durur (G5) | Kabul edildi |
| 0084–0086 | Paralel oturuma ayrıldı: A3.3 (0084–0086). Oturum kendi satırlarını `main`'e birleşirken ekler | Ayrıldı |
