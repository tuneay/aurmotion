# 0019. Mac kabuğu Tauri 2 olarak kalır; dört kompozisyon kuralı

- **Durum:** Kabul edildi (kullanıcı onayı 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`p1-pencere-kompozisyonu-raporu.md`](../p1-pencere-kompozisyonu-raporu.md), [`teknoloji-yigini.md`](../teknoloji-yigini.md) §3.3

## Bağlam

[ADR 0006](0006-masaustu-tauri-react-yerli-yuzeyler.md) Tauri 2 kabuğunu P1 kapısına bağladı. Wgpu/Metal tuval ile React paneli aynı pencerede gözle görülür dikiş bırakmamalıydı; bırakırsa Mac kabuğu SwiftUI + AppKit'e geçecekti. P1 deneyi bunu ekran kaydında eflatun boşluk sayarak ve telemetriyle ölçtü.

## Değerlendirilen seçenekler

- **Tauri kalır, kurallarla:**
  - Ölçülen tek dikiş vardı: dikey boyutlandırmada panelin altında WKWebView şeridi. Bu şerit bir yerleşim kuralıyla 0'a indi.
  - Tek arayüz kod tabanı korunur.
  - Bedeli: HTML tuvalin üstüne çıkamaz.
- **SwiftUI + AppKit:** Paneller süreç içinde ve eşzamanlı çizilir, katman sınırı yoktur. Ama gecikme ve sunum davranışı kontrol koşulunda aynı çıktı. Windows ve web için ikinci bir arayüz kod tabanı gerekir.
- **Kararı ertele:** Ölçülmeyen kalemler (Tab gezinmesi, 1× ekran, tuval üstü saydam web görünümü) kapıyı düşürecek türde değil; ertelemenin getirisi düşük.

## Karar

Mac kabuğu **Tauri 2** olarak kalır; 0006 onaylanır. A7'de kabuk şu dört kurala uyar:

1. **Eşzamanlı yüzey boyutlandırma:** Tuval ve zaman çizelgesi, yeni boyutu görünümleri taşıyan aynı Core Animation işleminde çizer: `presentsWithTransaction`, commit, `waitUntilScheduled`, `present`. Drawable'ı motor kendisi alır ve sunar.
2. **Web panelleri dikeyde boyutlanmaz:** Ekran yüksekliğinde, üste sabit durur ve pencere tarafından kırpılır. Görünen yükseklik panele ayrıca bildirilir.
3. **İlk kare çizilmeden pencere gösterilmez.**
4. **Tuvalin üstüne yalnızca yerli öğe çıkar.** Tuvale taşan menü, popover ve ipucu yerlidir. Panel içindeki öğeler HTML olabilir.

Belirleyici gerekçe: Kalan tek dikiş yerleşimle kapandı. Ölçülen diğer sınırlar (gecikme, boyutlandırma sırasında `presentedTime`) web görünümü olmadan da aynıydı; SwiftUI'ye geçmek onları çözmez.

## Sonuçlar

- **Kazanç:**
  - Tek arayüz kod tabanı.
  - Rust → TypeScript tipli komut köprüsü.
  - `apps/desktop` açılabilir.
- **Bedel:**
  - Tuval üstü katmanlar yerli yazılır.
  - Panel yerleşimi görünen yüksekliği ayrıca izler.
  - Sync boyutlandırma ana iş parçacığını bekletir; web düzeni p50 13 ms gecikir, ama önlemle görünmez.
  - Panel kodu, tuval odaklanınca gelen `window blur`'u uygulama blur'u saymamalı.
- **Açık kalan:** Girdiden görüntüye gecikme pencere içinde p50 ≈33 ms, en iyi ayarla sentetik p50 28 ms. Bu kabuğa değil macOS pencere bileşimine ait. 16 ms bütçesi A7'de tam ekran doğrudan sunum ve olay anında render ile yeniden ölçülür.
- **Yeniden açma koşulu:** A7'de dört kurala rağmen kayıtta ölçülen bir dikiş. Ya da tuval üstü yerli katmanların (kural 4) tasarım sistemini taşıyamaması.
