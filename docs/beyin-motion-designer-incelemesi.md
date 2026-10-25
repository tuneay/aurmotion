# Beyin incelemesi: bir motion designer'ın gözünden

> Beyin incelemesi oturumu, 2026-10-25, dal `claude/brain-designer-review-a9db5a`, yerel `main` 16dc403'ten. Kurucunun sözü: «Bir sohbet görevlendir, motion designer olmasını söyle; kod yazarak motion üretiyor ya, oradaki becerilerini düşünerek beyne ne yapılmalı, nasıl genişletmek, nasıl iyileştirmek gerekiyorsa.»
>
> **Kanıt düzeyleri:**
> - **[ölçüm]**: kare, belge, kapı ya da sayım.
> - **[görüş]**: bu oturumun yargısı; §7'deki kör karşılaştırmayla doğrulanacak.
> - **[tahmin]**: henüz ölçülmemiş sayı.
>
> **Ücretli model çağrısı yok, indirme yok, kurulum yok.** `pnpm install --frozen-lockfile --offline` depodaki kilit dosyasından, ağsız. Çizim A3.3 dalının derlenmiş ikilileriyle yapıldı (`atelier-doc-apply`, `atelier-render-worker`).
>
> **Teslimler:** bu belge; film betiği [`packages/sdk/examples/tasarimci-ozellik-filmi.ts`](../packages/sdk/examples/tasarimci-ozellik-filmi.ts); varlıkları ve kareleri [`beyin-incelemesi/`](beyin-incelemesi/); direktif taslakları [`../directives/drafts/`](../directives/drafts/README.md); ADR taslağı [0100](adr/0100-beyin-v2-pano-fizibilite-ve-kareler.md); A4.3 promptuna ek bölüm.

## 0. Kurucuya özet

1. **film-1 "alakasız" çünkü metaforun nesneleri hiç çizilmedi** [ölçüm]. Yönetmen "film şeridi, mürekkep halka, fırça darbesi" dedi. Ekrana bej grenli zeminde 44 piksellik kodlar çıktı: fırça bir "/" karakteri, eşitlik işaretleri nokta gibi okunan "=" karakterleri, şerit ise tam kare bir zemin gradyanı. Nedenler beş katmanlı:
   - Kütüphanede şekil, çizgi, görsel ve kamera kelimesi yok.
   - Plan cümle olarak yazılıyor, resim olarak değil.
   - Beyin ürettiği kareyi hiç görmüyor.
   - Linter bunu ölçmüyor.
   - Direktifin tek örneği, ortalanmış başlık arketipini öğretiyor.
2. **Aynı motorla, bir tasarımcının sırasıyla yazılan film okunuyor** [ölçüm]. Bu oturumda yazdığım 14,5 saniyelik özellik filmi ilk derlemede kabul edildi ve final kapılarının sekizini geçti. Sıra şuydu: önce anahtar görüntü, sonra ızgara, vuruş ve okuma pencereleri, en son betik, ardından gözle iki tur. Ama beynin yapamayacağı dört el işi gerektirdi:
   - vektör varlık çizmek;
   - varlıkların hash'ini bağlamak;
   - fontun ölçüsünü okumak;
   - kamerayı elle taklit etmek.
3. **Opus'un gücü serbest koddu; beyin onu altı kurucuya kapatmış** [görüş]. A4.3, imza anından önce iki şeyi açmalı: filmin nesnelerini kodla çizmeyi ve kendi karelerine bakmayı. Bunların çoğu P7, P9 ve P10'u beklemez. Ayrı bir adım olarak hemen başlayabilir (§5, öneri: A4.2b).
4. **Beyin veri uydurdu** [ölçüm]. film-1'deki "a3f9 … 7c21 → b8e4" kodları gerçek bir hash değil, ama çekimin ürün gerçeği onları "render hash'i" diye sunuyor. Yeni kural: veri gibi görünen her metnin bir kaynağı olur, yoksa çizilmez.
5. **"İyileşti"yi kör A/B ölçeriz** (§7). Aynı brief'lerde beyin v1 ile v2 karşılaştırılır; ADR 0053'ün protokolü, kurucu ve iki tasarımcı. Önceden yazılmış güç: ≈ 194 karşılaştırma. İlk ücretli koşu koordinatör üzerinden kurucu onayıyla [tahmin: 200–300 USD].

## 1. film-1 neden "alakasız" oldu

### 1.1 Kareler

A3.3 film-1'i değiştirmeden render etti. Föy 10 kare (40, 100, 150, 200, 280 / 330, 400, 520, 700, 800); kaynak `a3.3-primitifler-raporu.md` §5:

![film-1, A3.3'ün render'ı](beyin-incelemesi/film-1-kareler.jpg)

