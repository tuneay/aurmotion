# 0042. Bileşen kütüphanesi `packages/ui`: React Aria Components, düz CSS ve token değişkenleri, yaylar CSS `linear()` ile

- **Durum:** Kabul edildi (kullanıcı onayı 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`tasarim-sistemi.md`](../tasarim-sistemi.md) §11, [`packages/ui`](../../packages/ui/)

## Bağlam

A6.4, masaüstü panellerinin bileşenlerini istiyordu. Sabitler:

- Davranış React Aria Components'tan gelir; hazır görsel kütüphane ve stok ikon seti yoktur ([0025](0025-arayuz-gorsel-dili.md), `TYP-18`).
- Her değer `@atelier/tokens`'tan gelir ([0026](0026-tasarim-tokenlari-tek-kaynak.md)).
- Hareket yalnızca motion token'larıyla yapılır. Çerçevenin varsayılan yayı ve easing'i kullanılmaz (`HRK-10`).
- Bileşenler iki temada, klavyeyle ve azaltılmış harekette çalışır.

Tüketiciler: A2.6 görüntüleyicisi ve A7'nin `apps/desktop`'u, A6.5'in ekranları.

## Değerlendirilen seçenekler

- **Stil: düz CSS, token değişkenleri, React Aria'nın `data-*` durumları:**
  - Bağımlılık yok; tek bir `ui.css`.
  - Durumlar (`data-hovered`, `data-focus-visible`, `data-entering`) doğrudan seçicidir.
  - Hangi değerin hangi token'dan geldiği dosyada okunur ve testle denetlenir.
- **CSS modülleri ya da CSS-in-JS:** Paketleyiciye bağımlılık getirir. Değerler yine token değişkenidir, kazanç yok.
- **Tailwind:** Sınıf adlarıyla ikinci bir değer sistemi kurar; token'larla çakışır.
- **Yaylar: CSS `linear()`:** Yayın kendisi örneklenir ve durulma süresi boyunca çalışır. Tarayıcı yerli çizer, JavaScript yok.
- **Yaylar: bir hareket kütüphanesi (ör. sitenin Motion'ı, [0038](0038-tanitim-sitesi.md)):** Her açılır pencereye JavaScript döngüsü ekler. React Aria'nın giriş ve çıkış durumlarıyla çift iş yapar.
- **Etkileşim testi: Vitest + happy-dom + Testing Library:** Vite'ın derleyicisiyle TSX'i doğrudan çalıştırır, hafif. jsdom daha eksiksiz ama ağır.

## Karar

- **Paket:** `packages/ui` (`@atelier/ui`). React 19.3.1 ve react-dom eş bağımlılık; react-aria-components 1.22.1 (Apache-2.0) tek çalışma zamanı bağımlılığı. Sürümler tam sabit.
- **Stil:** `src/ui.css`, yalnızca token değişkenleriyle. Ham uzunluk, süre, easing ya da renk yazılmaz. Bunu `test/rules.test.ts` denetler. Yeni bir değer önce `tokens.json`'a girer.
- **Hareket:**
  - Üretici her yay token'ını CSS'e iki değişken olarak yazar: `--motion-<ad>-duration` (durulma süresi: hedefin %0,1'i içinde kalana kadar) ve `--motion-<ad>-easing` (`linear()`).
  - Yayın formülü `packages/tokens/src/spring.ts`'tedir. Bu, `atelier-solver`'daki yayın aynısıdır ve aynı altın değerlerle test edilir.
  - Açılış `motion.quick`, kapanış `motion.exit`, ipucu `motion.fade`, ipucu beklemesi `motion.hint`.
  - Sürükleyerek değiştirmede değer imleci `motion.drag` ile izler. Her kare tam bir adıma düşer ve son kare hedefin kendisidir.
  - Azaltılmış harekette yalnızca `motion.fade` kalır. Sistem ayarı ya da kökteki `data-motion` belirler.
- **İkonlar:** `packages/ui/icons.json`, tek kaynak. Yalnızca SVG yol verisi, 16 px ızgara, 1,5 çizgi. Paneller `Icon` bileşeniyle çizer. Motor A7'de aynı dosyayı okur ([0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md)).
- **Testler:** Vitest 5.0.3, happy-dom 20.14.6, Testing Library (MIT). Her bileşen klavyeyle sınanır.
- **Galeri:** `packages/ui/gallery`. Vite 8.3.4 ile açılır (`pnpm --filter @atelier/ui gallery`). Gözden geçirme için bir kopyası özel bir claude.ai artifact'ı olarak yayımlanır.

## Sonuçlar

- **Kazanç:**
  - Görünüşün tamamı token'a bağlı ve test edilebilir.
  - Paneller ile motor aynı yayı kullanır.
  - Yeni bileşen yazmanın yolu belli: React Aria bileşeni, `ui-*` sınıfı, token değişkenleri.
- **Bedel:**
  - `linear()` yay hedefi değişince yeniden başlar. Hız korunmaz; panellerdeki açılış ve kapanışta fark edilmez. Sürükleme bu yüzden JavaScript'tedir.
  - happy-dom, React Aria'nın açılışta ilk öğeye odak verişini tarayıcı gibi yapmıyor. Menü ve palet testleri odağı tarayıcının koyduğu yere koyar; açılış odağı galeride, tarayıcıda denetlenir.
- **Yeniden açma koşulu:**
  - WKWebView'da `linear()` ya da `color-mix()` desteğinde bir açık bulunursa.
  - happy-dom'un sınırları bir hatayı gizlerse; o zaman jsdom ya da tarayıcıda test.
