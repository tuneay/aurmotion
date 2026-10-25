# Koordinatör devri

> İlk sürüm 2026-10-24, önceki koordinatörün context'i dolunca yazıldı; aynı gün ikinci koordinatör §3–§5 ve §7'yi güncelledi. Yeni koordinatör önce `CLAUDE.md`'yi, sonra bu belgeyi okur. Belgeleri baştan sona okumaz; okuma haritası `CLAUDE.md` §1'de.

## 1. Koordinatörün işi

- **Adımları başlatır.** Her adımın promptu oturum başlamadan `docs/oturumlar/` altına yazılır; oturum `start_session` ile açılır. Kullanıcı istediyse hemen başlatılır, kendi önerinse kart olarak sunulur. Bir arka plan bildirimiyle açılan turda uygulama doğrudan başlatmayı reddeder; o turda kart sunulur.
- **Biten işi doğrular ve `main`'e birleştirir.** Bir oturumun raporu kanıt değildir; dal ve kontroller kendin denetlenir. Kullanıcının bir oturumun penceresinde verdiği karar geçerlidir; `list_events` ile kendi sözleri bulunur ve raporda alıntılanır.
- **ADR numaralarını dağıtır.** Paralel oturumlara aralık verilir (§4) ve dizine "Ayrıldı" satırı yazılır; birleşince satır kaldırılır.
- **Kullanıcının kararını gerektiren her şeyi ona getirir:** ADR onayı, ⏸ durakları, bağımlılık ve indirme onayları, push.
- **Kendisi büyük kod yazmaz.** Küçük belge düzeltmeleri, prompt yazımı ve birleştirme dışında iş adım oturumlarındadır.

## 2. Kurallar (yaşanarak öğrenildi)

- **Kurucu devri, genişletme (2026-10-25 akşam):** kurucu «geri kalan işlemler için oturum görevlendirmene de izin veriyorum; A3'ün işlerini bitirmesi için vesaire, beynin vesaire, ayarlarsın sen» dedi: koordinatör sıradaki oturumları kendi başlatır (Opus, kendi çalışma kopyası); kurucuya para, push, dış hizmet ve ekranını ya da zamanını alan işler sorulur.
- **Kurucu devri (2026-10-25 sabahı):** kurucu, "onlar bana bir şey sormasa sen birleştirsen her şeyi en son" dedi. Adım içi kararları ve ADR'leri oturumlar kendileri verir ("Kabul edildi (tarih; kurucu devri: oturum kararı)"), koordinatör birleştirmede gözden geçirir ve kurucuya sonunda toplu rapor verir. Kurucuya yine sorulur: GitHub'a push; para harcayan iş (model çağrısı bütçesi, bulut hesabı, ücretli hizmet); dış hizmete veri gönderme. Bağımlılık ve araç kurulumu koordinatörün onayıyla (tam sürüm, lisans); indirme yok.
- **Push yok.** GitHub'a yalnızca kullanıcı isteyince gönderilir. Yerel `main` origin'in çok önünde; CI'daki lavapipe koşusu ve altın kare kayıtları ilk push'ta görülecek (ADR 0056: ilk koşu kırmızı olacak).
- **Paralel oturumlar kendi çalışma kopyasında** (`use_worktree: true`), `main`'den dalla; birleştirmeyi koordinatör yapar.
- **Kurucunun site oturumu** (`apps/site`) ana klasörde, bağımsız olarak çalışabilir. Ana klasörde commit atarken yalnızca kendi dosyalarını al: `git commit -m … -- <yollar>`.
- **Birleştirme yöntemi:**
  1. Dalın commit'leri, kapsamı ve dokunmaması gereken yerler: `git log --oneline main..<dal>`, `git diff --stat main...<dal>`.
  2. ADR durumları. "Önerildi" varsa önce kullanıcıya kısa özetle onay sorulur. Onay ADR'ye ("Kabul edildi (tarih, kullanıcı onayı)"), dizine ve yol haritasına işlenir.
  3. Çakışmalar: `git merge-tree --write-tree --name-only main <dal>`.
  4. Geçici bir çalışma kopyasında deneme birleştirmesi: `git worktree add .claude/worktrees/coord-merge-<ad> -b coord/merge-<ad> main`, sonra `git merge --no-ff <dal>`. Fontlar ana klasörden kopyalanır: `rsync -a --include='*/' --include='*.ttf' --exclude='*' /Users/tuneay/dev/Studio/fonts/ fonts/`. `CARGO_TARGET_DIR=/Users/tuneay/dev/Studio/target` taze derlemeyi kısaltır. Ardından `scripts/check.sh all` (arka planda; 8–12 dk). Yalnızca TypeScript ve belge değişmişse `ts` ve `tokens` yeter, Rust değişmediği raporda yazılır.
  5. Yeşilse ana klasörde `git merge --ff-only <deneme commit'i>`; sonra `git worktree remove --force` ve `git branch -d`.
