# P5 · Kodlu primitif çalışma zamanı: oturum promptu

> Hazırlayan: koordinasyon oturumu (2026-10-24). Bağımlılıklar tamam: A1.4 (sözleşmedeki `behavior` yuvası), A2.1 (değerlendirici ve render grafiği). A2.3, A6.4 ve P6 ile aynı anda yürür; kendi çalışma kopyasında, kendi dalında çalışır, birleştirmeyi koordinasyon oturumu yapar. ADR'ler: 0045–0047.

```
aurmotion (kod adı atelier) için paralel kol P5'i yap: kodlu primitif çalışma zamanı. Claude'un her filme özel yazdığı kodun motorla tek sözleşmeden konuştuğu yer burası (ADR 0029).

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- ADR 0028 (sözleşme biçimi ve `behavior` yuvası), 0029, 0030 (değerlendirici), 0031 (render grafiği)
- crates/atelier-motion/CLAUDE.md ve bir sözleşme örneği (primitives/text@1.json)
- spec/02 §10
- docs/cekirdek-mimari.md §4 ("Primitive çalışma zamanı" satırı), docs/render-mimarisi.md §2 ("Shader" satırı)

GÖREV:
1. JS motoru seçimi (ADR). Ölçütler:
   - belirlenimcilik: aynı girdi, aynı arka uçta aynı bit
   - kum havuzu: dosya, ağ, saat yok
   - bellek ve süre sınırı
   - ileride web (WASM) uyumu
   - boyut ve lisans
   Adaylar örneğin Boa (saf Rust), QuickJS (rquickjs), V8. TypeScript nasıl çalışacak: yazım anında JS'e derlenip derlenen hali hash'le mi saklanacak, yoksa çalışma anında mı derlenecek? Bu da karara dahil.
2. Mantık modülünün API'si:
   - Girdi: parametreler, kare, tohum, yuva ilerlemesi.
   - Çıktı: sözleşmedeki kanal türlerine göre özellik değerleri.
   - Kare-saf olmalı ve değerlendiricinin çözülmüş sahnesine oturmalı.
3. Kum havuzu:
   - Math.random yalnızca tohumla; Date ve saat yok; I/O yok.
   - Sonsuz döngü süre sınırına, bellek bombası bellek sınırına takılır.
   - Her ihlal kodlu bir ret verir; motor çökmez.
4. Sürüm ve hash: Modül baytlarının BLAKE3'ü sözleşmedekiyle eşleşmeli. Kod değişirse yeni sürüm gerekir (ADR 0028).
5. WGSL modülleri:
   - Sözleşme denetimi ve doğrulama (naga) bu adımda yapılır.
   - Shader'ın render grafiğinde çalışması A3.1'deki shader düğümünün işi. Ama küçükse burada da yapılabilir; benimle netleştir.
6. Bir el yazımı kodlu primitif (öneri getir) uçtan uca çalışmalı: sözleşme, kabul hattı, değerlendirici, render, PNG.

DOKUNMA:
- spec/'in anlamı.
- A2.3'ün alanı (crates/atelier-media).
- atelier-eval ve atelier-render'da yalnızca bağlantı için gereken en küçük açık API değişir.
- docs/yol-haritasi.md §6'da yalnızca P5 satırı.

KURALLAR:
- Her bağımlılık ve indirme için önce bana sor: tam sürüm, lisans, gerekçe.
- Kendi dalında commit at; push yok.
- ADR'ler 0045–0047 (paylaşılan notta `coordinator-adr-ranges.md`).
- Modül notları yeni crate'in CLAUDE.md'sine.
- cargo PATH'te yoksa: export PATH="$(brew --prefix rustup)/bin:$PATH"

BİTTİ (yol haritası P5):
- El yazımı bir kodlu primitif sözleşmeden geçiyor ve aynı arka uçta bit bit aynı render ediliyor.
- Kum havuzundan kaçış testleri başarısız oluyor: dosya, ağ, saat, rastgelelik, sonsuz döngü, bellek.
- Kararlar ADR'lerde.
- scripts/check.sh all yeşil.
- P9'un (imza hareket motorları) promptu docs/oturumlar/ altında.

Sonunda kısa rapor ver: kararların, ölçtüğün belirlenimcilik ve süre değerleri, yapmadıkların.
```
