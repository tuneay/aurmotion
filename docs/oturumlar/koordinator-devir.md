# Koordinatör devri

> İlk sürüm 2026-10-24, önceki koordinatörün context'i dolunca yazıldı; aynı gün ikinci koordinatör §3–§5 ve §7'yi güncelledi. Yeni koordinatör önce `CLAUDE.md`'yi, sonra bu belgeyi okur. Belgeleri baştan sona okumaz; okuma haritası `CLAUDE.md` §1'de.

## 1. Koordinatörün işi

- **Adımları başlatır.** Her adımın promptu oturum başlamadan `docs/oturumlar/` altına yazılır; oturum `start_session` ile açılır. Kullanıcı istediyse hemen başlatılır, kendi önerinse kart olarak sunulur. Bir arka plan bildirimiyle açılan turda uygulama doğrudan başlatmayı reddeder; o turda kart sunulur.
- **Biten işi doğrular ve `main`'e birleştirir.** Bir oturumun raporu kanıt değildir; dal ve kontroller kendin denetlenir. Kullanıcının bir oturumun penceresinde verdiği karar geçerlidir; `list_events` ile kendi sözleri bulunur ve raporda alıntılanır.
- **ADR numaralarını dağıtır.** Paralel oturumlara aralık verilir (§4) ve dizine "Ayrıldı" satırı yazılır; birleşince satır kaldırılır.
- **Kullanıcının kararını gerektiren her şeyi ona getirir:** ADR onayı, ⏸ durakları, bağımlılık ve indirme onayları, push.
- **Kendisi büyük kod yazmaz.** Küçük belge düzeltmeleri, prompt yazımı ve birleştirme dışında iş adım oturumlarındadır.

## 2. Kurallar (yaşanarak öğrenildi)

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

## 3. Durum (2026-10-24, ikinci devir)

**`main`:** `scripts/check.sh all` yeşil; 320 Rust testi, `packages/ui` 55, `packages/sdk` 22, `directives` 28, `apps/desktop` 3 test.

**Bitenler:**
- A0; A1.1–A1.4; A2.1–A2.5b (render, metin, H.264 ve ProRes, kalite kapıları, Vello kapı kararı ADR 0060–0061, örtüşen konturlar ve CRF nöbeti ADR 0063–0064); 🏁 **M1 kapandı** (2026-10-24: `first-frame` ve `text-sheet` 4K ProRes, deterministik, dokuz kapı, hash raporu); **A2.6** uygulama görüntüleyicisi (`apps/desktop`: Tauri 2 kabuğu, tek yüzey, köprü Rust'ta, sunum yolu ve bit eşitliği; ADR 0067–0068; ⏸ demo kurucu onaylı); **A3.1** dither, 2×2 süper örnekleme, hareket bulanıklığı, gren ve shader düğümü (ADR 0069–0071; final 4×4 kurucu kararı, 3.1b); **A7.1** masaüstü v1: yerli zaman çizelgesi, tuval etkileşimi, alt pencereler, düzenleme ve kanıt, sürekli ölçek, kullanım bulgularının 18'i (ADR 0072–0073); **A4.2** beyin servisi v1: WASM çekirdek, dört dönüş araç, direktif CI'ı model yazarla, düzeltme döngüsü deneyi (ADR 0074–0076); A6.1–A6.5 (tasarım sistemi, bileşenler, yedi onaylı ekran ve his prototipleri).
- P1, P2 (19 font ailesi), P3, P4 (0008 Claude Cowork), P5 (kodlu primitif çalışma zamanı), P6 (görünüm ölçümü, ADR 0048–0049).
- Mimari sıçrama: ADR 0051–0054. **A4.0** film yazım SDK'sı: ADR 0058–0059 ve 0062 (0051'in 3× eşiği ölçüme göre düzeltildi; kullanıcı A yolunu seçti). **A4.1** direktifler v1: `directives/` paketi, İngilizce direktifler, ajan şemaları `atelier-perception`'dan üretilir, direktif CI'ı ve kalibrasyon düzeneği (ADR 0065–0066).

