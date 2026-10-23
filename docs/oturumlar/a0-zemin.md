# A0 · Zemin: oturum promptu

> **Tarihî kayıt:** Bu prompt A0 oturumunda (2026-10-23) kullanıldı ve olduğu gibi korunuyor. İçindeki "Upvera Studio", ürünün o zamanki geçici adı. Ürünün adı artık **aurmotion** ([ADR 0015](../adr/0015-urun-adi-aurmotion.md)).

```
Upvera Studio (geçici ad; kodda nötr kod adı `atelier` kullanılacak) projesinin A0 · Zemin aşamasını yap. Çalışma klasörü: /Users/tuneay/dev/Studio

ÖNCE OKU (sırayla): FELSEFE.md, docs/README.md, docs/yol-haritasi.md (özellikle §0, §2 A0 ve §5), docs/teknoloji-yigini.md (özellikle §5 kod tabanı yapısı), docs/cekirdek-mimari.md §12 (kararlar). Bu belgeler projenin anayasası ve mimarisi; kararları yeniden tartışma, uygula. Çelişki görürsen bana sor.

GÖREV (A0 adımları 0.1–0.4):
1. Git deposu: Klasör henüz git deposu değil. `git init`, ana dal `main`. references/ altındaki source.mp4 dosyaları büyük (toplam ~200 MB): bunları Git LFS ile mi izleyelim yoksa depo dışında mı tutalım, bana sor; cevaba göre .gitignore ya da .gitattributes yaz. Uzak depo ekleme ve push yapma.
2. Monorepo: docs/teknoloji-yigini.md §5'teki yapı, crate ve paket adlarında `upvera-` yerine `atelier-` önekiyle. Rust workspace (rust-toolchain.toml ile sabit stable sürüm), pnpm workspace (TypeScript strict), biçimlendirme ve lint (rustfmt, clippy -D warnings; TypeScript için tek bir araç seç ve gerekçesini ADR'ye yaz), EditorConfig. Crate'ler yalnızca derlenen iskeletler olsun; erken kod yazma. Mevcut FELSEFE.md, docs/ ve references/ yerinde kalsın; taşıma.
3. CI: GitHub Actions iş akışları: Rust (fmt, clippy, test), TypeScript (tip kontrolü, lint), referans kataloğu doğrulaması (`python3 references/_tools/build_catalog.py` sıfır hatayla bitmeli).
4. CLAUDE.md (kökte): Gelecekteki bütün ajan oturumları için proje rehberi. Okuma sırası, kalite çıtası ve FELSEFE'nin özü, kod kuralları (kod ve commit mesajları İngilizce, belgeler Türkçe), test ve ADR disiplini, oturum düzeni (docs/yol-haritasi.md §4) ve "yapma" listesi (çerçeve varsayılan yayı, SF Pro, GSAP, lisanssız varlık vb.). Kısa ve keskin olsun; ayrıntı için belgelere bağlantı ver.
5. ADR'ler (docs/adr/, kısa MADR formatı): şimdiye kadarki kararlar. Rust motor, niyet belgesi, şemaya bağlı operasyon günlüğü (CRDT değil), Vello + soyutlama, ara renderer yok, Tauri + React + yerli GPU yüzeyleri ve karar kapısı, AWS bulut yığını, kredi tabanlı fiyat, serif odaklı OFL font stratejisi, kod adı ve dil kuralları, TypeScript lint aracı.

KURALLAR: Araç eksikse (rustup, cargo, node, pnpm) kurmadan önce bana sor. İndirme yapacaksan önce sor. Hiçbir şeyi uzak bir yere gönderme.

BİTTİ TANIMI: `cargo build`, `cargo test`, `cargo clippy -- -D warnings` ve TypeScript tip kontrolü temiz; katalog doğrulaması sıfır hata; CLAUDE.md ve ADR'ler yazılı; ilk commit `main` dalında; docs/yol-haritasi.md §6'da A0 satırları güncellendi. Sonunda yaptıklarını, bilinçli olarak yapmadıklarını ve sıradaki adım (A1.1) için önerilerini kısaca raporla.
```
