# Koordinatör devri

> İlk sürüm 2026-10-24, önceki koordinatörün context'i dolunca yazıldı; aynı gün ikinci koordinatör §3–§5 ve §7'yi güncelledi. Yeni koordinatör önce `CLAUDE.md`'yi, sonra bu belgeyi okur. Belgeleri baştan sona okumaz; okuma haritası `CLAUDE.md` §1'de.

## 1. Koordinatörün işi

- **Adımları başlatır.** Her adımın promptu oturum başlamadan `docs/oturumlar/` altına yazılır; oturum `start_session` ile açılır. Kullanıcı istediyse hemen başlatılır, kendi önerinse kart olarak sunulur. Bir arka plan bildirimiyle açılan turda uygulama doğrudan başlatmayı reddeder; o turda kart sunulur.
- **Biten işi doğrular ve `main`'e birleştirir.** Bir oturumun raporu kanıt değildir; dal ve kontroller kendin denetlenir. Kullanıcının bir oturumun penceresinde verdiği karar geçerlidir; `list_events` ile kendi sözleri bulunur ve raporda alıntılanır.
- **ADR numaralarını dağıtır.** Paralel oturumlara aralık verilir (§4) ve dizine "Ayrıldı" satırı yazılır; birleşince satır kaldırılır.
- **Kullanıcının kararını gerektiren her şeyi ona getirir:** ADR onayı, ⏸ durakları, bağımlılık ve indirme onayları, push.
- **Kendisi büyük kod yazmaz.** Küçük belge düzeltmeleri, prompt yazımı ve birleştirme dışında iş adım oturumlarındadır.

## 2. Kurallar (yaşanarak öğrenildi)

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

## 3. Durum (2026-10-24, ikinci devir)

**`main`:** `scripts/check.sh all` yeşil; 320 Rust testi, `packages/ui` 55, `packages/sdk` 22, `directives` 28, `apps/desktop` 3 test.

**Bitenler:**
- A0; A1.1–A1.4; A2.1–A2.5b (render, metin, H.264 ve ProRes, kalite kapıları, Vello kapı kararı ADR 0060–0061, örtüşen konturlar ve CRF nöbeti ADR 0063–0064); 🏁 **M1 kapandı** (2026-10-24: `first-frame` ve `text-sheet` 4K ProRes, deterministik, dokuz kapı, hash raporu); **A2.6** uygulama görüntüleyicisi (`apps/desktop`: Tauri 2 kabuğu, tek yüzey, köprü Rust'ta, sunum yolu ve bit eşitliği; ADR 0067–0068; ⏸ demo kurucu onaylı); **A3.1** dither, 2×2 süper örnekleme, hareket bulanıklığı, gren ve shader düğümü (ADR 0069–0071; final 4×4 kurucu kararı, 3.1b); **A7.1** masaüstü v1: yerli zaman çizelgesi, tuval etkileşimi, alt pencereler, düzenleme ve kanıt, sürekli ölçek, kullanım bulgularının 18'i (ADR 0072–0073); **A4.2** beyin servisi v1: WASM çekirdek, dört dönüş araç, direktif CI'ı model yazarla, düzeltme döngüsü deneyi (ADR 0074–0076); **A3.1b** Vello'nun karo kenarı sızıntısı kapandı (üçüncü yama), final 4×4, x264 ayarı çubuklu rampada 0 bant (ADR 0077–0078); A6.1–A6.5 (tasarım sistemi, bileşenler, yedi onaylı ekran ve his prototipleri).
- P1, P2 (19 font ailesi), P3, P4 (0008 Claude Cowork), P5 (kodlu primitif çalışma zamanı), P6 (görünüm ölçümü, ADR 0048–0049).
- Mimari sıçrama: ADR 0051–0054. **A4.0** film yazım SDK'sı: ADR 0058–0059 ve 0062 (0051'in 3× eşiği ölçüme göre düzeltildi; kullanıcı A yolunu seçti). **A4.1** direktifler v1: `directives/` paketi, İngilizce direktifler, ajan şemaları `atelier-perception`'dan üretilir, direktif CI'ı ve kalibrasyon düzeneği (ADR 0065–0066).

**Onay bekleyen, birleşmemiş:** yok. A2.5 (ADR 0060–0061), A2.5b (ADR 0063–0064) ve A2.6 (ADR 0067–0068) 2026-10-24'te kabul edilip `main`'e alındı.

