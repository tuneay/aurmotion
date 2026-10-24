# Koordinatör devri

> 2026-10-24. Önceki koordinatörün context'i dolduğu için kurucunun isteğiyle yazıldı. Yeni koordinatör önce `CLAUDE.md`'yi, sonra bu belgeyi okur. Belgeleri baştan sona okumaz; okuma haritası `CLAUDE.md` §1'de.

## 1. Koordinatörün işi

- **Adımları başlatır.** Her adımın promptu oturum başlamadan `docs/oturumlar/` altına yazılır; oturum `start_session` ile açılır. Kullanıcı istediyse hemen başlatılır, kendi önerinse kart olarak sunulur.
- **Biten işi doğrular ve `main`'e birleştirir.** Bir oturumun raporu kanıt değildir; dal ve kontroller kendin denetlenir.
- **ADR numaralarını dağıtır.** Paralel oturumlara aralık verilir (§4).
- **Kullanıcının kararını gerektiren her şeyi ona getirir:** ADR onayı, ⏸ durakları, bağımlılık ve indirme onayları, push.
- **Kendisi büyük kod yazmaz.** Küçük belge düzeltmeleri, prompt yazımı ve birleştirme dışında iş adım oturumlarındadır.

## 2. Kurallar (yaşanarak öğrenildi)

- **Push yok.** GitHub'a yalnızca kullanıcı isteyince gönderilir. Yerel `main` origin'in çok önünde; CI'daki lavapipe koşusu ve altın kare kayıtları ilk push'ta görülecek.
- **Sıralı iş ana klasörde ve doğrudan `main`'e.** Aynı anda birden fazla oturum çalışacaksa her biri kendi çalışma kopyasında (`use_worktree: true`) çalışır ve birleştirmeyi koordinatör yapar.
- **Kurucunun site oturumu** (`apps/site`, "Aurmotion web sayfası tasarımı") ana klasörde, bağımsız olarak çalışabilir. Bu yüzden ana klasörde commit atarken yalnızca kendi dosyalarını al: `git commit -m … -- <yollar>`.
- **Birleştirmeden önce:**
  1. Dalın commit'leri, kapsamı ve dokunmaması gereken yerler.
  2. ADR durumları. "Önerildi" durumunda bir ADR varsa önce kullanıcıya kısa bir özetle onay sorulur, sonra birleştirilir. Onay hem ADR'ye hem dizine hem yol haritasına işlenir.
  3. Çakışmalar: `git merge-tree --write-tree --name-only main <dal>`.
  4. Birden fazla dal varsa geçici bir çalışma kopyasında deneme birleştirmesi yapılır. Font dosyaları ana klasörden kopyalanır, böylece indirme gerekmez. Ardından `scripts/check.sh all` çalıştırılır.
- **Tablo çakışmaları** (`docs/adr/README.md`, `docs/yol-haritasi.md` §6) için `scripts/coord/merge_table_rows.py` kullanılır. İki taraf aynı satırı değiştirmiş ve ikisi de "⏳" ise eski satırı seçer; böyle bir satır elle çözülür. Kodda kullanılmaz; kod çakışması gözle çözülür.
- **Bağlantı denetimi:** `python3 -I scripts/coord/check_md_links.py <dosyalar>`.
- **zsh tuzakları:**
  - `path` ve `fpath` değişken adı olarak kullanılmaz; PATH'i ezer.
  - `$DEĞİŞKEN` kelimelere bölünmez. Yollar açıkça yazılır ya da `${(f)DEĞİŞKEN}` kullanılır.
  - `"$b:dosya"` biçimi `:` değiştiricisine takılır; `"${b}:dosya"` yazılır.
  - `echo ====` hata verir.
- **`cargo` PATH'te değil:** `export PATH="$(brew --prefix rustup)/bin:$PATH"`.
- **Çalışma kopyalarında font dosyası ve referans videosu yok.** Fontlar ana klasörden kopyalanır; videolar ana klasördeki mutlak yoldan okunur.
- **Yeni referans videosu** `references/_inbox/`'a konur. `.gitignore`, `references/` altındaki her `.mp4` ve `.mov` dosyasını dışarıda tutar.

## 3. Durum (devir anında)

