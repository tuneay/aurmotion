# CLAUDE.md

**aurmotion:** yapay zekâ yerli bir motion üretim stüdyosu. Kullanıcı ne istediğini anlatır; Claude niyet belgesi ve motorun sözleşmeleri içinde kod yazarak benzersiz işler üretir. Hedef, Claude'un tek başına yapabildiğinin ve After Effects tarzı işlerin ötesi ([ADR 0029](docs/adr/0029-kodlu-primitifler-birinci-sinif.md)). Kodda ürün adı geçmez; nötr kod adı **`atelier`**'dir ([ADR 0012](docs/adr/0012-kod-adi-ve-dil-kurallari.md)). Ad her yerde küçük harfle yazılır ([ADR 0015](docs/adr/0015-urun-adi-aurmotion.md)).

Bu dosya her oturumda otomatik yüklenir; bu yüzden kısa tutulur. Ayrıntı bağlantılı belgelerdedir.

## 1. Okuma haritası

Ne okuyacağını görev belirler. Her şeyi okumak zaman ve token yakar: bölüm numarasıyla oku, gerisini açma.

**Her oturumda:**
1. Bu dosya. Zaten yüklü.
2. [`docs/yol-haritasi.md`](docs/yol-haritasi.md)'nde yalnızca kendi adımın: bitti tanımı (§2) ve ilerleme satırı (§6). Dosyanın tamamını okuma; `grep -n "1.1" docs/yol-haritasi.md` yeter.
3. Oturum promptundaki okuma listesi ([`docs/oturumlar/`](docs/oturumlar/)).

**Göreve göre** (yollar `docs/` altında):

| Görev | Oku |
|---|---|
| Niyet belgesi, çözücü, operasyon günlüğü (A1) | `cekirdek-mimari.md` §2–§4, §8.1 · `veri-mimarisi.md` §3 · ADR 0002, 0003 |
| Hareket token'ları, primitifler, imza hareket (A1.4, A3.3, P9) | `mimari.md` §3.2–§3.3 · `cekirdek-mimari.md` §8.1 · FELSEFE |
| Varlık ustalaştırma: yükleneni bileşene çevirmek (P10) | `mimari.md` §3.9 · `tipografi-stratejisi.md` §4 · ADR 0034 |
| Kodlu primitifler ve çalışma zamanı (P5, A4.3) | `cekirdek-mimari.md` §4 · `../spec/02-belge-modeli.md` §10 · ADR 0002, 0029 |
| Render, renk, kalite kapıları (A2, A3.1) | `render-mimarisi.md`, ilgili bölüm · ADR 0004, 0005 |
| Işık, malzeme, 3D, görünüm ölçümü (P6–P8) | `render-mimarisi.md` §2, §3, §8–§8.1 · ADR 0004, 0029 |
| Metin ve font (A2.2, P2) | `tipografi-stratejisi.md` · `render-mimarisi.md` §5 · ADR 0011 |
| Algı ve linter'lar (A3.2) | `mimari.md` §3.5 · `cozumler.md` Y1 · araştırma raporu §8 |
| Ses (P3, A5) | `mimari.md` §3.4 · `cozumler.md` Y2 · FELSEFE ilke 6 |
| Altın set, hakem, cırcır (A4.4) | `../evals/README.md` · ADR 0053, 0054, 0103, 0104 |
| Yapay zekâ beyni ve direktifler (A4) | `mimari.md` §3–§4 · `direktif-mimarisi.md` · `cozumler.md` · FELSEFE |
| Masaüstü ve arayüz (P1, A2.6, A6, A7) | `tasarim-sistemi.md` · `teknoloji-yigini.md` §3–§4 · `urun-akisi.md` §2 · ADR 0006, 0019, 0025, 0042, 0043 |
| Bulut, veri, kredi (A8) | `teknoloji-yigini.md` §1–§2 · `veri-mimarisi.md` · ADR 0009, 0010 |
| Ürün akışları (A9) | `urun-akisi.md` |
| Referans işleme ("inbox'ı işle") | `../references/README.md` · `../references/techniques.md` (grep) |
| Altyapı, CI, araç zinciri | Bu dosya yeter |

- **[`FELSEFE.md`](FELSEFE.md)** (11 KB): Kaliteye, harekete, tipografiye, sese, markaya ya da yapay zekâ ajanlarına dokunan işte tamamını oku. Saf altyapı işinde §2'deki özet yeter.
- **Kararlar:** [ADR dizini](docs/adr/README.md) her kararı tek satırda özetler. Yalnızca işine dokunan ADR'yi aç.
- **Belge haritası:** [`docs/README.md`](docs/README.md) hangi belgenin hangi konunun sahibi olduğunu söyler.

