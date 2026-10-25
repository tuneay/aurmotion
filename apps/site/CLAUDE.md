# apps/site

Tanıtım sitesi: statik Next.js çıktısı. Aboneliği satar: ziyaretçiyi ücretsiz başlamaya, Mac uygulamasına ve bir plana gönderir. Kararlar: [ADR 0038](../../docs/adr/0038-tanitim-sitesi.md), [ADR 0092](../../docs/adr/0092-sitenin-satis-duzeni.md).

## Komutlar

```bash
pnpm --filter @atelier/site dev        # http://localhost:3100 (.claude/launch.json "site")
pnpm --filter @atelier/site test       # node --test: hareket token'ları, kanıt sayıları, fiyatlar, SSS kaynakları, büyük harf
pnpm --filter @atelier/site typecheck  # next typegen + tsc
pnpm --filter @atelier/site build      # out/ altına statik HTML; scripts/check.sh ts de çalıştırır
apps/site/scripts/placeholder-films.sh # yer tutucu filmleri references/'tan public/films/'e keser (ffmpeg)
```

## Kurallar

- **Hareket yalnızca `src/motion/tokens.ts`'ten:**
  - `t.*` geçişlerini ya da `spring(token)`'ı kullan.
  - Motion'a çıplak `duration`, `ease` ya da `visualDuration` verme.
  - Yeni bir yay gerekiyorsa önce `@atelier/tokens`'a ya da `atelier.motion@1`'e girer.
  - Okunması beklenen metnin bekleme süresi `readMs` ile hesaplanır (`TYP-01`).
- **Renk anlam taşır:**
  - Kutup iki biçimde kullanılır. Yapay zekâ anlamında (`--color-ai-*`, temaya göre): yönetmenin ışık dalgası, düşünme çizgisi, brief kutusunun ve sahnedeki seçimin halkası, işareti. Marka ışığı olarak (`--kutup-*`, `src/content/brand.ts`, ADR 0023): hero gökyüzü, filmin üst kenarına düşen ışık, uygulama simgesi ve arkasındaki ışık.
  - Gökyüzü sayfanın üst kenarından düşer: kampanya şeridinin ve navbar'ın arkasından başlar, sahnenin üst kenarına iner. Açılışta bir kez yükselir, okur brief yazarken parlar ve uzar, sonra sönük bir ışığa iner.
  - Sayfadaki her ışık aynı eğriyle söner: `globals.css`'teki `--scrim` maske duraklarıyla. `filter: blur` yok; ışığın kenarı ya da halkası görünmez. Gren ışığın kuyruğunu da örter, son 8 bit basamağını dağıtır.
  - Düğmeler, menü ve kartlar nötrdür.
  - Kişi renkleri küçük işaretlerde kalır. Durum renklerinin yanında bir biçim vardır.
- **Uydurma yok:**
  - Sayfadaki sayılar hesaplanır; örnek `src/content/proof.ts`. Testle sabitlenir.
  - Müşteri logosu, alıntı, metrik ya da "ekran görüntüsü" eklenmez. Önerilen plan "Recommended" der; "Most popular" gibi ölçülmemiş bir iddia yazılmaz.
- **Satış düzeni (ADR 0092):**
  - Tek ana eylem "Start free", brief kutusunun içinde; "Download for Mac" altındaki satırda sessiz bir bağlantı. O satır ücretsiz kredinin sayısını söyler.
  - Kampanya şeridi `src/content/promo.ts`'ten: `enabled` açar, bitiş tarihi geçince tarayıcıda kendiliğinden kapanır. Nötrdür. Bitiş son haftaya kadar tarih, sonra gün olarak yazılır; geri sayım saati yok. Teklif sürerken navigasyondaki "Pricing" bağlantısı indirimi rozetle taşır.
  - Her film bir giriş kapısıdır: karenin tamamı "Make one like this" bağlantısıdır ve ilk filmi o filmden başlatır (`startFrom`, "beğendiğin bir video göster" akışı). Hap işaretçi varken üzerine gelince, dokunmatikte hep görünür.
  - Planlar yıllık faturanın değerini dolarla söyler ("You save $180 in the first year"); aylıkta aynı tutar yıllığa geçiren bir düğmedir. Hero'daki satır ücretsiz kredinin sayısını `pricing.ts`'ten alır.
  - Fiyatlar `src/content/pricing.ts`'te ve **taslaktır**; gerçek sayıları kurucu verir. Yıllık fiyat on ayın bedeli, kampanya yalnızca yıllık planın ilk yılına; her fiyat tam dolardır, test denetler.
  - SSS cevapları `src/content/faq.ts`'te; her biri dayandığı belgeyi `source` ile taşır, test dosyanın var olduğunu denetler. Kurucunun kararını bekleyen cevap `"draft"` der.
- **Filmler:**
  - Yuvalar `src/content/films.ts`'te. Ekrandayken sessiz ve döngüde oynar, çıkınca durur. Yalnızca sahnedeki film sesi istekle açar.
  - Sunucuda ve tarayıcıda hesaplanan çizimler (dalga formu, eğriler) yuvarlanmış sayılarla yazılır; aksi halde float yolu farkı hydration'ı bozar.
  - Dosyalar `public/films/`'tedir ve git'e girmez. Şimdilik `scripts/placeholder-films.sh` onları referans kütüphanesinden keser: başka stüdyoların işleri, yalnızca bu makinede. Site yayınlanmadan (A8) kendi filmlerimizle değişir.
- **Kopya:**
  - Ürün iddiaları `docs/`'taki bir karara ya da akışa dayanır.
  - Ürün adı ve bağlantılar yalnızca `src/content/site.ts`'te.
  - Büyük harf yok; bir test bunu CSS'te denetler.
