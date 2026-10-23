# 0010. Kredi tabanlı fiyat; kredi defteri bizde

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §12.5, [`veri-mimarisi.md`](../veri-mimarisi.md) §6, [`urun-akisi.md`](../urun-akisi.md) §12

## Bağlam

Bir videonun maliyeti üç kalemden oluşuyor:
- model token'ları
- GPU-saniye
- depolama ve veri aktarımı

Bu kalemler videodan videoya çok değişiyor ve gerçek değerleri henüz bilinmiyor.

## Karar

- **Fiyat, video başına krediyle yapılır.** Kredinin karşılığı, gerçek maliyet ölçümleriyle sonradan belirlenir. Bu yüzden ölçüm ilk günden eksiksizdir: her iş adımı birim maliyetin bir kopyasını taşıyan bir kullanım olayı üretir.
- **Kredi defteri bizim veritabanımızdadır.** Stripe yalnızca ödeme olaylarını iletir.
- **Defter çift girişlidir:**
  - Kayıtlar değişmezdir; yalnızca eklenir.
  - Kayıt türleri: `grant`, `purchase`, `reserve`, `capture`, `release`, `refund`, `adjustment`.
  - Her kayıt bir tekrar engelleme (idempotency) anahtarı taşır.
  - Bakiye hiçbir zaman eksiye düşmez.
  - Birim tam sayıdır (mili-kredi).
- **Fiyat tabloları sürümlüdür.** Fiyat değişince yeni sürüm açılır; eski işler eski sürümle faturalanmış kalır.
- **Kullanıcıya görünen kurallar:**
  - Pahalı bir adımdan önce tahmin gösterilir ve kredi rezerve edilir.
  - Kullanılmayan kısım geri döner.
  - Sistem kaynaklı başarısızlıkta kredi otomatik iade edilir.
  - Doğrudan düzenleme, önizleme, yorum ve paylaşım bedavadır.

## Sonuçlar

- **Kazanç:**
  - "Bu film bize kaça mal oldu?" sorusu kalem kalem cevaplanır.
  - Fiyat ölçümden türetilir.
- **Bedel:** Defter ve ölçüm altyapısı ilk sürümün parçasıdır (A8.5). Rezerv, kesinleşme ve iade senaryoları testle kanıtlanmalıdır.
- **Açık nokta:** Yerel render'ın kredi harcamaması bir öneri ([`render-mimarisi.md`](../render-mimarisi.md) §11); henüz karar değil.