**Bütünüyle okunmayanlar:**

| Dosya | Boyut | Nasıl okunur |
|---|---|---|
| `docs/arastirma/01-motion-design-ve-ai-slop.md` | 212 KB | Yalnızca gereken bölüm ya da kural kodu: `grep -n "HRK-10" …` |
| `docs/arastirma/research_notes/` | 404 KB | Ham kanıt arşivi. Bir iddianın kaynağı sorulmadıkça açılmaz |
| `references/*/*/breakdown.md` | 12–45 KB | Yalnızca görevin ilgilendiği referans, ilgili bölüm |
| `references/*/*/motion-measurements.json` | 93 KB | `jq` ile sorgula |
| `references/catalog.json` | 29 KB | `jq` ile sorgula; özet tablo `references/INDEX.md` |
| `docs/mimari.md` | 39 KB | Bölüm bölüm |

Uzun komut çıktısını `tail` ya da `grep` ile kısalt.

## 2. Kalite çıtası

- **Cırcır:** Yeni sürüm, mevcut şampiyonu yenemiyorsa girmez. Kod için de geçerli.
- **Ölç:** Her iddia ölçülür. "Çalışıyor gibi" bitti değildir; bitti, ölçülebilir tanımın karşılanmasıdır.
- **Az ama doğru:** Emin değilsen ekleme, çıkar. Erken soyutlama yok, erken kod yok.
- **Dokunulmayan piksel değişmez:** Determinizm ve hash, test edilen bir sözleşmedir: aynı girdi, aynı arka uçta aynı bit.
- **Varsayılana güvenme:** Çerçeve ve model varsayılanları slop'un kaynağıdır. Her sayı bir token'a ya da ölçülmüş bir kaynağa bağlanır.
- **Kullanıcı L3'ün altını hiç görmez.** Hedef her işte L5'tir (FELSEFE, kalite merdiveni).

Kararları yeniden tartışma; uygula. Bir karar yanlış görünüyorsa ya da iki belge çelişiyorsa kendin çözme, kullanıcıya sor.

## 3. Depo haritası

```
crates/atelier-{doc,solver,motion,eval,code,render,text,audio,media,perception,engine}   Rust motor
crates/atelier-tokens    packages/tokens'tan üretilen arayüz token'ları (Rust)
services/sync            Rust senkron sunucusu (atelier-doc)
services/render-worker   Rust başsız render işçisi (atelier-engine)
services/api-brain       TypeScript yapay zekâ beyni
packages/types           Rust'tan üretilen TypeScript tipleri
packages/tokens          Arayüz token'larının tek kaynağı (tokens.json) ve üreticisi (ADR 0026)
packages/ui              Panel bileşenleri, ikonlar (icons.json) ve galeri: React Aria + token'lar (ADR 0042)
apps/site                Tanıtım sitesi: statik Next.js ve Motion (ADR 0038, P11)
directives/              Direktifler v1: anayasa, zanaat, roller (İngilizce); direktif CI'ı ve kalibrasyon düzeneği (ADR 0065, 0066)
evals/                   Altın set, cırcır farkı, hakem koşusu, kalibrasyon kapısı, bekçi ve sayaç, A/B planları (ADR 0103, 0104)
docs/  docs/adr/         Türkçe belgeler ve karar kayıtları
docs/oturumlar/          Oturum promptları (yol haritası §5)
spec/                    Niyet belgesi şartnamesi ve örnek belgeler (A1.1)
references/              Referans kütüphanesi (videolar depo dışında, ADR 0014)
fonts/                   Font manifesti, doğrulama kayıtları, kartlar (dosyalar depo dışında, ADR 0020)
scripts/check.sh         CI'ın çalıştırdığı kontrollerin aynısı
vendor/                  Yamalı üçüncü taraf kaynaklar, workspace dışında (vello_shaders: ADR 0039)
```

Kod klasörlerinin hepsi şu an derlenen iskeletlerdir. Henüz olmayan klasörler, adımları gelince açılır:
- `apps/desktop`: A2.6 (görüntüleyici), ardından A7
- `apps/web`: A9
- `infra/`: A8.1

## 4. Komutlar