**Onay bekleyen, birleşmemiş:** yok. A2.5 (ADR 0060–0061), A2.5b (ADR 0063–0064) ve A2.6 (ADR 0067–0068) 2026-10-24'te kabul edilip `main`'e alındı.

Açık kurucu kararları: teslim formatı ProRes 422 HQ mı 4444 mü (sayılar ADR 0064'te; karar gelene kadar 422 HQ); iki Vello gölgelendirici yamasının yukarı bildirimi (dış hizmete veri gönderir, yapılmadı).

**Sıradaki işler, sırayla:**
1. **A4.2** · Beyin servisi: **`main`'de** (2026-10-25; ADR 0074–0076 kabul, 0076'nın kararı kurucunun devriyle oturumun: 0051 kalır, SDK birincil). Beyin servisi `services/api-brain`, WASM çekirdek `crates/atelier-core`, `check.sh brain` ve CI işi, wasm32 hedefi `rust-toolchain.toml`'da. İkinci ölçüm: SDK 22, ham 23 deneme; doğruluk 20/20'ye 18/20. Oturum toplamı 452 çağrı, 42,36 USD. Sıradaki karar (A4.3 promptunda): ayrı iddia aracının ürüne alınması, 0075'i değiştirir, yeni ADR ister. Motor beynin filmlerini A3.3'e kadar çizemez (yukarıdaki bulgular).
2. **A3.1b** · Final 4×4 ve kenarlı gradyan: çalışıyor (`local_b9bff688-aba9-4ace-a7fa-3f134f5eaab0`, Opus), ADR 0077–0078.
3. **A7.2** · Proje paketi: prompt `docs/oturumlar/a7.2-proje-paketi.md` (A7.1 yazdı). Başlamadan kurucu kararları: sürüklerken eşitlemesiz sunum varsayılan kalsın mı; tek tık ve tuştaki 16 ms açığı (p50 28–34 ms) kabul mü, deney mi; küçük pencerede paneller (K3) ve yüksek kontrast ile arayüz ölçeği (K4); SQLite bağımlılığı (sürüm, lisans). A7.1'in canlı turu yapılmadı ("Sonra"): A7.2'nin ilk işi kurucuyla sürükleme, menü, Tab, boyutlandırma ve sarma denemesi.
4. **A3.2** · Algı modülü: prompt hazır (`docs/oturumlar/a3.2-algi-modulu.md`); A4.2'nin notları (telemetrisiz dönüşler, `atelier-eval`'in WASM'a girişi: ADR 0074 "Açık konu") birleştirmede eklenir; kurucuya önerilecek.

**A4.2'nin canlı testinden bulgular** (2026-10-25, kurucuyla; A3.3 ve A4.3 promptlarına girer):
- **Motor beynin yazdığı filmleri çizemiyor.** Değerlendirici yalnızca `solid@1`, `mark@1`, `text@1` (ve kodlu primitifler ile shader düğümünden `grain_gradient@2`) çiziyor; hareket için yalnızca giriş ve çıkışta opaklık kanalı var. `text@1`'in `reveal` ve `accelerate_out`'u (bulanıklık, öteleme, ölçek, maske), `word_swap@1`, `iris@1` ve `grain_gradient@1` `unsupported_primitive` ile düşüyor; kütüphane kartları ve SDK kurucuları altısını da sunduğu için her beyin filmi bunları kullanıyor. A3.3'ün işi; o güne kadar beyin neyin çizildiğini bilmeli (kütüphane kartında render bayrağı ya da bir `ENGINE_FACTS` satırı: A4.2'nin devamı ya da A4.3). Kurucu uçtan uca film testini A3.3'ten sonra yapacak.
- **Beyin varlık hash'lerini boş bırakıyor.** Görünüş font dosyasını adlandırıyor ama `assets/<id>/hash` hiç yazılmıyor; görüntüleyici fontu bağlayamıyor. Testte hash kullanıcı operasyonuyla verildi (`spec/04` §3). Ürün tarafında varlık akışının (P10 ya da A7) işi, ya da beyin marka kitinin lisans kaydından yazar: A4.3 ve P10 promptlarında karar.
- Demo brief'i 0,96 USD'de (8 çağrı) durduruldu; commit yok.

