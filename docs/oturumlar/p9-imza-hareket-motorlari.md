# P9 · İmza hareket motorları: oturum promptu

> Hazırlayan: P5 oturumu (2026-10-24). Bağımlılıklar: A1.4 (sözleşme ve hareket kütüphanesi), P5 (kodlu primitif çalışma zamanı, ADR 0045–0047). P5 dalı birleşmeden başlamaz; `atelier-code`, `burst@1` ve `Content::Vector` `main`'de olmalı. ADR numaralarını koordinasyon oturumundan al (paylaşılan nottaki `coordinator-adr-ranges.md`).

```
aurmotion (kod adı atelier) için paralel kol P9'u yap: imza hareket motorları. Emsallerdeki imza anlarını (logo morfu, ikincil hareket, hız rampası) motorun ölçülebilir araçları olarak kur. Claude bu araçlarla her filme özel imza anı yazacak (ADR 0029, Y13).

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- ADR 0028 (sözleşme), 0029 (kodlu primitifler), 0045 (kum havuzu), 0046 (mantık API'si, `content` çizimi), 0047 (WGSL)
- crates/atelier-code/CLAUDE.md ("Kodlu primitif yazmak" bölümü) ve örnek: crates/atelier-motion/primitives/burst@1.json ile burst@1/logic.ts
- references/product-explainer/0001-elevenlabs-agents-architect/breakdown.md (sahne 2 ve 19: "II" logo-köprü morfu ve tersi) ve references/feature-launch/0006-elevenlabs-image-video/breakdown.md (tek nesnenin kesintisiz biçim değişimi)
- references/techniques.md: T01 (logo-köprü morfu), T12 (şekil → arayüz morfu)
- docs/cekirdek-mimari.md §8.1 (HRK kuralları, slop sınırları)

GÖREV:
1. Şekil morfu (kodlu primitif, ör. `morph@1`):
   - İki vektör varlık arasında yol eşleme: kontur sayısı ve yönü, başlangıç noktası, segment sayısını eşitleme (alt bölme).
   - Ara şekiller yuvanın ilerlemesiyle `content` kanalında; renk token'dan.
   - Eşleme kararı (hangi kontur hangisine) belirlenimci olmalı ve testle sabitlenmeli.
   - Kontur sayısı farklıysa ne olacağı (doğma ve ölme noktaları) bir karar; ADR.
2. İkincil hareket:
   - Takip, gecikme, sürüklenme. Bir öncü katmanın hareketine bağlı yay zincirleri.
   - Yaylar config'siz olmaz. Varsayılan yay (HRK-10) linter'da hata kalır.
   - Slop sınırları (aşırı zıplama, sonsuz salınım) ölçülür ve kural olarak yazılır.
   - Bir katmanın başka bir katmanı okuması sözleşmede yok. Gerekiyorsa biçim değişikliği öner, kendin karar verme.
3. Hız rampası: zaman yeniden eşleme eğrisi. Bir hareketin ya da bir sahnenin hızı kare-saf bir fonksiyonla değişir.
4. Parametreler emsallerden ölçülür. "II" morfunun süresi, ayrılma mesafesi ve eğrisi referans klipten çıkarılır (ölçüm yöntemi P6 ile uyumlu). Her sayı kaynağına bağlanır.
5. Gösterim: ElevenLabs "II" logo morfu türünden bir geçiş, elle yazılmış bir belgeyle kurulur ve emsal klibiyle yan yana gösterilir. Marka kimliği kopyalanmaz: kendi şekillerimiz, kendi renklerimiz; zanaat alınır.

KISITLAR VE BİLİNENLER (P5'ten):
- Mantık çağrısı 1 000 yoklamalık yakıt (sıkı döngüde yaklaşık 40 ms), 16 MiB bellek ve 256 KiB yığınla sınırlı. Morf yol eşlemesi bütçeyi aşarsa önce ölç, sonra ADR 0045'in yeniden açma koşuluyla bütçeyi öner.
- Katman başına tek mürekkep, en çok 65 536 segment.
- Math.random yalnızca tohumdan ve her çağrıda baştan başlar.
- Aşkın fonksiyonlar platform libm'inden gelir: aynı arka uçta aynı bit.
- Shader düğümü A3.1'de. Piksel içerik (gradyan, ışık) bu adımın işi değil.

DOKUNMA:
- spec/'in anlamı.
- atelier-code'un kum havuzu kuralları (yeni host fonksiyonu gerekiyorsa sor).
- atelier-eval ve atelier-render'da yalnızca bağlantı için gereken en küçük açık API değişir.
- docs/yol-haritasi.md §6'da yalnızca P9 satırı.

KURALLAR:
- Her bağımlılık ve indirme için önce bana sor: tam sürüm, lisans, gerekçe.
- Kendi dalında commit at; push yok.
- Yayımlanmış bir primitif dosyası değişmez; kod değişirse yeni sürüm.
- cargo PATH'te yoksa: export PATH="$(brew --prefix rustup)/bin:$PATH"

BİTTİ (yol haritası P9):
- "II" türünden bir morf elle yazılmış belgeyle kuruluyor, aynı arka uçta bit bit aynı render ediliyor ve emsal klibiyle yan yana gösteriliyor.
- İkincil hareket ve hız rampası birer kodlu primitif ya da motor özelliği olarak testli.
- Parametreler ölçüme bağlı; kararlar ADR'lerde.
- scripts/check.sh all yeşil.

Sonunda kısa rapor ver: kararların, ölçtüğün değerler (süre, yakıt, bit eşitliği), yapmadıkların.
```
