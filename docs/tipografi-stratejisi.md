# Tipografi Stratejisi (v0.1)

> Karar: **Serif odaklı, son derece estetik ve lisansı platform kullanımına uygun bir yazı kütüphanesi.** SF Pro kullanılmaz: Apple'ın lisansı fontu yalnızca Apple platformları için arayüz maketlerinde kullanmaya izin veriyor (`docs/arastirma/01-…` §7.8).
> İlgili: `docs/render-mimarisi.md` §5 (metin render'ı), `FELSEFE.md` (TYP kuralları), `docs/cozumler.md` Y13 (marka hareket kimliği).
>
> ⚠️ Hiçbir aile **doğrulanmadan kütüphaneye girmez** (§7). 1–4. adımlar (kaynak, lisans, glif kapsamı, eksenler) 16 aile için P2'de yapıldı: [`fonts/INDEX.md`](../fonts/INDEX.md). 5–7. adımlar A2.2'yi bekliyor; o zamana kadar aileler kütüphaneye girmiş sayılmaz.

---

## 1. Neden serif?

- **Ayrışma:** Yapay zekâ ile üretilmiş içeriğin bugünkü varsayılanı grotesk bir sans (Inter ve ardından Space Grotesk). İyi seçilmiş bir serif, ilk karede "bu şablon değil" der.
- **Ses:** Serifler editoryal, güvenilir, insani bir ses taşır. Claude Duet (0003) gibi en sıcak lansman filmleri bu sesi kullanıyor.
- **Hareket potansiyeli:** Değişken serif fontların optik boyut, ağırlık, eğim ve fonta özel eksenleri canlandırılabilir. İtalik geçişi, sans fontlarda olmayan güçlü bir vurgu hareketi sunar.
- **Risk:** Yüksek kontrastlı seriflerin kılcal çizgileri hareket halinde titreyebilir. Bu bir render sorunu ve çözümü var (§5, `docs/render-mimarisi.md` §5).

---

## 2. Lisans katmanları

| Katman | Ne | Lisans durumu |
|---|---|---|
| **A. Çekirdek kütüphane** | Uygulamayla birlikte gelen, küratörlü aileler | **SIL Open Font License (OFL)**: ticari kullanım, videoda kullanım ve uygulamaya gömme serbest. Tek kısıt fontun tek başına satılmaması; biz font satmıyoruz |
| **B. Marka fontları** | Müşterinin kendi kurumsal fontu | Müşteri yükler ve lisans beyanında bulunur; lisans kaydı tutulur (`TYP-10`). Kaydı olmayan font render'a giremez |
| **C. Premium dökümhane ortaklıkları** (S2+) | Dünyanın en iyi ticari serifleri | Platformumuz müşteri videolarını bu fontlarla render edeceği için standart masaüstü lisansı yetmez. Dökümhaneyle **uygulama/platform lisansı** müzakere edilmeli |

---

## 3. Çekirdek kütüphane: serif kısa listesi

Her aile bir **kişiliğe** hizmet eder. Hiçbiri tek başına "varsayılan" değildir (§6).

| Aile | Karakter | Değişken eksenler (P2'de doğrulandı) | En iyi kullanım | Hareket notu |
|---|---|---|---|---|
| **Fraunces** | Yumuşak, ifadeli "eski stil" display; sıcak ve kişilikli | opsz, wght, SOFT, WONK | Cesur editoryal, sıcak ve oyuncu markalar | SOFT ekseni (sert → yumuşak) canlandırılabilir: bir imza anı adayı |
| **Newsreader** | Rafine editoryal, gazete zarafeti | opsz, wght; ayrı italik | Premium, güvenilir, "ciddi" markalar | Optik boyut başlıkta ve metinde farklı kesim verir; ölçek animasyonunda sürekli |
| **Source Serif 4** | Nötr, sağlam, çok yönlü | opsz, wght | Kurumsal ve teknik premium | En güvenli başlangıç; kılcal riski düşük |
| **Roboto Serif** | Teknik, çok eksenli | opsz, wdth, wght, GRAD | Yazılım, veri ve mühendislik markaları | **GRAD (grade) ekseni:** metin genişliği değişmeden "kalınlık hissi" değişir. Vurgu, satır yeniden akmadan canlandırılabilir |
| **Bodoni Moda** | Yüksek kontrastlı Didone, lüks | opsz, wght | Moda, lüks, dramatik lansman | ⚠ Kılcal çizgiler: büyük puntoda ve optik boyutla kullanılmalı; hareket halinde süper örnekleme şart |
| **Cormorant** | Zarif, çok yüksek kontrastlı Garamond türevi display | wght | Zarif, sakin, rafine | ⚠ Kılcal riski yüksek; yalnızca büyük başlıkta |
| **EB Garamond** | Klasik kitap seslisi | wght | Edebi, kültürel, eğitim | Uzun metin kartlarında güçlü |
| **Young Serif** | Kalın, dost canlısı display | wght; ayrı italik (6.002 sürümüyle geldi) | Tüketici ürünleri, sıcak markalar | Hareket konumla ve ölçekle yapılır; ağırlık hareketi A2.2'de test edilecek |

**Dikkat edilecek iki popüler aile:** Instrument Serif ve Playfair Display (ikisi de OFL) son yıllarda girişim sitelerinde çok yaygınlaştı. Bu yüzden "ikinci derece varsayılan" riski taşıyorlar (`TYP-09`). Yalnızca marka kitinden geliyorsa ya da bilinçli olarak seçilirse kullanılırlar; sistem bunları hiçbir zaman kendiliğinden önermez.

### Premium ortaklık adayları (S2+, platform lisansı gerekir)
GT Super (Grilli Type), Tiempos ve Signifier (Klim), Canela (Commercial Type), Reckless (Displaay), PP Editorial New (Pangram Pangram), Ogg (Sharp Type). Hepsi ticari; fiyat ve kullanım koşulları dökümhaneyle görüşülmeli.

### Lisans bekleyen sans aileler (kurucunun listesi, 2026-10-24)

Bu aileler ancak platform lisansı alınınca kütüphaneye girer. O zamana kadar yalnızca katman B olarak kullanılabilirler: müşteri kendi lisansıyla getirir, lisans kaydı tutulur.

| Aile | Sahibi | Neden bekliyor |
|---|---|---|
| **Söhne** | Klim Type Foundry | Ticari. Müşteri videolarını render eden bir platform için uygulama ya da platform lisansı gerekir (katman C) |
| **Neue Haas Grotesk** | Monotype | Ticari; katman C |
| **Helvetica Now** | Monotype | Ticari; katman C |
| **Satoshi** | Indian Type Foundry (Fontshare) | Ücretsiz ama OFL değil: ITF Free Font License. 2.0 sürümünün (17 Ağustos 2026) 02. maddesi fontun bir SaaS platformunda ya da tasarım aracında üçüncü kişilere, "seçilebilir font" olarak bile sunulmasını yasaklıyor ([lisans](https://www.fontshare.com/licenses/itf-ffl)). Kullanım için ITF'ten özel lisans gerekir |
| **General Sans** | Indian Type Foundry (Fontshare) | Satoshi ile aynı lisans ve aynı neden |

Fontshare ailelerini aurmotion'ın kendi işlerinde kullanmak serbesttir: kendi sitemiz, kendi tanıtım filmimiz. Kural yalnızca müşteri filmleri içindir.

---

## 4. Eşlik eden sans ve mono (OFL)

Serif başlıkların yanında arayüz metni, etiketler ve teknik doku için.

| Rol | Aileler | Not |
|---|---|---|
| Sans | Geist, IBM Plex Sans, Hanken Grotesk, Schibsted Grotesk, Bricolage Grotesque, Manrope, DM Sans, Plus Jakarta Sans | Inter yalnızca marka kitinde varsa. Son üçü 2026-10-24'te kurucunun isteğiyle eklendi (doğrulama: [`fonts/INDEX.md`](../fonts/INDEX.md)); girişim sitelerinde çok yaygın oldukları için portföy sınırı uygulanır (§6) |
| Mono | IBM Plex Mono, JetBrains Mono, Geist Mono | Durum şeritleri (T02), kod, ölçü etiketleri |

**Ürün arayüzü kendi fontunu korur:** Arayüz yeniden inşa edilirken ürünün gerçek fontu kullanılır (lisansı müşteriden). Kütüphane fontları anlatı katmanı içindir.

### Başlangıç eşleşmeleri (kişiliğe göre, kalibre edilecek)

| Hareket kişiliği | Başlık | Metin / etiket |
|---|---|---|
| Kesin ve sakin | Source Serif 4 | Geist + Geist Mono |
| Cesur ve editoryal | Fraunces | Bricolage Grotesque |
| Lüks ve dramatik | Bodoni Moda | Hanken Grotesk |
| Sıcak ve güvenilir | Newsreader | IBM Plex Sans |
| Teknik ve hassas | Roboto Serif | IBM Plex Mono |

---

## 5. Serif ile hareket tipografisi kuralları

Render tarafı `docs/render-mimarisi.md` §5'te. Tasarım kuralları:

1. **Optik boyut otomatik:** Değişken fontlarda `opsz` ekseni, ekrandaki gerçek piksel boyutuna bağlanır ve ölçek animasyonu boyunca sürekli güncellenir. Büyüyen bir başlık, büyürken display kesimine geçer.
2. **Kılcal çizgi kuralı:** Hareket halindeki metinde en ince çizgi, çıktı çözünürlüğünde bir eşiğin altına düşmemeli (ör. 1,2 px, öneri). Düşüyorsa sırayla şunlar denenir: optik boyut, ağırlık, punto, süper örnekleme. Didone'lar (Bodoni Moda, Cormorant) için en küçük hareketli punto daha yüksektir.
3. **İtalik bir hareket aracıdır:** Vurgulanan kelimenin italiğe geçmesi, seriflerin en güçlü editoryal hareketidir. Değişken italik ekseni varsa eksen canlandırılır; yoksa metrikleri eşlenmiş bir çapraz geçiş kullanılır.
4. **Satır akışı bozulmaz:** Vurgu, satırın yeniden akmasına (reflow) yol açmamalıdır. Bunun için GRAD ekseni, renk ya da italik kullanılır; ağırlık değişimi yalnızca satır sonu güvenliyse yapılır.
5. **Glifleri değil, satırı canlandır.** İki ölçülmüş ailenin ortak dersi bu (`docs/cekirdek-mimari.md` §8.1):
   - **Apple (WWDC24):** Her glifi canlandırmak tekdüze hissettirir. Varsayılan birim kelimedir; glif düzeyi yalnızca vurgulanan kelimede.
   - **GPT-5 (0007, ölçüldü):** Glifler tek karede tam opak belirir. "Smooth" hissini satırın kesintisiz süzülmesi verir (`@ease.glide`, ~600 ms).

   Serif fontlarda ikinci yaklaşım ayrıca avantajlı: fade ve bulanıklık olmadığı için kılcal çizgiler hiçbir ara karede yarı saydam titremez.
6. **Yazım ritmi insan gibidir, metronom gibi değil** (0007, ölçüldü):
   - İlk 1–3 kelime blok halinde gelir.
   - Ardından kelime içinde ~67 ms, boşluktan sonra ~133 ms aralıklarla devam eder.
   - Vurgulu kelimeden önce ~600 ms duraklama olur; vurgulu kelime harf başına 133–200 ms ile yavaşlar.
   - Özel adlar ("ChatGPT") tek blok halinde gelir.
   - Bir başlık, son glifinden sonra kelime sayısı × ~0,33 sn ekranda kalır.
7. **Sayılar:** Sayaçlarda (T22) **tablo rakamları** (`tnum`) zorunlu. Aksi halde her rakam değişiminde sayı yatayda titrer. Metin içinde orantılı ya da eski stil rakamlar.
8. **Aralık:** Küçük harfli serif metin harf aralığıyla açılmaz. Büyük harfli küçük etiketler hafif pozitif aralık alır. Başlık aralıkları her aile için font kartında boyut tablosu olarak tutulur.
9. **Türkçe:**
   - Glif kapsamı: ğ Ğ ş Ş ı İ ç Ç ö Ö ü Ü (ve diğer hedef diller) her ailede doğrulanır.
   - Büyük/küçük harf dönüşümleri yerel kurallarla yapılır: i → İ, ı → I. Yanlış dönüşüm ("ISTANBUL", "İSTANBUL" yerine) bir L1 hatasıdır.
   - **Sıkı satır aralığında aksan çarpışması:** Başlıklarda 1,0 civarı satır yüksekliği yaygın. Ama Ğ, İ, Ş gibi büyük harf aksanları üst satıra değebilir. Linter, satırlar arasındaki glif sınır kutularını kontrol eder.
10. **Ligatür ve kerning açık.** Sahte kalın ve sahte italik (yapay eğme/kalınlaştırma) yasak.
11. **Font ilk kareden önce yüklenir;** font dosyasının hash'i render kaydına yazılır (`TYP-08`).

---

## 6. Yakınsamaya karşı: tek varsayılan font yok

- **Kişilikten seçim:** Font, markanın hareket kişiliğinden ve marka kitinden seçilir. Sistemde "varsayılan font" diye bir şey yoktur.
- **Portföy sınırı:** Farklı markalara ait filmlerde tek bir aile, marka kitinden gelmiyorsa, portföyün belirli bir oranından (ör. %15, öneri) fazla kullanılmaz. Benzersizlik bekçisi bunu izler (`MRK-06`).
- **Kütüphane büyür:** Yeni aileler, doğrulama sürecinden geçerek düzenli olarak eklenir.

---

## 7. Doğrulama süreci: bir aile kütüphaneye nasıl girer?

1. **Kaynak:** Font, resmi kaynağından (dökümhane ya da resmi depo) alınır. İndirme kullanıcı onayıyla yapılır.
2. **Lisans:** Lisans dosyası okunur, hash'iyle kaydedilir; platform kullanımına uygunluk teyit edilir.
3. **Glif kapsamı:** Bir betik Türkçe ve Latin Genişletilmiş-A kapsamını, istenirse Kiril ve Yunan kapsamını kontrol eder.
4. **Eksen envanteri:** Değişken eksenler ve aralıkları kaydedilir.
5. **Statik test föyü:** Kendi motorumuzda video boyutlarında render: başlık, metin, rakamlar, Türkçe pangram, sıkı satır aralığı.
6. **Hareket testi:** Ölçek animasyonu, optik boyut taraması, alt piksel kaydırma ve italik geçişi. Kılcal titreme ölçülür.
7. **Tasarımcı onayı:** Kıdemli bir tasarımcı imzalar. Aile bir **yazı ailesi kartı** ile kütüphaneye girer.

**Kayıt yeri:** Manifest, lisans dosyaları, doğrulama kayıtları ve kartlar [`fonts/`](../fonts/README.md) altındadır. Font dosyaları git'e girmez; manifestteki SHA-256 ile indirilir ([ADR 0020](adr/0020-font-dosyalari-depo-disinda.md)).

### Yazı ailesi kartı
Primitive kartlarının tipografideki karşılığı:
- metrikler ve optik boyut eşlemesi
- izin verilen ağırlıklar
- boyuta göre aralık tablosu
- hareket halindeki en küçük güvenli punto
- önerilen eşleşmeler
- glif kapsamı
- lisans dosyası hash'i
- portföy kullanım oranı
