# 0015. Ürün adı aurmotion; proje paketi uzantısı `.aurmotion`

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [0012](0012-kod-adi-ve-dil-kurallari.md), [`veri-mimarisi.md`](../veri-mimarisi.md) §2, [`yol-haritasi.md`](../yol-haritasi.md) A6.1

## Bağlam

Ürünün geçici adı "Upvera Studio" idi. Kurucu, ürünün adını **aurmotion** olarak belirledi. Ad belgelerin her yerine yayıldığı için şunların karara bağlanması gerekiyordu:
- yazım ve Türkçe ekler
- proje paketinin dosya uzantısı (`.upvera`)
- adı içinde taşıyan kavramlar ("Upvera slop")

Kod bu karardan etkilenmez; kod adı `atelier` ([0012](0012-kod-adi-ve-dil-kurallari.md)).

## Değerlendirilen seçenekler

**Uzantı**
- **`.aur`:** Kısa ve markaya yakın. Ama başka formatlarla çakışıyor:
  - Phoenix FD simülasyon önbellekleri: 3D ve VFX aracı, yani kullanıcılarımızın komşuluğu.
  - AutoREALM harita dosyaları.

  Proje paketimiz bir klasör paketi. Aynı makinede uzantıyı başka bir uygulama da sahiplenirse Finder paketi yanlış uygulamayla açabilir ya da düz bir klasör gibi gösterebilir.
- **`.aurmotion`:** Açık ve bilinen bir çakışması yok. macOS'ta tam kelimeli paket uzantıları yaygın (`.sketch`, `.fcpbundle`, `.logicx`).
- **Kararı A7.2'ye bırakmak:** O zamana kadar belgeler eski adı taşırdı.

**Kavram**
- **"aurmotion slop":** Doğrudan yeniden adlandırma.
- **"Ev slop'u":** Addan bağımsız. FELSEFE'nin kendi "ev stili" ifadesine dayanır.

## Karar

- **Ad:** aurmotion. Her yerde küçük harfle yazılır, cümle başında da.
- **Ekler:** Türkçe ekler kesme işaretiyle gelir: aurmotion'ın, aurmotion'a, aurmotion'da. İngilizce metinde: aurmotion's.
- **Proje paketi uzantısı:** `.aurmotion`.
- **Kavram:** Kendi slop'umuz **"Ev slop'u"** diye anılır. Ad bir daha değişse de terim değişmez.
- **Belgeler:** Aynı gün yeni ada geçirildi. Eski adı yalnızca tarihî A0 promptu ([`docs/oturumlar/a0-zemin.md`](../oturumlar/a0-zemin.md)) korur.
- **Alan adı:** `aurmotion.com` kurucu tarafından alındı (2026-10-23).

## Sonuçlar

- **Kazanç:**
  - Belgelerde tek ad.
  - Çakışmasız bir uzantı.
  - Addan bağımsız bir slop kavramı.
- **Bedel:** Uzantı uzun (10 karakter). macOS'ta bu yaygın ve sorun değil.
- **Açık:** A6.1'in geri kalanı, yani logo yönü ve ürünün kendi tipografisi.