- **Apple logosu:** "Download for Mac" düğmesinde işletim sisteminin fontundaki U+F8FF glifi kullanılır (ADR 0024'teki yol). Apple çizimi depoya girmez. Apple dışı cihazlarda düğmede indirme oku görünür. Apple'ın marka kuralları logonun izinsiz kullanımına izin vermez; bu risk kurucunun bilgisindedir (2026-10-24).
- **Yazı:**
  - Sayfa yazısı `system-ui`'dır; SF Pro dosyası hiçbir yere girmez.
  - Büyük başlık ölçeği `globals.css`'te, apple.com ölçümüyle.
  - Kelime işareti Hanken Grotesk 700, `next/font` ile.
- **Hover:** Renk değişimi anlıktır; CSS'te `transition` yazılmaz. Yalnızca düğme ikonu eylemi önizleyen bir dönüşüm yapar (`src/content/icons.ts`). Dinlenme ve hover path'leri aynı komutları paylaşır; bunu test denetler.
- **Hareketin görevleri:** Seçim göstergeleri (navbar bölümü, fatura anahtarı) `motion.move` ile kayar. Açılan her şey (SSS cevabı, ses dalgası, filmdeki hap, başlık çubuğunun yüzeyi, brief kutusunun halkası) `motion.quick` ile açılır, `motion.exit` ile kapanır. Değişen fiyat eskisini `motion.exit` ile yukarı gönderir, yenisi `motion.quick` ile yerine çıkar. Kaydırmayı izleyen her şey (bölüm işaretinin seçimi) yaysızdır.
- **Hero:**
  - Başlık iki satırlık bir sözdür ("Describe the film. / Watch it get made."), ikinci satır daha sessiz mürekkepte. Başlıkta animasyon yok; en büyük boyalı öğe hemen görünür.
  - Söz, ilk ekranda iki yarısıyla tutulur: okur brief kutusuna yazar, altındaki sahne filmin yapılışını gösterir.
  - Brief kutusu düz bir GET formudur (`site.links.signup?brief=…`): "Start free" yazılan brief'i kayda taşır, betik yüklenmeden de çalışır. Örnek çipleri kısa adlıdır, basınca brief'in tamamı kutuya girer.
  - Okur kutudayken Kutup halkası kutuyu sarar (`motion.quick` / `motion.exit`) ve gökyüzü parlar (`motion.think`); çıkınca `spring.calm` ile söner.
  - İlk ekran her cihazda ölçülür: 320 × 568'den 2560 × 1300'e başlık, kutu ve güvence satırı ilk ekranda, yatay taşma yok. Üst boşluk `clamp` ile kısa ekranlarda daralır; ızgara sütunu `minmax(0, 1fr)`, alan genişliği kutudan gelir.
- **Kanıt şeridi:**
  - Oynatma kafası yerli bir `<input type="range">`'dir; klavye ve ekran okuyucu ondan gelir. Etiketin her bilgisi `describeFrame`'den gelir.
  - Değişen her kare, düşünme çizgisi üzerine vardığı anda parlar (`arrival`, `motion.think` eğrisinin tersi). `motion.glow` sonra kareler soldan sağa, bir `motion.quick` tepkisine yayılarak `spring.calm` ile nötr banda soğur; kesme yok.
- **Başlık çubuğu:** Sayfanın genişliğinde, sabit: üstte kampanya şeridi, altında navigasyon. Hero'da şeffaftır, gökyüzü arkasından görünür. Sayfa kaydırınca şerit katlanır (`spring.smooth`), "−30%" rozeti şeritten Pricing bağlantısına uçar (`layoutId` "offer", `motion.move`; dönüşte geri uçar) ve çubuk opak bir yüzey alır (`motion.quick` / `motion.exit`). Yüzeyin alt kenarı çizgi değil, sayfanın içine sönen kısa bir `--scrim`. Rozet indiğinde öteki bağlantılar ona yer açmak için aynı yayla kayar. Yüzen hap navbar ve ilerleme çizgisi yok.
- **Bölüm işareti:** Okunan bölüm, üstü görünür alanın %40'ını geçmiş son bağlantılı bölümdür; aradaki bölümler (kanıt, ilkeler) öncekine aittir, işaret bağlantılar arasında hiç kaybolmaz. Adın altındaki kısa çizgi `motion.move` ile kayar.
- **Sahne (hero'nun altı):** Yönetmen bir cümleden film yapar: tuvalde brief alanı okuma hızında yazılır, düşünme çizgisi tuvalin üst kenarında `motion.think` ile koşar, brief köşeye çekilir (`motion.move`), üç rota sırayla gelir ve her biri logoyu kendi film yayıyla indirir, brief "calm" dediği için yönetmen sakin olanı Kutup halkasıyla seçer, seçilen kart filme açılır (`layoutId`, `motion.move`). Alttaki zaman çizelgesi aynı anda kurulur: klipler başlangıçlarından soldan sağa `spring.smooth` ile büyür, ses dalgası 120 bpm'lik vuruşlarla çizilir, oynatma kafası filmin kendi saatini doğrusal izler. Sahne, başlığın okuma süresi geçince (ekranda görünüyorsa) ya da göründüğünde bir kez oynar; azaltılmış harekette son haliyle durur.
- **Kaydırma:** Kaydırmayı izleyen her şey yaysızdır; kaydırma okuyucunun kendi elidir.
- **Azaltılmış hareket:** Konum, ölçek ve dönüş yok; yalnızca solma. Filmler kendiliğinden oynamaz; okur "Play" ile başlatır.
- **Doğrulama:** Tarayıcı paneli gizliyken WAAPI animasyonları ilerlemez. Görsel kontrolü panel açıkken yap ya da `document.getAnimations().forEach(a => a.finish())` ile son kareye sar.