- **Tablo çakışmaları** (`docs/adr/README.md`, `docs/yol-haritasi.md` §6) için `scripts/coord/merge_table_rows.py`. İki taraf aynı satırı değiştirmiş ve ikisi de "⏳" ise ilk tarafı seçer; böyle bir satır elle çözülür (A2 satırında yaşandı: dalın sürümü alındı). "Ayrıldı" satırları birleşince elle kaldırılır ve dizin numara sırasına sokulur. Kodda kullanılmaz; kod çakışması gözle çözülür (eklemeli iki taraf birlikte tutulur).
- **Bağlantı denetimi:** `python3 -I scripts/coord/check_md_links.py <dosyalar>`.
- **Anlam çakışması:** Paralel oturumlar aynı `struct`'a alan eklerse git çakışma göstermez, birleşim derlenmez (`RenderRecord`: A2.5b `overlaps`, A3.1 `antialiasing` ve `shaders`, A2.6'nın `cache.rs` test kaydı). Deneme kontrolü bunun için şart; düzeltme bir satırsa koordinatör yapar ve commit mesajına yazar.
- **Zincir kırılırsa indirme olmasın:** `rsync` font kopyası her deneme zincirinin ilk adımıdır; `check.sh rust` fontu bulamazsa `fetch.py` indirir (bir kez oldu, kurucuya bildirildi).
- **zsh tuzakları:**
  - `path` ve `fpath` değişken adı olarak kullanılmaz; PATH'i ezer.
  - `$DEĞİŞKEN` kelimelere bölünmez. Yollar açıkça yazılır ya da `${(f)DEĞİŞKEN}` kullanılır.
  - `"$b:dosya"` biçimi `:` değiştiricisine takılır; `"${b}:dosya"` yazılır.
  - `echo ====` hata verir.
- **`cargo` PATH'te değil:** `export PATH="$(brew --prefix rustup)/bin:$PATH"`.
- **Çalışma kopyalarında font dosyası ve referans videosu yok.** Fontlar ana klasörden kopyalanır; videolar ana klasördeki mutlak yoldan okunur.
- **Yeni referans videosu** `references/_inbox/`'a konur. `.gitignore`, `references/` altındaki her `.mp4` ve `.mov` dosyasını dışarıda tutar.

## 3. Durum (2026-10-25 gece, üçüncü devir)

