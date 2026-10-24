# 0011. Serif odaklı OFL font kütüphanesi; SF Pro yok

- **Durum:** Kabul edildi · SF Pro maddesi masaüstü arayüzü için [0024](0024-arayuz-yazisi-sistem-fontu.md) ile daraldı
- **Tarih:** 2026-10-23
- **Kaynak:** [`tipografi-stratejisi.md`](../tipografi-stratejisi.md), [`FELSEFE.md`](../../FELSEFE.md) (`TYP-08`, `TYP-09`, `TYP-10`)

## Bağlam

Yapay zekâ ile üretilmiş içeriğin bugünkü varsayılanı grotesk bir sans: önce Inter, onu yasaklayınca Space Grotesk. Ayrıca platformumuz müşteri videolarını render edecek. Bu yüzden her fontun lisansı, platform kullanımına uygun olmalı.

## Karar

- **Çekirdek kütüphane serif odaklıdır.** Aileler SIL Open Font License (OFL) lisanslıdır: ticari kullanım, videoda kullanım ve uygulamaya gömme serbest.
- **Kısa liste:** Fraunces, Newsreader, Source Serif 4, Roboto Serif, Bodoni Moda, Cormorant, EB Garamond, Young Serif. Bunlara eşlik eden sans ve mono aileler eklenir.
- **Lisans katmanları:**
  1. **Çekirdek:** OFL aileler, uygulamayla birlikte gelir.
  2. **Marka fontları:** Müşteri yükler ve lisans beyanında bulunur. Lisans kaydı olmayan font render'a giremez.
  3. **Premium dökümhane fontları:** Platform lisansıyla, S2'den itibaren.
- **SF Pro kullanılmaz.** Lisansı yalnızca Apple platformları için arayüz maketlerine izin veriyor.
- **Doğrulanmadan hiçbir aile kütüphaneye girmez** (P2):
  - resmi kaynak (indirme kullanıcı onayıyla)
  - lisans dosyasının hash'i
  - Türkçe glif kapsamı
  - eksen envanteri
  - test föyü ve hareket testi
  - tasarımcı onayı ve yazı ailesi kartı
- **Varsayılan font yoktur.** Font, markanın hareket kişiliğinden seçilir.
  - Inter ve Space Grotesk kendiliğinden önerilmez.
  - Instrument Serif ve Playfair Display, ikinci derece varsayılan riski taşır; kendiliğinden önerilmez.
- **Font ilk kareden önce yüklenir;** dosya hash'i render kaydına yazılır.

## Sonuçlar

- **Kazanç:**
  - İlk karede "bu şablon değil" diyen bir ses.
  - Lisans riski sıfıra yakın.
- **Bedel:**
  - Yüksek kontrastlı seriflerin kılcal çizgileri hareket halinde titreyebilir. Bu, render tarafında süper örnekleme ve kılcal çizgi kuralıyla çözülür ([`render-mimarisi.md`](../render-mimarisi.md) §5).
  - Doğrulama süreci emek ister.