**A8.2 · Kimlik** (kurucu isteği, 2026-10-25 sabahı): prompt `docs/oturumlar/a8.2-kimlik.md`, ADR 0079–0080; WorkOS AuthKit, yerel Postgres'e karşı geliştirme, A8.1'i beklemez; web kaydı AuthKit'in sayfalarıyla, `apps/web` A9'da. Üyelik satışı A8.5 (Stripe).

**Paralel yürüyebilecekler:** **A4.2** beyin servisi (prompt hazır, `a4.2-beyin-servisi.md`; başlamadan kurucu kararları: A3.2 telemetrinin sırası, Claude API erişimi ve `@anthropic-ai/sdk`, wasm32 hedefi; ajanların modeli kurucu tercihiyle Opus 5.5); P9 (prompt hazır); P7 (P6 bitti, A3.1 bekliyor); P10. Çalışan: A3.1b (Opus), kararlarını kendisi alıp bitiriyor (kurucu devri, 2026-10-25 sabahı).

**Oturumlar (2026-10-24):** A2.5 `local_c5b0aa23-f917-4998-a691-e94024ca589f`, A4.0 `local_249984b2-aca2-468a-ab04-617d5632eaf4`, A6.5 `local_99d39a9d-7981-4910-829b-6664035ca94b`. A6.5'in galeri sunucusu (3200) açık kalmış olabilir.

**Gece notu (2026-10-25):** Kurucu uyudu; bu koordinatör oturumuyla yarın kaldığı yerden, yol haritasındaki sırayla devam edilecek. Sabah bekleyen kararlar: A3.1b'nin ADR 0077 (üçüncü Vello yaması, final 4×4) ve 0078 (x264 ayarı); A4.2'nin ikinci ölçümü ve ADR 0076'nın akıbeti; A7.2'nin dört kararı; A3.2'nin önerisi. Oturumlara "yeni iş başlatma, bekle" dendi.

## 4. ADR numaraları

- **`main`'de:** 0001–0043 ve 0045–0076. **0044 kullanılmadı** (dizinde notu var).
- **Dalda bekleyen:** yok.
- **Ayrılmış** (dizinde satırı var): A3.1b 0077–0078, A8.2 0079–0080. **Sıradaki boş numara:** 0081. Numarası koda ya da belgeye girmiş bir ADR kaydırılmaz; çakışırsa henüz birleşmemiş olan kaydırılır.

## 5. Temizlik

- Birleşmiş oturumların çalışma kopyaları ve dalları duruyor (`git worktree list`); `main`'in önünde commit'i olmayanlar güvenle kaldırılabilir. Oturumları arşivlemek (`archive_session`) yalnızca kullanıcının onayıyla.

## 6. Kullanıcı

- Kurucu, Tuna Akgün. Türkçe yazar. Momentum ister; kararları kısa özetle ister, çoğu zaman oturumun kendi penceresinde verir.
- Her indirme ve kurulum önce sorulur. Push yok.
- Arayüzde büyük harf yok; SF Pro yalnızca Mac arayüzünde, filmde değil.
- Kalıcı tercihleri hafızada: `~/.claude/projects/-Users-tuneay-dev-Studio/memory/`.

## 7. Yeni koordinatör için prompt

```
Sen aurmotion'ın yeni koordinatör oturumusun. Önce CLAUDE.md'yi, sonra docs/oturumlar/koordinator-devir.md'yi oku; belgeleri baştan sona okuma. Ardından sırayla:
1. A4.2'nin ADR 0076 kararını (dört seçenek; öneri 4) ve ADR 0074–0075 onayını bana kısaca özetleyip iste; kararı A4.2 oturumuna ilet. Birleştirme karardan sonra, devir belgesindeki yöntemle; push etme.
2. A3.1b'nin biten dalını doğrula, ADR 0077–0078'i bana getir, main'e birleştir; altın kareler ve apps/desktop'ın presented testi yeni main'de yeniden ölçülür.
3. A7.2 için dört kararı sor (devir belgesi §3), sonra docs/oturumlar/a7.2-proje-paketi.md ile kendi çalışma kopyasında Opus modeliyle başlat; A3.2'nin promptunu bana öner (A4.2'nin notlarıyla).
```
