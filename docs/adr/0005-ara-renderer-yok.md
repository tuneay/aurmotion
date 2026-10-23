# 0005. Ara renderer yok; gerçek motor başsız başlar

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §10 ve §12.4, [`mimari.md`](../mimari.md) §5

## Bağlam

Kaliteyi erken kanıtlamanın hızlı bir yolu var: Remotion ya da HyperFrames gibi hazır bir renderer ile demo üretmek, gerçek motoru sonra yazmak. Ama o demo, ürünün kendisini değil başka bir aracı kanıtlar ve sonunda çöpe gider.

## Değerlendirilen seçenekler

- **Ara renderer ile erken kanıt:** İlk görüntü hızlı gelir. Yazılan kod atılır ve kanıtlanan şey ürün değildir.
- **Gerçek motor, başsız:** İlk kanıt daha geç gelir, ama hiçbir şey iki kez yazılmaz.

## Karar

- **Ara renderer yok.** İlk kilometre taşı arayüzsüz bir çıktıdır (M1): belge → çözücü → render grafiği → 4K ProRes ya da MP4 → hash raporu.
- **Kuzey yıldızı testleri** bu başsız motorla yapılır.
- **Remotion ve HyperFrames** yalnızca kıyas referansıdır; ürün yolunda yer almazlar.

## Sonuçlar

- **Kazanç:**
  - Çöpe gidecek kod yazılmaz.
  - Kanıtlanan şey ürünün kendisidir.
  - Ara aracın lisans koşullarına bağımlılık oluşmaz.
- **Bedel:** İlk görsel kanıt için A1 ve A2'nin bitmesi gerekir.
