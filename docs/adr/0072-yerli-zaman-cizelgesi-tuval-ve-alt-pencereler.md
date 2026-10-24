# 0072. Yerli zaman çizelgesi, tuval ve alt pencereler: sunum hattı yeni çizim türleriyle büyür, Vello'ya ikinci bir geçiş açılmaz; ikonlar ve metin AppKit örtüsü; taşanlar token'la çizilen `NSPanel`; girdi geldiği anda çizilir, sürüklerken drawable ekran tazelemesini beklemez

- **Durum:** Önerildi (A7.1 oturumu, 2026-10-25; kurucu onayı birleştirmede)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.1-zaman-cizelgesi-ve-tuval-raporu.md`](../a7.1-zaman-cizelgesi-ve-tuval-raporu.md), [`tasarim-sistemi.md`](../tasarim-sistemi.md) §3, §11, §12; [0019](0019-mac-kabugu-tauri-kalir.md), [0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md), [0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md), [0068](0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md); `apps/desktop/src-tauri/src/{draw.rs,present.rs,present.wgsl,compose.rs,glyph.rs,icons.rs,chrome.rs,view.rs}`

## Bağlam

A2.6'nın sunum hattı düz ve yuvarlak dörtgenleri, filmin karesini ve metin örtülerini tek geçişte çiziyordu ([0068](0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md)). §12'nin geri kalanı eğri (seçili klibin giriş eğrisi), gradyan (Kutup: değişiklik bandı, düşünme çizgisi, çalışan yönetmenin işareti), gölge (araç hapının `shadow.popover`'ı), döndürülmüş kare (anahtar kare), dama (tuval zemini) ve ikon (`icons.json`) istiyordu; A7.1 promptu bunların Vello'nun kapsamasıyla mı yoksa hattın büyümesiyle mi çizileceğini bu adıma bıraktı. Taşan öğeler (ipucu, öneri kartı, tuval üstü komut paleti) alt pencere olacaktı ([0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md)); nasıl çizileceği ve hareketlerinin hangi saatle süreceği açıktı. [0019](0019-mac-kabugu-tauri-kalir.md)'un açık kalanı da buradaydı: tuvalde girdiden görüntüye 16 ms.

## Değerlendirilen seçenekler

**Eğri, gradyan, gölge ve ikon için:**

- **Vello, her karede ikinci bir sahne:** zaman çizelgesinin vektörleri ayrı bir kapsama dokusuna, sonra sunum geçişine. Eğri ve ikon kendiliğinden gelir; ama her kare için ikinci bir GPU geçişi ve doku, Vello'nun gradyanları sRGB'de karışır (panellerin CSS'i Oklab'da), gölge yoktur, metin yine AppKit'tendir. Filmin vektör yolu ([0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md), [0063](0063-her-yol-birlesmis-gider.md)) arayüz çizimine karışır.
- **Sunum hattı büyür:** aynı pipeline'a birkaç dörtgen türü: iki duraklı gradyan (Oklab'da karışır, CSS Color 4'ün varsayılanı gibi), Gauss bulanık yuvarlak kutu (CSS `box-shadow`'un kapalı biçimi), yuvarlak uçlu çizgi parçası, 45° kare, dama, halka (iç boşluklu dörtgen) ve örtünün kapsamasını gradyanla dolduran ikon. Her biri parça gölgelendiricide birkaç satır; kare yolu (tür 1) değişmez. İkonlar metin gibi AppKit'le (CoreGraphics) örtü dokusuna çizilir: `icons.json`'un SVG yolları ayrıştırılır, çizgi ve dolgu işletim sisteminindir.

**Alt pencereler için:**

- **`NSPopover`:** [0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md) dışladı.
- **Alt pencerede saydam `WKWebView`:** React bileşenleri aynen gelir; ama ilk boyaması ölçülmedi, her açılış bir web görünümü yükler.
- **Kenarlıksız `NSPanel`, içerik Rust'ta çizilen tek bir `AppKit` görünümü:** gölgeyi görünüm çizer (`NSShadow`, token'dan), köşe ışığı Oklab'dan örneklenmiş duraklarla `NSGradient`; paletin sorgusu gerçek `NSTextField` (IME, dikte, yazım denetimi). Hareket kabuğun tick'inden, token yaylarıyla: pencerenin alfası ve içerik katmanının ölçeği.

**Girdiden görüntüye için** (ölçümler raporun §4.4'ünde):

- **A2.6'nın yolu:** girdi bir sonraki tick'te çizilir, drawable ekran tazelemesini bekler. Gerçek sarma p50 29,0 ms.
- **2 drawable:** sentetik sarmada 49,7 → 43,8 ms. Tek başına yetmez.
- **Tazelemeyi beklememek (`displaySyncEnabled = NO`) ve girdiyi geldiği anda çizmek:** gerçek sarma p50 9,0 ms, %94'ü ≤ 16 ms. Ama oynatmada da kapalı kalırsa 30 fps'in sunum aralığı p95 51 ms olur: ritim bozulur.
- **Tam ekran:** sentetik sarmada 18,2 ms; yüzey panellerin sütunlarında saydam olduğu için doğrudan ekrana sunum devreye girmez.

## Karar

1. **Sunum hattı büyür, Vello'ya ikinci bir geçiş açılmaz.** `Quad` 80 bayta çıkar (bir `extra` alanı); türler: düz (halka seçeneğiyle), kare, örtü, gradyan, gölge, çizgi parçası, karo, dama, gradyanlı ikon. Gradyan Oklab'da karışır; uçları token renklerinin sRGB kodlarıdır, ortası Oklab orta noktasıdır (test). Gölge `shadow.popover`'ın katmanlarıdır: CSS bulanıklık yarıçapı σ'nın iki katı sayılır, yayılma kutuyu büyütür. Her parti kendi kırpmasını taşır (makas dikdörtgeni): tuval yaprağı ve üstündekiler tuvale, izler izlere kırpılır. **Kare yolu ve [0068](0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md)'in bit eşitliği sözleşmesi değişmez**; `presented.rs` 270 karenin 270'inde geçer.
2. **Çizim bir görüntü listesidir** (`draw.rs`): sırasıyla dörtgenler, kare, metin ve ikon, her biri kırpmasıyla; aynı geometriden hedefler çıkar ve vuruş testi, ipuçları ve erişilebilirlik öğeleri hedefleri okur. Metin ve ikonu platform rasterleştirir (`compose.rs`); pencere ve ekran dışı anlık görüntüler aynı yoldan geçer.
3. **İkonlar `icons.json`'dan, olduğu gibi:** SVG yol verisi (M, L, H, V, C, A, Z; yay, SVG'nin uç nokta dönüşümüyle kübiklere) okunur, CoreGraphics çizer ve doldurur. Panellerin dosyasıdır; ayrı bir kopya yoktur.
4. **Taşanlar `NSPanel`'dir** (`chrome.rs`): ipucu (odak almaz, fareyi geçirir), öneri kartı, palet ve önündeki perde, zemin menüsü. İçerik token'larla `AppKit` üzerinde çizilir; gölgeyi görünüm çizer; açılış `motion.quick` ve `scale-from`, kapanış `motion.exit`, ipucu `motion.hint` sonra `motion.fade`, azaltılmış harekette yalnızca solma; hepsi kabuğun tick'inde `time::ease` ile, `AppKit`'in varsayılan animasyonu kullanılmaz. Kart ve palet `packages/ui`'deki `Button` ve `CommandPalette`'in davranışını taşır: aynı sözler, Tab ve ⇧Tab, ↵ ve boşluk, ↑↓, esc; odak halkası yalnızca klavyeden gelen odakta.
5. **Erişilebilirlik:** yüzeyin kendi denetimleri (araçlar, yakınlaştırma, zemin, işaretler, klipler, anahtar kareler, cetvel, tuval) `NSAccessibilityElement` olarak verilir; adları panellerdeki adlarıdır ("Seç", "El", "Yönetmen önerisi", "mark, kareler 0–60"); bas eylemi tıklamanın aynısıdır. Denetimler değişince düzen bildirimi gönderilir.
6. **Girdi geldiği anda çizilir; drawable yalnızca etkileşim sürerken ekran tazelemesini beklemez.** Cetvelde ya da izlerde sürükleme, el aracı, bir tık ya da ok tuşu sunumu hemen yapar ve katmanın `displaySyncEnabled`'ını kapatır; sürükleme bitip çeyrek saniye geçince açılır. Oynatma ritmini tazeleme tutar. Ölçüm düğmeleri: `ATELIER_DESKTOP_EVENT_RENDER=0` tick'i bekler, `ATELIER_DESKTOP_SYNC=0` eşitlemeyi hep kapatır, `ATELIER_DESKTOP_DRAWABLES`, `fullscreen` betik aşaması.

Belirleyici gerekçe: her yeni tür birkaç satır gölgelendiricidir ve 0,2 ms'lik tek geçişin içinde kalır; Vello'ya ikinci bir geçiş, panellerle aynı gradyanı ve gölgeyi vermeden GPU işini ikiye katlardı. Alt pencerede `AppKit` görünümü metin girişini sistemden alır ve ilk boyaması anlıktır. Sürüklemede tazelemeyi beklememek 16 ms'yi sürüklemelerde karşılar, oynatmada beklemek ritmi korur.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27.0.1, 2026-10-24/25; rapor §4): programatik boyutlandırmada 686 karede, kurucunun canlı boyutlandırmasında 2481 karede eflatun 0; 2264 canlı boyutlandırma sunumunun hepsi işlemin içinde. Gerçek sarma p50 9,0–10,0 ms (%86–94 ≤ 16 ms); el aracı p50 19,7 ms; tek tık ve ok tuşu p50 27,9 / 33,9 ms (geçmiyor). 720p 30 fps oynatmada sunum aralığı p50 = p95 = 33,33 ms, saatin gerisinde kare 0. Çizim p50 0,19 ms. 11 erişilebilirlik öğesi, adlarıyla günlükte.
- **Kazanç:**
  - §12'nin her öğesi tuvalle aynı karede, aynı işlemde; dikiş yok.
  - Kutup gradyanı paneldeki CSS ile aynı uzayda karışır.
  - İkonların ve token'ların tek kaynağı korunur.
  - Sürüklemede girdiden görüntüye 16 ms içinde.
- **Bedel:**
  - Kart ve palet iki kez yazılır (React ve `AppKit`); eşlik sözle ve testle korunur ([0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md)'in bedeli).
  - `NSShadow`'un bulanıklığı CSS'inkiyle piksel piksel aynı değildir; anlık görüntülerde göz kararı yakın, ölçülmedi.
  - Tek tık ve ok tuşu 16 ms'yi geçmiyor (p50 28–34 ms): sürükleme dışında tek bir sunum, kompozitörün bir sonraki geçişini bekliyor gibi; boşta da eşitlemeyi kapatmak sıradaki deneydir (rapor §6).
  - Eşitleme kapalıyken `presentedTime` bazı sunumlarda gelmez; ölçüm o sunumları sayamaz (raporda sayısıyla).
- **Yeniden açma koşulu:**
  - Bir öğe bu türlerle çizilemezse (ör. serbest biçimli eğri düzenleme, A7.3): o zaman arayüz vektörleri için Vello ya da bir yol türü yeniden tartılır.
  - Eşitlemesiz sunum bir donanımda yırtılma gösterirse ya da oynatma dışında ritmi bozarsa.
  - Alt pencerede saydam `WKWebView` 100 ms altında ölçülürse ([0043](0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md)'in koşulu).
