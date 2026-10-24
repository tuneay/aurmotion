# 0025. Arayüz görsel dili: tek nötr düzlem, dört renk anlamı, büyük harf yok, kendi hareket token'larımız

- **Durum:** Kabul edildi (kullanıcı onayı 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`tasarim-sistemi.md`](../tasarim-sistemi.md) §2, §3, §5, §9

## Bağlam

A6.2 ve A6.3, masaüstü arayüzünün ilkelerini, hareket dilini ve görsel token'larını istiyordu. Sabit kısıtlar:

- Çerçeve nötr gridir; kullanıcı filmin renklerini doğru değerlendirmelidir.
- Koyu ve açık tema vardır.
- Hareket kendi yaylarımızla yapılır.
- WCAG AA geçilir, klavye önceliklidir.
- Bileşenler React Aria üzerine kurulur.

Kurucunun tarifi:

- Kişilik: keskin, sessiz, hızlı.
- Örnekler: Linear, Raycast, Figma, Rive.
- Tema sistemi izler.

## Değerlendirilen seçenekler

- **Çizgi:** Tek düzlem, paneller 1 piksellik çizgiyle ayrılır. Hiç renk yok. Linear sessizliği.
- **Ada:** Tuval pencerenin tamamı, paneller üstünde yüzer. Seçim Kutup camgöbeğindedir. Yüzen paneller tuvali örtüyor; P1'in dördüncü kuralıyla da çatışıyor.
- **Paspartu:** Film orta koyulukta gri bir paspartunun içinde durur. Renk derecelendirme pratiğine en yakın seçenek, ama logonun siyah dünyasından uzak.
- **Rafine Çizgi (prototip):**
  - SF Pro, büyük harf yok, tek yaprak, kutusuz değerler, yüzen araç hapı.
  - Yönetmen önerisi ilgili karede.
  - Mobbin'de Linear, Jitter, Framer, Figma, Rive, Luma ve Frame.io'nun arayüzleri incelendi.
- **Renk:** Rafine Çizgi'nin üstüne dört renk katmanı denendi: yapay zekâ, durum, kişi, rol. Her biri prototipte ayrı açılıp kapandı.

## Karar

Rafine Çizgi dört renk katmanıyla kabul edildi:

- **Tek nötr düzlem:**
  - Çerçeve, kenar çubuğu, özellik paneli ve zaman çizelgesi aynı tonda.
  - Tuval ince çerçeveli tek bir yaprak olarak öne çıkar.
  - Gölge yalnızca yüzen öğelerde, iki kademe yükselti.
- **Renk dört anlam taşır, süs taşımaz:**
  - Yapay zekâ (Kutup aurorası, yalnızca yönetmen çalışırken)
  - Durum (`ok`, `warn`, `error`)
  - Kişiler (altı renk)
  - Roller (kroma ≤ 0,05)
- **Renk kuralları:**
  - Tuvale renk değmez.
  - Seçim renksizdir: beyaz ve koyu çift çizgi.
  - Renk tek başına bilgi taşımaz.
- **Büyük harf yok:**
  - Başlık, etiket, düğme ve menü cümle düzenindedir.
  - Birimler küçük harftir.
  - Tuşlar sembolle gösterilir.
- **Hareket:**
  - Üstüne gelme ve seçim anlıktır.
  - Açılış `motion.quick` (T 0,25 sn), kapanış `motion.exit` (T 0,15 sn).
  - Nesne `motion.move`, sürükleme `motion.drag` ile hareket eder; yapay zekâ `motion.think` ile görünür.
  - Azaltılmış harekette yalnızca 150 ms solma kalır.
  - Çerçevenin varsayılan yayı ve easing'i kullanılmaz.
- **İmza anı:** Öneri uygulanınca:
  - düşünme çizgisi geçer
  - nesne kayar
  - değişen kareler bir an aurora ile parlar
  - parlama kanıta döner: kaç kare değişti, kaçı aynı kaldı, hash eşit.

## Sonuçlar

- **Kazanç:**
  - Filmi bozmayan, keskin ve sessiz bir arayüz.
  - Renk görünür olduğunda bir şey söylüyor.
  - FELSEFE'nin "kanıtı göster" ilkesinin ekranda bir karşılığı var.
- **Bedel:**
  - Tuvalin ve zaman çizelgesinin üstüne çıkan öğeler HTML olamaz ([0019](0019-mac-kabugu-tauri-kalir.md), kural 4). Bunlar araç hapı, öneri kartı, ipuçları ve komut paletidir. Yerli ya da motor çizimi olacaklar ve aynı token'ları `atelier-tokens`'tan alacaklar. Bu A6.4 ve A7'nin işidir.
  - Renksiz seçim, çok parlak beyaz filmlerde ince dış çizgiye dayanır. A7'de gerçek içerikte ölçülür.
- **Yeniden açma koşulu:**
  - Kullanıcı testinde seçim ya da odak, gerçek film içeriğinde ölçülebilir biçimde kaybolursa.
  - Rol tonları taramaya yardım etmezse.
