# apps/site

Tanıtım sitesi: statik Next.js çıktısı, ziyaretçiyi Mac uygulamasına ve web uygulamasına gönderir. Karar: [ADR 0038](../../docs/adr/0038-tanitim-sitesi.md).

## Komutlar

```bash
pnpm --filter @atelier/site dev        # http://localhost:3100 (.claude/launch.json "site")
pnpm --filter @atelier/site test       # node --test: hareket token'ları, kanıt sayıları, büyük harf
pnpm --filter @atelier/site typecheck  # next typegen + tsc
pnpm --filter @atelier/site build      # out/ altına statik HTML; scripts/check.sh ts de çalıştırır
```

## Kurallar

- **Hareket yalnızca `src/motion/tokens.ts`'ten:**
  - `t.*` geçişlerini ya da `spring(token)`'ı kullan.
  - Motion'a çıplak `duration`, `ease` ya da `visualDuration` verme.
  - Yeni bir yay gerekiyorsa önce `@atelier/tokens`'a ya da `atelier.motion@1`'e girer.
  - Okunması beklenen metnin bekleme süresi `readMs` ile hesaplanır (`TYP-01`).
- **Renk anlam taşır:**
  - Kutup iki biçimde kullanılır. Yapay zekâ anlamında (`--color-ai-*`, temaya göre): yönetmenin ışık dalgası, düşünme çizgisi, "AI-native" hapı. Marka ışığı olarak (`--kutup-*`, `src/content/brand.ts`, ADR 0023): hero gökyüzü, uygulama simgesi ve arkasındaki ışık.
  - Gökyüzü yönetmen çalışırken parlar, sonra sönük bir ışığa iner.
  - Düğmeler, menü ve kartlar nötrdür.
  - Kişi renkleri küçük işaretlerde kalır. Durum renklerinin yanında bir biçim vardır.
- **Uydurma yok:**
  - Sayfadaki sayılar hesaplanır; örnek `src/content/proof.ts`. Testle sabitlenir.
  - Müşteri logosu, alıntı, metrik ya da "ekran görüntüsü" eklenmez.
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
- **Başlık düzenlemesi:**
  - Kelimenin altında bir düzenleme paneli açılır. İmleç `spring.smooth` ile gelir, basar ve basılı tutar.
  - Kutup halkası `motion.think` süresince doğrusal dolar; tutmak zaman biriktirmektir.
  - Halka dolunca dönüşüm bir anda olur: ışık patlar, eski kelime `motion.exit` ile söner, yenisi `spring.snappy` ile oturur.
  - Kelimeler bütündür. Hücre genişliği yerleşimden (`offsetWidth`) em cinsinden ölçülür; ekrandaki kutu, giriş ölçeğini de içerdiği için kullanılmaz.
- **Kanıt şeridi:** Oynatma kafası yerli bir `<input type="range">`'dir; klavye ve ekran okuyucu ondan gelir. Etiketin her bilgisi `describeFrame`'den gelir.
- **Kaydırma:** Navbar'daki zaman çizelgesi kaydırmayı yaysız izler; kaydırma okuyucunun kendi elidir.
- **Azaltılmış hareket:** Konum, ölçek ve dönüş yok; yalnızca solma. Sahneler bitmiş hallerinde durur.
- **Doğrulama:** Tarayıcı paneli gizliyken WAAPI animasyonları ilerlemez. Görsel kontrolü panel açıkken yap ya da `document.getAnimations().forEach(a => a.finish())` ile son kareye sar.
