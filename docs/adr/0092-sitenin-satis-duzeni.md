# 0092. Sitenin satış düzeni: tek ana eylem, kampanya şeridi, film yuvaları, taslak fiyatlar

- **Durum:** Kabul edildi (kurucu isteği, 2026-10-25); fiyatlar taslak
- **Tarih:** 2026-10-25
- **Kaynak:** [`apps/site/CLAUDE.md`](../../apps/site/CLAUDE.md) "Satış düzeni" ve "Filmler"; [0038](0038-tanitim-sitesi.md), [0010](0010-kredi-tabanli-fiyat.md)

## Bağlam

Kurucu, tanıtım sitesinin abonelik satmasını istedi: ziyaretçiye "bu üyelik bana lazım" dedirten bir düzen, indirim dönemlerinde açılan bir şerit, referans videolarıyla doldurulan film alanları, fiyat bölümü. Hero'nun üstündeki ışık arka plana temiz oturmalı; yapay zekâ üretimi gibi duran ayrıntılar çıkmalı.

Kısıtlar:

- Fiyat video başına krediyle yapılır; kredinin karşılığı henüz ölçülmedi (0010). Planların fiyatı hiçbir belgede yok.
- Uydurma yok: müşteri logosu, alıntı, ölçülmemiş metrik yok (0038).
- Referans videoları başka stüdyoların işleri; depoya girmez (0014).

Mobbin'de iyi satan sitelerin düzenine bakıldı: ElevenLabs, Descript, Jasper, Webflow (fiyat); Seed (şerit); Runway, Leonardo, Vimeo (film vitrini); Zaro, Attio (SSS). İkinci turda kurucu Higgsfield'i örnek gösterdi; sitesi ve fiyat sayfası incelendi (2026-10-25): "Pricing" bağlantısında indirim rozeti, her örnekten "bunu yeniden yarat" girişi, planlarda dolarla tasarruf, kredinin somut çıktıya çevrilmesi, topluluk işlerinin istemleriyle gösterilmesi.

## Değerlendirilen seçenekler

- **Fiyatsız erken erişim:** Uydurma riski yok, ama fiyat görünmeden satış düzeni denenemez.
- **Taslak fiyatlar, tek dosyada:** Düzen gerçek sayılarla görülür; sayılar kurucunun kararına kadar taslak olarak işaretli kalır.
- **Hero'da köşe sahneleri ve film birlikte:** Ürün parçaları kalır, ama başlığın etrafı kalabalıklaşır; isim etiketli imleçler hazır şablon gibi okunur.

## Karar