| Yönetmenin ve sanat yönetmeninin planı (`shot-lists.json`, `look.json`) | Ekrana çıkan (`script.ts`, föy) [ölçüm] |
|---|---|
| "Yatay akan film şeridi zamanın kendisidir" (sh01'in odağı `serit`) | Tam kareye yayılan bir `grain_gradient@1`: şerit zeminin kendisi oldu. Akışı `flow` parametresi |
| "Her karenin altında kısa bir mürekkep kodu" | Tek satır metin, `"a3f9     e04b     7c21     91d6     5b8e"`, 44 px, karenin yüksekliğinin %4'ü; kare yok |
| "Mürekkep bir halka yalnızca o kareyi çevreler" | `iris@1`: bütün kareyi bir daireye kapatan maske, halka değil |
| "Tek bir fırça darbesi hedef kareyi yeniden yazar" | Düzeltme kırmızısında 132 px'lik bir "/" karakteri |
| "Kamera hareketi: işaretlenen kareye yavaş itiş", "kamera geri çekilir" | Belgede kamera yok (şema 1, ADR 0087); iki geçiş `camera_move` beyan ediyor, hiçbir şey hareket etmiyor |
| "Eşitlik işaretleri uzaklığa göre birer birer yanar" | Elle tahmin edilmiş x'lerde (650, 805, 1115, 1270) dört adet 44 px "=": kodlar değişken genişlikli bir serifte (Fraunces) dizildiği için kodların arasına oturmuyorlar; föyde nokta gibi okunuyorlar |
| "İmza o karenin biçiminden büyür" | `bridge_from`: "aurmotion" kelimesi kenarlarından açılır; kare biçimi yok |

Sanat yönetmeninin kimlik metni iyi bir metin: motiflerin rolü, imza geçişi, ton. Ama bunlar **cümle olarak** kaldı. Bu cümleleri resme çeviren bir adım da, onları çizecek bir kelime de yok.

### 1.2 Belge ölçüleri

İki belge aynı motorda, aynı SDK ile ve aynı altı kurucuyla yazıldı. Ölçüm, belgelerin kendisinden alındı [ölçüm]:

| Ölçü | film-1 (beyin) | Tasarımcı filmi (bu oturum) | Kural |
|---|---|---|---|
| Çekim / katman / anahtar kare | 5 / 20 / 0 | 4 / 16 / 18 | |
| Primitifler | 13 `text@1`, 5 `grain_gradient@1`, 1 `iris@1`, 1 `word_swap@1` | 8 `text@1`, 8 `mark@1` | |
| Nesne katmanı (yazı ve zemin dışı) | 0 | 8 (şerit, değişen band, simgenin üç parçası) | |
| Yalnız yazı taşıyan karelerin payı | %100 | %0 | `GRS-09` > %40 uyarı |
| Metin katmanlarının x'i | 14'ün 10'u `center, 960` | Bir eksene hizalı: şeridin sol kenarı (241, 421), bandın ortası (1032), token satırı (726) | `HRK-21` |
| En sık giriş paketinin payı | %91 (11 girişin 10'u `reveal` + `ease.glide`) | %60 (5'in 3'ü) | `HRK-21` > %60 uyarı |
| Yazı ölçeği | 44 / 132 / 200 | 44 / 60 / 158 / 280 | `TYP-13` |
| Geçişler | 2 `persistent_element` (biri yeniden tanımlanmış bir zemin), 2 `camera_move` (kamera yok) | 3 `persistent_element`: şerit → yakın şerit, yanan band → geniş band, band → simgenin gövdesi | `SRK-01` |
| Uydurma veri | 6 hash kodu, ürün gerçeği "render hash'i" diyor | 0; sayılar `apps/site/src/content/proof.ts`'ten, testli | `GRS-16` |
| Kabule kadar deneme | 4 derleme, 1 gönderim (A4.2 raporu §6) | 1 derleme, 1 gönderim | |
| Linter | temiz | (çalıştırılmadı; linter beynin kabul hattında) | |

**Linter film-1'i temiz buldu.** Bu yüzden ölçüm katmanı bir bulgudur: film-1'i yakalayacak kuralların hepsi araştırma raporunda yazılı ama hiçbiri çalışmıyor. Bu kurallar şunlar:
- yalnız yazı taşıyan karelerin payı (`GRS-09`);
- marka varlığı (`MRK-01`);
- giriş imzası (`HRK-21`);
- ölü bekleme (`HRK-23`);
- ritim (`SRK-06`).

A3.2'nin paketi bunları ölçmüyor: `crates/atelier-perception/src`'de 22 kural kodu geçiyor. `GRS-09`, `HRK-21`, `HRK-23` ve `SRK-06` hiç yok; `MRK-01` yalnızca ajan şemasında bir alanın açıklaması [ölçüm].

### 1.3 Teşhis: beş katman ve veri

Her katman kendi başına film-1'i bozmaya yeterdi. Birlikte, "alakasız"ı açıklarlar.

1. **Kelime (kütüphane ve SDK).** Beynin elindeki kelimeler şunlar: metin, kelime takası, grenli zemin, iris, işaret (marka varlığı ister), düz renk. Şekil, çizgi (kontur), görsel, grup dönüşümü ve kamera yok.
   - Motorun 11 primitifinden 5'ine SDK'dan ulaşılamıyor: `text@2`, `cursor@1`, `focus@1`, `grain_gradient@2`, `burst@1`. Kurucusu yok (`packages/sdk/src/primitives.ts`). Beynin kartı da altısını listeliyor (`services/api-brain/src/agents/context.ts`, `PRIMITIVES`).
   - Render katmanı SVG'de konturu adıyla reddediyor (`crates/atelier-render/CLAUDE.md`, "SVG'de çizgi"). "Mürekkep halka" bugün hiçbir yoldan çizilemez.
2. **Plan.** Yönetmenin planı yalnızca zaman ilişkileri taşıyor. `ShotList` şemasında kompozisyon, ölçek, kamera ve taşınan nesne yok; bağ bir düz yazı alanı (`bond_in`).
   - Sanat yönetmeni direktifi stil karesi istiyor (Output 3). Boru hattı onu üretmiyor (`art-director.ts`: "style frames … wait").
   - Hiçbir adım "bu nesneyi çizebilir miyiz?" diye sormuyor. Hareket tasarımcısı karşılığı olmayan nesneyi sessizce bir karakterle ikame ediyor.
   - Beyin zamanı planlıyor, **mekânı planlamıyor.** A1.5'in uzamsal kısıtları (ADR 0088) da SDK'da değil.
3. **Gözler.** Hareket tasarımcısının dönüşleri sırasıyla `tsc`, kabul, lint ve zaman okumasıdır. Kare yok.
   - Direktif "look at the contact sheet before you say the shot is done" diyor; beyin föy vermiyor.
   - Durma ölçütü, belgenin kabul edilmesi ve linter'da hata olmaması (`pendingFilm`): film derlendiği an iş bitmiş sayılıyor.
4. **Ölçüm.** Kompozisyon ve zevk kuralları linter'da yok (§1.2).
   - `SRK-01` beyan edilen bağı sayıyor: kamerasız bir belgede `camera_move` geçiş "bağlı" geçiyor.
   - Telemetri A3.2'de geldi, ama beynin `telemetry` aracı hâlâ yalnız zaman okuyor (`session.ts`, "until A3.2").
5. **Örnek ve zevk.** Hareket tasarımcısı direktifinin tek çalışan örneği iki ortalanmış metin: (960, 540) ve (960, 700), `reveal` ile. Bu tam olarak `HRK-21`'in "bilinen jenerik giriş" dediği arketip; model onu öğreniyor.
   - Altın film yok.
   - Katman 6 (emsaller) boş: `context.ts`, "Layer 6 … joins when the reference intake does (A4.3)".
   - Rota seçimi sabit ilk rota; film-1 tipikliği `high` olan rotayla yapıldı.
6. **Veri.** Brief'te gerçek bir hash raporu yoktu; beyin kodları uydurdu. Linter bunu göremez: `GRS-16` bir kaynağa karşı denetler, kaynak yoksa denetlenecek bir şey de yoktur.

## 2. Kendi filmim: bir tasarımcı nasıl çalışır

### 2.1 Brief (kendime yazdım)

> Özellik filmi, 1920×1080, 60 fps, 120 BPM 4/4, 12–15 sn. Ürün: aurmotion. Özellik: cerrahi düzenleme ve kanıtı. Tasarımcı 10 saniyelik, 24 fps'lik, 240 karelik bir filmde tek bir yayı değiştirir: `spring.bouncy` → `spring.snappy`. aurmotion yalnızca o yayın değdiği 121–142. kareleri (22 kare) yeniden çizer; kalan 218 kare bit bit aynı kalır. Veri: `apps/site/src/content/proof.ts`, `apps/site/test/proof.test.ts` sabitler. Hedef kitle: hareket tasarımcıları. Kopya Türkçe, kart başına en fazla beş kelime. Marka: ADR 0023'ün simgesi ve kelime işareti; ürünün kendi renk token'ları.

### 2.2 Süreç, karar sırasıyla

1. **Vaat, tek cümle.** "Bir yayı değiştir; yalnızca o 22 kare yeniden çizilir, 218 kare bit bit aynı kalır."
2. **Veri envanteri: neyi kanıtlayabilirim?** Depoda gerçek ve testli bir kanıt var (`proof.ts`). Film onun üstüne kurulur; hiçbir sayı uydurulmaz.
3. **Anahtar görüntü.** Filmin kendisi bir nesne: 240 ince çubuk, kare başına bir çubuk, her 24 karede bir saniye işareti. Değişen 22 çubuk ürünün "değişim bandı" renginde yanar. Bu renk `packages/tokens/tokens.json`'daki `ai-start`; dokümantasyonunda "change band" yazıyor, yani ürünün kendi anlamı. Bütün film bu tek görüntünün etrafında kurulur: geniş, yakın, kanıt, imza.
4. **Fizibilite: bunu çizebilir miyim?** Önce motoru okudum. Şekil primitifi yok; `mark@1` bir vektör varlığı çizer. Çubukları veriden bir SVG olarak ürettim (`varliklar/uret.py`). Simgenin üç parçasını da ADR 0023'ün ölçülerinden çizdim; simgenin kendi SVG'si maske kullanıyor ve render katmanı maskeyi reddediyor. Kamera yok; geri çekilişi iki katmanın aynı anahtar kareleriyle kurdum.
5. **Çekim listesi ve vuruş ızgarası** (120 BPM, vuruş 500 ms):

   | Çekim | Süre | Ne olur | Bağ |
   |---|---|---|---|
   | s1 · şerit | 0,0–2,0 sn (4 vuruş) | Şerit 0,96'dan 1,00'e oturur (`ease.glide`, 780 ms); "240 kare, 10 saniye." 0,25'te yazılır | — |
   | s2 · değişiklik | 2,0–4,5 sn (5 vuruş) | 4× yakın plan; "spring.bouncy" 3,23'te hızlanarak çıkar, "snappy" 3,5'te en hızlı karede gelir (T69, T71); 4,0'da, bir vuruş sonra, 22 çubuk yanar | Aynı şerit, ölçekte kesme |
   | s3 · kapsam ve kanıt | 4,5–10,0 sn (11 vuruş) | Geniş plan; 5,0'da "Yalnızca 22 kare."; 6,75'te etiket çıkar; 7,0–7,63'te geri çekiliş (`ease.layout`); 7,75'te "218" şeridin içinden açılır (T01); 8,35'te "kare bit bit aynı." | Yanan band, yakından uzağa |
   | s4 · imza | 10,0–14,5 sn (9 vuruş) | 22 çubuk aynı yerde, aynı boyda simgenin gövdesine döner ve iner (`ease.glide`, 450 ms; ADR 0023); daire soldan gelir ve noktadan büyür (`spring.snappy`); parıltı en son oturur; ad gövdeden açılır; kilit 3,1 sn tutulur | Band → gövde |

   **Okuma pencereleri betikten önce hesaplandı** (`TYP-01`, en az max(0,833 sn, karakter ÷ 17)) [ölçüm, çözücü kabul etti]:

   | Metin | Pencere | Gereken |
   |---|---|---|
   | "240 kare, 10 saniye." | 1,27 sn | 1,18 sn |
   | "spring.bouncy" | 1,23 sn | 0,83 sn |
   | "Yalnızca 22 kare." | 1,27 sn | 0,94 sn |
   | "kare bit bit aynı." | 1,17 sn | 1,06 sn |
   | Kilit | 3,1 sn | 3 sn (`MRK-02`) |

   Kesmelerin hepsi vuruşta (2,0, 4,5 ve 10,0 sn). Sebep–sonuç bir vuruş arayla verildi: önce değişiklik, sonra değdiği kareler.
6. **Izgara ve ölçek.**
   - Kompozisyonun ekseni nesnenin kendisinden geliyor (şeridin sol kenarı, bandın ortası), kanvasın ortasından değil.
   - Yazı ölçeği 280 / 158 / 60 / 44; kahraman sayı ile etiket arası oran 5,8 (`TYP-13`).
   - Metnin y'si cap ortası olduğu için (`atelier-text`) taban çizgilerini fontun OS/2 tablosundan hizaladım: Hanken Grotesk'in cap yüksekliği 697/1000.
   - Tek aralıklı satırda advance 0,6 em; 60 px'te 36 px. İki adın genişliği aynı, satır kımıldamaz.
7. **Renk rolleri.**
   - Zemin `#020202`: markanın zemini, ADR 0023.
   - Parlak `#fafafa`: simge.
   - Çubuk `#868686` ve etiket `#ababab`: ürünün `text-tertiary` ve `text-secondary` token'ları.
   - Değişim `#54fc93`: `ai-start`. Renk yalnızca anlam taşıdığı yerde.
8. **Betik.** Ancak bunlardan sonra yazıldı. İlk derlemede kabul edildi (belge `111a50f7…`).
9. **Gözle iki tur.**
   - 1. tur: şerit "zaman" gibi okunmuyordu, düz bir barkoddu. Saniye işaretleri eklendi ve etiketler işaretlerden açıldı (347 ve 653 px).
   - 2. tur: tam çözünürlükte bir kesit.
   - Föyün küçültülmüş hali 6 px'lik çubuk aralığını düz griye çeviriyor (§8.3). Kesit olmadan bunu bir kusur sanabilirdim.

### 2.3 Sonuç

![Tasarımcı filmi, altı anahtar kare (1:2 ölçek)](beyin-incelemesi/tasarimci-filmi-kareler.png)

Final videonun kapıları, A3.3'ün `atelier-render-worker`'ı ile [ölçüm]:
- **Geçen sekiz kapı:** determinizm (870 karenin üç bağımsız render'ı aynı), boş kare, kod çözme, renk etiketleri, bantlaşma (0), flaş (0), marka rengi PNG (ΔE 0,000) ve video (en kötü `#54fc93 → #53fc93`, ΔE2000 0,079).
- **`cadence` kalıyor:** kilidin durağan tutuşunda "kod çözmede tekrar", kareler 685–718. Neden yay kuyrukları; motorun bulgusu (§8.1).
- **Video:** 4,4 MB, 2,43 Mbit/sn. Karşılaştırma için film-1, grenli beş zeminiyle 338 Mbit/sn idi (A3.3 §5).
- **Kapılarla render:** 192 sn duvar saati, tepe bellek 1,08 GB.

**Dürüst değerlendirme** [görüş]:
- **Nerede iyi:** L1 ve L2 yerinde, L3'e yakın (süreklilik ve eğriler yerinde). Hikâye sessizde çalışıyor: sebep, kapsam, kanıt, marka.
- **Neden L5 değil:** 0001'in yanında koyulursa yenmez. Film bir diyagram kadar sade: doku yok (film greni şema 2'de, SDK'da değil), ışık yok, derinlik yok, gerçek arayüz yok, ses yok (`SES-14`: ses kararı verilmemiş video kullanıcıya gösterilmez; A5).
- **Bir kural ihlali:** Kapanış çekimi medyan çekimin 1,5 katından kısa (4,5 < 5,25 sn, `SRK-06` uyarısı). Sürekliliği (s3'ü tek çekimde kamera hareketiyle tutmayı) kurala tercih ettim; bilinçli ve yazılı.

Bu film bir tavan değil. Aynı kelimelerle, tasarımcı sırasıyla bile "alakalı" bir film çıktığının kanıtı.

### 2.4 Takıldığım yerler

Her biri, beynin bugün yapamayacağı bir şey [ölçüm: betikte ve araç zincirinde yaşandı]:

| # | Takıldığım yer | Ne yaptım | Kimin işi |
|---|---|---|---|
| T1 | Şekil, çizgi, dikdörtgen primitifi yok | `mark@1`'e (sözleşmesi "markanın işareti" diyor) veriden ürettiğim SVG'leri verdim. Beyin vektör varlık yazamaz | A4.3 (kodlu primitifin vektör çıkışı, ADR 0052), P9 ya da ayrı bir motor adımı (`shape@1`, kontur) |
| T2 | Kamera ve grup dönüşümü yok | Geri çekilişi iki katmanın aynı eğrili anahtar kareleriyle kurdum. Her katman kendi çapası çevresinde ölçeklendiği için bandın x'ini şeridin ölçeğiyle elle telafi ettim. On katmanda yönetilemez | 3.3c (motor), A4.3 (SDK kurucusu) |
| T3 | Katman çekimler arasında taşınamıyor | Şerit dört kez yeniden tanımlandı. Bağ bir beyan; kesmede aynı nesnenin aynı yerde olduğunu hiçbir şey denetlemiyor | SDK'da `carry` (A4.3), bağ doğrulaması (linter adımı) |
| T4 | İşaretin giriş ve çıkış yuvası yok, opaklık ve renk anahtar karesi yok | Çubuklar "yanarken" belirmek yerine ani giriyor. Yeşil band beyaz gövdeye kesmede dönüyor, geçiş canlandırılamıyor | Motor: `mark@2`, opaklık ve renk kanalı (P9 ya da A3.x) |
| T5 | Markanın hareketi (ADR 0023: "daire soldan gelir, `spring.snappy`") ifade edilemiyor: anahtar karede yay yasak (bilinçli), işaretin yay alan yuvası yalnızca `cover` ("kadrajı örter") | Daireyi ve parıltıyı `cover` ile 1 px'ten büyüttüm: yuvanın anlamını zorlayan bir kullanım | Motor: `mark@2`'nin `enter` yuvası |
| T6 | Uzun kamera ve ortam eğrisi token'ı yok: `ease.glide` en çok 780, `ease.layout` 700, `ease.exit` 700 ms. `HRK-11` kamerada 1 sn'den uzununa izin veriyor | Yavaş itiş yazamadım; durağan tuttum (`HRK-23` riski) | 3.3c (T18'in ölçümüyle kamera token'ları), kütüphane |
| T7 | Tasarım pikseli tam sayı (`spec/01` §5); ADR 0023'ün dairesi 47,4 birimde | Simgenin parçaları en çok 0,5 px kaydı | Bilinen kural; beynin bilmesi gerekiyor (kart) |
| T8 | Metnin y'si cap ortası; farklı boyları taban çizgisinde hizalamak fontun cap yüksekliğini ister | Fontun ikilisinden OS/2'yi okudum. Beyin font ölçüsü almıyor | Kart (A4.3); şema 2'nin `align` ve `gap`'i SDK'ya gelince (A4.3) |
| T9 | `bridge_from` kaynaktan yalnızca yatay kayıyor | "218" şeridin altından değil, yaklaşık 540 px yandan kayarak açılıyor | P9 (köprü morfu) |
| T10 | Sayaç (T22), üstü çizme (T08) ve gerçek arayüz bileşeni yok | "218" sayamıyor; arayüzün hash raporu paneli gösterilemedi. Özellik filmi gerçek arayüzsüz kaldı (`MRK-08`) | P10 (varlık ustalaştırma), P9 |
| T11 | Varlıkların hash'i boş (A4.2 bulgu 12) | BLAKE3'ü kendim hesaplayıp belgeye elle yazdım | A4.3 (beynin varlık deposu), P10 |
| T12 | SDK'nın 6 kurucusu; motorun 11 primitifi | `focus@1` ile itiş, `text@2` ile vurgu yazamadım | A4.3 (kurucular; 0058'e ek ADR) |
| T13 | Veriyi geometriye bağlamanın yolu yok: tablo varlığı (ADR 0089) SDK'da değil | Kare sayısını ve aralığı Python'da sabitledim | A4.3 (şema 2 doğuşu; A1.5 notu) |
| T14 | Kare yok | İki render turu olmadan saniye işaretlerini ve etiket boşluklarını göremezdim | §5 G1 |

## 3. Beynin süreci ile tasarımcının süreci

| Karar | Tasarımcı (bu oturum) | Beyin bugün | Fark |
|---|---|---|---|
| Vaat, anlatı sözleşmesi | İlk iş | Yönetmen; iyi yazıyor (film-1'in sözleşmesi tekrarlanabilir bir cümle) | yok |
| Rotalar ve ıraksama | Tek rota (kendi brief'im) | Üç rota, tipiklik tahmini; ama boru hattı ilk rotayı seçiyor | küçük |
| Veri envanteri | `proof.ts`'yi buldum | Yok; veri uydurdu | **büyük** |
| Anahtar görüntü | Her şeyden önce | Yok (stil karesi şemada yok) | **büyük** |
| Fizibilite | Motoru okudum, metaforu ona göre seçtim, eksiği el işiyle kapattım | Yönetmen ve sanat yönetmeni kütüphaneyi yalnızca kelime listesi olarak görüyor; hareket tasarımcısı sessizce ikame ediyor | **büyük** |
| Mekân: ızgara, ölçek, odak boyu | Nesneden gelen eksen, 4 boy, cap hizası | Yok; 10/14 metin 960'ta | **büyük** |
| Zaman: vuruş, okuma pencereleri | Betikten önce, tabloda | Vuruş var; okuma süresi çözücüde, sonradan | küçük |
| Kamera ve çerçeveleme | Yakın / geniş, ölçekte kesme, elle geri çekiliş | `camera_move` beyanı | **büyük** |
| Bağ | Taşınan nesne, aynı yer ve boy | Beyan; iki kez yeniden tanımlanmış zemin | orta |
| Bakmak ve düzeltmek | İki tur, bir düzeltme | Yok; derlenince bitti | **büyük** |
| Ses | Yok | Yok | ikimizde de eksik (A5) |

**Sıra da farklı.** Tasarımcı resimden zamana, zamandan koda gider. Beyin cümleden koda gider; resim, varsa, en sonda ve tesadüfen oluşur.

## 4. Opus'un gücünü kullanma planı

Bu belgeyi yazan model, beynin her rolünde çalışan modelin kendisi (Opus 5.5). Yazdığım film, aynı modelin araç verildiğinde ne yapabildiğinin kanıtı. Yapamadığı her şey bir araç eksiğinin kanıtı.

1. **Kod sahneyi kursun, yalnızca imza anını değil** [görüş]. Bu oturumda en çok işe yarayan şey, veriden geometri üreten 40 satırlık bir betikti (`uret.py`: 240 çubuk, aralık, işaretler). Bu, ADR 0052'nin "veri varlığından geometri"sinin ta kendisi; mantık modülü `content` kanalında vektör döner (P5).
   - Öneri: A4.3'ün ilk kodlu primitifi, panodaki çizilemeyen nesneler olsun. Tarif şöyle: "filmin nesnesi: şerit, halka, kart, satır". İmza anı turnuvası bunun üstüne gelir.
   - Kütüphanede karşılığı olmayan her pano öğesi bir kodlu primitif işi açar. Ya da yönetmene geri döner: sessiz ikame yok.
2. **Gözler: kareler araç olsun.** Opus çok kipli. Tasarımcının işi çizip bakmaktır; beyin bakamıyor. Önerilen beşinci dönüş `frames` (ADR 0100):
   - olay tabanlı föy: her hareketin başı, ortası, sonu ve her kesmenin iki yanı;
   - bir de 1:2 kesitler (§8.3).
   - Hareket tasarımcısı panoyla yan yana bakar. Yazar öz eleştiri yapar, ama şampiyonu seçmez (ADR 0053).
3. **Direktif: yaratıcı zanaat.** Bugünkü zanaat dosyaları neyin yanlış olduğunu söylüyor (eşik listeleri); nasıl sahneleneceğini söylemiyor. Yeni bir zanaat dosyası öneriyorum: `craft/staging.md`, [taslak](../directives/drafts/craft/staging.md). İçeriği:
   - önce anahtar görüntü;
   - nesne yazıdan önce;
   - ölçek ve odak;
   - nesneden gelen eksen;
   - bağ bir nesnedir;
   - okuma pencereleri betikten önce;
   - bakmadan bitti deme.

   Her kural gerekçesiyle (`direktif-mimarisi.md` §3).
4. **Az örnekle öğretme: altın filmler.** İki üç iyi örnek yirmi kuraldan çok şey öğretir. Hareket tasarımcısı direktifinin örneği jenerik arketipi öğretiyor; yerine bu filmin bir kesiti önerildi ([taslak](../directives/drafts/roles/motion-designer.md)). Katman 4 ya da 6'ya "altın film" kartları girer. Her kart şunları taşır:
   - brief → pano → çekim listesi → betik eşlemesi;
   - föy;
   - neden işe yaradığı.

   Adaylar:
   - Bu film.
   - A3.4'ün elle kuracağı 0001 54–67 bölümü.
   - Örnek 03'ün betiği, 0001 54–67'nin markasız hali.

   Kart vision ile okunur: föy, betik kadar önemli.
5. **Eleştirmen döngüsü** (ADR 0053, A4.4). Eleştirmen şunları görür: kareler, pano, aynı türden anın emsal föyü. Yazarın betiğini görmez. Her turda en zayıf halkaya, tek boyuta bakar.
   - Panodan sapma, telemetrinin sınır kutusundan ölçülür (A3.2'nin telemetrisi "ekran sınır kutusu"nu zaten veriyor).
   - "Odak elemanı kadrajda kaybolmuş" gibi bulgular ölçüm olur, his olmaz.
6. **His sözlüğü** (A9). Şimdi değil. Ama staging taslağı brief sıfatlarının hangi pano kararlarına dönüştüğünü davranış olarak yazar, sayı vermeden: "sakin", daha az kesme ve daha uzun tutuş demektir. Sayıları tasarımcılar ve tercih verisi verir (`cozumler.md` Y9.3).

## 5. Sıralı boşluk listesi ve öneriler

Sıra, film-1'in "alakasız"lığına etkiye göre [görüş].

| # | Boşluk | Tür | Öneri | Adım | Nasıl ölçülür |
|---|---|---|---|---|---|
| G1 | Beyin kareyi görmüyor | gözler | `frames` dönüşü: yerel render'dan olay tabanlı föy ve 1:2 kesit. "Bitti" = kabul + lint + panoyla öz eleştiri turu (bilgi taşıyan bulgu ya da açık "değişiklik yok") | ADR 0100 → **A4.2b** (önerilen yeni adım) ya da A4.3 görev 2'nin parçası (render'ın beyinden çağrılması zaten orada karar) | Öz eleştiriden sonra düzeltme oranı; v1 ↔ v2 kör A/B (§7) |
| G2 | Pano ve fizibilite yok; plan mekân taşımıyor | plan | `Board` yapılandırılmış çıktısı (sanat yönetmeni, stil karesinin tipli hali); fizibilite kapısı çekirdekte: her öğe bir primitife, bir kodlu primitif adayına ya da sağlanmış bir varlığa eşlenir, eşlenmeyen geri döner | ADR 0100 → A4.2b; şema `atelier-perception::agent` | İkame sayısı 0; panodan sapma (sınır kutusu) |
| G3 | Nesne kelimeleri yok: şekil, kontur, görsel | kelime | Kısa vadede kodlu primitifin vektör çıkışı ve SDK'da kodlu kurucu. Orta vadede veri primitifi `shape@1` (dikdörtgen, yuvarlak köşe, çizgi, elips; dolgu ve kontur) ve render'da kontur | A4.3 (görev 1, 5); P9 ya da ayrı motor adımı (koordinatör) | Planlanan nesnelerin çizilen payı |
| G4 | Kamera ve grup dönüşümü yok | kelime | 3.3c'nin kamerası; SDK kurucusu; panoda çerçeve alanı (geniş, yakın, ölçek) | 3.3c → A4.3 (SDK); ADR 0100 (pano) | `camera_move` beyanı ile ölçülen kamera hareketi arasında fark yok |
| G5 | Veri uyduruluyor | veri, direktif | Veri gibi görünen her metin (sayı, hash, tarih, ad) brief'ten, tablo varlığından (ADR 0089) ya da üründen gelir; yoksa çizilmez. Yönetmen bir veri envanteri yazar | Direktif taslakları → A4.2b; linter (`GRS-16`'nın kaynaksız veri satırı) | Uydurma veri sayısı 0 (§7'de elle sayılır) |
| G6 | Kompozisyon ve zevk linter'ları yok | ölçüm | `GRS-09`, `MRK-01`, `HRK-21`, `HRK-23`, `SRK-06`; odak elemanının sınır kutusu; bağ doğrulaması (taşınan öğe kesmede aynı yer, boy ve renk); kamerasız `camera_move` bağsız sayılır | A3.2'nin devamı bir linter adımı (`crates/atelier-perception`; koordinatör) | film-1 bu kurallarla en az üç uyarı almalı (testin fikstürü) |
| G7 | Direktif jenerik arketipi öğretiyor; yaratıcı zanaat yok; A4.2'nin üç açığı | direktif | `craft-staging@1`, `motion-designer@2`, `director@2`, `art-director@2` taslakları ([`directives/drafts/`](../directives/drafts/README.md)); `f.lock` çıkar, `f.palette`'in imzası örneklenir, `noUnusedLocals` söylenir | A4.2b ya da A4.3'ün direktif sürümü; direktif CI'ı | Direktif CI'ı (model yazar) ve §7 |
| G8 | Altın film ve emsal föyü yok | zevk | Altın film kartları (bu film, A3.4'ün bölümü, örnek 03); katman 6'ya seçilen emsalin föyü | A4.2b (kartlar), A3.4 (ikinci altın film), A4.3 (`evals/golden`) | §7 |
| G9 | Katman çekimler arasında taşınamıyor | kelime | SDK'da `shot.carry(layer)`: bir katmanın son durumunu sonraki çekime aynı parametrelerle ve bağla taşır. Uzun vadede film düzeyinde katman (şema) | A4.3 (SDK); şema kararı ileride | Bağ doğrulaması (G6) |
| G10 | Kanallar: işaretin giriş ve çıkışı yok, opaklık ve renk anahtar karesi yok | kelime | `mark@2` (`enter`, `exit`; yay alan büyüme), opaklık her primitifte canlandırılabilir; renk karışımı (`Paint::mix`, `text@2`'de var) bir kanal olarak | P9 ya da A3.x (koordinatör) | ADR 0023'ün kilit hareketi doğrudan yazılabiliyor |
| G11 | Uzun kamera ve ortam eğrisi token'ı yok | kelime | Kamera token'ları T18 ve 0008'in uzun itişlerinden ölçülür (`ease.camera_*`) | 3.3c / A3.4 | `HRK-11`'in kamera bandında token var |
| G12 | Kart eksik: 6 primitif, "çizemediğin" listesi yok, yalnız hareket tasarımcısına gidiyor | plan | Kart 11 primitifi ve her birinin `when` / `not_when`'ini taşır; "bugün çizilemeyenler" listesi yönetmene ve sanat yönetmenine de gider; font ölçüleri (cap, x yüksekliği, advance) | A4.2b (`context.ts`) | Fizibilite retleri |
| G13 | Gerçek arayüz yok; özellik filmi yazılamıyor | kelime | P10'un ustalaştırılmış arayüz bileşeni | P10 (kurucunun "ürün özelliği filmi" testinin ön koşulu) | `MRK-08` uyarısı 0 |
| G14 | Durma ölçütü "derlendi" | ölçüm | G1'in "bitti"si; şampiyon/rakip A4.4'te | A4.2b, A4.4 | Tur başına bilgi taşıyan bulgu |
| G15 | Rota seçimi sabit ilk rota | plan | Demoda kurucu seçer (⏸); otomatik koşuda fizibilitesi en yüksek rota ve ayrıca `low` rota birlikte | A4.2b | §7'de rota başına sonuç |

**A4.2b önerisi.** G1, G2, G5, G7, G8, G12, G14 ve G15 P7, P9 ve P10'u beklemiyor. Bunlar film-1'i "alakalı" yapacak işlerin çoğu. A4.3 ise bağımlılık notuna göre P7, P9 ve P10'dan sonra başlıyor. Bu yüzden bunların ayrı bir adımda, hemen ve ölçülerek yapılmasını öneriyorum: **A4.2b · Beyin v2**. İçeriği: pano, fizibilite kapısı, kareler, kart, direktif sürümü, altın film kartları. Kodlu primitif ve turnuva A4.3'te kalır.

Bu bir öneri: koordinatörün ve kurucunun kararı. Kabul edilmezse aynı maddeler A4.3'ün görevlerine eklenir (A4.3 promptundaki ek bölüm her iki yolu da yazıyor).

## 6. Beynin yeni boru hattı taslağı (v2)

```
brief
 0. Anlama · yönetmen
    ürün gerçekleri, veri envanteri (brief, marka kiti, tablolar): neyi kanıtlayabiliriz, neyi gösteremeyiz
 1. Rotalar ×3 · yönetmen
    tipiklik + her rotanın ekrandaki nesneleri ve çizilebilirlik notu (kart)                     ⏸ kullanıcı seçer
 2. Anlatı, vuruş ızgarası, heyecan eğrisi, çekim listesi · yönetmen
    süreler vuruşta; her okunan metnin penceresi önceden hesaplı (TYP-01); kesmeler ızgarada
    kapılar: ürün takası (ADR 0054), okuma bütçesi, ritim (SRK-06)
 3. Görünüş + pano · sanat yönetmeni
    token'lar, kimlik; her çekim için bir anahtar kare: öğeler (tür, ne gösterdiği, primitifi),
    yer (kanvas çizgileri, ADR 0088), boy (yüksekliğin yüzdesi), renk rolü, çerçeve, taşınan öğe
    kapı: fizibilite. Eşlenmeyen öğe ya yeniden sahnelenir (2'ye döner) ya kodlu primitif işi açar (4)
 4. Nesneler ve veri · hareket tasarımcısı
    eksik nesneler için kodlu primitif ya da vektör varlık (A4.3); tabloların bağlanması; varlık hash'leri
 5. Betik · hareket tasarımcısı
    SDK (kamera, şema 2–3, kodlu kurucu). Dönüşler:
    tsc → kabul → lint → telemetri ve pano farkı (sınır kutusu, odak boyu, bağ) → KARELER (föy, 1:2 kesit)
    öz eleştiri: pano ve emsal föyüyle yan yana; bilgi taşıyan bulgu yoksa durur (ilke 10)
 6. Eleştirmen · A4.4 (kör, iki sıra, yazarı görmez; en zayıf halka, tek boyut)
 7. Şampiyon/rakip, cırcır · A4.4 → kullanıcı
```

**Masaüstünün tıkla-söyle yolu.** A7.4, beyne ince bir giriş ekliyor (`src/suggest.ts`, koordinatörün notu, 2026-10-25). Bu giriş var olan editör rolünü ve araç döngüsünü kullanıyor, belgenin üstüne ham operasyon yazıyor. Bu yol da bugün değişikliğin karesini görmüyor. v2'nin iki parçası ona da uygulanır:
- **Kareler:** düzenlemenin kapsamındaki karelerin önce/sonra föyü.
- **Fizibilite notu:** istenen değişikliği motor çizemiyorsa yerine başka bir şey konmaz, söylenir.

Yolun kendisi A7.4'ün kararıdır; boru hattı önerileri A4.3'e gider.

**Maliyet** [tahmin]:
- v1'in filmi 13 çağrı, 2,07 USD (A4.2 §6).
- v2 bunun üstüne panoyu (1–2 çağrı), en çok iki kare turunu (görsel girdi) ve yeniden yazımları ekler. Film başına 4–6 USD [tahmin].
- Render yerel süreçte ve ücretsiz. Bu filmin bir karesi, sürecin açılışı dahil, 0,11–0,15 sn sürüyor; kapılarla tam film ise 192 sn [ölçüm]. Bu yüzden döngüde tam film değil, yalnız föy.

## 7. "İyileşti" nasıl ölçülür (A4.4'e girdi)

**Önceden yazılır, koşudan önce commit'lenir** (ADR 0053 §6; A4.2'nin düzeneği gibi).

- **Brief seti (8):**
  - film-1'in brief'i (marka, metafor);
  - bu oturumun brief'i (özellik, veri);
  - iki marka brief'i;
  - iki tipografi ya da lansman brief'i;
  - P10'dan sonra arayüz varlıklı iki özellik brief'i.
- **Kollar:**
  - **A:** beyin v1, donmuş commit.
  - **B:** beyin v2 (§6).
  - **C:** yalnız ilk iki brief için tasarımcı filmi, çapa.
  - **D:** Claude Motion (A4.5'in kuzey yıldızı; bu ölçümde değil).
- **Birincil soru**, kör ve iki sırayla sorulur: "Hangisi brief'in istediği filmi anlatıyor ve bir motion designer'ın elinden çıkmış gibi?" Kurucunun yöntemiyle, emsalin aynı türden anıyla yan yana gösterilir.
- **Yargıçlar:** model yargıcı taze bağlamda ve yazarı görmez; en az biri farklı aileden; kalibrasyon kapısı (A4.4). İnsan paneli: kurucu ve en az iki tasarımcı.
- **Güç:** %60'a %40 fark için ≈ 194 bağımsız karşılaştırma (ADR 0053). Örnek düzenek: 8 brief × 4 tohum × 2 kol = 64 film → 32 çift × 6 yargıç (3 model, 3 insan) = 192, iki sırayla.
- **İkincil ölçüler**, yargıçsız ve deterministik:

  | Ölçü | Beklenen yön |
  |---|---|
  | `GRS-09` payı | düşer |
  | Nesne katmanı payı | yükselir |
  | Odak elemanının sınır kutusu, yüksekliğin yüzdesi | yükselir |
  | `HRK-21` payı | ≤ %60 |
  | Doğrulanmış bağ payı (G6) | yükselir |
  | Uydurma veri sayısı | 0, zorunlu |
  | Fizibilite ikamesi | 0, zorunlu |
  | Kabule kadar deneme, çağrı, USD, duvar saati | raporlanır |
- **Kurucunun ikili sorusu:** "Bu film istediğimle alakalı mı?" Film başına evet ya da hayır.
- **Karar:** B, A'nın yerini yalnızca şu koşullarda alır: Bradley–Terry gücünün aralığı eşitliği dışarıda bırakır (cırcır), L1'de gerileme yoktur, uydurma veri ve ikame sıfırdır.
- **Maliyet** [tahmin]: 64 film × 4–6 USD ve yargıç çağrıları ≈ 200–300 USD. Ücretli koşu kurucu onayı ister: koordinatör üzerinden.

## 8. Motorun ve kapıların bulguları

Bu bölümün işi `crates/`'te; bu oturum dokunmadı.

1. **Yay kuyruğu durağan kareyi bitirmiyor** [ölçüm].
   - Ad 11,4 sn'de (684. kare) oturuyor. Kilidin "durağan" tutuşunda kareler 695. kareye kadar her karede değişmeye devam ediyor; sonra 699–710, 718, 719, 723, 731 ve 808–850 arasında 14 karede daha değişiyor (render kaydının kare hash'leri).
   - Neden: `spring.snappy`'nin (T 0,5 sn, zıplama 0,15) kuyruğu 8 bitin altında oynuyor. H.264 bunları aynı karelere çözüyor, `cadence` kapısı da "kod çözmede tekrar" diye kalıyor.
   - Sonuçlar:
     - Kapı yanlış pozitif veriyor.
     - Durağan bir kilidin kareleri hiç aynılaşmıyor; içerik adresli önbellek onları paylaşamıyor.
     - "Dokunulmayan piksel" kanıtının durağan aralıkları da gürültülü.
   - film-1'de görülmedi, çünkü grenli zemin her kareyi zaten değiştiriyordu.
   - Öneri: yayın algısal süresinden sonra değer, yarım kodun altında kalan farkta hedefe oturur. Ya da kapı, render edilen fark kodlayıcının nicemlemesinin altındaysa tekrarı kabul eder. Karar motorun (A3.x ya da 3.3c'nin bitişiğinde) ve ADR ister.
2. **`SRK-01` beyanı sayıyor.** Kamerasız belgede `camera_move` bağlı geçiyor (G6).
3. **Küçültülmüş föy ince deseni siliyor** [ölçüm]. 6 px'lik çubuk aralığı 1:3 küçültmede düz gri görünüyor; tam çözünürlükte keskin. Görsel eleştirmen küçük föy görürse doğru kareyi kusurlu sanar. Föy 1:2 kesit taşımalı (ADR 0100).
4. **Bit hızı:** grensiz bu film 2,43 Mbit/sn, grenli film-1 338 Mbit/sn. ADR 0078'in yeniden açma koşulu gren filmlerine özgü (A3.3 §5'in notu).

## 9. Bilinçli olarak yapmadıklarım

- **Ücretli model çağrısı yok.** Beyin v2 koşturulmadı; §7 bir düzenek önerisi. Model olarak ben yazdım; kanıt film ve takılma listesi.
- **Kod değişikliği yok:** `crates/`, `spec/`, `apps/`, `services/api-brain/src`, `packages/sdk/src`, `fonts/` değişmedi. Önerilerin hepsi belge, taslak ya da ADR.
- **Direktifler yayına girmedi.** Taslaklar `directives/drafts/`'ta; `loadSet` onları okumaz, set hash'i ve rol sürümleri değişmedi. Benimsenmeleri direktif CI'ından geçer (README'de adımlar).
- **Ses yok.** İki filmde de ses kararı yok (A5).
- **Final videolar depoya girmedi.** Bu filmin 4,4 MB'lık videosu ve kapı raporu yalnız bu makinede. Belgeye föyler girdi: kendi filmimin 58 KB'lık PNG'si ve film-1'in 23 KB'lık JPEG'i.
- **Azaltılmış hareket çözümü yazılmadı** (A3.5).

## 10. Yeniden üretmek

1. **Varlıklar.** `python3 docs/beyin-incelemesi/varliklar/uret.py <klasör>`. BLAKE3 değerleri:

   | Dosya | BLAKE3 |
   |---|---|
   | `strip.svg` | `6a59500e…` |
   | `segment.svg` | `3774d1d9…` |
   | `simge-daire.svg` | `38554b21…` |
   | `simge-govde.svg` | `b3ded5d3…` |
   | `simge-parilti.svg` | `de3cf76a…` |
   | Hanken Grotesk | `cd9f2c17…` |
   | IBM Plex Mono | `a9cfd501…` |

2. **Belge.** Betiği SDK ile derle (`runScript`). Doğuşu `atelier-doc-apply`'a ver; kabul edilen belge `111a50f7…`. Varlık hash'lerini belgeye yaz: beyin bugün bunu yapmıyor (T11).
3. **Kareler ve film.** `atelier-render-worker <belge> <kare|film> <çıktı> <fontlar> <svg'ler>`.
