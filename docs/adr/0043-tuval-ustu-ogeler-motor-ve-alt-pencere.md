# 0043. Tuval ve zaman çizelgesi üstündeki öğeler: içeriğe bağlı olanı motor çizer, taşanı alt pencere taşır; NSPopover yok

- **Durum:** Kabul edildi (kullanıcı onayı 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`tasarim-sistemi.md`](../tasarim-sistemi.md) §12

## Bağlam

[0019](0019-mac-kabugu-tauri-kalir.md)'un dördüncü kuralı: tuvalin üstüne yalnızca yerli öğe çıkar, çünkü HTML web görünümünün sınırında kesilir. Bu öğeler araç hapı, öneri kartı, ipuçları, tuval üstü komut paleti ve zaman çizelgesinin kendi çizimidir: klipler, anahtar kareler, oynatma kafası, vuruş ızgarası, cetvel, işaretler, değişiklik bandı, seçim. Her biri için çizim yolu seçilmeliydi. Görsel dilleri aynı token'lardan gelmelidir (`atelier-tokens`).

## Değerlendirilen seçenekler

- **Motor çizimi (wgpu, Vello):** Tuvalle aynı karede ve aynı Core Animation işleminde çizilir, 0019'un birinci kuralına uyar. Vektör ikonlar ve gölge Vello'da hazır. Metni CoreText'le çizmek gerekir ([0024](0024-arayuz-yazisi-sistem-fontu.md)). Erişilebilirlik öğeleri yerli görünümden ayrıca verilmelidir.
- **Alt pencere (kenarlıksız, odak almayan `NSPanel`, ana pencereye bağlı):** Tuvalin ya da pencerenin sınırını aşabilir. AppKit görünümleri sistem metin servislerini (IME, dikte, yazım) kendiliğinden verir. Her açılışta bir pencere sunumu var.
- **`NSPopover`:** Yerli ve hazır. Ama ok ve sistem malzemesi taşır; `raised` zemini, `shadow.popover`'ı ve yarıçapı token'dan alamaz. Gerekçesiz cam da yasaktır (`GRS-04`).
- **Alt pencerede saydam WKWebView:** React bileşenleri tek kod tabanında kalır. Ama P1 bunu ölçmedi; ilk boyamanın gecikmesi bilinmiyor.

## Karar

- **Motor çizer:** İçerikle birlikte kayan, yakınlaşan ya da zamana bağlı her şey:
  - tuvalde: seçim, tutamaklar, boyut etiketi ve tuvalin içinde kalan araç hapı
  - zaman çizelgesinde: cetvel ve etiketleri, vuruş ızgarası, klipler, anahtar kareler, seçili klibin giriş eğrisi, oynatma kafası ve zaman etiketi, işaretler, değişiklik bandı, düşünme çizgisi, dalga formu
  - İkonlar `packages/ui/icons.json`'dan okunur. Metin CoreText'le sistem fontundan çizilir. Değerler `atelier-tokens`'tandır.
- **Alt pencere taşır:** Tuvalin ya da zaman çizelgesinin sınırını aşabilen ya da metin girişi isteyen her şey: ipuçları, öneri kartı, tuval üstü komut paleti. İçerik AppKit görünümleriyle, aynı token'larla çizilir. Gölgeyi pencere değil görünüm çizer (`shadow.popover`).
- **NSPopover kullanılmaz.**
- **Davranış eşliği:** Tuval üstü komut paleti ve öneri kartı, `packages/ui`'deki `CommandPalette` ve `Button`'ın davranışını aynen taşır: klavye, odak, metinler. Belirtimleri `tasarim-sistemi.md` §11 ve §12'dedir.

## Sonuçlar

- **Kazanç:**
  - Zaman çizelgesinin her pikseli tuvalle aynı karede; dikiş yok.
  - Taşan öğeler pencere sınırında kesilmez.
  - Metin girişinde Mac'in yerli servisleri var.
  - Görünüm tek kaynaktan: token'lar ve `icons.json`.
- **Bedel:**
  - Komut paleti ve öneri kartı iki kez yazılır: paneller için React, tuval için AppKit. Eşlik belirtimle ve A7'nin testleriyle korunur.
  - Motorun çizdiği denetimlerin erişilebilirliği (NSAccessibility öğeleri) A7'de ayrıca yazılır.
- **Yeniden açma koşulu:**
  - A7, alt pencerede saydam WKWebView'un ilk boyamasını 100 ms altında ölçerse. O zaman palet ve kart React'ten gelebilir.
  - Alt pencere sunumu tuvalle görünür bir gecikme ya da dikiş bırakırsa.