- **Sıra, alıcının karar sırası:** ne yapıyor (hero ve film, film vitrini), nasıl çalışıyor, neden güvenilir (kanıt, ilkeler), ne kadar, kalan sorular, kapanış.
- **Tek ana eylem "Start free"**, web uygulamasının kayıt sayfasına gider; hero'da brief kutusunun içindedir. "Download for Mac" ikincildir. 0038'deki "Open in browser" düğmesi çıkar; web uygulaması altbilgide kalır. Eylemin altındaki satır kredi kaygısını, her zaman bedava olanla karşılar (0010).
- **Kampanya şeridi ve başlık çubuğu:** `src/content/promo.ts`'teki `enabled` açar. Bitiş son haftaya kadar tarih, sonra gün olarak yazılır; geri sayım saati yok. Nötrdür. Şerit, sayfa genişliğindeki sabit başlık çubuğunun üst satırıdır. Sayfa kaydırınca şerit katlanır ve "−30%" rozeti Pricing bağlantısına uçar; teklif hiçbir zaman gözden çıkmaz. Hero'da çubuk şeffaftır; kaydırınca opak olur, alt kenarı çizgi yerine sayfaya sönen kısa bir geçiştir. Yüzen hap navbar ve ilerleme çizgisi yok; bölüm işareti okunan bölümü izler ve bağlantılar arasında kaybolmaz.
- **Işık:** Gökyüzü sayfanın üst kenarından düşer, şeridin arkasından başlar ve filmin üst kenarına iner. Bulanıklık yerine her ışık aynı eğriyle söner (`--scrim`); gren ışığın kuyruğunda son 8 bit basamağını dağıtır.
- **Filmler:** Yuvalar `src/content/films.ts`'te; ekrandayken sessiz oynar, çıkınca durur. Dosyalar git dışındaki `public/films/`'te. Şimdilik referans kütüphanesinden kesilen yer tutuculardır; site yayınlanmadan (A8) kendi filmlerimizle değişir.
- **Fiyat:** Üç plan (Free, Pro, Studio), yıllık fatura varsayılan ve on ayın bedeli. Kampanya yalnızca yıllık planın ilk yılına uygulanır. Önerilen plan "Recommended" der, "Most popular" demez. Sayılar `src/content/pricing.ts`'te ve **taslaktır**. Her fiyatın tam dolar olduğu testle denetlenir.
- **SSS:** Her cevap dayandığı belgeyi taşır; kurucunun kararını bekleyen cevap "draft" der.
- **Sahne:** Hero'nun altındaki film çerçevesi, yönetmenin bir cümleden film yaptığı sahnedir: brief yazılır, düşünme çizgisi koşar, üç rota hareket ederek gelir, brief'e uyan rota seçilip filme açılır, altında zaman çizelgesi kendini kurar ve filmin saatini izler. Yapay zekâ ürünün kendi akışıyla gösterilir (urun-akisi.md §4); "AI-native" hapı geri gelmez.
- **Hero:** Başlıktaki "keyframes → words" düzenlemesi ve "1 word changed · 3 untouched" çipi kalktı (kurucu: hazır şablon gibi duruyor). Başlık iki satırlık bir söz: "Describe the film. / Watch it get made." Okur brief'ini kutuya yazar; "Start free" brief'i kayda taşır (`?brief=`), sahne de filmin yapılışını gösterir. İlk ekran 320 × 568'den 2560 × 1300'e ölçüldü: başlık, kutu ve güvence satırı her boyutta ilk ekranda.
- **Kanıt kutusu:** Değişen kareler düşünme çizgisi üzerlerine vardıkça parlar, sonra soldan sağa sakin bir geçişle nötr banda soğur; 150 ms'lik kesme kalkar.
- **Higgsfield'den alınanlar, dürüst biçimleriyle:** "Pricing" bağlantısı teklifi rozetle taşır; her film "Make one like this" girişidir ve ilk filmi ondan başlatır (S1'deki "beğendiğin bir video göster"); planlar yıllık tasarrufu dolarla söyler, aylıkta aynı tutar yıllığa geçiren bir düğmedir; hero ücretsiz kredinin sayısını söyler.
- **Higgsfield'den alınmayanlar:** geri sayım saati ve "Most popular" (ölçülmemiş iddia); kredinin "N film" olarak gösterilmesi (bir filmin kredi maliyeti henüz ölçülmedi, veri-mimarisi §6); filmlerin istemleriyle gösterilmesi (yer tutucu filmler bizim değil; kendi filmlerimiz gelince eklenir).
- **Çıkanlar:** Köşe sahneleri ve isim etiketli imleçler; parıltılı "AI-native" hapı; adım numaraları ve token adları ("01", `spring.smooth`); kullanılmayan küre ikonu.

## Sonuçlar

- **Kazanç:**
  - Ziyaretçi ilk ekranda bir film görür ve tek bir eyleme yönelir.
  - Fiyat ve kampanya tek dosyadan değişir; hesaplar testle sabit.
  - Sayfanın bütün ışıkları aynı eğriyle söner, hiçbirinin halkası görünmez.
- **Bedel:**
  - Fiyatlar karar değil; kurucu gerçek sayıları verene kadar site yayınlanamaz.
  - Yer tutucu filmler yalnızca bu makinede; CI'da ve başka makinede film çerçeveleri boş görünür.
  - Sayfa uzadı; hero'daki film yaklaşık 5 MB.
- **Yeniden açma koşulu:** Kredinin karşılığı ölçülünce (veri-mimarisi §6) fiyatlar ve plan sınırları yeniden kurulur. Sahada dönüşüm ölçülünce sıra ve eylem metni ona göre değişir.
