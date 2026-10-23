# 0012. Kod adı `atelier`; dil kuralları

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`yol-haritasi.md`](../yol-haritasi.md) §0.6 ve §0.7, [`teknoloji-yigini.md`](../teknoloji-yigini.md) §5

## Bağlam

Ürün adı tasarım sürecinde değişebilir. Kodda ürün adı geçerse, her ad değişikliği crate'lere, paketlere, yollara ve tiplere yayılan bir taşıma işine döner.

Ekip ve ürün belgeleri Türkçe. Kod ekosistemi, bağımlılıklar ve araçlar ise İngilizce.

## Karar

- **Kodda ürün adı kullanılmaz.** Nötr kod adı `atelier`'dir:
  - crate'ler `atelier-*`
  - npm paketleri `@atelier/*`
- **Ürün adı değişse de kod değişmez.**
- **Ürün adı:** 2026-10-23'te **aurmotion** olarak belirlendi; önceki geçici ad "Upvera Studio" idi. GitHub deposu `tuneay/aurmotion`. Yazım, uzantı ve belgelerin yeni ada geçişi: [0015](0015-urun-adi-aurmotion.md). Kod bu değişiklikten etkilenmedi.
- **İngilizce olanlar:** kod, kod yorumları, commit mesajları, dal adları ve yapılandırma dosyalarındaki yorumlar.
- **Türkçe olanlar:** ürün belgeleri (`FELSEFE.md`, `docs/`, ADR'ler, `CLAUDE.md`).
- **Terim eşlemesi:** Belgelerdeki Türkçe terimlerin koddaki İngilizce karşılıkları `CLAUDE.md`'deki sözlükte tutulur. Kodda aynı kavram için tek bir ad kullanılır.

## Sonuçlar

- **Kazanç:** Ad değişikliği koda dokunmaz. Bu durum, kayıt yazıldığı gün yaşandı.
- **Bedel:** İki dil arasında terim eşlemesinin bakımı gerekir.
