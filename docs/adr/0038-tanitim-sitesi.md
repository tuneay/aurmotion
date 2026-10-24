# 0038. Tanıtım sitesi: `apps/site`, statik Next.js ve Motion; yaylar token'lardan, yazı işletim sisteminden

- **Durum:** Kabul edildi (kurucu isteği ve seçimleri, 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`teknoloji-yigini.md`](../teknoloji-yigini.md) §5; [`apps/site/CLAUDE.md`](../../apps/site/CLAUDE.md)

## Bağlam

Kurucu, ziyaretçiyi Mac uygulamasına ve web uygulamasına gönderen bir tanıtım sayfası istedi. Tarz olarak Gumloop'un ana sayfası örnek alındı. İstekler:

- "En iyi ve en temiz" arayüz teknolojisi
- mikro animasyonlar
- yazı olarak SF Pro

Kurucunun seçimleri: sayfa İngilizce olacak; düğmeler "Download for Mac" ve "Open in browser" olacak.

Sabit kısıtlar:

- GSAP yok.
- SF Pro filmde ve logoda yok; font dosyası depoya ya da bir sunucuya girmez ([0024](0024-arayuz-yazisi-sistem-fontu.md)).
- Varsayılan yay yok (`HRK-10`).
- Uydurma ekran ya da sayı yok (`GRS-10`, `GRS-16`).
- Token'ların tek kaynağı var ([0026](0026-tasarim-tokenlari-tek-kaynak.md)).

## Değerlendirilen seçenekler

- **Astro + React adaları:** En az JS. Ama panellerin ve ileride `packages/ui`'nin dili React; iki yığın olur.
- **Vite + React, tek sayfa:** Yalın. Ama HTML önceden üretilmez; başlık JS gelmeden görünmez, arama motoru boş sayfa görür.
- **Next.js 16, statik çıktı (`output: "export"`):**
  - HTML derlemede üretilir.
  - React ve `@atelier/tokens` doğrudan kullanılır.
  - Çıktı S3 ve CloudFront'a konur ([0009](0009-aws-bulut-yigini.md)); sunucu yok.
- **Animasyon:** GSAP lisans gereği elendi. Motion (MIT) seçildi. Yayı kütle, sertlik ve sönümle kurulabildiği için Apple modeli birebir taşınabiliyor.

## Karar

- **Yer ve çatı:** `apps/site`, Next.js 16.4.2 statik çıktı, React 19.3.1, Motion 14.3.0. Sürümler tam sabit; her biri seçildiği gün en az dokuz günlüktü. Tailwind yok; stiller CSS modülleri ve `tokens.css`.
- **Yazı:**
  - Sayfa `system-ui` yığınını kullanır: Apple cihazlarda SF Pro'yu işletim sistemi çizer, öbür platformlarda o platformun sistem fontu gelir. SF Pro dosyası hiçbir yere girmez.
  - Büyük başlık ölçeği apple.com'da ölçüldü (2026-10-24; 80 px'te −0,015 em, 56'da −0,005, 40'ta 0).
  - Kelime işareti Hanken Grotesk 700'dür ([0023](0023-logo-anahtar.md)). `next/font` derlemede indirir ve sitenin kendisinden sunar; dosya depoya girmez ([0020](0020-font-dosyalari-depo-disinda.md)).
- **Hareket:**
  - Her geçiş bir token'dan gelir: arayüz yayları `@atelier/tokens`'tan, film yayları `atelier.motion@1`'den.
  - Yay, Apple modelinin kütle-sertlik karşılığıdır: k = (2π/T)², c = 2(1−b)·2π/T. Bir test, Motion'ın kendi üretecini bu parametrelerle token formülüyle karşılaştırır.
  - Motion'ın `visualDuration` kestirmesi kullanılmaz.
- **İçerik:**
  - Müşteri logosu şeridi yok, uydurma ekran yok.
  - Sahneler ürünün token'larıyla çizilmiş özellik parçalarıdır; ekran görüntüsü iddiası taşımazlar.
  - Sayfadaki sayılar hesaplanır. Örnek: kanıt bölümünde 22 kare değişir, 218 kare aynı kalır. Bu sayılar testle sabittir.
- **Bağlantılar:** `site.ts`'te tek yerde; `aurmotion.com` alan adı altında.

## Sonuçlar

- **Kazanç:**
  - Ziyaretçi, ürünün imza anını (yönetmen önerisi ve kanıt) ilk saniyelerde başlığın kendisinde görür.
  - Site, arayüzle aynı token'ları ve hareket fiziğini kullanır.
  - CI sitenin derlenmesini, tiplerini ve testlerini denetler.
- **Bedel:**
  - Sayfanın yüklediği JS 229 KB (gzip). Bunun 58 KB'ı sayfa ve Motion; kalanı React ve Next çalışma zamanı.
  - Windows ve Android'de başlık SF Pro değil, o sistemin fontuyla görünür.
  - Uygulamalar yayına çıkana kadar indirme ve web bağlantıları boşa gider.
- **Yeniden açma koşulu:**
  - Sahada ölçülen LCP ya da etkileşim gecikmesi hedefi aşarsa, Astro ya da `LazyMotion` yeniden tartılır.
  - Apple sistem fontunun kullanım koşulları değişirse.
