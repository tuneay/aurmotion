# Tasarım Sistemi (v1.0)

> aurmotion masaüstü uygulamasının kendi arayüzü: logo, ilkeler, arayüz hareket dili, tipografi, renk, boşluk, yarıçap, gölge ve ekran düzeni.
> Video font kütüphanesi ve filmlerin görsel dili bu belgenin konusu değildir; onlar [`tipografi-stratejisi.md`](tipografi-stratejisi.md) ve [`mimari.md`](mimari.md) §3.2'dedir.
> Kararlar: ADR [0023](adr/0023-logo-anahtar.md) (logo), [0024](adr/0024-arayuz-yazisi-sistem-fontu.md) (arayüz yazısı), [0025](adr/0025-arayuz-gorsel-dili.md) (görsel dil ve hareket), [0026](adr/0026-tasarim-tokenlari-tek-kaynak.md) (token'lar).
> Değerlerin tek kaynağı [`packages/tokens/tokens.json`](../packages/tokens/tokens.json). Bu belgedeki sayılar oradan alınmıştır; çelişirlerse dosya doğrudur ve belge düzeltilir.
> İlgili: [`FELSEFE.md`](../FELSEFE.md), [`teknoloji-yigini.md`](teknoloji-yigini.md) §3.6 ve §4, [`urun-akisi.md`](urun-akisi.md) §0–§2, ADR [0019](adr/0019-mac-kabugu-tauri-kalir.md).

---

## 0. Özet

- **Logo:** Anahtar simgesi, yani küçük bir a. Daire ve gövdeden kurulu, iç boşluğunda klasik sparkle var. Uygulama simgesinin köşesinde Kutup ışığı yanar. Kelime işareti Hanken Grotesk.
- **Kişilik:** Keskin, sessiz, hızlı. Örnekler Linear, Raycast, Figma ve Rive.
- **Yüzey:** Tek nötr düzlem. Tuval, ince çerçeveli tek bir yaprak olarak öne çıkar.
- **Renk:** Çerçeve gridir. Renk dört anlam taşır: yapay zekâ, durum, kişi, rol.
- **Yazı:** macOS sistem fontu (SF Pro) ve SF Mono, işletim sistemi üzerinden. Büyük harf hiçbir yerde yok.
- **Tema:** Sistemi izler; koyu ve açık eşit özenle.
- **Hareket:** Kendi yaylarımız (Apple modeli). Üstüne gelme ve seçim anlıktır.

---

## 1. Logo (A6.1)

Karar ve ölçüler: [ADR 0023](adr/0023-logo-anahtar.md). Dosyalar: [`docs/marka/`](marka/).

![Anahtar simgesi](marka/simge.svg)

### 1.1 Simge: Anahtar

Simge küçük bir a: bir daire, bir dikey gövde ve iç boşlukta dört kollu bir sparkle. Daire ve gövde iki ilkel şekildir. Sparkle negatif alandadır; ışığı, aurora'yı ve yapay zekâyı aynı anda söyler. Arayüzde yönetmenin işareti de aynı sparkle'dır (§5.2).

- **Izgara:** 96 birimlik x yüksekliği. Gövdenin dikey kenarları (72 ve 102) 6'nın katında. Böylece simge 16 ve 32 piksel yükseklikte çizildiğinde gövde tam piksel sınırına düşer.
- **Optik düzeltmeler:**
  - Daire düz kenarlardan 0,6 birim taşar.
  - Gövde dairenin sağ ucundan 6 birim dışarıdadır; çentik 6,1 birim derinliktedir ve dibi 2 birim yarıçapla yumuşatılır.
  - Sparkle dairenin merkezinden 4,4 birim sola, optik merkeze alınır. Uçları 0,8 birim yuvarlatılır.
- **Üç çizim:** ana çizim 48 px ve üstü; 24–32 px ve 16–20 px için kolları kalınlaşan ayrı çizimler. 16 pikselde iç boşluk en az 3 piksel kalır.

### 1.2 Renk ve gradyan

- Simge tek renktir: siyah zeminde beyaz, beyaz zeminde siyah. Marka zemini siyahtır.
- **Kutup gradyanı** yeşilden camgöbeğine gider (`#54FC93` → `#1BE5EE`). Aurora'nın gerçek rengi, oksijenin 557,7 nm yeşilidir.
- Logoda gradyan yalnızca uygulama simgesinin sağ alt köşesinden doğan ışıktır. Arayüzde ise yalnızca yapay zekâ katmanında yaşar (§5.2).

### 1.3 Kelime işareti ve kilit düzeni

- `aurmotion`, her zaman küçük harf ([0015](adr/0015-urun-adi-aurmotion.md)). Hanken Grotesk 700, harf aralığı −0,035 em. SF Pro logoda kullanılamaz (ADR 0024).
- Simge yüksekliği 0,76 em ve tabanı yazının taban çizgisine oturur.
- Simge ile yazı arası ve logonun çevresindeki en küçük boşluk bir gövde genişliğidir.
- Kelime işaretinin dış hatlara dökülmesi ve harf aralığının elle ayarlanması A6.4'ün çıktısıdır.

### 1.4 Uygulama simgesi

![Uygulama simgesi](marka/uygulama-simgesi.svg)

- macOS ızgarası: 1024 tuvalde 824 birimlik gövde.
- Gövde, sürekli eğrilikli bir süperelipstir (n = 5); düz köşe yarıçaplı kare değil.
- Siyah gövde, beyaz simge (gövde genişliğinin %55'i), sağ alt köşede Kutup ışığı. Işık gövdenin sınırında kesilir.

### 1.5 Logonun hareketi

1. Gövde yukarıdan iner (`@ease.glide`, 450 ms).
2. Daire soldan gelip gövdeye yaslanır (`@spring.snappy`).
3. Sparkle en son yerine oturur (`@spring.snappy`).

Azaltılmış harekette konum, ölçek ve dönüş yoktur; yalnızca 250 ms'lik bir solma kalır.

---

## 2. İlkeler (A6.2)

FELSEFE'nin arayüzdeki karşılığı. Her bileşen ve ekran bu listeden geçer.

1. **Çerçeve susar, film konuşur.** Paneller, çizgiler ve denetimler nötr gridir. Ekranda renkli olan tek büyük şey filmdir.
2. **Renk bir şey söyler.** Dört anlam vardır: yapay zekâ, durum, kişi ve rol (§5.2). Süs için renk yoktur; her rengin bir cümlelik gerekçesi vardır.
3. **Büyük harf yok.**
   - Başlıklar, etiketler, düğmeler ve menüler cümle düzenindedir.
   - Birimler küçük harftir: px, ms, sn, fps, bpm.
   - Etiket olarak kısaltma yazılmaz.
   - Tuşlar sembolle gösterilir (⌘, ⌥, ↵); harfli kısayol etikette gösterilmez, yalnızca menüde ve ipucunda görünür.
   - Logo ve ürün adı da küçük harftir.
4. **Tek yaprak.** Çerçeve, kenar çubuğu, özellik paneli ve zaman çizelgesi aynı tonda tek bir düzlemdir. Yalnızca tuval ince çerçeveli bir yaprak olarak öne çıkar. Gölge yalnızca yüzen öğelerdedir.
5. **Değerler kutusuz.** Etiket solda, değer sağda düz metin. Kutu yalnızca üstüne gelince ya da düzenlerken görünür.
6. **Araçlar yüzer.** Tuvalin altında tek bir hap; kenarlarda araç çubuğu yok.
7. **Yönetmen ilgili karede.** Öneri, zaman çizelgesinde ilgili karede bir işaret ve kart olarak gelir. Ayrı ve sürekli açık bir sohbet paneli yoktur; sohbet komut paletinden açılır.
8. **Kanıt görünür.** Her düzenlemeden sonra kaç karenin değiştiği ve kalanların hash'inin eşit olduğu gösterilir (FELSEFE ilke 7).
9. **Her sayı gerçek.** Zaman kodu, kare sayısı, vuruş ve kredi veriyle tutarlıdır; maketlerde de (`GRS-16`).
10. **Klavye öncelikli.** Her eylem komut paletinden (⌘K) ve bir kısayoldan erişilir. Odak her zaman görünür.
11. **Az ama doğru.** Bir öğe yerini hak etmiyorsa çıkar (FELSEFE ilke 4).

---

## 3. Arayüz hareket dili (A6.2)

Arayüz hareketi filmlerin hareket token'larıyla aynı modeli kullanır: Apple'ın algısal süre (T) ve zıplama (b) modeli ([`mimari.md`](mimari.md) §3.2). Çerçevenin varsayılan yayı ve easing'i kullanılmaz. CSS geçişi yazılacaksa yalnızca aşağıdaki eğrilerle yazılır.

### 3.1 Token'lar

| Token | Değer | Ne zaman |
|---|---|---|
| `motion.instant` | yok | Üstüne gelme, seçim, odak. Arayüz gecikmeden cevap verir. |
| `motion.quick` | yay, T 0,25 sn, b 0 | Açılır pencere, komut paleti, panel açılışı. Ölçek `scale-from` (0,98) değerinden 1'e. |
| `motion.exit` | yay, T 0,15 sn, b 0 | Kapanış. Çıkış hiçbir zaman girişten yavaş değildir. |
| `motion.move` | yay, T 0,5 sn, b 0,15 (`@spring.snappy`) | Tuvalde ya da zaman çizelgesinde yer değiştiren nesne. |
| `motion.drag` | yay, T 0,15 sn, b 0,14 (`@spring.interactive`) | Sürükleme ve ileri-geri sarma sırasında imleci izleme. |
| `motion.think` | bezier (0, 0,25, 0, 0,95), 700 ms (`@ease.glide`) | Yönetmenin düşünme çizgisi. |
| `motion.glow` | 1200 ms bekleme | Değişen karelerin parlayıp kanıta dönmesinden önceki süre. |
| `motion.fade` | bezier (0,42, 0, 0,58, 1), 150 ms | Azaltılmış hareket: yalnızca solma. İpuçları da bununla açılır. |

`atelier-tokens` testleri sınırları denetler: arayüz yayları 100–500 ms bandında, zıplama ≤ 0,15, çıkış ≤ giriş, solma ≤ 150 ms ve doğrusal değil.

### 3.2 Kurallar

- **Neden yazılamayan hareket yok** (`HRK-20`). Panel açılır çünkü kullanıcı istedi; nesne kayar çünkü değişti.
- **Bekleme yok.** Açılış 250 ms'yi geçmez. Seçim ve üstüne gelme anlık olduğu için arayüz hiçbir zaman geride kalmaz.
- **Kademe içerikten.** Birden çok öğe sırayla gelecekse gecikme içerikten türetilir (uzaklık, önem); sabit ofset yok (`HRK-03`).
- **Azaltılmış hareket:** Konum, ölçek ve dönüş yoktur. Yalnızca `motion.fade` ile solma kalır; `scale-from` 1 olur.

### 3.3 İmza anı: yönetmen önerisi

Ürünün tek parlak anı. Bir öneri uygulanınca:

1. Öneri kartı `motion.exit` ile kapanır.
2. Zaman çizelgesinin üst kenarında, Kutup gradyanında ince bir çizgi `motion.think` ile soldan sağa geçer: yönetmen çalışıyor.
3. Değişen nesne `motion.move` ile yeni yerine kayar.
4. Değişen kare aralığı cetvelde Kutup gradyanıyla belirir ve `motion.glow` süresince parlar.
5. Parlama nötr bir banda döner. Durum çubuğu kanıtı yazar: "19 kare değişti · kalan 221 kare aynı, hash eşit · Geri al".

Aurora yalnızca 2. ve 4. adımda yanar; sonra söner. Böylece renk "yapay zekâ şu an burada çalıştı" demek olur.

---

## 4. Tipografi (A6.1)

Karar ve lisans: [ADR 0024](adr/0024-arayuz-yazisi-sistem-fontu.md).

- **Arayüz yazısı macOS'in sistem fontudur:**
  - SF Pro: `system-ui`, NSFont ve CoreText.
  - SF Mono: `ui-monospace`.
  - İkisi de işletim sistemi üzerinden kullanılır; font dosyası depoya ve uygulama paketine girmez.
  - Filmlerde, render çıktısında ve logoda kullanılmaz (`TYP-10`).
- **Diğer platformlar:** Windows ve web geldiğinde aynı token sistemin kendi fontunu kullanır. CSS yığını `-apple-system, BlinkMacSystemFont, system-ui, sans-serif`.
- **Yerli yüzeyler:** Motorun çizdiği tuval ve zaman çizelgesi, arayüz yazısını CoreText'in sistem fontuyla çizer (A7).
- **Rakamlar her yerde tablo rakamıdır** (`tabular-nums`). Zaman kodu ve değerler SF Mono'dadır.
- **Türkçe sayı biçimi:** 1.240 kredi, 0,50 sn, %62, 00:03:06.

| Token | Yazı | Boyut / satır | Ağırlık | Harf aralığı | Kullanım |
|---|---|---|---|---|---|
| `caption` | SF Pro | 11 / 14 | 400 | +0,06 px | Cetvel etiketleri, tuşlar |
| `small` | SF Pro | 12 / 16 | 400 | 0 | Üst veri, birimler, durum çubuğu |
| `body` | SF Pro | 13 / 16 | 400 | −0,08 px | Varsayılan arayüz metni |
| `body-strong` | SF Pro | 13 / 16 | 600 | −0,08 px | Bölüm başlıkları, vurgu |
| `title` | SF Pro | 15 / 20 | 600 | −0,23 px | Panel ve pencere başlıkları |
| `display` | SF Pro | 22 / 28 | 600 | +0,35 px | Ana ekran ve boş durum başlıkları |
| `value` | SF Mono | 12 / 16 | 400 | 0 | Özellik paneli değerleri |
| `timecode` | SF Mono | 13 / 16 | 500 | 0 | Zaman kodu, oynatma kafası etiketi |

Harf aralıkları Apple'ın boyuta göre izleme tablosundan gelir. 20 pikselin üstünde SF Pro Display'e geçildiği için aralık artıya döner.

---

## 5. Renk (A6.3)

### 5.1 Nötr çerçeve

Çerçevenin bütün renkleri akromatiktir (kroma 0). Bunu `chrome_is_neutral` testi denetler. Saydam tonlar beyaz (koyu tema) ya da siyah (açık tema) üstünden kurulur, böylece her yüzeyde aynı göreli farkı verir.

| Token | Koyu | Açık | Kullanım |
|---|---|---|---|
| `frame` | L 0,175 | L 0,968 | Pencere, kenar çubuğu, özellik paneli, zaman çizelgesi |
| `raised` | L 0,215 | L 1,0 | Açılır pencere, komut paleti, araç hapı |
| `text` | L 0,96 | L 0,18 | Birincil metin ve simgeler |
| `text-secondary` | L 0,74 | L 0,42 | Etiketler |
| `text-tertiary` | L 0,62 | L 0,50 | İpuçları, birimler |
| `hover` / `selected` / `fill` | beyaz %4,5 / %8,5 / %6 | siyah %4 / %7 / %4,5 | Üstüne gelme, seçili satır, düzenlenen değer |
| `line` / `edge` | beyaz %8,5 / %10 | siyah %8 / %10 | Saç çizgileri, ikincil düğme kenarı |
| `primary` / `on-primary` | L 0,96 / 0,16 | L 0,18 / 0,98 | Yüzey başına tek birincil düğme |
| `ring` | beyaz %55 | siyah %60 | Odak halkası, seçili klip kenarı |

**Kontrast** her token'da ölçülür: `text_meets_aa_on_frame_and_raised` ve `markers_and_rings_meet_non_text_aa` testleri.

- Metin her zeminde 4,5:1'i geçmelidir.
- İşaretler ve halkalar 3:1'i geçmelidir.
- İlk ölçümde koyu temada üçüncül metin, açılır pencere zemininde 4,44:1 çıktı. Token L 0,60'tan 0,62'ye çekildi.

**Tuval zeminleri** temadan bağımsızdır:

| Zemin | Değer |
|---|---|
| Dama | `#EBEBEB` / `#CDCDCD` |
| Siyah | `#000000` |
| Beyaz | `#FFFFFF` |
| %18 gri | `#767676` (doğrusal 0,18; testle denetlenir) |

### 5.2 Dört anlam katmanı

| Katman | Token'lar | Nerede | Gerekçe |
|---|---|---|---|
| **Yapay zekâ** | `ai-start`, `ai-end` (Kutup) | Yönetmen işareti, öneri kartının köşe ışığı, düşünme çizgisi, değişiklik bandı | Aurora yalnızca yönetmen çalışırken yanar; sonra söner. |
| **Durum** | `ok`, `warn`, `error` | Kanıt onayı, linter uyarısı (ör. "logo vuruştan 133 ms önce giriyor"), kalite kapısı hatası | Bir şey geçti, dikkat istiyor ya da durdu. |
| **Kişiler** | `person-1` … `person-6` | Avatarlar, imleçler, zamana bağlı yorum işaretleri | Kimin ne dediği bir bakışta okunur. |
| **Roller** | `role-text`, `role-shape`, `role-media`, `role-audio` | Zaman çizelgesindeki kliplerin dolgusu, ses dalga formu | Taramayı kolaylaştırır. Kroma ≤ 0,05; bunu `role_tints_stay_quiet` testi denetler. |

**Kurallar:**

- **Tuvale renk değmez.** Renkli her şey zaman çizelgesinde ya da panellerdedir. Tuvalin kenarı nötrdür; eşzamanlı kontrast filmi bozmaz.
- **Seçim renksizdir.** Tuvaldeki seçim çift çizgidir: beyaz çizgi ve ince koyu dış çizgi. Her film renginin üstünde görünür. Seçili klip `ring` ile çizilir.
- **Renk tek başına bilgi taşımaz.** Her renkli işaretin bir biçimi (sparkle, üçgen, harf) ve bir ipucu metni vardır.
- **Küçük işaretler, büyük alanlar değil.** Durum ve kişi renkleri 16 piksellik işaretlerdedir. Büyük renkli yüzey yalnızca filmdir.

### 5.3 Renk ürünün neresinde yaşar

| Yer | Renk | Gerekçe |
|---|---|---|
| Editör | En az | Film tek renkli şeydir. Aurora yalnızca yönetmen anında; durum ve kişi küçük işaretlerde. |
| Ana ekran | Orta | Projeler kendi film kareleriyle görünür. "Yeni film" girişi uygulama simgesinin köşe ışığını taşır. |
| Marka merkezi | Müşterinin paleti | Burada renk bizim değil, markanındır. Arayüz geri çekilir. |
| İnceleme | Kişiler | Zamana bağlı yorumlar yazanın renginde. |
| Dışa aktarım | İlerleme | Render ilerlemesi aurora çizgisiyle, kalite kapısı `ok` onayıyla biter. |

---

## 6. Boşluk, yarıçap ve boyut (A6.3)

| Boşluk | px | | Yarıçap | px | Kullanım |
|---|---|---|---|---|---|
| `2xs` | 2 | | `xs` | 4 | Tuşlar, küçük resimler |
| `xs` | 4 | | `s` | 6 | Değerler, kesimli denetim öğeleri, klipler |
| `s` | 8 | | `m` | 8 | Düğmeler, satırlar |
| `m` | 12 | | `l` | 10 | Tuval yaprağı |
| `l` | 16 | | `xl` | 12 | Açılır pencere, araç hapı |
| `xl` | 24 | | `2xl` | 14 | Komut paleti |
| `2xl` | 32 | | `full` | 999 | Avatar, anahtar, işaret |

**Sabit boyutlar:**

- Başlık çubuğu 44 px, satır ve denetim 28 px, zaman çizelgesi izi 28 px, durum çubuğu 30 px.
- Sahneler kenar çubuğu 232 px. Zaman çizelgesinin isim sütunu da 232 px; ikisi alt alta hizalanır.
- Özellik paneli 268 px, zaman çizelgesi 224 px.
- Simge kutusu 16 px, çizgi kalınlığı 1,5 px.

---

## 7. Gölge ve yükselti (A6.3)

- **Yükselti iki kademedir:** düzlem (`frame`) ve yüzen (`raised`). Ara katman yoktur.
- **Yüzen öğeler** (açılır pencere, komut paleti, araç hapı) tek bir gölge kullanır, `shadow.popover`: 0,5 piksellik bir halka ve tek bir yumuşak düşüş (koyu: 16 px aşağı, 48 px bulanık, siyah %55; açık: siyah %16).
- **Kesimli denetimin seçili öğesi** `shadow.control` kullanır.
- Gerekçesiz cam, parlama ya da renkli gölge yoktur (`GRS-04`). macOS kenar çubuğunun yerli malzemesi bir istisna adayıdır; kararı A7'dedir.

---

## 8. Erişilebilirlik

- **Kontrast:** Metin 4,5:1, işaret ve halka 3:1. Token testleriyle her iki temada ölçülür.
- **Klavye:** Her eylem klavyeyle yapılabilir. Komut paleti ⌘K, kapatma esc, gezinme ↑↓, seçme ↵. Odak halkası her zaman görünür (`ring`). Bileşenler React Aria Components üzerine kurulur (A6.4).
- **Azaltılmış hareket:** §3.2.
- **Renk körlüğü:** Renk tek başına bilgi taşımaz (§5.2).

---

## 9. Editörün düzeni

| Alan | İçerik |
|---|---|
| Başlık çubuğu | Pencere düğmeleri, kenar çubuğu, geri al; ortada proje adı ve sürüm; sağda ara (⌘K), ortak çalışanlar, paylaş ve dışa aktar |
| Sahneler | Yönetmenin hikâye sözleşmesinden kurduğu sahneler, küçük resimleriyle. Seçili sahnenin katmanları zaman çizelgesindedir. |
| Tuval yaprağı | Film karesi, çift çizgili seçim, boyut etiketi. Altta yüzen araç hapı: seç, el, metin, şekil, kalem, yakınlaştırma, tuval zemini. |
| Özellikler | Seçili katmanın adı; tasarım ve hareket sekmeleri. Dönüşüm, giriş yayı ve eğrisi, zamanlama (sar, doldur, sabit), vuruşa yapıştırma. |
| Zaman çizelgesi | Oynatma, zaman kodu, vuruş ızgarası, yakınlaştırma. Cetvelde yönetmen, durum ve yorum işaretleri. İzlerde rol tonlu klipler, anahtar kareler ve seçili klipte giriş eğrisi. Oynatma kafasının üstünde zaman. |
| Durum çubuğu | Kanıt (değişen ve aynı kalan kareler, hash), kalite kapısı, kredi, kayıt durumu |
| Komut paleti | Ortada; öneriler ve gezinme; altta ↑↓ gez · ↵ seç · esc kapat |

**P1'in dördüncü kuralı** ([ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md)): Tuvalin ve zaman çizelgesinin üstüne yalnızca yerli öğe çıkar. Bu yüzden şu öğeler HTML değil, yerli ya da motorun çizdiği öğelerdir:

- tuval üstündeki araç hapı
- zaman çizelgesindeki öneri kartı ve ipuçları
- tuvalin üstüne açılan komut paleti

Örnekler: `NSPopover`, alt pencere ya da motor çizimi. Görsel dilleri aynı token'lardan gelir (`atelier-tokens`); bu, A6.4 ve A7'nin işidir.

---

## 10. Token'lar: tek kaynak ve üretim

Karar: [ADR 0026](adr/0026-tasarim-tokenlari-tek-kaynak.md).

- **Kaynak:** [`packages/tokens/tokens.json`](../packages/tokens/tokens.json). Her token'ın bir `doc` alanı vardır; bu açıklama üretilen koda yorum olarak geçer.
- **Üretici:** `packages/tokens/scripts/generate.mjs`. Bağımlılıksızdır ve şu dosyaları yazar:
  - `packages/tokens/src/index.ts`: paneller için TypeScript sabitleri.
  - `packages/tokens/tokens.css`: CSS değişkenleri. Açık değerler `:root`'ta, koyu değerler `prefers-color-scheme` ve `[data-theme]` altında.
  - `crates/atelier-tokens/src/lib.rs`: motorun çizdiği yüzeyler için Rust sabitleri. Değer tipleri elle yazılmış `model.rs`'tedir.
- **Kurallar:** `crates/atelier-tokens/tests/rules.rs` (kontrast, nötr çerçeve, rol tonları, %18 gri, hareket bantları, tip ölçeği).
- **Tazelik:** `scripts/check.sh tokens` yeniden üretir, biçimler ve karşılaştırır; CI'da ayrı bir iştir. Üretilen dosyalar elle düzenlenmez.

---

## 11. Prototip ve araştırma

- **Prototip:** [`prototipler/editor.html`](prototipler/editor.html) ve [`prototipler/logo.html`](prototipler/logo.html). Tarayıcıda açılan tek dosyalık sayfalar; renk katmanları, yönetmen anı ve komut paleti orada oynatılabilir. Bu belge onların yazılı karşılığıdır; çelişirlerse belge ve token'lar doğrudur. Kurucunun claude.ai'daki özel kopyaları aynı içeriği taşır.
- **Mobbin araştırması** (2026-10-24):
  - [Linear](https://mobbin.com/screens/980af8d9-c125-4164-90ed-727692cd6946): tek yaprak, cümle düzeni.
  - [Jitter](https://mobbin.com/screens/95e6a52a-46b7-4486-8afd-bee3bbce5e89): kutusuz değerler, oynatma kafasında zaman.
  - [Framer](https://mobbin.com/screens/b9342420-e6c8-4183-8194-c56791fc13f8) ve [Figma](https://mobbin.com/screens/b62f7a88-50de-4ef0-bd2f-a238d83dd36a): yüzen araç hapı.
  - [Rive](https://mobbin.com/screens/a21ef588-6033-4665-b4dc-c734fdac0220): hareket aracında özellik paneli.
  - [Luma](https://mobbin.com/screens/323d6217-d80a-4b4f-825e-32768ac6ee9e): yapay zekâ çalışırken köşeden doğan ışık.
  - [Frame.io](https://mobbin.com/screens/a5570f8f-da0c-4aac-b387-86edb3c7cbc6): kişi renginde zamana bağlı yorum.
  - [VEED](https://mobbin.com/screens/07fba964-8b9e-4133-9af6-55ca7c3fd4d4): kaçınılan örnek; doygun klip renkleri ürünü tüketici aracı gibi gösteriyor.
