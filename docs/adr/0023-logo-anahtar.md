# 0023. Logo: Anahtar simgesi, Kutup gradyanı, Hanken Grotesk kelime işareti

- **Durum:** Kabul edildi (kullanıcı onayı 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`tasarim-sistemi.md`](../tasarim-sistemi.md) §1, dosyalar [`docs/marka/`](../marka/)

## Bağlam

A6.1'in ad kısmı [0015](0015-urun-adi-aurmotion.md) ile kapandı; logo yönü açık kaldı. Kurucunun çerçevesi: Maple örneğindeki gibi bir simge ve bir kelime işareti; anlam aurora ve aura'dan; küçük harf; büyük markaların minimalizmi; temiz bir gradyan. Siyah zemin ve uygulama simgesinin bir köşesinde gradyan da üçüncü turda istendi.

## Değerlendirilen seçenekler

- **1. tur, düz siluetler** (Hale, Perde, İz): Tek parça biçimler. Kurucu fazla jenerik buldu.
- **2. tur, iç kurgulu işaretler** (Kıvrım, Yankı, Döngü): VS Code, Figma ve ChatGPT'nin zanaati; katlanan düzlem, tekrar, kendi üstünden geçen yol. Kurucu hâlâ jenerik buldu.
- **3. tur, siyah zeminde blok işaretler** (Anahtar, Geçiş, Gecikme): Pawxy, Nodus, Tally, Fragmatic ve zomp örneklerinin dili. Anahtar seçildi.
- **İç boşluk:** anahtar kare baklavası, Dönen, Işık ve Klasik sparkle. Klasik seçildi.

## Karar

- **Simge:** küçük a. Bir daire, bir dikey gövde ve iç boşlukta klasik dört kollu sparkle. Ölçüler 96 birimlik x yüksekliğinde:
  - **Daire:** merkez (47,4; 48), yarıçap 48,6. Düz kenarlardan 0,6 birim optik taşma.
  - **Gövde:** x 72–102, y 0–96. Dikey kenarları 6'nın katında; 16 ve 32 pikselde piksel sınırına düşer.
  - **Çentik:** 6,1 birim derinlik, dibi 2 birim yarıçapla yumuşatılır.
  - **Sparkle:** merkez (43; 48), kol 21,5. Kenarlar kübik eğri; kontrol noktaları merkeze 0,45 oranında. Uçlar 0,8 birim yuvarlatılır.
- **Küçük boy çizimleri:** 24–32 px için kol 23, oran 0,52, uç 1,3. 16–20 px için kol 25, oran 0,62, uç 1,8. Çentik yumuşatması yalnızca ana çizimde.
- **Renk:** Simge tek renktir: siyah zeminde `#FAFAFA`, beyaz zeminde `#0A0A0A`. Marka zemini siyah `#020202`.
- **Gradyan "Kutup":** `oklch(0.88 0.2 152)` (`#54FC93`) → `oklch(0.84 0.14 200)` (`#1BE5EE`). Yalnızca uygulama simgesinin sağ alt köşesinden doğan ışık olarak kullanılır; simgenin kendisine girmez. Arayüz çerçevesine de girmez.
- **Kelime işareti:** `aurmotion`, küçük harf. Hanken Grotesk 700, harf aralığı −0,035 em. OFL 1.1; P2'de doğrulandı. Ailede ₺ yok; kelime işaretinde gerekmiyor.
- **Kilit düzeni:**
  - Simge yüksekliği 0,76 em; tabanı yazının taban çizgisine oturur.
  - Simge ile yazı arası ve logonun çevresindeki en küçük boşluk bir gövde genişliğidir (30 birim).
- **Uygulama simgesi:** macOS ızgarası, 1024'te 824 gövde. Süperelips n = 5, siyah gövde. Simge, gövde genişliğinin %55'i.
- **Hareket:**
  - Gövde iner: `@ease.glide`, 450 ms.
  - Daire soldan gelir: `@spring.snappy`.
  - Sparkle en son oturur: `@spring.snappy`.
  - Azaltılmış harekette yalnızca 250 ms solma.
- **Dosyalar:** `docs/marka/simge.svg`, `simge-32.svg`, `simge-16.svg` ve `uygulama-simgesi.svg`.

## Sonuçlar

- **Kazanç:**
  - 16 pikselde okunan, tek renkli, siyah zeminde güçlü bir işaret.
  - Marka rengi yalnızca uygulama simgesinin köşesinde; nötr arayüz çerçevesi korunur.
- **Bedel:**
  - Klasik sparkle bugün yapay zekâ ürünlerinin ortak simgesi. Kurucu, Dönen ve Işık seçenekleri varken bu riski bilerek seçti.
  - Kelime işareti henüz dizgi. Dış hatlara dökülmesi ve harf aralığının elle ayarlanması font dosyası ve fontTools ister; A6.4'ün çıktısıdır.
- **Yeniden açma koşulu:** Logo kapalı tanıma testi (`MRK-06` benzeri). İlk kullanıcı testinde 10 kişiden en az 3'ü simgeyi başka bir yapay zekâ ürünüyle karıştırırsa sparkle biçimi yeni bir ADR'yle yeniden açılır. Seçenekler Dönen ve Işık.