**⏸ DURAKLAMA (2026-10-25 gece, kurucu):** «Sakın 200–300 dolar harcatma, o fiyatlar inanılmaz fazla; bir şey başlatma, bitti burada işimiz; diğer oturumlar bitirsin, iletmesin bir şey; şimdilik devam etmeyeceğiz.» Bu yüzden: hiçbir ücretli koşu yok (A4.4'ün v1 ↔ v2 kör A/B planı yazılır ama koşulmaz; bir daha önerilirse çok daha ucuz bir düzenekle); yeni oturum açılmaz (A3.4, A4.2b, 3.2b promptları hazır, bekler); biten dallar birleştirilmeden bekler. Kurucu devam deyince ilk iş §5a'daki dalları §2'deki yöntemle birleştirmek.

**5a. Birleşmeyi bekleyen dallar (2026-10-25 gece):**
- **3.3c** · Film kamerası: `claude/a3-3c-film-camera-ff1011`, 5 commit (236ba24…ac1b166), `check.sh all` yeşil; şema 3 kamera, derinlik, kesmeler, 0001'in T18'i 0,18–0,34 px içinde; ADR 0096–0097 kabul. Birleştirmede: `crates/` ve `spec/` ile şema 3; A4.2b'nin panosu çerçeve alanını buradan alır.
- **A7.4** · Yapay zekâ paneli: `claude/determined-babbage-4ea4c9` (11 commit, son fbfab22), `check.sh all` yeşil (572 Rust testi); harcanan 4 istek / 19 çağrı / **1,08 USD** (bütçe 5 USD). Kod, ADR 0098–0099, rapor (`docs/a7.4-yapay-zeka-paneli-raporu.md` §8 birleştirme notları: paket biçimi 3, `suggest.rs` `Op` eşleşmesi tükenen, `shell/director.rs`, `bridge.rs` → `packages/types` yeniden üret, `Opened.provided`, fixture `seq`, `suggest.ts` A4.3'ün `rawReference`'ını kullanıyor, ADR dizini satırı bölündü) ve 7.4b promptu (`docs/oturumlar/a7.4b-oynatma-ve-m4.md`; yol haritası A7 tablosuna satırı eklenmeli) commit'li. Tek tık kararı: taban pencerenin bileştirilmesi, opak katman yazılmadı (0099 §7). Kurucunun ekranında bu dalın ve A7.3'ün pencereleri açık kalmış olabilir. **M4 kapanmadı:** beynin 1080p filmi editörde gerçek zamanlı oynamıyor (7.4b). `services/api-brain/scripts/suggest.ts` eklendi; paket biçimi 3; kurucunun onaylı bütçesinden (≤ 5 USD) harcanan tutar raporunda.
- **A4.4** · Hakem düzeneği ve altın set: `claude/a4-4-judges-golden-set-30a594` (70ab1dd, 0625887, bf09b30): `evals/` açık, altın set bit-bit yeniden üretiliyor, hakem düzeneği kayıtlı ve sahte yargılarla test ediliyor; A/B planı kurucunun tepkisinden sonra yalın hâle getirildi (yalnız kurucunun yargıçlığıyla, tahmin 22–30 USD), commit'li ve koşulmamış; para harcanmadı; `ts` ve `evals` kontrolleri yeşil. `HRK-22` (24 fps emsal) ve `TYP-01` (aşamalı metinde okuma penceresi) kararı kurucuda; birleştirmede sorulur.


**`main`:** `scripts/check.sh all` yeşil (2026-10-25 gece, `coord/merge-brain` deneme dalında; beyin incelemesi ve altın örnekler dahil); 546 Rust testi (56 test ikilisi); TypeScript: `packages/ui` 57, `packages/sdk` 27, `packages/types` 8, `directives` 29, `services/api-brain` 28 (+ `test:engine` 17, `test:api` 15), `apps/desktop` 17, `apps/site` 22 test.

**Bitenler:**
- A0; A1.1–A1.5 (**A1 ✅**; şema 2: veri tablosu, uzamsal fark kısıtları, `film.shutter` ve `film.grain`, göç; ADR 0087–0089); A2.1–A2.6 (🏁 **M1 kapandı** 2026-10-24; görüntüleyici ADR 0067–0068); A3.1, A3.1b, A3.2, A3.3, 3.3b (dither, 4×4, hareket bulanıklığı, gren, shader düğümü, final 4×4, x264 ayarı, telemetri, analizör, L1 linter, görünüm metrikleri; ilk primitifler: kanallar, metin hareket modeli, `text@2`, `cursor@1`, `focus@1`, `iris@1`, `word_swap@1`, on iki teknik emsalle yan yana; motor şema 2'yi okur: `primitive::placed` tek konum okuyucusu, `film.shutter` obtüratör, film geneli gren çıktı dönüşümünden önce; ADR 0069–0071, 0077–0078, 0081–0086, 0095). 3.3'ün tasarımcı imzası (şeritlerin göz onayı) kurucuda.
- A4.0 SDK (ADR 0058–0059, 0062), A4.1 direktifler (0065–0066), A4.2 beyin servisi v1 (0074–0076; ajan modeli kurucu tercihiyle Opus 5.5).
- A6.5 his prototipleri; A7.1 masaüstü v1 (0072–0073), A7.2 proje paketi (0090–0091), A7.3 doğrudan düzenleme, sürüm ağacı, önce/sonra, hash raporu (0093–0094; kurucunun eliyle sürükleme p50 9,0 ms, %97,4 ≤ 16 ms; tık ve tuş p50 28–33 ms, darboğaz boştaki bileştiricinin ilk sunumu, 0091'in yeniden açma koşulu tuttu, 7.4'te tartılır; paket biçimi 2, şema 1 paketi göçle açılıyor); A8.2 kimlik (0079–0080; canlı WorkOS denemesi kurucunun hesabını ve yerel Postgres'i bekliyor).
- P1, P2, P3, P4 (0008), P5 (0045–0047), P6 (0048–0049), P11 site (0038; 0092 kurucunun kendi site oturumu).
- Mimari sıçrama ADR 0051–0054.

**Onay bekleyen, birleşmemiş:** yok. 2026-10-25'te kurucu devriyle oturum kararı olarak kabul edilip birleşenler: ADR 0079–0095; koordinatör birleştirmede inceledi, kurucuya toplu raporlandı.

Açık kurucu kararları: teslim formatı ProRes 422 HQ mı 4444 mü (sayılar ADR 0064'te; karar gelene kadar 422 HQ); iki Vello gölgelendirici yamasının yukarı bildirimi (dış hizmete veri gönderir, yapılmadı); A8.2'nin canlı denemesi için WorkOS hesabı ve yerel Postgres (dış hesap ve kurulum); P10 için model bütçesi ve Figma hesabı; A8.1 için AWS hesabı.

**Çalışanlar:**
1. **3.3c** · Film kamerası (`spec/`, `atelier-doc`, `atelier-eval`, `atelier-engine`, `atelier-render`), `local_be5849dc-0005-4c01-8d5c-6bea518890af`, prompt `docs/oturumlar/a3.3c-film-kamerasi.md`, ADR 0096–0097. 2026-10-25 akşam, kurucunun "devam edelim" sözüyle `coord/merge-a33b`'den (3.3b dahil; o uç sonra `main` oldu) açıldı; `main`'e ff denemesi gerekmez. Motor hattının tek yazarı.
2. **A4.4** · Eleştirmenler, hakem düzeneği ve altın set (`evals/`, `docs/`), `local_79954bb7-b6b0-40ae-9a32-7ec1f55fb9f8`, prompt `docs/oturumlar/a4.4-elestirmenler-ve-altin-set.md`, ADR 0103–0104; 2026-10-25 akşam kurucunun genişletilmiş devriyle koordinatör başlattı, `coord/merge-brain`'den (o uç sonra `main` oldu). Paralı A/B koşusu ve insan paneli kurucuya ayrıca sorulur.
3. **Beyin incelemesi: motion designer gözüyle** (`docs/`, `directives/`, `packages/sdk/examples`), `local_c87e5639-f8d8-4e30-a571-ecfb09d7b1ca`, ADR 0100–0101 (gerekirse). Kurucu isteği, 2026-10-25 akşam: «Opus 5.5 video motion üretiminde çok iyi … bir sohbet görevlendir, motion designer olmasını söyle; beyne ne yapılmalı, nasıl genişletmek, nasıl iyileştirmek gerekiyorsa.» Oturum SDK ile kendi filmini yazar, beynin boru hattı ve direktiflerle kendi sürecini karşılaştırır, `docs/beyin-motion-designer-incelemesi.md`'yi ve A4.3 promptuna önerileri yazar; kod değiştirmez, ücretli çağrı yapmaz.

3. **Emsalden elle film: beyin için altın örnekler** (`docs/`, `packages/sdk/examples`), `local_647b2048-85fe-458c-9aa6-8d8267102f5b`; kurucu kartı başlattı (2026-10-25 akşam). 0007 ve 0008'den bölümler SDK ile elle, telemetriyle ölçülü, emsalle yan yana şerit; A3.4'ün 0001 bölümüne girmez; ADR beklenmez. Beyin incelemesiyle aynı dosyalara dokunabilir (`packages/sdk/examples`, yol haritası A4 satırı): birleştirmede dikkat.
4. **A7.4** · Yapay zekâ paneli (`apps/desktop`), `local_061152c8-cd10-4147-bd99-2a5365b2cf24`, prompt `docs/oturumlar/a7.4-yapay-zeka-paneli.md`, ADR 0098–0099; kurucu kartı başlattı. Ürün hattının tek yazarı; ücretli model çağrısı kurucuya sorulur; ilk işi kurucuyla canlı turun kalanı (pencere açmadan koordinatöre yazar).

**Sırada (motor hattı tek sıra):** 3.3c (çalışıyor) → A3.4 → 3.2b (kompozisyon linter'ları; prompt `a3.2b-kompozisyon-linterlari.md`, ADR 0105) → A3.5; A3.4 (M2 denemesi; promptu A3.3 yazdı, `a3.4-m2-denemesi.md`) → P9 ve P7 → A3.5 → A4.3 (P7, P9 ve P10'dan sonra). Her biri öncekinin birleşmesini bekler. Beyin hattı: A4.4 (çalışıyor); **A4.2b** beyin v2 (prompt `a4.2b-beyin-v2.md`; ADR 0100 kabul + 0101–0102) A7.4 ve 3.3c birleşince; A4.3 ikisinden sonra. Ürün hattı (tek yazar): **A7.4** yapay zekâ paneli (🏁 M4; promptu A7.3 yazdı, `docs/oturumlar/a7.4-yapay-zeka-paneli.md`, ADR 0098–0099; ilk işi canlı turun kalanı; ücretli model çağrısı kurucuya sorulur), sonra yeni 7.7 şekil ve kalem araçları; A8.1 (AWS hesabı kurucudan), A8.5 (Stripe; A8.2'den sonra). P10 kurucunun model bütçesini ve Figma hesabını ister.

**Birleştirme notu (2026-10-25):** A8.2 + A7.2 + A3.2 + A1.5 tek deneme dalında (`coord/merge-a82`) üst üste birleşti; kurucunun site oturumu `main`'de çalıştığı için ff onun commit'ini bekledi. Yakalanan anlam çakışmaları: `shell.rs` `handle()` too_many_lines (iki tuval komutu ayrı fonksiyona), `bridge.rs` `Command` birleşimi ve `packages/types`'ın yeniden üretimi, `package.rs`'teki manifest testi A1.5 şemayı 2 yapınca sabite bağlandı. Tablolar `scripts/coord/merge_table_rows.py` ile; iki taraf da ⏳ ise betik `main`'i seçer, dalın satırı elle alınır.

**A3.3 birleştirme notu (2026-10-25 öğleden sonra):** dal `claude/a3-3-primitives-0db624`, altı commit; A3.2 ve A1.5'i görmemişti. Anlam çakışmaları: `atelier-eval/src/lib.rs` (A3.2'nin `evaluate_layers`'ı A3.3'ün dört adımı üstüne yeniden kuruldu: bağlar, her katman, ayar katmanları; adımı başarısız katman hatasını taşır ve sonraki adımlardan düşer, `Layers` artık `clips` taşır); `errors.rs`'te A3.3'ün anlam verdiği `cover` testi düştü, katman katman testler görüntü markasını başarısız katman olarak kullanır; `atelier-perception/src/sample.rs` `Content::Drawing`'i (cursor@1) okur (parçaların sınır birleşimi, tek mürekkep yok, `Drawn::Drawing`); `crates/atelier-engine/CLAUDE.md` iki tarafın birleşimi; `docs/README.md` A3.3 raporu 6g; algı telemetri testlerinde "motorun değerlendiremediği katman" örneği `reveal` metniydi (A3.3 anlam verdi), görüntü markası oldu (`photo` varlığı föye eklendi, kod `unsupported_primitive`). Deneme kontrolünde üç tur: clippy `type_complexity` ve `too_many_lines`, sonra bu iki test. A3.3'ün notu: `grain_gradient@1` greni @2 birimine çevrildi (× 3,8 / 0,9084, ADR 0086 §8), main'deki @1 filmleri (A4.2'nin film-1'i dahil) yaklaşık %10 daha grenli; `Op::Vector` `blur`, `Op::Composite` `mask` ve `layering` aldı.

**3.3b birleştirme notu (2026-10-25 akşam):** dal `claude/confident-mahavira-6187ee`, üç commit; `main`'den yalnızca devir belgesi commit'leriyle ayrılmıştı, çakışma yok, tablolar temiz. API değişiklikleri: `frame_graph` obtüratör argümanı almaz (eski imza `frame_graph_with`), `Shutter.angle` → `angle_mdeg`, grafik eşitliği açıyı içerir, `Scene` literalleri `grain: None` ister; `RenderRecord`'a `shutter` ve `grain` eklendi, masaüstünün kare önbelleği bir kez dolar. Altın kareler: dört yeni satır (`space 0`, `space 55`, `shutter 12`, `grain 0`), 19 eski satır aynı. Bilerek yapılmayanlar: T70 kayma başlangıcının anın değerine bağlanması (180° karelerini değiştirir), kanvas dışı teslim çözünürlüğünde gren, σ seçimi (P7), obtüratör ve grenin masaüstü kayıt görünümünde gösterimi. Rapor `docs/a3.3b-motor-sema-2-raporu.md` §6. Koordinatör hatası: birleştirme kontrolü bitmeden deneme kopyası kaldırıldı; o kontrolün günlüğü yarım kaldı, kod aynı ağaçla A7.3'ün kontrolünde (546 test) doğrulandı; devir taslağı kaybedildi, buraya yeniden yazıldı.

**A7.3 birleştirme notu (2026-10-25 akşam):** dal `a7.3-direct-editing`, iki commit; çakışma yalnızca `docs/README.md` (A7.3 raporu 6i) ve ADR dizininin ayrılmış satırı. `packages/types` birleştirmeden sonra yeniden üretildi (`check.sh types` iki kez: ilki bayat der ve yazar, ikincisi temiz; önce `pnpm install --frozen-lockfile` ve `pnpm --filter @atelier/desktop build`, yoksa Tauri makrosu `dist` ister). Oturumun dürüstlük notları: betikli ölçüm koşularını kurucunun onayı gelmeden açtı (onay sonra geldi); kurucunun açık bıraktığı uygulama penceresi açık kalmış olabilir, kapatınca "Kaydetme" denir; paket biçimi 2'ye çıktı, eski ikili yeni paketi açmaz ve söyler. Koordinatörün hızlandırması: derlenmiş hedef dizini `.claude/coord-target` (yerel `.git/info/exclude`'da, 11 GB), deneme dallarında `CARGO_TARGET_DIR=/Users/tuneay/dev/Studio/.claude/coord-target`; aynı anda tek kontrol.

**Oturumlar (2026-10-25):** 3.3c `local_be5849dc-0005-4c01-8d5c-6bea518890af`, beyin incelemesi `local_c87e5639-f8d8-4e30-a571-ecfb09d7b1ca`, altın filmler `local_647b2048-85fe-458c-9aa6-8d8267102f5b`, A7.4 `local_061152c8-cd10-4147-bd99-2a5365b2cf24`; bitenler: A7.3 `local_425b0e1f-07e5-4fa3-bfb8-a8cc29118b60`, 3.3b `local_f515fb2a-1b1b-480c-ba8e-c0c5c7182e34`, A3.3 `local_e4f73361-b673-4164-a4b8-96a33d8f7d06`, A3.2 `local_64d26215-3899-4287-b07a-4833c44299c0`, A1.5 `local_b7dad215-0c0e-4cb4-8c0a-54e7ba6187ce`, A7.2 `local_b4ded26d-c0ba-409c-ba91-28db24a7627a`, A8.2 `local_64f848ec-9d84-4fa1-8098-60ba7fefc10f`, A3.1b `local_b9bff688-aba9-4ace-a7fa-3f134f5eaab0`, A4.2 `local_4e2ccae5-3573-4888-b795-733f1570fe22`. Biten oturumların worktree'leri §5'e göre temizlenir.

## 4. ADR numaraları

- **`main`'de:** 0001–0043, 0045–0095 ve 0100 (Önerildi) (0092: P11 dördüncü tur, kurucunun site oturumu). **0044 kullanılmadı** (dizinde notu var).
- **Dalda bekleyen:** yok.
- **Ayrılmış** (dizinde satırı var): 3.3c 0096–0097, A7.4 0098–0099, A4.2b 0101–0102 (0100 beyin incelemesinin önerisi, A4.2b kabul eder), A4.4 0103–0104, 3.2b 0105. **Sıradaki boş numara:** 0106. Numarası koda ya da belgeye girmiş bir ADR kaydırılmaz; çakışırsa henüz birleşmemiş olan kaydırılır.

## 5. Temizlik

- Birleşmiş oturumların çalışma kopyaları ve dalları duruyor (`git worktree list`); `main`'in önünde commit'i olmayanlar güvenle kaldırılabilir. Oturumları arşivlemek (`archive_session`) yalnızca kullanıcının onayıyla.

## 6. Kullanıcı

- Kurucu, Tuna Akgün. Türkçe yazar. Momentum ister; kararları kısa özetle ister, çoğu zaman oturumun kendi penceresinde verir.
- Her indirme ve kurulum önce sorulur. Push yok.
- Arayüzde büyük harf yok; SF Pro yalnızca Mac arayüzünde, filmde değil.
- Kalıcı tercihleri hafızada: `~/.claude/projects/-Users-tuneay-dev-Studio/memory/`.

## 7. Yeni koordinatör için prompt

```
Sen aurmotion'ın yeni koordinatör oturumusun. Önce CLAUDE.md'yi, sonra docs/oturumlar/koordinator-devir.md'yi oku; belgeleri baştan sona okuma. §3'ün başındaki DURAKLAMA notunu oku: kurucu devam demeden oturum açma, para harcatma; önce §5a'daki dalları birleştir. Kurucu devri geçerli (§2): oturumlar kendi adımlarının kararlarını alır ve ADR'lerini kendileri kabul eder, sen birleştirmede inceler ve kurucuya toplu rapor verirsin; kurucuya yalnızca push, para ve dış hizmet sorulur. Sırayla:
1. Çalışanların (3.3c, beyin incelemesi, altın filmler, A7.4) biten dallarını §2'deki yöntemle deneme dalında doğrula (fontları önce rsync'le; anlam çakışması bekle), main'e birleştir; push etme.
2. 3.3c birleşince A3.4'ü (`a3.4-m2-denemesi.md`, A3.3 yazdı) Opus'la kendi çalışma kopyasında başlat; ardından §3'teki sıra: P9 ve P7, A3.5. Ürün hattında A7.4 (kart önerildi; başlamadıysa başlat).
3. Her yeni oturuma ADR aralığını §4'ten ver ve dizine "Ayrıldı" satırı yaz; birleşince satırı düşür, §4'ü güncelle.
```
