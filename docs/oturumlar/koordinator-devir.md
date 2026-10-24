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
- **zsh tuzakları:**
  - `path` ve `fpath` değişken adı olarak kullanılmaz; PATH'i ezer.
  - `$DEĞİŞKEN` kelimelere bölünmez. Yollar açıkça yazılır ya da `${(f)DEĞİŞKEN}` kullanılır.
  - `"$b:dosya"` biçimi `:` değiştiricisine takılır; `"${b}:dosya"` yazılır.
  - `echo ====` hata verir.
- **`cargo` PATH'te değil:** `export PATH="$(brew --prefix rustup)/bin:$PATH"`.
- **Çalışma kopyalarında font dosyası ve referans videosu yok.** Fontlar ana klasörden kopyalanır; videolar ana klasördeki mutlak yoldan okunur.
- **Yeni referans videosu** `references/_inbox/`'a konur. `.gitignore`, `references/` altındaki her `.mp4` ve `.mov` dosyasını dışarıda tutar.

## 3. Durum (2026-10-24, ikinci devir)

**`main` 36bc9c3:** `scripts/check.sh all` yeşil; 275 Rust testi, `packages/ui` 55, `packages/sdk` 22 test.

**Bitenler:**
- A0; A1.1–A1.4; A2.1–A2.4 (render, metin, H.264 ve ProRes, kalite kapıları); A6.1–A6.5 (tasarım sistemi, bileşenler, yedi onaylı ekran ve his prototipleri).
- P1, P2 (19 font ailesi), P3, P4 (0008 Claude Cowork), P5 (kodlu primitif çalışma zamanı), P6 (görünüm ölçümü, ADR 0048–0049).
- Mimari sıçrama: ADR 0051–0054. **A4.0** film yazım SDK'sı: ADR 0058–0059 ve 0062 (0051'in 3× eşiği ölçüme göre düzeltildi; kullanıcı A yolunu seçti).

**Onay bekleyen, birleşmemiş:**

| Dal | İş | Bekleyen |
|---|---|---|
| `claude/hopeful-leavitt-7e1108` | A2.5 · Vello kapı kararı: eğriler CPU'da düzleşir, `fine.wgsl` dikey kenar yaması, altın kareler yenilendi, M1 tanımı 4K ProRes'te ölçüldü (20,7 sn, dokuz kapı); 282 test | ADR 0060 ve 0061 "Önerildi". Deneme birleştirmesi hazır: `.claude/worktrees/coord-merge-a40`, dal `coord/merge-a40`, `main`'in ucuna A2.5 birleştirilmiş, dizin çözülmüş. `check.sh all` bu içerikte yeşil: 282 Rust testi (sonraki tek fark bu belge). `main`'e almadan önce `git merge-base --is-ancestor main coord/merge-a40` doğru olmalı; değilse denemeyi §2'deki yöntemle `main` üstüne yeniden kur |

A2.5b başlamadan kullanıcıdan üç karar daha: örtüşen konturlar için `i_overlay` 9.1.0 (MIT OR Apache-2.0) mı bağımlılıksız melez yol mu; teslim formatı ProRes 422 HQ mı 4444 mü (CRF nöbeti açıldı, ADR 0060); iki gölgelendirici yamasının Vello'ya yukarı bildirimi (dış hizmete veri gönderir).

**Sıradaki işler, sırayla:**
1. A2.5'in ADR onayı, sonra `main`'e.
2. **A2.5b** · Örtüşen konturlar. Prompt `docs/oturumlar/a2.5b-ortusen-konturlar.md` (A2.5 birleşince `main`'de). Bitince M1 kapanışı.
3. **A2.6** · Uygulama görüntüleyicisi ve ⏸ demosu. **Promptu yazılmadı;** tanımı yol haritası §2 satır 2.6. A6.4 bileşenleri ve A6.5 ekranları (`packages/ui`, `/screens.html`) hazır; `apps/desktop` bu adımda açılır.
4. A7.1 promptu hazır (`docs/oturumlar/a7-masaustu-uygulamasi.md`) ama A2.6'dan sonra.

**Paralel yürüyebilecekler:** **A4.1** direktifler v1 (prompt hazır, `a4.1-direktifler-v1.md`; SDK `main`'de); P9 (prompt hazır); P7 (P6 bitti, A3.1 bekliyor); P10.

**Oturumlar (2026-10-24):** A2.5 `local_c5b0aa23-f917-4998-a691-e94024ca589f`, A4.0 `local_249984b2-aca2-468a-ab04-617d5632eaf4`, A6.5 `local_99d39a9d-7981-4910-829b-6664035ca94b`. A6.5'in galeri sunucusu (3200) açık kalmış olabilir.

## 4. ADR numaraları

- **`main`'de:** 0001–0043, 0045–0059 ve 0062. **0044 kullanılmadı** (dizinde notu var).
- **Dalda bekleyen:** 0060–0061 (A2.5).
- **Sıradaki boş numara:** 0063. Paralel başlayacak oturumlara aralık ver ve dizine "Ayrıldı" satırı yaz: öneri A2.5b 0063–0064, A4.1 0065–0066. Numarası koda ya da belgeye girmiş bir ADR kaydırılmaz; çakışırsa henüz birleşmemiş olan kaydırılır.

## 5. Temizlik

- `.claude/worktrees/coord-merge-a40` koordinatörün deneme kopyasıdır; A2.5 `main`'e alınınca `git worktree remove --force` ve `git branch -d coord/merge-a40`.
- Birleşmiş oturumların çalışma kopyaları ve dalları duruyor (`git worktree list`); `main`'in önünde commit'i olmayanlar güvenle kaldırılabilir. Oturumları arşivlemek (`archive_session`) yalnızca kullanıcının onayıyla.

## 6. Kullanıcı

- Kurucu, Tuna Akgün. Türkçe yazar. Momentum ister; kararları kısa özetle ister, çoğu zaman oturumun kendi penceresinde verir.
- Her indirme ve kurulum önce sorulur. Push yok.
- Arayüzde büyük harf yok; SF Pro yalnızca Mac arayüzünde, filmde değil.
- Kalıcı tercihleri hafızada: `~/.claude/projects/-Users-tuneay-dev-Studio/memory/`.

## 7. Yeni koordinatör için prompt

```
Sen aurmotion'ın yeni koordinatör oturumusun. Önce CLAUDE.md'yi, sonra docs/oturumlar/koordinator-devir.md'yi oku; belgeleri baştan sona okuma. Ardından sırayla:
1. A2.5'in ADR 0060–0061'ini bana kısaca özetle ve onayımı iste; A2.5b için üç kararı da sor (i_overlay mi melez yol mu; ProRes 422 HQ mı 4444 mü; yamaların Vello'ya bildirimi). Onaylarsam hazır deneme birleştirmesini (.claude/worktrees/coord-merge-a40, dal coord/merge-a40) devir belgesindeki yöntemle doğrulayıp main'e ileri sar; push etme.
2. Birleşince A2.5b'yi (docs/oturumlar/a2.5b-ortusen-konturlar.md) ve A4.1'i (docs/oturumlar/a4.1-direktifler-v1.md) kendi çalışma kopyalarında başlat; ADR aralıklarını devir belgesi §4'ten ver ve dizine yaz.
3. A2.6'nın promptunu yaz (yol haritası §2, satır 2.6; A6.4 bileşenleri ve A6.5 ekranları hazır) ve bana öner.
```
