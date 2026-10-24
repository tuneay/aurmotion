# 0029. Kodlu primitifler birinci sınıf: Claude her filme özel kod yazar, motorun sözleşmeleri içinde

- **Durum:** Kabul edildi (2026-10-24, kullanıcı yönlendirmesi)
- **Tarih:** 2026-10-24
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §1 ve §4, [`cozumler.md`](../cozumler.md) Y4 ve Y13, [`spec/02-belge-modeli.md`](../../spec/02-belge-modeli.md) §10; [0002](0002-niyet-belgesi.md)

## Bağlam

Kullanıcı ne istediğini anlattığında, benzersiz bir iş çıkması için Claude'un arkada kod yazması gerekir. Motion işinin özü budur. Kullanıcının hedefi, bu kodun motorlarımızla kusursuz uyumlu çalışması. Ürün aynı zamanda bir üretim stüdyosu olmalı ve After Effects tarzı işlerin de ötesine geçmeli.

Belgeler kodu istisna olarak tanımlıyordu (`cekirdek-mimari.md` §1, S3 satırı). İki uç da yetersiz:
- **Serbest kod** (S1, Claude Motion'ın tabanı): Kırılgandır, ölçülemez, düzenleme cerrahi değildir (Y4).
- **Yalnızca veri primitifleri:** Kütüphaneyle sınırlı kalır. Bütün filmler birbirine benzemeye başlar, yani Ev slop'u (Y13).

## Değerlendirilen seçenekler

- **Yalnızca veri primitifleri ve küratörlü kütüphane:** Güvenli ve ölçülebilir. Ama benzersizliğin tavanı kütüphanenin büyüklüğüdür.
- **Serbest kod, motordan bağımsız:** Esnek. Ama ölçüm, çözücü, cerrahi düzenleme ve kalite kapıları dışarıda kalır; taban çizgisini geçemez.
- **Sözleşmeli kod:** Kod, motora bir primitif olarak girer ve veri primitifleriyle aynı sözleşmeye uyar.

## Karar

**Sözleşmeli kod.**

- **Kod birinci sınıftır.** Claude, bir brief'ten gelen her filmde gerektiği kadar kod yazar:
  - primitif mantığı: kum havuzlu TypeScript
  - shader: WGSL
  - markaya özel geçişler

  İmza anları bu yolla doğar (Y13).
- **Tek sözleşme.** Veri primitifleri ve kodlu primitifler, `spec/02` §10'un altı yükümlülüğüne aynı biçimde uyar:
  - parametre şeması
  - hareket yuvaları
  - canlandırılabilir özellikler
  - okuma pencereleri
  - R11 kısıtları
  - belirlenimcilik

  Çözücü, linter'lar ve kalite kapıları ikisini aynı görür. Formatı A1.4'ün ADR'si (0028) tanımlar ve kod için bir yer bırakır: modül başvurusu, giriş noktaları, içerik hash'i, sürüm.
- **Kum havuzu:**
  - Değerlendirme kare-saftır; rastgelelik yalnızca tohumla gelir.
  - Dosya, ağ ve saat erişimi yoktur.
  - Bellek ve süre sınırlıdır.
  - Kod içerik hash'iyle sürümlenir.
  - Aynı arka uçta bit bit aynı sonucu verir.
- **Kapılar:** Kod render'a ancak şunlardan geçerse girer:
  - sözleşme doğrulaması
  - birim testleri
  - altın kareler
  - determinizm
  - linter'lar
  - gözler ve kulaklar

  Geçemeyen kod kullanıcıya ulaşmaz.
- **Terfi:** Kazanan kodlu primitif sürümlü olarak kütüphaneye girer (`direktif-mimarisi.md` öğrenme döngüsü). Markaya özel olanlar o markanın kütüphanesinde kalır; bir markanın imza anı başka bir markaya önerilmez.
- **Ürün konumu:**
  - aurmotion bir üretim stüdyosu. Kullanıcı ne istediğini anlatır.
  - Editör, yönetmek ve uzman kontrolü içindir; kullanıcıyı yeni bir After Effects'e taşımak hedef değildir.
  - Hedef, Claude'un tek başına yapabildiğinin ve After Effects tarzı işlerin ötesi.
- **Yol haritası:**
  - **P5:** kodlu primitif çalışma zamanı
  - **A4.3:** yapay zekânın kod yazması ve terfi

## Sonuçlar

- **Kazanç:**
  - Benzersizlik ile güvenilirlik birlikte gelir.
  - Claude'un kod gücü, motorun ölçümü ve cerrahi düzenlemesiyle birleşir.
  - Kütüphane her filmle büyür.
- **Bedel:**
  - Kum havuzu ve JS motoru seçimi P5'te bir ADR ister.
  - Kod yürütmek bir güvenlik yüzeyidir; kum havuzundan kaçış testleri bitti tanımının parçasıdır.
  - Kodun geçmesi gereken kapılar üretim süresine eklenir.
- **Yeniden açma koşulu:** Kum havuzu aynı arka uçta bit bit belirlenimciliği sağlayamazsa, kodlu primitifin hangi parçasının nerede çalışacağı (TypeScript mantığı ya da WGSL) yeniden değerlendirilir.