**`main`:** `scripts/check.sh all` yeşil, 250 Rust testi (P6 ve A2.4 hariç).

**Bitenler:**
- A0
- A1.1–A1.4
- A2.1–A2.3: render, metin, H.264 ve ProRes
- A6.1–A6.4: tasarım sistemi, logo, token'lar, bileşenler
- P1, P2 (19 font ailesi), P3, P4 (0008 Claude Cowork), P5 (kodlu primitif çalışma zamanı, QuickJS-ng)
- Mimari sıçrama: Fable, ADR 0051–0054, `docs/oneriler/`

**Planlananlar:**
- varlık ustalaştırma (P10, ADR 0034)
- ışık, malzeme, 3D ve imza hareket (P6–P9)
- uygulama görüntüleyicisi (A2.6)

**Onay bekleyen ve birleşmemiş dallar:**

| Dal | İş | Bekleyen |
|---|---|---|
| `claude/nostalgic-gates-a63031` | P6 · görünüm ölçümü: 0001, 0007, 0006 | ADR 0048–0049 "Önerildi" |
| `claude/exciting-snyder-3bce7a` | A2.4 · kalite kapıları, CPU referansı, altın kareler; 245 test | ADR 0050 ve 0055–0057 "Önerildi" |

A2.4'ün ADR'leri 0051–0054 ile çakışmasın diye 0051–0053'ten 0055–0057'ye kaydırıldı (`d66a857`). Bulgu: Vello eğri kenarlarda kenar doğruluğu kapısını geçmiyor; bu A2.5'in konusu.

**Güncelleme, 2026-10-24 (yeni koordinatör):** iki dalın altı ADR'si de kullanıcı onayıyla kabul edildi ve dallar `main`'e birleşti; A2.5'in promptu artık `main`'de.

**Sıradaki işler, sırayla:**
1. P6 ve A2.4'ün ADR'leri için kullanıcı onayı; ardından ikisini birleştir.
2. **A2.5** · Vello kapı kararı. Promptu A2.4 dalında (`docs/oturumlar/a2.5-vello-kapi-karari.md`); birleşince `main`'e gelir.
3. 🏁 **M1** · İlk kare.
4. **A2.6** · Uygulama görüntüleyicisi ve ⏸ demosu. Promptu henüz yazılmadı; tanımı yol haritası §2'de. A6.4 bileşenleri hazır.
5. A3 ve sonrası (yol haritası §2).

**Paralel yürüyebilecekler:**
- **A4.0** · Film yazım SDK'sı. Promptu hazır (`a4.0-film-yazim-sdk.md`); ADR'leri 0058'den başlar. Kullanıcı başlatmak istiyor.
- **P9** · İmza hareket motorları. Promptu P5 yazdı.
- **P10** ve **P7** (P7, P6'nın ölçümlerine bağlı).

## 4. ADR numaraları

- **Kullanılan:** 0001–0043 ve 0045–0057. **0044 kullanılmadı;** dizinde notu var.
- **Dallarda bekleyenler:** yok. 0048–0050 ve 0055–0057, 2026-10-24'te kabul edilip `main`'e birleşti.
- **Ayrılmış:** 0058–0059 A4.0, 0060–0061 A2.5 (dizinde satırı var). **Sıradaki boş numara:** 0062.
- **Paralel oturumlara aralık verilir.** Numarası koda ya da belgeye girmiş bir ADR kaydırılmaz; çakışırsa henüz birleşmemiş olan kaydırılır.

## 5. Temizlik

Birleşmiş oturumların çalışma kopyaları ve dalları duruyor. `git worktree list` ile görülür; `main`'in önünde commit'i olmayanlar güvenle kaldırılabilir. Oturumları arşivlemek (`archive_session`) yalnızca kullanıcının onayıyla yapılır.

## 6. Kullanıcı

- Kurucu, Tuna Akgün. Türkçe yazar. Momentum ister, işleri sırayla yürütür.
- Her indirme ve kurulum önce sorulur. Push yok.
- Arayüzde büyük harf yok; SF Pro yalnızca Mac arayüzünde, filmde değil.
- Kalıcı tercihleri hafızada: `~/.claude/projects/-Users-tuneay-dev-Studio/memory/`.
