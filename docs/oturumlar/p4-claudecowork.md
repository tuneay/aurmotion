# P4 · Yeni referans: claudecowork (inbox işleme): oturum promptu

> Hazırlayan: koordinasyon oturumu (2026-10-24). Kurucu `references/_inbox/claudecowork.mp4`'ü yükledi (3840×2160, 24 fps, 80,7 sn, H.264 + AAC, 100 MB). A6.4, P5, P6 ve A2.4 aynı anda çalışıyor. Bu oturum kendi çalışma kopyasında, kendi dalında çalışır; birleştirmeyi koordinasyon oturumu yapar.

```
aurmotion (kod adı atelier) için referans kütüphanesine yeni videoyu işle ("inbox'ı işle"). Video: /Users/tuneay/dev/Studio/references/_inbox/claudecowork.mp4

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü) ve FELSEFE.md (çıta ve slop kararı için)
- references/README.md: yapı, sınıflandırma, kimlik kuralları, "Yeni referans ekleme", etik
- Biçim örneği olarak references/launch-film/0007-openai-introducing-gpt5/breakdown.md ve meta.json. breakdown.md'nin yalnızca başlıklarına ve 1–2 bölümüne bak; tamamını okuma (45 KB).
- references/techniques.md: mevcut T kodları (grep ile)

GÖREV (README'deki 3. adım):
1. ID ve format:
   - Sıradaki global ID'yi ver (catalog.json'dan bak; muhtemelen 0008).
   - Formatı belirle (launch-film, feature-launch, product-explainer, promo-short ya da gerekiyorsa yeni bir format; boş klasör açılmaz).
   - Slug: marka-video-adı.
2. Videoyu taşı: ANA KLASÖRDE /Users/tuneay/dev/Studio/references/<format>/<id>-<slug>/source.mp4 olarak. Video git'e girmez (ADR 0014); kendi çalışma kopyanda video olmaz.
3. Kendi çalışma kopyanda yaz:
   - breakdown.md: 0007'nin bölüm yapısı (çekim listesi, görsel dil, hareket dili, ses ölçümleri, anlatı, zanaat imzaları, teknik adayları, yapmadıkları, dürüst değerlendirme)
   - meta.json: zorunlu alanlar build_catalog.py'deki listede
   - contact-sheet.jpg: 20 kare
   - yeni teknikler techniques.md'ye; mevcutlar T koduyla eşlenir, "NEW:" bırakma
   - videonun SHA-256'sı sources.sha256'ya
   - katalog: python3 references/_tools/build_catalog.py
4. Ölç, tahmin etme: kesmeler, çekim süreleri, metin tutuşu ve ses (loudness, tempo) ffmpeg ile ya da ana daldaki atelier-audio ile. Ölçemediğini "çıkarım" diye işaretle.
5. Çıta (A/B/C): gerekçesiyle ve dar kapsamlı olabilir (tier_scope).
6. Işık ve doku dikkat çekiciyse (gren, vurgu yuvarlanması, ışık), breakdown'da ayrı bir not düş ve bunu raporunda söyle. P6 oturumu (görünüm ölçümü) bu videoyu kendi ölçüm listesine alıp almayacağına karar verecek.

ETİK: Referanslar zanaat öğrenmek içindir. Markanın kimliği (logo, motif, imza renk, metin) müşteri işlerine kopyalanmaz (README §Etik).

DOKUNMA:
- references/_tools/build_catalog.py'nin zorunlu alanları.
- P6'nın look-measurements dosyaları ve betikleri.
- Motor crate'leri.
- docs/yol-haritasi.md §6'da yalnızca P4 satırı.

KURALLAR:
- İndirme gerekirse önce sor.
- Kendi dalında commit at; push yok.
- ADR beklenmiyor; gerekirse 0054.

BİTTİ:
- Video yerinde ve özeti doğrulanıyor (shasum -a 256 -c).
- breakdown.md, meta.json ve contact-sheet.jpg yazıldı.
- Katalog sıfır hatayla yeniden üretildi.
- scripts/check.sh refs yeşil.
- P4 satırı güncel.

Sonunda kısa rapor ver: ID, format, çıta ve gerekçesi, öne çıkan 3 zanaat imzası, P6 için not.
```
