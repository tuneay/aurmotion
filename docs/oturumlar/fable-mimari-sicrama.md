# Fable · Mimari sıçrama: aurmotion'ı 5–10 kat ileri taşıyacak fikirler

> Hazırlayan: koordinasyon oturumu (2026-10-24), kurucunun isteğiyle. Bu oturum kod yazmaz: düşünür, araştırır, önerir. Hiçbir öneri kullanıcı onaylamadan karar olmaz. Kendi çalışma kopyasında, kendi dalında çalışır.

```
aurmotion (kod adı atelier) için bir mimari sıçrama araştırması yap. Kod yazma; düşün, araştır, öner.

BAĞLAM:
- aurmotion bir motion üretim stüdyosu. Kullanıcı ne istediğini anlatır.
- Claude, API'miz üzerinden niyet belgesi yazar ve motorun sözleşmeleri içinde kod yazar (kodlu primitif, shader). Böylece benzersiz filmler üretir (ADR 0002, 0029). Yüklenen her varlık ustalaştırılır (ADR 0034).
- Taban çizgisi Claude Motion: Claude'un serbest kodla video üretmesi.
- Kurucunun yönlendirmesi (2026-10-24): Claude Motion'dan farklı bir paradigma istemiyoruz. Claude, tıpkı Claude Motion'da olduğu gibi, kod yazarak film üretecek. Hedef, bunun motion için baştan sona özelleşmiş, kat kat gelişmiş halini kurmak.
- Hedef: aynı brief'le kör testte hem onu hem stüdyo işlerini yenmek (yol haritası M3, M5).
- Bugün hazır olanlar: belge modeli, zaman çözücü, hareket kütüphanesi, primitif sözleşmeleri, render (PNG, H.264, ProRes), metin, ses çekirdeği, tasarım sistemi.
- Yapay zekâ beyni (A4) henüz yazılmadı; yalnızca kâğıtta duruyor. En büyük kaldıraç burada.

OKU:
- CLAUDE.md (yüklü) ve FELSEFE.md (tamamı)
- docs/mimari.md §0–§4 (bölüm bölüm)
- docs/cozumler.md: Y1–Y13'ün sorun ve çözüm kısımları
- docs/direktif-mimarisi.md
- docs/cekirdek-mimari.md §1–§4 ve §11
- docs/yol-haritasi.md §1–§3
- ADR dizini (docs/adr/README.md); yalnızca işine dokunanları aç. En az şunlar: 0002, 0003, 0008, 0027, 0028, 0029, 0034
- spec/README.md
- docs/arastirma/01-motion-design-ve-ai-slop.md yalnızca gerektiğinde, bölüm bölüm (212 KB; toptan okuma yok)

SORU: aurmotion'ı 5–10 kat ileri taşıyacak şey ne?
"Kat" şu ölçütlerden en az birinde ölçülür:
- kör testte kazanma oranı (Claude Motion'a ve stüdyo işine karşı)
- bir filmin brief'ten L3 kalitesine ulaşma süresi ve maliyeti
- markalar arası benzersizlik
- kullanıcının bir düzeltmeyi yalnızca bir kez söylemesi

MERKEZ SORU: Claude'un film yazarken yazdığı kod ne olmalı?
- Bugünkü mimari: Claude niyet belgesine tipli operasyonlar yazar; gerektiğinde kodlu primitif yazar (ADR 0002, 0029). Burada kod ikinci yoldur.
- Alternatif: Claude, motion'a özel bir TypeScript SDK'sı ya da diliyle film yazar. Bu kod niyet belgesine ve kodlu primitiflere derlenir.
  - Kısıtlar, token'lar ve primitifler birer API'dir.
  - Çözücü hataları derleme hatası gibi döner.
  - Render ve ölçüm test çıktısı gibi döner.
- Karma yollar.
Bu yolları şu ölçütlerle karşılaştır:
- Claude'un en iyi olduğu biçimde yazması
- cerrahi düzenleme ve hash kanıtı
- determinizm
- ölçülebilirlik
- kütüphanenin her filmle büyümesi
Taban eşitliği şart: Claude Motion'ın bugün kodla yapabildiği her şeyi bizim yapımız da yapabilmeli; hiçbir yetenek kaybı olmamalı. Boşlukları ve nasıl kapanacaklarını göster.

Claude Motion'ı doğrudan incele. Herkese açık belgelerinden ve araştırma raporundaki bilgilerden şunları çıkar: ne yapıyor, nasıl bir kod yazıyor, nerede takılıyor.

İNCELENECEK ALANLAR (en az bunlar; etkiye göre sırala):
0. Özelleşmiş kod ortamı: Kod yazan bir modeli motion'da kat kat iyi yapan ortam özellikleri neler?
   - anında görsel geri bildirim: kare, telemetri, kısa video
   - hareket, tipografi ve ses için alan API'leri
   - emsallerden çıkan tarifler
   - marka kimliği kilidi
   - eleştirmen döngüsü
   - kod parçalarının sürümlü kütüphanesi
   Her özellik Claude'un hangi yetersizliğini (cozumler.md Y1–Y13) kapatıyor ve ne kadar?
1. Yapay zekâ yönetmenliği protokolü (A4): Claude'un API'mizle film yazma döngüsü.
   - Araç yüzeyi: tipli operasyonlar, çözücü geri bildirimi, çelişki raporları, render edip ölçen araçlar.
   - Planlama, çekim ajanları, kodlu primitif yazımı.
   - Bütçe, önbellek ve model yönlendirme.
   Claude Motion'ı yenmek için gereken asıl fark ne?
2. Ölçme bilimi: "daha iyi"yi otomatik ve dürüstçe ölçmek.
   - Eleştirmen kalibrasyonu ve insan paneli.
   - Kör A/B protokolü ve istatistiksel güç.
   - Aynı modelin kendi işini yargılarken taraf tutması.
   - Altın set ve ileride öğrenilmiş bir zevk modeli.
3. Hareket grameri: primitiflerin üstünde, bileşimsel bir dil.
   - Koreografi.
   - Marka motiflerinden imza anı üretimi.
   - Yenilik puanı.
   - Kütüphanenin her filmle büyümesi.
4. Yaratıcılık ve yakınsama: "en olası fikre" kaymayı yapısal olarak önlemek.
   - Rota çeşitliliği, ürün takası testi, benzersizlik bekçisi.
5. Hız ve maliyet: iterasyonun saniyelere inmesi.
   - Kısmi render, önbellek, paralel çekimler.
   - Kredi başına kalite.
6. Kör noktalar: mimarinin en büyük 5 riski ve her birini kapatacak en ucuz deney.

ÇIKTI:
- docs/oneriler/2026-10-mimari-sicrama.md (Türkçe).
  - Başta tek sayfalık bir yönetici özeti.
  - Merkez sorunun cevabı: önerdiğin kod yolu ve gerekçesi.
- En fazla 7 öneri, etkiye göre sıralı. En yüksek etki, Claude'un kod yazma gücünü motora en sıkı bağlayan fikirden gelmeli. Her öneri için:
    - fikir
    - neden 5–10 kat: hangi ölçütte, ne kadar, kanıt düzeyi
    - mevcut mimariyle ilişkisi: neyi değiştiriyor, neyi ekliyor
    - maliyet ve risk
    - ilk ucuz deney, yani doğrulama yolu
    - yol haritasındaki yeri
- Benimsenecek kararlar için taslak ADR'ler, yalnızca öneri olarak (docs/oneriler/ altında, numarasız).
- Mevcut belgeleri, ADR'leri ve yol haritasını DEĞİŞTİRME. Onaydan sonra koordinasyon oturumu işler.

KURALLAR:
- Kod yazma. Prototip gerekiyorsa öner, yapma.
- İddiaları kanıt düzeyiyle yaz: ölçüm, standart, öneri ya da görüş (FELSEFE ilke 3).
- Alınmış kararları yeniden tartışabilirsin, ama gerekçeyle: hangi ADR, neden, yerine ne.
- Web araştırması serbest (yalnızca okuma). Hiçbir şeyi bir yere gönderme, indirme yapma.
- Kendi dalında commit at; push yok.

BİTTİ:
- Belge yazıldı.
- Kısa rapor: en etkili 3 öneri ve her birinin ilk deneyi.
```
