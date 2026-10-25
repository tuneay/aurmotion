# Tasarım Sistemi (v1.2)

> aurmotion masaüstü uygulamasının kendi arayüzü: logo, ilkeler, arayüz hareket dili, tipografi, renk, boşluk, yarıçap, gölge ve ekran düzeni.
> Video font kütüphanesi ve filmlerin görsel dili bu belgenin konusu değildir; onlar [`tipografi-stratejisi.md`](tipografi-stratejisi.md) ve [`mimari.md`](mimari.md) §3.2'dedir.
> Kararlar: ADR [0023](adr/0023-logo-anahtar.md) (logo), [0024](adr/0024-arayuz-yazisi-sistem-fontu.md) (arayüz yazısı), [0025](adr/0025-arayuz-gorsel-dili.md) (görsel dil ve hareket), [0026](adr/0026-tasarim-tokenlari-tek-kaynak.md) (token'lar), [0042](adr/0042-bilesen-kutuphanesi-packages-ui.md) (bileşen kütüphanesi), [0043](adr/0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md) (tuval üstü öğeler).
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
- **Bileşenler:** `packages/ui`, React Aria üzerine kendi görsel dilimiz (§11). Tuvalin ve zaman çizelgesinin üstündekileri motor ya da alt pencere çizer (§12).
- **Ekranlar:** Yedi ana ekran boş, dolu ve hata durumlarıyla ve beş his prototipi gerçek kodla galerinin ikinci sayfasında (§14). Panel gecikmesi ölçüldü: en kötü 72 ms, bütçe 100 ms.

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
- **Dış hatlar (A6.4):** [`kelime-isareti.svg`](marka/kelime-isareti.svg), [`kilit-yatay.svg`](marka/kilit-yatay.svg) ve siyah zeminli [`kilit-yatay-ters.svg`](marka/kilit-yatay-ters.svg). Üretici [`marka/_tools/kelime_isareti.py`](marka/_tools/kelime_isareti.py): fontun kendi aralık tablosu, −0,035 em ve elle ayar. Font SHA-256'sı manifestle denetlenir; aynı font aynı SVG'yi verir.
- **Elle aralık** (font biriminde, 1000/em; çiftler göze göre):

| Çift | Ayar | Neden |
|---|---|---|
| r → m | −18 | r'nin kolunun altı açık; m'nin gövdesi boşlukta kalıyordu |
| o → t | −6 | Yuvarlak o, t'nin çizgisinin yanında gevşek duruyordu |
| t → i | +10 | t'nin çizgisi i'ye uzanıyor; çift sıkışıyordu |
| diğerleri | 0 | Fontun aralığı yeterli |

![Yatay kilit düzeni](marka/kilit-yatay.svg)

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
| `motion.hint` | 500 ms bekleme | İpucu açılmadan önce. Bir ipucu açıkken sonraki hemen açılır; klavye odağında bekleme yok. |
| `motion.fade` | bezier (0,42, 0, 0,58, 1), 150 ms | Azaltılmış hareket: yalnızca solma. İpuçları da bununla açılır. |

`atelier-tokens` testleri sınırları denetler: arayüz yayları 100–500 ms bandında, zıplama ≤ 0,15, çıkış ≤ giriş, solma ≤ 150 ms ve doğrusal değil.

**CSS'te yay:** Üretici her yayı iki değişkene yazar: `--motion-<ad>-easing`, yayın kendisinden örneklenmiş bir `linear()`; `--motion-<ad>-duration`, yayın hedefin %0,1'i içinde kaldığı ilk an. Algısal süre T'dir: hareket T anında %98,6 tamamdır, kalan kuyruk gözle seçilmez. Ölçülen durulma süreleri: `quick` 368 ms, `exit` 221 ms, `move` 697 ms, `drag` 210 ms. Formül `packages/tokens/src/spring.ts`'tedir, `atelier-solver`'ın yayıyla aynıdır ve aynı altın değerlerle test edilir ([0042](adr/0042-bilesen-kutuphanesi-packages-ui.md)).

### 3.2 Kurallar

- **Neden yazılamayan hareket yok** (`HRK-20`). Panel açılır çünkü kullanıcı istedi; nesne kayar çünkü değişti.
- **Bekleme yok.** Açılış algısal olarak 250 ms'yi geçmez (`motion.quick`'in T'si). Seçim ve üstüne gelme anlık olduğu için arayüz hiçbir zaman geride kalmaz.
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
| `label` | SF Pro | 13 / 16 | 500 | −0,08 px | Düğme, kesim ve sahne adları |
| `title` | SF Pro | 15 / 20 | 600 | −0,23 px | Panel ve pencere başlıkları |
| `query` | SF Pro | 15 / 20 | 400 | −0,23 px | Komut paletinin sorgusu |
| `display` | SF Pro | 22 / 28 | 600 | +0,35 px | Ana ekran ve boş durum başlıkları |
| `value` | SF Mono | 12 / 16 | 400 | 0 | Özellik paneli değerleri |
| `timecode` | SF Mono | 13 / 16 | 500 | 0 | Zaman kodu |
| `playhead` | SF Mono | 11 / 14 | 500 | 0 | Oynatma kafası etiketi, tuvaldeki boyut etiketi |
| `initials` | SF Pro | 11 / 14 | 600 | +0,06 px | Avatar ve yorum işaretindeki baş harf |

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
| `scrim` | siyah %18 | siyah %18 | Komut paletinin arkası |
| `on-person` | L 0,14 | L 0,14 | Kişi renginin üstündeki baş harf |
| `selection-line` / `selection-halo` | beyaz / siyah %55 | aynı | Tuvaldeki seçim çizgisi ve dış çizgisi, tutamaklar |
| `selection-text` | L 0,14 | L 0,14 | Tuvaldeki boyut etiketinin yazısı |

**Kontrast** her token'da ölçülür: `text_meets_aa_on_frame_and_raised` ve `markers_and_rings_meet_non_text_aa` testleri.

- Metin her zeminde 4,5:1'i geçmelidir.
- İşaretler ve halkalar 3:1'i geçmelidir.
- İlk ölçümde koyu temada üçüncül metin, açılır pencere zemininde 4,44:1 çıktı. Token L 0,60'tan 0,62'ye çekildi.
- Baş harfler her kişi renginde 4,5:1'i geçer (`initials_meet_aa_on_every_person_color`). İlk ölçümde açık temada `person-2` üstünde L 0,18 yazı 4,43:1 çıktı; `on-person` L 0,14 oldu.
- Tuvaldeki seçim, filmin rengi ne olursa olsun 3:1'i geçer: beyaz çizgi ya da koyu dış çizgiden biri öne çıkar. Test sRGB küpünü kanal başına 15'er adımla tarar (`canvas_selection_shows_on_any_film_color`); en kötü değer 3,21:1. Boyut etiketinin yazısı 4,5:1'i geçer.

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
- Odak halkası 2 px, denetimden 2 px uzakta (WCAG 2.4.13; `focus_ring_is_thick_enough`).
- İşaretçi hedefleri en az 24 px'tir (WCAG 2.5.8; `targets_meet_minimum_size`). Anahtar kare ve işaret gözle 8 ve 16 px'tir ama izin ve cetvelin tam yüksekliğinde yakalanır.
- Bileşen ve yerli öğe ölçüleri (A6.4): araç düğmesi 32, düğme topu 14, anahtar 30 × 18, avatar 22, sahne küçük resmi 64, zaman çizelgesi denetim çubuğu 36, cetvel 24, işaret 16, anahtar kare 8, tutamak 8, öneri kartı 300, komut paleti 560 (sorgu 52, öğe 36, liste en çok 360, üstten 110), ipucu en çok 240, açılır pencere en az 180, kaydırıcı 120, değer en az 88 (çiftte 76), düşünme çizgisi 1,5, dalga formu çubuğu 1,5.

---

## 7. Gölge ve yükselti (A6.3)

- **Yükselti iki kademedir:** düzlem (`frame`) ve yüzen (`raised`). Ara katman yoktur.
- **Yüzen öğeler** (açılır pencere, komut paleti, araç hapı) tek bir gölge kullanır, `shadow.popover`: 0,5 piksellik bir halka ve tek bir yumuşak düşüş (koyu: 16 px aşağı, 48 px bulanık, siyah %55; açık: siyah %16).
- **Kesimli denetimin seçili öğesi** `shadow.control` kullanır.
- **Düğme topları** (kaydırıcı, anahtar) `shadow.knob` kullanır: 0,5 piksellik halka ve 1 px'lik kısa bir düşüş.
- **Opaklık token'ları:** devre dışı denetim 0,4; birincil düğmenin üstüne gelme 0,9; değişiklik bandının parlaması 0,38; öneri kartının köşe ışığı köşede 0,2, sönerken 0,08.
- Gerekçesiz cam, parlama ya da renkli gölge yoktur (`GRS-04`). macOS kenar çubuğunun yerli malzemesi bir istisna adayıdır; kararı A7'dedir.

---

## 8. Erişilebilirlik

- **Kontrast:** Metin 4,5:1, işaret ve halka 3:1. Token testleriyle her iki temada ölçülür.
- **Klavye:** Her eylem klavyeyle yapılabilir. Komut paleti ⌘K, kapatma esc, gezinme ↑↓, seçme ↵. Odak halkası her zaman görünür (`ring`). Bileşenler React Aria Components üzerine kurulur (A6.4).
  - Tuval ve zaman çizelgesi Tab sırasında bir duraktır (sahnelerden sonra, özelliklerden önce); oradayken yüzey kendi halkasını çizer, Tab ve ⇧Tab panele döner, esc her yerden tuvale döner (A7.1, [ADR 0072](adr/0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md)).
  - Taşıma tuşları (←, →, Home, End) bir metin alanı ya da onları kendisi kullanan bir denetim (kaydırıcı, bölümlü denetim, menü) odakta değilse her yerde oynatmanındır; ␣ odaktaki düğmeyi basar, odak yoksa oynatır.
- **Azaltılmış hareket:** §3.2.
- **Renk körlüğü:** Renk tek başına bilgi taşımaz (§5.2). Durum işaretleri şekliyle de ayrılır ve ekran okuyucuya adıyla gider: doğrulandı ✓, uyarı üçgen, hata daire (`StatusItem`, A7.2).
- **Yüksek kontrast:** Her temanın token setinde açıkça seçilmiş bir "daha fazla kontrast" hâli; metin 7:1 (WCAG 2.2 SC 1.4.6), işaret ve halka 4,5:1 (ev kuralı). Panel `prefers-contrast: more`'u, yüzey sistemin artırılmış kontrast ayarını izler ([ADR 0091](adr/0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §4; uygulaması yol haritasında 7.5).
- **Arayüz ölçeği:** Tek bir uygulama tercihi; basamakları token, üst sınırı %200 (WCAG 2.2 SC 1.4.4). Panel ve yüzeyin metni ve yerleşimi aynı katsayıyla büyür (aynı kayıt, 7.5).

---

## 9. Editörün düzeni

| Alan | İçerik |
|---|---|
| Başlık çubuğu | Pencere düğmeleri, kenar çubuğu, geri al; ortada proje adı ve sürüm; sağda ara (⌘K), ortak çalışanlar, paylaş ve dışa aktar |
| Sahneler | Yönetmenin hikâye sözleşmesinden kurduğu sahneler, küçük resimleriyle. Seçili sahnenin katmanları zaman çizelgesindedir. |
| Tuval yaprağı | Film karesi, çift çizgili seçim, boyut etiketi. Altta yüzen araç hapı: seç, el, metin, şekil, kalem, yakınlaştırma, tuval zemini. |
| Özellikler | Seçili katmanın adı; tasarım ve hareket sekmeleri. Dönüşüm, giriş yayı ve eğrisi, zamanlama (sar, doldur, sabit), vuruşa yapıştırma. |
| Zaman çizelgesi | Oynatma, zaman kodu, vuruş ızgarası, yakınlaştırma. Cetvelde yönetmen, durum ve yorum işaretleri. İzlerde rol tonlu klipler, anahtar kareler ve seçili klipte giriş eğrisi. Oynatma kafasının üstünde zaman. |
| Durum çubuğu | Kanıt (değişen ve aynı kalan kareler, hash), kalite kapısı, kredi, kayıt durumu ("pakette · kayıt N" ya da kaydedilmemiş düzenleme sayısı ve "Paket olarak kaydet", A7.2) |
| Komut paleti | Ortada; öneriler ve gezinme; altta ↑↓ gez · ↵ seç · esc kapat |

**Küçük pencerede paneller kullanıcının elindedir** ([ADR 0091](adr/0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §3): kenar çubuğu (⌃⌘S) ve özellikler (⌥⌘I) Görünüm menüsünden, başlık çubuğundaki düğmeden ve kısayolla gizlenir; gizlenen panelin yeri tuvale geçer, durum pencereyle hatırlanır. Pencere bir paneli kendiliğinden kapatmaz: yerleşim kullanıcının elinin altında değişmez. Tek istisna kullanıcının eylemidir: gizli özelliklerdeyken metin aracıyla basmak, sözcükleri soran paneli geri açar (A7.3). En küçük pencere 720 × 480.

**Kenar çubuğu iki sekmedir** (A7.3, [ADR 0094](adr/0094-surum-agaci-once-sonra-ve-hash-raporu.md)): sahneler ve paketin sürümleri. Sürümler: şimdiki duruma ad, adlı sürümler yeniden eskiye (günlükteki kaydı ve durum hash'i); birini seçmek onu yaprakta şimdiki durumun yanına koyar, "Bu sürüme dön" tek kayıttır. Hash raporu da buradan ve Dosya menüsünden.

**P1'in dördüncü kuralı** ([ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md)): Tuvalin ve zaman çizelgesinin üstüne yalnızca yerli öğe çıkar. Bu yüzden şu öğeler HTML değil, yerli ya da motorun çizdiği öğelerdir:

- tuval üstündeki araç hapı
- zaman çizelgesindeki öneri kartı ve ipuçları
- tuvalin üstüne açılan komut paleti

Hangisinin motorla, hangisinin alt pencereyle çizileceği ve görsel dilleri §12'dedir ([0043](adr/0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md)).

---

## 10. Token'lar: tek kaynak ve üretim

Karar: [ADR 0026](adr/0026-tasarim-tokenlari-tek-kaynak.md).

- **Kaynak:** [`packages/tokens/tokens.json`](../packages/tokens/tokens.json). Her token'ın bir `doc` alanı vardır; bu açıklama üretilen koda yorum olarak geçer.
- **Üretici:** `packages/tokens/scripts/generate.mjs`. Bağımlılıksızdır ve şu dosyaları yazar:
  - `packages/tokens/src/index.ts`: paneller için TypeScript sabitleri.
  - `packages/tokens/tokens.css`: CSS değişkenleri. Açık değerler `:root`'ta, koyu değerler `prefers-color-scheme` ve `[data-theme]` altında.
  - `crates/atelier-tokens/src/lib.rs`: motorun çizdiği yüzeyler için Rust sabitleri. Değer tipleri elle yazılmış `model.rs`'tedir.
- **Kurallar:** `crates/atelier-tokens/tests/rules.rs` (kontrast, baş harf ve boyut etiketi kontrastı, tuval seçiminin her film renginde görünmesi, nötr çerçeve, rol tonları, %18 gri, hareket bantları, tip ölçeği, hedef boyutu, odak halkası).
- **Yay:** `packages/tokens/src/spring.ts` elle yazılmıştır; üretici onu yay token'larını CSS `linear()`'a çevirmek için, paneller sürüklemede imleci izlemek için kullanır.
- **Tazelik:** `scripts/check.sh tokens` yeniden üretir, biçimler ve karşılaştırır; CI'da ayrı bir iştir. Üretilen dosyalar elle düzenlenmez.

---

## 11. Bileşenler (A6.4)

Karar: [ADR 0042](adr/0042-bilesen-kutuphanesi-packages-ui.md). Kod: [`packages/ui`](../packages/ui/). Galeri (tasarım dosyası): `pnpm --filter @atelier/ui gallery`.

- **Kurgu:** Davranış React Aria Components'tan, görünüş `src/ui.css`'ten. CSS yalnızca token değişkenleri kullanır; ham uzunluk, süre, easing ya da renk yazılmaz (`test/rules.test.ts`).
- **Durumlar:** Üstüne gelme `hover`, seçim `selected`, düzenlenen değer `fill`. Hepsi anlıktır.
- **Odak:** Klavyeyle gelen odakta 2 px `ring`, 2 px uzakta. Fareyle tıklamada halka çıkmaz.
- **Hareket:** Açılış `motion.quick` ile `scale-from`'dan, kapanış `motion.exit` ile. İpucu `motion.hint` bekler ve `motion.fade` ile açılır. Azaltılmış harekette yalnızca solma kalır; sistem ayarı ya da kökteki `data-motion="reduced"` belirler.
- **Dil:** Bütün metinler cümle düzeninde, Türkçe sayı biçiminde (`tr-TR`). Değer alanları basamak gruplamaz: 1284, 1.284 değil.

| Bileşen | Görünüş | Klavye |
|---|---|---|
| `Button` | 28 px, `radius.m`, `label` yazısı. Birincil `primary`, ikincil `edge` kenarlı, hayalet `text-secondary` | Tab, ↵, boşluk |
| `IconButton` | 28 px kare, hayalet; adı ve kısayolu ipucunda | Tab, ↵; odakta ipucu |
| `SegmentedControl` | `fill` iz, seçili kesim `raised` ve `shadow.control` | ←→ gez, boşluk seç |
| `Toggle` | Etiket solda; 30 × 18 iz, 14 px top. Açıkken iz `text`, top `frame`; top `motion.move` ile kayar | Boşluk |
| `Slider` | Etiket, 120 px iz (4 px, `fill`), dolgu `text-secondary`, 14 px top, değer `value` yazısında | ←→, Home, End |
| `ValueField` | Kutusuz değer: etiket solda, değer sağda. Kutu üstüne gelince `fill`, düzenlerken `fill` ve `ring`. Etiketi sürükleyince değer imleci `motion.drag` ile izler; 2 px bir adım, ⇧ ile on adım; her kare tam bir adım | ↑↓ adım, ↵ onay, esc |
| `Menu`, `Popover` | `raised`, `radius.xl`, `shadow.popover`; öğe 28 px, odakta `selected`; seçimde onay, alt menüde ok; harfli kısayol yalnızca burada | ↑↓, ↵, → alt menü, esc |
| `Tip` | `raised`, `radius.m`, `small` yazısı, en çok 240 px | Odakta hemen açılır |
| `Kbd` | Sembolle tuş: ⌘ ⌥ ⇧ ↵; `caption` yazısı, `edge` kenar. Ekran okuyucu adıyla okur ("komut k") | |
| `List`, `SceneRow`, `LayerRow` | Satır 28 px, `radius.m`. Sahne: 64 px küçük resim, ad (`label`), süre (`small`, `text-tertiary`). Katman: rol ikonu, ad | ↑↓ seçimi taşır |
| `Avatar`, `AvatarGroup` | 22 px, kişi rengi, baş harf `on-person`. Grupta `frame` halkayla üst üste | |
| `Marker` | 16 px; yönetmen sparkle'ı (çalışırken Kutup gradyanı), uyarı üçgeni `warn`, yorum yazarın renginde baş harf. Hedef 24 px; ne olduğunu ipucu söyler | Tab; odakta ipucu |
| `CommandPalette` | 560 px, `radius.2xl`, `raised`, `scrim` önünde, üstten 110 px. Sorgu 52 px `query` yazısı; öğe 36 px; grup başlığı `small`; altta ↑↓ gez · ↵ seç · esc kapat | ⌘K aç, yaz ve süz, ↑↓, ↵, esc |
| `StatusBar`, `Proof`, `StatusItem` | 30 px, `small`, `text-tertiary`. Kanıt: "21 kare değişti · kalan 219 kare aynı, hash eşit · Geri al", onay `ok`. Kapsam dışında bir karenin hash'i değişirse `error` ve sözle söylenir | Geri al bir düğme |
| `TextField`, `TextArea` (A6.5) | Etiket üstte `text-secondary`; `fill` kuyu, `radius.m`, odakta `ring`. Hata: `error` saç çizgisi ve sözle mesaj. `query` boyu filmin brief'i için | Tab, yazı |
| `Checkbox` (A6.5) | 16 px kutu, `radius.xs`, `edge` kenar; seçili `text` üstüne `frame` onay | Boşluk |
| `Tabs` (A6.5) | Yatay: `label` yazısı, seçili sekmenin altında 2 px `text` gösterge. Dikey (ana pencerenin alanları): 28 px satır, seçili `selected` | ←→ ya da ↑↓ gez ve seç |
| `TileGrid`, `Tile` (A6.5) | 232 px sütunlar; 16:9 medya `radius.s`, ad `label`, üst veri `small` `text-tertiary`; üstüne gelme `hover`, seçili `selected` | Oklar gez ve seç, ↵ aç |
| `EmptyState` (A6.5) | `display` başlık ne yapılacağını söyler, bir iki cümle, en çok bir birincil düğme. Boş ekran yok | |
| `Notice`, `Badge` (A6.5) | `fill` şerit ya da hap; durum işareti renk ve sözle birlikte; hata `alert` olarak okunur | |
| `Progress`, `Meter` (A6.5) | 4 px `fill` iz, dolgu `text-secondary`; yönetmen ya da render çalışırken Kutup gradyanı (§5.3); belirsiz ilerleme `motion.think` ile süpürür, azaltılmış harekette durur | |
| `Table` (A6.5) | Statik; 28 px satır, `line` saç çizgisi, başlık `small` `text-tertiary`, sayılar sağda tablo rakamı | |
| `Swatch` (A6.5) | 16 ya da 64 px; marka rengi içeriktir, çerçeve değil; adı ve değeri birlikte okunur | |
| `Dialog` (A6.5) | `raised`, `radius.2xl`, `shadow.popover`, `scrim` önünde, üstten 110 px; geniş boy palet genişliğinin iki katı (önce/sonra) | esc kapatır, odak tetikleyiciye döner |
| `DropZone` (A6.5) | Kesik `edge` saç çizgisi, `fill`; bırakma hedefiyken `selected`; "Dosya seç" düğmesi dosya seçiciyi açar | Tab, ↵ |
| `Link` (A6.5) | `text`, alt çizgi `edge`; üstüne gelince `text` | Tab, ↵ |

**İkonlar:** [`packages/ui/icons.json`](../packages/ui/icons.json), tek kaynak; paneller `Icon` ile çizer, motor A7'de aynı dosyayı okur. Yönetmenin sparkle'ı logonun 16 px çizimidir.

**Testler:** Her bileşen klavyeyle sınanır (Vitest + happy-dom). Yay, sürüklemenin yayı ve CSS kuralları ayrıca test edilir.

---

## 12. Tuval ve zaman çizelgesi: yerli öğeler (A6.4)

Karar: [ADR 0043](adr/0043-tuval-ustu-ogeler-motor-ve-alt-pencere.md). Bu öğeler HTML değildir (0019 kural 4). Belirtim çizimleri galerinin son bölümündedir. Uygulama A7'nindir; değerler `atelier-tokens`'tan, ikonlar `icons.json`'dan gelir.

**A2.6 (2026-10-24):** Görüntüleyici bu tablonun tuval yaprağını, zaman kodunu, cetveli ve etiketlerini, vuruş ızgarasını ve oynatma kafasını etiketiyle motorun yüzeyinde çiziyor; metin CoreText'le sistem fontundan ([ADR 0068](adr/0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md)). Yaprakta kare 1:1 ya da tam sayı ölçekle gösterilir, ara ölçek yoktur.

**A7.1 (2026-10-25):** Tablonun her öğesi yerli: motor çizer (sunum hattına gradyan, gölge, çizgi parçası, karo, dama ve halka türleri eklendi; Kutup gradyanı panellerin CSS'i gibi Oklab'da karışır), ipucu, öneri kartı, tuval üstü komut paleti ve zemin menüsü token'larla çizilen `NSPanel`'dir; ikonlar `icons.json`'dan CoreGraphics'le ([ADR 0072](adr/0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md)). Araç hapı şimdilik seç ve el, yakınlaştırma ve zemin taşır; metin, şekil ve kalem doğrudan düzenlemeyle (A7.3) gelir. Öneri kartında "Dal olarak dene" öneri dallarıyla (A7.4) gelir. Motorun denetimleri NSAccessibility öğesidir. Yaprak sürekli ölçekte sığar: tam sayı büyütme filmin kodlarıdır, başka her ölçek doğrusal ışıkta alan ortalamasıdır; %100 bir film pikseli bir noktadır, "piksel piksel" ayrı bir komuttur (kullanım bulguları K1, K2). Ölçümler [`a7.1-zaman-cizelgesi-ve-tuval-raporu.md`](a7.1-zaman-cizelgesi-ve-tuval-raporu.md).

**A7.3 (2026-10-25):** Tuvalde doğrudan düzenleme ([ADR 0093](adr/0093-masaustunde-dogrudan-duzenleme.md)): katmana basıp sürüklemek onu taşır, tutamak boyutlandırır; her adım bir kayıt, bir sürükleme tek geçmiş girdisi. Tutamaklar yalnızca boyutu bir parametre olan katmanda çizilir (`mark@1`'in `size`'ı); metnin boyutu yazı token'ıdır, tutamağı yoktur. Araç hapında metin aracı: basılan yere bir imleç çizgisi, sözcükler özellikler panelinde yazılır. Şekil ve kalem sonraki adımdadır. Önce/sonra yaprakta bir perdedir ([ADR 0094](adr/0094-surum-agaci-once-sonra-ve-hash-raporu.md)): solda önceki durumun karesi, sağda şimdiki; perde `selection-line` kılçizgisi, ortasında tutamak; üstte iki yanın adı, altta karenin hash notu ("kare 36 · hash eşit"). Ölçümler [`a7.3-dogrudan-duzenleme-raporu.md`](a7.3-dogrudan-duzenleme-raporu.md).

**Çizim yolu:**

- **Motor (wgpu, Vello):** içerikle kayan, yakınlaşan ya da zamana bağlı her şey. Metin CoreText'le sistem fontundan.
- **Alt pencere** (kenarlıksız, odak almayan `NSPanel`, ana pencereye bağlı; içerik AppKit görünümleri): tuvalin ya da zaman çizelgesinin sınırını aşabilen ya da metin isteyen her şey.
- `NSPopover` kullanılmaz: ok ve sistem malzemesi token alamaz.

### 12.1 Tuval

| Öğe | Yol | Değerler |
|---|---|---|
| Tuval yaprağı | Motor | `radius.l`, kenar `line` (1 px); zemin `canvas.*` |
| Seçim | Motor | Nesnenin sınırından `space.xs` dışarıda; içte 1 px `selection-line`, dışta 1 px `selection-halo`. Renk yok |
| Tutamaklar | Motor | Dört köşede `size.handle` (8 px) kare; dolgu `selection-line`, kenar 1 px `selection-halo`; köşe yuvarlatması yok. Yalnızca boyutu bir parametre olan katmanda; basılan alan karenin `space.2xs` dışı (A7.3) |
| Metin imleci | Motor | Metin aracının basıldığı yerde `size.row` boyunda dikey `selection-line` kılçizgisi, iki yanında `selection-halo`; sözcükler gelene kadar (A7.3) |
| Perde | Motor | Önce/sonra: yaprağın üstünde dikey `selection-line` kılçizgisi `selection-halo` içinde, ortada `size.handle` tutamak; iki yanın adı ve karenin hash notu boyut etiketinin çipinde (A7.3) |
| Boyut etiketi | Motor | Seçimin altında, `space.s` aşağıda, ortada. `playhead` yazısı, `selection-text`; zemin `selection-line`, kenar `selection-halo`, `radius.xs`, iç boşluk `space.2xs` / `space.xs`. Değer piksel cinsinden, "384 × 480" |
| Araç hapı | Motor | Yaprağın altında, ortada, alttan `space.l`. Zemin `raised`, `radius.xl`, `shadow.popover`, iç boşluk `space.xs`, araç arası `space.2xs`. Araç düğmesi `size.tool` (32), `radius.m`; üstüne gelince `hover`, seçili araç `selected` ve `text`, diğerleri `text-secondary`. Ayraç 1 × 16 px `line`. Yakınlaştırma `label` yazısında ("%62"): %100 bir film pikseli bir noktadır, sığdır sürekli bir orandır. Zemin seçici 16 px, `radius.xs`, `edge` kenar |
| Tuval üstü komut paleti | Alt pencere | §11'deki `CommandPalette`'in ölçüleri ve davranışı; ana pencerenin tamamını `scrim` örter. Sorgu `NSTextField`'dır: IME, dikte, yazım denetimi yerli |
| İpuçları | Alt pencere | `Tip`'in görünüşü; `motion.hint` bekler, `motion.fade` ile açılır; imlecin altında `space.xs` |

### 12.2 Zaman çizelgesi

Düzen yukarıdan aşağıya: denetim çubuğu (`size.timeline-bar`, 36), cetvel (`size.ruler`, 24), izler (`size.track`, 28). İsim sütunu `size.sidebar` (232).

| Öğe | Yol | Değerler |
|---|---|---|
| Zaman kodu | Motor | `timecode` yazısı, `text`; toplam süre `text-tertiary`. Biçim dd:ss:kk (00:03:18) |
| Cetvel | Motor | Her saniyede 1 px × `space.xs` çentik, `line`. Etiket çentiğin üstünde ortalı, `caption` yazısı, `text-tertiary` ("0:03") |
| Vuruş ızgarası | Motor | Her vuruşta 1 px dikey çizgi, `beat`, izlerin tam yüksekliğinde. Vuruş çözücüden gelir |
| İz | Motor | 28 px. İsim sütununda rol ikonu `text-tertiary`, ad `text-secondary`; seçili izde ad `text`, iz zemini `hover` |
| Klip | Motor | İzin içinde üstten ve alttan `space.xs`, `radius.s`. Dolgu `clip`; rol tonları açıkken `role-*`. Seçili klip `clip-selected` ve içte 1 px `ring` |
| Anahtar kare | Motor | `size.keyframe` (8) kare, 45° döner; `keyframe`. Seçili olan `text` ve çevresinde `size.ring` kalınlığında `frame` halka |
| Giriş eğrisi | Motor | Yalnızca seçili klipte; 1,5 px `text-secondary`, klibin içinde `space.2xs` boşlukla; eğri, girişin yay token'ından örneklenir |
| Dalga formu | Motor | `size.wave-bar` (1,5) çubuklar, aralarında `space.2xs`; renk `role-audio` ile `text`'in %30 karışımı (rol tonları kapalıyken `waveform`). Genlik ses analizinden gelir |
| Oynatma kafası | Motor | 1 px `text`, cetvelden izlerin sonuna. Üstünde zaman etiketi: `playhead` yazısı, zemin `text`, yazı `frame`, `radius.xs`, iç boşluk `space.2xs` / `space.xs`; saniye virgüllü ("0:03,8") |
| İşaretler | Motor | `size.marker` (16), cetvelde dikey ortada; `Marker`'ın görünüşü. Altındaki cetvel etiketini `frame` renkli diskiyle örter. Hedef 24 px |
| Değişiklik bandı | Motor | Cetvelde değişen kare aralığı; üstten ve alttan `space.2xs`, `radius.s`. Parlarken Kutup gradyanı `opacity.band-glow` (0,38) ile; `motion.glow` sonra `selected`'a `motion.fade` ile döner |
| Düşünme çizgisi | Motor | Zaman çizelgesinin üst kenarında, isim sütunundan sağ kenara; `size.think-line` (1,5) yüksek, Kutup gradyanı. `motion.think` ile soldan sağa açılır, `motion.exit` ile söner |
| Öneri kartı | Alt pencere | Yönetmen işaretinin altında `space.xs`. `size.card` (300), iç boşluk `space.m`, satır arası `space.s`, `radius.xl`, `raised`, `shadow.popover`. Köşe ışığı: sol üstten radyal Kutup gradyanı, `opacity.card-light-near` → `card-light-far` → saydam. Başlık sparkle ve "Yönetmen" (`body-strong`); metin `body`, `text-secondary`, vurgular `text` ve 500. Eylemler: birincil "Uygula", ikincil "Dal olarak dene", sağda hayalet "Geç" |

**Yönetmen anı** (§3.3) bu öğelerle oynar: kart `motion.exit` ile kapanır → düşünme çizgisi `motion.think` → nesne ve klibi `motion.move` ile kayar → değişiklik bandı parlar, `motion.glow` → bant nötre döner, durum çubuğu kanıtı yazar. Azaltılmış harekette çizgi ve kayma yoktur; bant yalnızca solar.

**Erişilebilirlik:** Motorun çizdiği denetimler (araç hapı, işaretler, klipler) yerli görünümden NSAccessibility öğeleri olarak verilir; adları panellerdeki karşılıklarıyla aynıdır (A7).

---

## 13. Prototip ve araştırma

- **Prototip:** [`prototipler/editor.html`](prototipler/editor.html) ve [`prototipler/logo.html`](prototipler/logo.html). Tarayıcıda açılan tek dosyalık sayfalar; renk katmanları, yönetmen anı ve komut paleti orada oynatılabilir. Bu belge onların yazılı karşılığıdır; çelişirlerse belge ve token'lar doğrudur. Kurucunun claude.ai'daki özel kopyaları aynı içeriği taşır. A6.5'te editör gerçek bileşenlere taşındı (§14); `editor.html` A6.2–A6.3'ün kaydı olarak kalır.
- **Mobbin araştırması** (2026-10-24):
  - [Linear](https://mobbin.com/screens/980af8d9-c125-4164-90ed-727692cd6946): tek yaprak, cümle düzeni.
  - [Jitter](https://mobbin.com/screens/95e6a52a-46b7-4486-8afd-bee3bbce5e89): kutusuz değerler, oynatma kafasında zaman.
  - [Framer](https://mobbin.com/screens/b9342420-e6c8-4183-8194-c56791fc13f8) ve [Figma](https://mobbin.com/screens/b62f7a88-50de-4ef0-bd2f-a238d83dd36a): yüzen araç hapı.
  - [Rive](https://mobbin.com/screens/a21ef588-6033-4665-b4dc-c734fdac0220): hareket aracında özellik paneli.
  - [Luma](https://mobbin.com/screens/323d6217-d80a-4b4f-825e-32768ac6ee9e): yapay zekâ çalışırken köşeden doğan ışık.
  - [Frame.io](https://mobbin.com/screens/a5570f8f-da0c-4aac-b387-86edb3c7cbc6): kişi renginde zamana bağlı yorum.
  - [VEED](https://mobbin.com/screens/07fba964-8b9e-4133-9af6-55ca7c3fd4d4): kaçınılan örnek; doygun klip renkleri ürünü tüketici aracı gibi gösteriyor.

---

## 14. Ekranlar ve his prototipleri (A6.5)

Yedi ekran ve beş his prototipi kurucu onaylı (2026-10-24). Galerinin ikinci sayfası: `pnpm --filter @atelier/ui gallery`, sonra `/screens.html`. Kod [`packages/ui/gallery/screens/`](../packages/ui/gallery/screens/). Sayfanın üstündeki şerit ekranı, durumu (boş, dolu, hata), temayı, hareketi ve pencereyi sığdırmayı seçer; pencere 1280 × 800 çizilir ve sığdırılır. Ekranlar yalnızca `packages/ui` bileşenleriyle kuruludur; eksik bileşenler önce kütüphaneye girdi (§11, A6.5 satırları).

**Örnek veri tek yerden gelir** (`screens/film.ts`, `GRS-16`): marka ("Kuzey", örnek olduğu yazılı), üç proje, kişiler, kredi defteri ve dışa aktarım profilleri. Film 10 sn, 24 fps, 240 kare, 120 bpm; her sahne, katman, vuruş, zaman kodu ve kredi toplamı oradan türetilir. **Kanıt sayıları hesaplanır:** her karenin durumu (hangi katman görünür, girişi ne kadar oturmuş) FNV-1a ile hash'lenir; bir düzenlemeden önce ve sonra karşılaştırılır. "21 kare değişti · kalan 219 kare aynı, hash eşit" bu karşılaştırmanın sonucudur, yazılmış bir sabit değil. Hata durumundaki "kapsam dışında 3 karenin hash'i farklı" da gerçek bir sızıntıdan hesaplanır: öneri yalnızca kartın girişini oynatmalıyken bütün klibi oynatmış, klibin sonundaki üç kare değişmiştir.

### 14.1 Yedi ekran

| Ekran | Dolu | Boş | Hata |
|---|---|---|---|
| Ana ekran | "Yeni film" girişi (brief, format, süre, oran, "beğendiğin bir video göster", rota tahmini); son projeler film kareleriyle ve kalite durumuyla; markalar; durum çubuğunda kredi | "İlk filmini anlat": tek giriş, üç örnek, "markanı kur" uyarısı | Bağlantı yok uyarısı; render'ı başarısız proje `error` rozetiyle; durum çubuğu "çevrimdışı" |
| Marka merkezi | Kit sürüm 3, kilitli: dört renk büyük örneklerle (renk markanındır, §5.3), fontlar lisans kaydıyla, üç hareket kişiliği 5 saniyelik döngülü önizlemeyle, tempo ve imza geçişi, ses kimliği, proje kuralları, arayüz kaynakları | "Markanı kur": ürün adresi ve dosya bırakma alanı | Site taranamadı; font lisans kaydı yok; logonun vektörü yok; eksik ekran "uydurulmaz, istenir" |
| Editör | §9'daki düzen gerçek bileşenlerle; tuval ve zaman çizelgesi yer tutucu (§14.2) | Katmansız proje: boş yaprak, tek sahne, "⌘K ile ekle" | Kapsam dışı değişiklik: kanıt sağlanamadı, kalite kapısı L3 altı uyarısı, durum çubuğunda `error` |
| İnceleme | Oynatıcı ve kare kaydırıcı; önce/sonra (sürüm 11 ile 12); hash raporu değişen aralıklarla; zamana bağlı yorumlar yazanın renginde, "yamaya dönüştür"; "müşteri onayladı" | Yorum yok; paylaşım bağlantısı | Onay kapısı kapalı: hash'i farklı kareler var, onay düğmesi devre dışı |
| Kütüphane | Primitifler (motorun yedi imzalı primitifi), emsaller (kullanıcının A çıtalı iki referansı; yalnızca zanaat alınır), varlıklar lisans köküyle | Emsal yok: bağlantı ya da dosya; varlık yok | Video alınamadı; lisans kaydı olmayan varlık "filmde kullanılamaz" |
| Dışa aktarım | Profiller tahmin ve kullanılabilir krediyle; kuyrukta süren Master 4K render'ı aurora çizgisiyle (149 / 240 kare) ve rezerv; kodlama sonrası kalite kontrolü; teslim edilen dosyalar | Profil seç; kuyruk boş | Render başarısız, kredi iade edildi; true peak sınırı aşıldı, teslimat geçmedi |
| Hesap | Aylık ölçer (1.760 / 3.000), bakiye, rezerve, kullanılabilir; plan ve yenileme; kalem kalem kullanım geçmişi ve toplamı; ekip rolleriyle | İlk ay: kullanım yok, tek kişi | Ödeme alınamadı; kart reddedildi |

Yeni film akışı (urun-akisi.md §4) sekizinci görünümdür: ana ekrandan başlar, kısa görüşme (her soru atlanabilir, atlanana gerekçeli varsayılan), rota seçimi (üç hareketli önizleme, biri beklenmedik, ikisi karıştırılabilir), animatik ve "hikâye ve tempo tamam mı?" kapısı; her adımda bir sonraki harcamanın tahmini. Başlık çubuğundaki süre gerçek geçen süredir. Yönetmenin beklemeleri örnektir ve ekranda öyle yazar; gerçek süre A4'te ölçülür.

### 14.2 Yer tutucular

Tuval yaprağı ve zaman çizelgesi canvas 2D ile çizilir ve ekranda "yer tutucu" yazar. Çizim §12'nin değerlerini ve `icons.json`'u kullanır; cetvel, vuruş ızgarası, klipler, anahtar kareler, seçili klibin giriş eğrisi (katmanın kendi yayından örneklenir), dalga formu, oynatma kafası ve etiketi, işaretler, değişiklik bandı ve düşünme çizgisi hepsi oradadır. Uygulamada bunları motor çizer (ADR 0043); öneri kartı, ipuçları ve araç hapı alt penceredir. Bu sayfada kart ve hap HTML'dir. Film içeriği markanın renkleriyle çizilir; metin yüzü serif yedeğidir, film fontu değildir.

### 14.3 Beş his prototipi

| His | Nasıl | Token |
|---|---|---|
| İleri geri sarma ve oynatma kafası | Cetvelde ya da izde basılı sürükleme; oynatma kafası imleci yayla izler, her kare tuvalde çizilir. ←→ bir kare, ⇧ ile on; Home, End; boşluk oynatır | `motion.drag` (`useSpringFollower`); azaltılmış harekette doğrudan |
| Tıkla ve düzenle | Tuvalde tıklayınca katman seçilir; özellik panelinde kutusuz değerin etiketi sürüklenince nesne tuvalde oynar. Bir sürükleme tek düzenlemedir; kanıt sürüklemenin başındaki belgeye göre hesaplanır | `ValueField`, `motion.drag` |
| Öneri dalı ve yönetmen anı | Cetveldeki sparkle'a tıklayınca kart açılır. "Uygula": kart `motion.exit` ile kapanır, düşünme çizgisi `motion.think` ile geçer, klip `motion.move` ile kayar, değişen kareler `motion.glow` süresince Kutup gradyanında parlar, bant nötre döner, durum çubuğu kanıtı yazar (§3.3). "Dal olarak dene": şampiyon ve dal yan yana, kare kaydırıcısı, değişiklikler tek tek seçilebilir ("bir kısmını al"), her birinin kaç kareyi değiştireceği hesaplanmış. Azaltılmış harekette çizgi ve kayma yoktur, bant yalnızca belirir | §3.3'ün beş adımı; süreler `springSettleMs` ve `motion.*.ms` |
| Komut paletiyle her eylem | ⌘K: öneriler, düzenle (geri al, katman ekle ve sil), oynat, görünüm (tuval zemini, rol tonları), git (yedi ekran), tema. Sorgu bir komuta uymuyorsa "Yönetmene sor: …" komutu sorgudan türer | `CommandPalette`, `onQueryChange` |
| Yeni film akışının ilk dakikası | §14.1'deki akış; her adımda tahmin, kapıda rezerv açıklaması | `Progress` (`ai`), `TileGrid`, `Dialog` |

### 14.4 Gecikme ölçümü

Bütçe: panellerde 100 ms (teknoloji-yigini.md §4.2). İki alet, ikisi de gerçek girdiyle dolar; sentetik olay sayılmaz:

- **Tarayıcı:** Event Timing API (`PerformanceObserver`, `event`), girdiden sonraki boyamaya kadar geçen süre; tarayıcı 8 ms'lik adımlara yuvarlar. Satırlar hedefin `data-probe` adına göre ayrılır.
- **ui:** işleyicinin başından (olayın `timeStamp`'inden) boyamadan sonraki ilk göreve (`requestAnimationFrame` + `setTimeout 0`) kadar.

Sayfadaki "Gecikme ölçümleri" düğmesi tabloyu açar. 2026-10-24 koşusu: Claude masaüstü uygulamasının tarayıcı bölmesi (Chromium), 1400 × 1000 görünüm, Vite geliştirme derlemesi, React geliştirme kipi ve StrictMode açık; üretim derlemesi daha hızlıdır. Etkileşimler tarayıcı otomasyonuyla verildi.

| Etkileşim | n | p50 | p95 | en çok |
|---|---|---|---|---|
| Özellik sekmesi (ui) | 10 | 13,7 ms | 31,4 ms | 31,4 ms |
| Sahne seç (ui) | 7 | 15,3 ms | 44,3 ms | 44,3 ms |
| Zaman çizelgesinde katman seç (ui) | 4 | 31,0 ms | 38,8 ms | 38,8 ms |
| Sürüm menüsü (ui) | 4 | 7,8 ms | 25,0 ms | 25,0 ms |
| Komut paleti aç (ui) | 8 | 15,2 ms | 55,7 ms | 55,7 ms |
| Paletle ekran değiştir, editör (ui) | 2 | 23,3 ms | 42,5 ms | 42,5 ms |
| Paletle ekran değiştir, ana ekran (ui) | 2 | 29,0 ms | 36,8 ms | 36,8 ms |
| Tıklama, boyamaya (tarayıcı) | 23 | 24 ms | 48 ms | 56 ms |
| Cetvelde tıklama, boyamaya (tarayıcı) | 5 | 16 ms | 16 ms | 16 ms |
| Klavye, zaman çizelgesi ←→ (tarayıcı) | 12 | 32 ms | 64 ms | 64 ms |
| Klavye, palet ⌘K ve esc (tarayıcı) | 20 | 32 ms | 72 ms | 72 ms |

En kötü değer 72 ms; her satır bütçenin altında. Tuvalin 16 ms'lik bütçesi bu sayfanın konusu değildir; o A7'de yerli tuvalde ölçülür (ADR 0019).

### 14.5 Bilinçli sınırlar

- Pencere sığdırılmışken komut paleti, iletişim kutuları ve ipuçları ölçeklenmez; 1:1 inceleme için "pencereyi sığdır" kapatılır ya da bölme en az 1.320 px açılır.
- Ses yoktur; "sessiz izle" hikâyenin sessizde çalıştığını denetleyen anahtardır.
- Üç kare 24 fps'te 125 ms'dir; kart "125 ms" geciktirilir. A6.4 galerisindeki "120 ms" yuvarlanmış anlatımdı.
- Primitif ve emsal karoları önizleme yerine ad taşır; primitif önizlemeleri motorun işidir.

