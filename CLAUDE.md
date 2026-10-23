# CLAUDE.md

**aurmotion:** yapay zekâ yerli bir motion design stüdyosu, "After Effects'in yapay zekâ yerli halefi". Kodda ürün adı geçmez; nötr kod adı **`atelier`**'dir ([ADR 0012](docs/adr/0012-kod-adi-ve-dil-kurallari.md)). Ad her yerde küçük harfle yazılır ([ADR 0015](docs/adr/0015-urun-adi-aurmotion.md)).

Bu dosya her ajan oturumunun giriş kapısıdır. Kısa tutulur; ayrıntı bağlantılı belgelerdedir.

## 1. Önce oku

1. [`FELSEFE.md`](FELSEFE.md): anayasa. Her karar ve her satır buna göre.
2. [`docs/README.md`](docs/README.md): belge haritası. Her belge tek bir konunun sahibidir.
3. [`docs/yol-haritasi.md`](docs/yol-haritasi.md):
   - §0: çalışma ilkeleri
   - §2: adımının bitti tanımı
   - §4: oturum düzeni
   - §6: ilerleme
4. Adımının belgeleri ve [`docs/adr/`](docs/adr/README.md).

Kararları yeniden tartışma; uygula. Bir karar yanlış görünüyorsa ya da iki belge çelişiyorsa kendin çözme, kullanıcıya sor.

## 2. Kalite çıtası

- **Cırcır:** Yeni sürüm, mevcut şampiyonu yenemiyorsa girmez. Kod için de geçerli.
- **Ölç:** Her iddia ölçülür. "Çalışıyor gibi" bitti değildir; bitti, ölçülebilir tanımın karşılanmasıdır.
- **Az ama doğru:** Emin değilsen ekleme, çıkar. Erken soyutlama yok, erken kod yok.
- **Dokunulmayan piksel değişmez:** Determinizm ve hash, test edilen bir sözleşmedir: aynı girdi, aynı arka uçta aynı bit.
- **Varsayılana güvenme:** Çerçeve ve model varsayılanları slop'un kaynağıdır. Her sayı bir token'a ya da ölçülmüş bir kaynağa bağlanır.
- **Kullanıcı L3'ün altını hiç görmez.** Hedef her işte L5'tir (FELSEFE, kalite merdiveni).

## 3. Depo haritası

```
crates/atelier-{doc,solver,render,text,audio,media,perception,engine}   Rust motor
services/sync            Rust senkron sunucusu (atelier-doc)
services/render-worker   Rust başsız render işçisi (atelier-engine)
services/api-brain       TypeScript yapay zekâ beyni
packages/types           Rust'tan üretilen TypeScript tipleri
docs/  docs/adr/         Türkçe belgeler ve karar kayıtları
spec/                    Niyet belgesi şartnamesi ve örnek belgeler (A1.1)
references/              Referans kütüphanesi (videolar depo dışında, ADR 0014)
scripts/check.sh         CI'ın çalıştırdığı kontrollerin aynısı
```

Şu an hepsi derlenen iskeletlerdir. Henüz olmayan klasörler, adımları gelince açılır:

| Klasör | Açıldığı adım |
|---|---|
| `directives/` | A4.1 |
| `evals/` | A4.3 |
| `packages/ui` | A6 |
| `apps/desktop` | P1 kararı + A7 |
| `apps/web` | A9 |
| `infra/` | A8.1 |

## 4. Komutlar

```bash
scripts/check.sh all    # CI ile birebir aynı: rust + ts + refs. Commit'ten önce yeşil olmalı
scripts/check.sh rust   # cargo fmt --check, clippy -D warnings, test
scripts/check.sh ts     # pnpm install --frozen-lockfile, biome ci, tsc
scripts/check.sh refs   # katalog doğrulaması; katalog bayatsa hata verir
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

## 6. Test ve ADR disiplini

- **Bitti tanımı:** Her adımın ölçülebilir bir bitti tanımı var (yol haritası §2). Adım, tanım karşılanınca biter.
- **Test kodla aynı commit'te gelir.**
  - Belge ve çözücü için: özellik tabanlı testler, fuzzing ve altın testler.
  - Render için: altın kareler ve determinizm (aynı arka uçta bit-bit aynı).
- **Önce test:** Bir hatayı düzeltmeden önce onu yakalayan testi yaz.
- **Gevşetme yok:** Testi geçirmek için testi ya da eşiği gevşetme.
- **ADR:** Mimari her karar `docs/adr/` altına yazılır ([şablon](docs/adr/sablon.md)). Kabul edilmiş bir karar değişirse yeni bir ADR yazılır. Sıra: önce belge, sonra ADR, en son yol haritası.

## 7. Oturum düzeni

Ayrıntı: [`docs/yol-haritasi.md`](docs/yol-haritasi.md) §4.

- **Bir oturum, bir adım.** Oturumun promptu şunları verir: adım numarası, bitti tanımı, okunacak belgeler, dokunulmayacak alanlar.
- **Kendi dalında çalış** (ör. `a1.1-intent-spec`); `main`'e doğrudan commit yok.
- **Kapsamın dışına çıkma.** Paralel oturumlar aynı dosyalara dokunmaz.
- **⏸ duraklarında dur.** Kullanıcı onayı olmadan sonraki aşamaya geçme.
- **Bitirince:**
  - Yaptıklarını ve bilinçli olarak yapmadıklarını özetle.
  - `docs/yol-haritasi.md` §6'yı güncelle.
  - Sıradaki adımın promptunu hazırla.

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

## 9. Yapma

- **Varsayılan yay yok:** Çerçevenin ya da modelin varsayılan yayını veya easing'ini kullanma. Config verilmemiş yay yoktur; motorun yayı `T = 0,5 sn, b = 0` (`HRK-10`).
- **SF Pro yok:** Lisansı izin vermiyor (`TYP-10`). Inter, Space Grotesk, Instrument Serif ve Playfair Display'i kendiliğinden önerme ([ADR 0011](docs/adr/0011-serif-odakli-ofl-font-stratejisi.md)).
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