Açık kurucu kararları: teslim formatı ProRes 422 HQ mı 4444 mü (sayılar ADR 0064'te; karar gelene kadar 422 HQ); iki Vello gölgelendirici yamasının yukarı bildirimi (dış hizmete veri gönderir, yapılmadı).

**Çalışanlar (2026-10-25 sabahı, kurucu devriyle, hepsi Opus, kendi çalışma kopyalarında):**
1. **A3.2** · Algı modülü (`atelier-perception`), ADR 0081–0083.
2. **A3.3** · İlk primitifler (`atelier-eval`, `atelier-motion`, `atelier-render`, `atelier-text`), prompt `docs/oturumlar/a3.3-ilk-primitifler.md`, ADR 0084–0086; beynin filmlerini çizilebilir kılar; A3.4 ve A3.5 promptlarını yazar.
3. **A1.5** · Şema 2 (`spec/`, `atelier-doc`, `atelier-solver`, `packages/types`), prompt `docs/oturumlar/a1.5-sema-2.md`, ADR 0087–0089.
4. **A7.2** · Proje paketi (`apps/desktop`), prompt `docs/oturumlar/a7.2-proje-paketi.md`, ADR 0090–0091; dört kararı oturum kendisi verir.
5. **A8.2** · Kimlik (`services/api-brain`, masaüstünün hesap kısmı), ADR 0079–0080; WorkOS hesabı ve yerel Postgres kurucudan (dış hesap ve kurulum).

**Sırada:** P9 ve P7 A3.3'ten sonra (motor hattı tek sıra); A3.4 (M2 denemesi) ve A3.5 A3.3'ten sonra; A4.3 P7, P9 ve P10'dan sonra; P10 model bütçesi ve Figma hesabı ister (kurucu); A8.5 A8.2'den sonra. Birleştirmede anlam çakışması beklenir (aynı `struct`'a paralel alan, `Op` varyantı): deneme kontrolü şart.

**A8.2 · Kimlik** (kurucu isteği, 2026-10-25 sabahı): prompt `docs/oturumlar/a8.2-kimlik.md`, ADR 0079–0080; WorkOS AuthKit, yerel Postgres'e karşı geliştirme, A8.1'i beklemez; web kaydı AuthKit'in sayfalarıyla, `apps/web` A9'da. Üyelik satışı A8.5 (Stripe).

**Paralel yürüyebilecekler:** **A4.2** beyin servisi (prompt hazır, `a4.2-beyin-servisi.md`; başlamadan kurucu kararları: A3.2 telemetrinin sırası, Claude API erişimi ve `@anthropic-ai/sdk`, wasm32 hedefi; ajanların modeli kurucu tercihiyle Opus 5.5); P9 (prompt hazır); P7 (P6 bitti, A3.1 bekliyor); P10. Çalışanlar yukarıda.

**Oturumlar (2026-10-24):** A2.5 `local_c5b0aa23-f917-4998-a691-e94024ca589f`, A4.0 `local_249984b2-aca2-468a-ab04-617d5632eaf4`, A6.5 `local_99d39a9d-7981-4910-829b-6664035ca94b`. A6.5'in galeri sunucusu (3200) açık kalmış olabilir.

**Gece notu (2026-10-25):** Kurucu uyudu; bu koordinatör oturumuyla yarın kaldığı yerden, yol haritasındaki sırayla devam edilecek. Sabah bekleyen kararlar: A3.1b'nin ADR 0077 (üçüncü Vello yaması, final 4×4) ve 0078 (x264 ayarı); A4.2'nin ikinci ölçümü ve ADR 0076'nın akıbeti; A7.2'nin dört kararı; A3.2'nin önerisi. Oturumlara "yeni iş başlatma, bekle" dendi.

## 4. ADR numaraları

- **`main`'de:** 0001–0043, 0045–0078 ve 0092 (P11 dördüncü tur). **0044 kullanılmadı** (dizinde notu var).
- **Dalda bekleyen:** yok.
- **Ayrılmış** (dizinde satırı var): A8.2 0079–0080, A3.2 0081–0083, A3.3 0084–0086, A1.5 0087–0089, A7.2 0090–0091. **Sıradaki boş numara:** 0093. Numarası koda ya da belgeye girmiş bir ADR kaydırılmaz; çakışırsa henüz birleşmemiş olan kaydırılır.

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
1. Çalışan oturumların (A8.2; açılmışsa A3.2 ve A7.2) biten dallarını devir belgesindeki yöntemle doğrula, ADR onaylarını bana kısaca özetleyip iste, main'e birleştir; push etme.
2. §3'teki sırayla devam et: A3.2'yi kart olarak öner ya da onayımla başlat (Opus); A7.2 için dört kararı sor, sonra başlat; A3.2 bitince A3.3'ün promptunu kontrol et ve öner.
3. Her yeni oturumu Opus modeliyle, kendi çalışma kopyasında aç; ADR aralığını §4'ten ver ve dizine yaz.
```