```bash
scripts/check.sh all    # CI ile birebir aynı: rust + ts + types + tokens + refs. Commit'ten önce yeşil olmalı
scripts/check.sh rust   # testlerin fontlarını getirir (fetch.py), cargo fmt --check, clippy -D warnings, test
scripts/check.sh media  # yalnızca atelier-media: GPU'suz video testleri; ffmpeg, macOS'ta AVFoundation çözer
scripts/check.sh ts     # pnpm install --frozen-lockfile, biome ci, tsc
scripts/check.sh types  # packages/types'ı Rust'tan yeniden üretir; bayatsa hata verir
scripts/check.sh tokens # token'ları tokens.json'dan yeniden üretir; bayatsa hata verir
scripts/check.sh refs   # katalog doğrulaması; katalog bayatsa hata verir
scripts/check.sh evals  # altın set kendini sabitler, evals'in türetilmiş dosyaları taze ve deterministik (GPU'suz)
pnpm fix                # Biome ile biçimle ve otomatik düzelt
```

`cargo` bulunamıyorsa (rustup Homebrew'dan kurulu): `export PATH="$(brew --prefix rustup)/bin:$PATH"`.

## 5. Kod kuralları

- **Dil:** Kod, yorum, commit mesajı ve dal adı İngilizce; belgeler Türkçe. Terimler için §8'deki sözlük kullanılır.
- **Commit:** Başlık İngilizce, emir kipinde ve en fazla 72 karakter. Gövde "neden"i anlatır. Bir commit, bir mantıksal değişiklik.
- **Rust:**
  - Sürüm `rust-toolchain.toml` ile sabit, edition 2024.
  - Workspace lint'leri `Cargo.toml`'dadır: clippy pedantic, `missing_docs`, `unsafe_code = deny`, testler dışında `unwrap` yok.
  - Bir lint'i susturmak gerekirse `#[expect(lint, reason = "…")]` kullanılır; gerekçesiz susturma yok.
  - `unsafe` yalnızca FFI ya da GPU sınırında, `// SAFETY:` yorumuyla ve yerel izinle yazılır.
- **TypeScript:**
  - `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` açık.
  - Biome ile biçimlenir ve lint edilir ([ADR 0013](docs/adr/0013-typescript-bicimlendirme-ve-lint-biome.md)).
  - `any`, `!` ve `console` yok.
- **Tipler Rust'ta tek kaynaktır.** TypeScript tipleri üretilir, elle yazılmaz ([ADR 0001](docs/adr/0001-motor-cekirdegi-rust.md)).
- **Bağımlılıklar:**
  - Sürüm tam sabitlenir; kilit dosyaları commit edilir.
  - Her yeni bağımlılığın gerekçesi ve lisans kontrolü olur; önemliyse ADR yazılır.
- **Determinizm:** Çıktıyı şunlar etkileyemez: sırasız koleksiyon iterasyonu, duvar saati, tohumsuz rastgelelik, platforma bağlı float yolu.
- **Üretilen dosyalar elle düzenlenmez:**
  - `references/catalog.json` ve `references/INDEX.md`
  - `references/techniques.md` içindeki "Görüldüğü yer" sütunu
  - `Cargo.lock` ve `pnpm-lock.yaml`
  - `packages/types/schema/atelier.schema.json` ve `packages/types/src/index.ts` (`atelier-doc`'tan üretilir; `scripts/check.sh types` yeniden üretir)

## 6. Test ve ADR disiplini

- **Bitti tanımı:** Her adımın ölçülebilir bir bitti tanımı var (yol haritası §2). Adım, tanım karşılanınca biter.
- **Test kodla aynı commit'te gelir.**
  - Belge ve çözücü için: özellik tabanlı testler, fuzzing ve altın testler.
  - Render için: altın kareler ve determinizm (aynı arka uçta bit-bit aynı).
- **Önce test:** Bir hatayı düzeltmeden önce onu yakalayan testi yaz.
- **Gevşetme yok:** Testi geçirmek için testi ya da eşiği gevşetme.
- **ADR:** Mimari her karar `docs/adr/` altına yazılır ([şablon](docs/adr/sablon.md)). Kabul edilmiş bir karar değişirse yeni bir ADR yazılır. Sıra: önce belge, sonra ADR, en son yol haritası.

## 7. Oturum düzeni

Ayrıntı: [`docs/yol-haritasi.md`](docs/yol-haritasi.md) §4–§5.

- **Bir oturum, bir adım.** Prompt `docs/oturumlar/` altına yazılır ve şunları verir:
  - adım numarası ve bitti tanımı
  - okuma listesi, §1'deki haritadan bölüm numarasıyla
  - dokunulmayacak alanlar
- **Sırayla ve doğrudan `main`'de:** Oturumlar sırayla çalışır ve yerel `main`'e doğrudan commit atar. Dal ve worktree yalnızca iki oturum aynı anda çalışacaksa açılır. GitHub'a push yalnızca kullanıcı isteyince.
- **Kapsamın dışına çıkma.** Paralel oturumlar aynı dosyalara dokunmaz.
- **Kök dosya kısa kalır.** Bir modülün kendine özgü kuralları, klasörü açılınca kendi `CLAUDE.md`'sine yazılır (ör. `crates/atelier-doc/CLAUDE.md`). O dosya yalnızca o klasörde çalışılırken yüklenir.
- **⏸ duraklarında dur.** Kullanıcı onayı olmadan sonraki aşamaya geçme.
- **Bitirince:**
  - Yaptıklarını ve bilinçli olarak yapmadıklarını özetle.
  - `docs/yol-haritasi.md` §6'daki kendi satırını güncelle.
  - Sıradaki adımın promptunu `docs/oturumlar/` altına yaz.

## 8. Sözlük: belge → kod

| Belgede | Kodda |
|---|---|
| niyet belgesi | intent document (`atelier-doc`) |
| zaman çözücü | time solver (`atelier-solver`) |
| kısıt / anahtar kare | constraint / keyframe |
| operasyon günlüğü / operasyon | operation log / op |
| durum hash'i / anlık görüntü | state hash / snapshot |
| öneri dalı | suggestion branch |
| primitif / hareket token'ı | primitive / motion token |
| render grafiği / kompozitör | render graph / compositor |
| kalite kapısı / altın kare | quality gate / golden frame |
| hareket telemetrisi / linter | motion telemetry / linter (`atelier-perception`) |
| yönetmen / eleştirmen | director / critic |
| şampiyon / rakip | champion / challenger |
| kredi defteri / kullanım olayı | credit ledger / usage event |
| çapa / okuma penceresi | anchor / reading window |
| zaman boyutu: sar / doldur / sabit | timing: hug / fill / fixed |
| düzen: sıralı / paralel; geçiş bağı | arrange: sequence / parallel; bond |
| vuruş ızgarası / vuruşa yapıştırma / elle sabitleme | tempo / snap / pin |
| en erken çözüm / çelişki döngüsü | least solution / conflict cycle |
| toplu operasyon / yol / kilit | batch / path / lock |
| kodlu primitif / kum havuzu | code primitive / sandbox |

## 9. Yapma

- **Varsayılan yay yok:** Çerçevenin ya da modelin varsayılan yayını veya easing'ini kullanma. Config verilmemiş yay yoktur; motorun yayı `T = 0,5 sn, b = 0` (`HRK-10`).
- **Filmde ve logoda SF Pro yok:** Lisansı videoya, render çıktısına ve logoya izin vermiyor (`TYP-10`). Masaüstü arayüzü macOS sistem fontunu yalnızca işletim sistemi üzerinden kullanır; font dosyası depoya ve pakete girmez ([ADR 0024](docs/adr/0024-arayuz-yazisi-sistem-fontu.md)). Inter, Space Grotesk, Instrument Serif ve Playfair Display'i kendiliğinden önerme ([ADR 0011](docs/adr/0011-serif-odakli-ofl-font-stratejisi.md)).
- **GSAP yok:** Editörde de çalışma zamanında da. Lisansı yasaklıyor.
- **Lisanssız varlık yok:** Lisans kaydı olmayan font, müzik, SFX ya da görseli kullanma ve depoya ekleme.
- **Uydurma yok:** Uydurma arayüz ekranı ya da veriyle uyuşmayan sayı, grafik veya tarih üretme.
- **Kimlik kopyalama yok:** Referanslardan marka kimliği (logo, motif, imza renk, metin) kopyalama; zanaati al.
- **Videolar git'e girmez:** `source.mp4` ya da başka büyük veya telifli dosya ekleme ([ADR 0014](docs/adr/0014-referans-videolari-depo-disinda.md)).
- **Kodda ürün adı yok:** Ürün adı değişti, kod değişmedi; böyle kalacak.
- **Ürün yoluna girmeyenler:** genel CRDT kütüphanesi ([0003](docs/adr/0003-semaya-bagli-operasyon-gunlugu.md)), ara renderer ve Remotion ([0005](docs/adr/0005-ara-renderer-yok.md)).
- **Erken açma yok:** Adımı gelmemiş bir klasörü ya da çatıyı açma. Tauri iskeleti P1 kararından önce kurulmaz.
- **Sessiz karar değişikliği yok:** Bir kararı ADR ve kullanıcı onayı olmadan değiştirme.
- **Onaysız dış işlem yok:** Kullanıcı onayı olmadan araç kurma, indirme yapma, `main`'e push etme ya da dış bir hizmete veri gönderme.
- **Ertelenmiş kusur yok:** "Sonra düzeltiriz" diye TODO bırakma. Ya şimdi doğru yap ya da yol haritasına bir adım olarak yaz.
- **Toptan okuma yok:** Büyük belgeleri bütünüyle okuma (§1).
