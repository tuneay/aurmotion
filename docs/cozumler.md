# Yetersizlikler ve En İyi Çözümler

> `docs/mimari.md` §1'de Claude'un motion design'da yetersiz kaldığı yerleri sıraladık. Bu belge her biri için **programın yapabileceği en iyi çözümü** tasarlıyor.
> İlke: Modelin yapamadığını modele zorlamak yerine, **programın** yapmasını sağla. Claude'a ancak en iyi yaptığı işi bırak: anlamak, karar vermek, yaratmak, eleştirmek.

Her başlık şu yapıda: **Sorun → Kök neden → Çözüm → Nasıl ölçeriz → Faz.**

---

## Y1. Hareketi göremiyorum

**Sorun:** Tek tek kareleri görebiliyorum ama zamanı algılamıyorum. Takılma, çakışma, mekanik zamanlama ve yanlış tempo fark edilmeden kalıyor.

**Kök neden:** Video bir zaman sinyali; benim girdim ise durağan görüntü ve metin.

**Çözüm: "Hareket telemetrisi". Hareketi resimden değil, veriden okumak.**

1. **Telemetri çıkarımı.** Motor, her eleman için kare başına transform değerlerini (konum, ölçek, dönüş, opaklık, bulanıklık), ekran sınır kutusunu, görünürlüğü ve z-sırasını kaydeder. IR bizim olduğu için bu **render etmeden, analitik olarak** hesaplanır: saniyeler sürer.
2. **Hareket analizörü** (deterministik kod) telemetriden şunları çıkarır:
   - Hız, ivme ve sarsıntı (jerk) eğrileri. Ani sıçramalar ve beklenmedik duruşlar işaretlenir.
   - **Easing sınıflandırması:** Her hareketi bilinen easing ailelerine uydurur ("expo-out", "lineer", "yay"). Lineer hareket istisna değilse uyarı verir.
   - **Ekran hızı:** Piksel/kare cinsinden. 60 fps'te keskin kenarlı hızlı kaydırmalar stroboskop etkisi yapar; eşik aşılırsa hareket bulanıklığı veya yavaşlatma önerilir.
   - **Koreografi sağlığı:** Aynı karede başlayan eleman sayısı, kademeli gecikmelerin dağılımı (birebir eşit aralık mekanik görünür), örtüşen hareket oranı (biri bitmeden diğeri başlıyor mu?).
   - **Dikkat zaman çizelgesi:** Her an en çok hareket eden veya kontrastı en çok değişen eleman, gözün gideceği yerdir. Aynı anda birden fazla güçlü odak varsa "dikkat çatışması" raporlanır.
   - **Okuma süresi:** Ekrandaki metin, kelime sayısına göre okunacak kadar kalıyor mu?
   - **Süreklilik:** Sahne sınırlarında bir eleman devrediliyor mu, yoksa her şey kaybolup yeniden mi beliriyor?
   - **Kadraj:** Güvenli alan ihlali, istenmeyen çarpışma (sınır kutusu kesişimi), kadraj dışına taşma.
3. **Hareket şartnamesi.** Analizör sonuçları benim en iyi anladığım dile, yani metne çevrilir:
   > "0,40–0,95 sn: kart 0,92→1,00 ölçekleniyor, expo-out, tepe hız 0,45 sn'de. Başlık karttan 120 ms sonra giriyor. 0,60 sn'de 4 eleman aynı karede başlıyor ⚠."

   Dil üzerinde akıl yürütmede çok güçlüyüm. Hareketi bu dile çevirmek, görme eksikliğimi büyük ölçüde kapatır.

   **Tek dil, şartname farkı** (2026-10-24): Şartname bir Rust tipidir ve TypeScript'e üretilir. Yönetmen çekimi aynı şemayla **planlar** (hedef), analizör aynı şemayla **ölçer**, eleştirmen aynı şemayla **eleştirir**. Derleme döngüsü hedef ile ölçüleni otomatik karşılaştırır; fark bir kusur listesi olarak bana test raporuyla döner (`mimari.md` §3.5, [ADR 0051](adr/0051-film-yazim-sdk.md)). Telemetri render istemediği için bu rapor beyinde saniyenin altında üretilir.
4. **Görsel özetler** (vision için):
   - **Koreografi şeridi:** Her eleman bir şerit; giriş, çıkış ve easing şekli üzerinde. "Her şey aynı anda" sorunu tek bakışta görünür.
   - **Onion-skin / iz görüntüsü:** Bir elemanın yolu, hayalet karelerle tek bir görselde.
   - **Olay tabanlı film şeridi:** Eşit aralıklı kareler yerine her animasyonun başı, ortası, sonu ve her kesmenin bir kare öncesi/sonrası.
   - **Hız eğrisi grafikleri.**
5. **Piksel denetimi.** IR'ın göremediği şeyler için (shader'lar, video kaynakları, bulanıklık) gerçek render üzerinde ölçüm yapılır: kareler arası titreme, luma sıçraması ve **gradyan bantlaşması**. Bantlaşma özellikle H.264 sıkıştırmasından sonra ortaya çıkar; emsallerdeki film greni bunu da çözüyor.
6. **Emsalle yan yana.** Aynı tür an (açılış, logo kilidi, UI demosu) için bizim film şeridimiz ve emsalin film şeridi aynı görselde gösterilir.

**Nasıl ölçeriz:** Analizörün işaretlediği sorunlar ile insan panelinin işaretledikleri ne kadar örtüşüyor? Yanlış pozitif oranı.
**Faz:** 1

---

## Y2. Duyamıyorum

**Sorun:** Ses ya hiç yok ya da görüntüyle ilgisiz çalıyor.

**Kök neden:** Sese doğrudan erişimim yok, ama ses tamamen ölçülebilir bir sinyal.

**Çözüm: "Ses partisyonu". Sesi notaya çevirmek.**

1. **Müzik analizi:** Tempo, vuruş ve ölçü başı ızgarası, bölümler (giriş, yükseliş, doruk, çözülüş), enerji eğrisi, frekans bantları ve doğal "nefes" noktaları JSON partisyona dönüşür. Gerektiğinde spektrogram görseli de üretilir.
2. **Etiketli SFX kütüphanesi:** Her ses dosyasının künyesi olur: kategori, alt tip, süre, **transient tepe noktasının ofseti**, zarf (atak/sönüm), parlaklık, ağırlık ve LUFS. Sesi dinlemeden künyesinden seçerim; bir besteci de orkestrasyonu partisyondan yapar.
3. **Tepe hizalaması:** Ses dosyasının başlangıcı değil, **en güçlü anı** olaya hizalanır. Bir whoosh'un doruğu kesme anına düşmelidir; dosyanın başı değil. Çoğu otomatik sistem bu ayrıntıyı kaçırıyor.
4. **Görüntü-ses enerji korelasyonu:** Telemetriden bir "görsel enerji eğrisi" (hareket miktarı ve kesme yoğunluğu) çıkarılır ve müziğin enerji eğrisiyle karşılaştırılır. Korelasyon düşükse rapor "müzik başka bir film için çalıyor" der.
5. **İki yönlü senkron çözücü:** Kesmeler önce ±k kare toleransla en yakın vuruşa çekilir; görüntü esner. Bu yetmezse müzik stem'leri ölçü sınırlarından kesilip uzatılarak görüntüye uyarlanır. Bu bir kısıt optimizasyonu: en az kaydırma, ama en kısa çekim süresi ve okuma süresi kurallarını bozmadan.
6. **"Nefes → vuruş" otomasyonu:** 0001'de ölçtüğümüz desen bir kurala dönüşür, ama ikiye ayrılmış haliyle. **Çukur esnektir:** Büyük bir kesmeden önce müzikte doğal boşluk yoksa 200–600 ms'lik otomatik ses çukuru (ya da filtre süpürmesi) oluşturulur. **Vuruş keskindir:** Kesmeye konan vuruşun geçici tepesi görüntüden en fazla 20 ms önde, 60 ms geride olabilir (`SES-08`; yayın standartlarından türetildi). Seslendirmeli filmlerde kesmeler, konuşmanın nefes aralıklarına oturur (0003 ve 0005'te ölçüldü).
7. **Maskeleme ve yoğunluk koruması:** Aynı frekans bandında 80 ms içinde iki SFX olmaz. Saniyedeki olay sayısının bir üst sınırı vardır. Aynı örnek art arda çalmaz (sıralı varyasyon ve ± perde).
8. **Miks otomasyonu:** Seslendirme varsa müzik zaman damgasıyla **önceden** 6–12 dB kısılır. Loudness profillere göre uygulanır (web/sosyal −14 ±1, podcast −16, EBU −23 LUFS); true peak hedefi −1,5 dBTP, sert sınır −1,0. Ölçüm AAC kodlamasından sonra yapılır (`docs/mimari.md` §3.4).
9. **İnsan kulağı:** Final öncesinde bir insan kısa bir dinleme kontrolü yapar. Sonucu tercih verisine gider.

**Nasıl ölçeriz:** Kesme-vuruş sapması (−20/+60 ms penceresi), SFX-olay sapması, loudness profil sapması, görüntü-ses korelasyonu.
**Faz:** 2

---

## Y3. Ortalamaya çekim (slop'un asıl kaynağı)

**Sorun:** Güçlü bir yönlendirme yoksa "ortalama iyi"ye kayıyorum: mor gradyan, cam efekti, her şey ortada, eşit kademeli giriş.

**Kök neden:** Belirsizlik karşısında en olası çıktı en sıradan çıktıdır. Anthropic buna "dağılımsal yakınsama" diyor. Bir varsayılanı yasaklamak da yetmez: model bir sonraki en olası varsayılana kayar (Inter yasaklanınca Space Grotesk). Çerçeve varsayılanları da aynı etkiyi yapar: hiçbir şey yapmamak bizi Apple'dan uzaklaştırır.

**Çözüm: "Kısıtlı yaratıcılık, emsale çapalama, kasıtlı farklılaşma."**

1. **Emsal çapalama:** Her proje, kütüphaneden etiketlerle 2–3 emsal seçer. Ajanlar bunların kırılımlarını, kontak föylerini ve teknik kartlarını alır. Bunlardan bir **stil DNA'sı** (palet ilişkileri, tipografi oranları, hareket temposu, kopya yoğunluğu) çıkarılır ve hedef olarak konur.
2. **Primitive tabanı:** Serbest animasyon yazılmaz; imzalı primitifler, izin verilen parametre aralıklarıyla kullanılır. Slop'un çoğu serbest alanda doğuyor.
3. **Önce ıraksa, sonra yakınsa:** Aynı fikrin N kopyası yerine **3 farklı yaratıcı rota** üretilir (farklı görsel metafor, farklı anlatı açısı). Model rotaları olasılıklarıyla birlikte önerir; düşük olasılıklı ama brief'e uyan bir rota bilinçli olarak seçeneklere girer. Kullanıcı ya da hakem bir rota seçer, derinleşme ondan sonra başlar.
4. **"Ürün takası testi":** IR'da her çekimin `product_truth` alanı zorunludur: bu çekim ürünün hangi gerçeğini gösteriyor? Ürün adını başka bir ürünle değiştirdiğinde hâlâ geçerli olan çekim jeneriktir ve reddedilir. Slop'u yakalamanın en basit, en güçlü testi bu.
5. **Kopya özgüllüğü:** Boş kalıp ifadeler yasak listesindedir. Kopyada ürüne özgü isim, rakam ve eylem oranı ölçülür.
6. **Slop linter'ı, slop eleştirmeni ve "slop müzesi":** Kütüphanede çıta-C örnekler, eleştirmenlere neyin yanlış olduğunu öğretir.
7. **Şablon benzerliği uyarısı (ileri faz):** Üretilen kareler, bilinen jenerik şablon estetiğine görsel olarak çok yakınsa uyarı verilir.

**Nasıl ölçeriz:** Kör testte "bunu yapay zekâ mı yaptı?" sorusuna "evet" diyenlerin oranı. Slop linter ihlali her zaman 0.
**Faz:** 0 (primitive tabanı ve linter), 1 (eleştirmen ve çapalama)
**Karar:** 3, 4 ve 7 eleştirmen yargısı değil **kapıdır**: rotalar tipiklik tahmini taşır ve en az biri düşük tipiklikli olur; ürün takası testi geçemeyen çekim reddedilir; benzerlik portföy düzeyinde ölçülür ([ADR 0054](adr/0054-iraksama-kapisi.md)).

---

## Y4. Uzun serbest kod kırılgan

**Sorun:** 60 saniyelik tek dosyada bir yeri düzeltirken başka bir yeri bozarım.

**Kök neden:** Bağlam büyüdükçe dikkat dağılır. Serbest metin düzenlemesinin kapsamı da belirsizdir.

**Çözüm: "Derleyici mimarisi".**

1. **IR tek doğruluk kaynağıdır.** Ben tüm filmin kodunu asla aynı anda görmem; bağlamım çekim düzeyindedir.
2. **IR → motor** (çözücü ve render grafiği) bizim deterministik kodumuzdur; ara renderer yoktur ([ADR 0005](adr/0005-ara-renderer-yok.md)). Ben motoru değil, IR'ı ve gerektiğinde sözleşmeli kodlu primitifleri yazarım ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)). IR'ı da elle operasyon dizerek değil, motorun tiplerinden üretilmiş SDK ile yazdığım betikle üretirim; betik operasyona derlenir, belge tek gerçek kalır ([ADR 0051](adr/0051-film-yazim-sdk.md)).
3. **Şemaya bağlı yamalar:** Değişiklikler `strict` araç ve JSON Schema ile doğrulanır. Geçersiz bir yama motora hiç ulaşmaz.
4. **Özel bileşen kum havuzu:** Tipli prop'lar, birim testleri ve görsel regresyon için "altın kareler".
5. **İçerik adresli render önbelleği:** Her çekimin IR'ından bir hash üretilir ve kareler bu hash'le önbelleğe alınır. Değişmeyen çekim yeniden render edilmez. Bu aynı zamanda "dokunulmayan piksel değişmez" sözünün **matematiksel kanıtıdır**: hash aynıysa kareler de aynıdır.
6. **Determinizm:** Tohumlu RNG, kare-saf fonksiyonlar, sürümü sabitlenmiş fontlar ve varlıklar.

**Nasıl ölçeriz:** Düzenlemelerde kapsam dışı piksel farkı (hedef her zaman 0), yama doğrulama hata oranı.
**Faz:** 0

---

## Y5. İlk taslak final değil

**Sorun:** Tek geçişte en iyiyi bulamam.

**Çözüm: "Aşamalı üretim ve odaklı iyileştirme".**

1. **Ucuzdan pahalıya kapılar:** Brief → rota → animatik → stil kareleri → çekimler → cila → ses → final. Pahalı aşamaya ancak ucuz aşama onaylandıktan sonra geçilir.
2. **Şampiyon/rakip cırcırı:** Yeni versiyon mevcudu yenemezse atılır.
3. **En zayıf halka:** İterasyon bütçesi, en düşük puanlı çekime ve en düşük puanlı boyuta harcanır.
4. **Tek boyutlu turlar:** Aynı turda hem zamanlama hem renk düzeltilmez. Böylece bir düzeltmenin diğerini bozduğu salınım önlenir.
5. **Cila geçişi:** Finalden önce zanaat imzaları listesi otomatik uygulanır ve kontrol edilir: vurgu-oturan yazım, imlecin hedefe yavaşlayarak varması, gren, mikro gecikmeler.
6. **Durma ölçütü:** Puan platoya ulaştığında veya bütçe bittiğinde durulur.

**Nasıl ölçeriz:** Tur başına puan artışı, platoya kadar geçen tur sayısı, video başına maliyet.
**Faz:** 1

---

## Y6. Varlık üretemiyorum

**Sorun:** Fotoğraf, doku ve 3D kodla sınırlı kalıyor; sonuç düz ve plastik görünüyor.

**Çözüm: "Varlık hattı".**

1. **Shader kütüphanesi:** Grenli gradyan, akış alanı, ışık sızıntısı, parçacık. Marka renklerine bağlı; sonsuz çeşitlilik ama kontrollü.
2. **UI yeniden inşa hattı:** Ekran görüntüsü, Figma veya URL → bileşen kiti (renkler, tipografi ve bileşenler otomatik çıkarılır) → niyet belgesinde canlandırılabilir bileşenler; durumlar ayrı tutulur. Emsallerin hepsinde arayüz yeniden çizilmiş; bu hat bizim en büyük ayrıştırıcımız. Yüklenen bütün varlık türleri için genişletilmiş hali: "varlık ustalaştırma" ([`mimari.md`](mimari.md) §3.9, [ADR 0034](adr/0034-varlik-ustalastirma.md)).
3. **Fotoğraf ve video:** Kullanıcı yüklemesi veya stok kaynakları. **Tek bir LUT ile renk birliği** sağlanır (0001'deki fotoğrafların tutarlılığı buradan geliyor) ve kırpma, yüz/konu algılamayla otomatik yapılır.
4. **Üretken görseller ve video (opsiyonel):** Stil kilidine bağlı, insan onaylı, yalnızca kum havuzunda bir varlık olarak (b-roll plakası, doku döngüsü). Metin ve logo her zaman kodla üstte çizilir; üretken modeller harfleri bozuyor. Hiçbir video modeli sert bağımlılık değildir.
5. **İkonlar:** Tek bir lisanslı set. Setleri karıştırmak yasak.
6. **Fontlar:** Marka fontu veya değişken fontlar; yerleşim gerçek metriklerle yapılır.

**Faz:** 0 (shader ve UI hattının çekirdeği), 2 (fotoğraf ve video)

---

## Y7. Zevkim kalibre değil

**Sorun:** "Güzel" kararım tutarlı değil ve eleştirmenler pohpohlamaya meyilli.

**Çözüm: "Kalibre hakem sistemi".**

1. **İkili karşılaştırma, iki sırayla:** A–B ve B–A olarak iki kez sorulur, böylece konum yanlılığı elenir. Sonuçlar tutarsızsa karar "berabere"dir.
2. **Çapalı rubrik:** Puanlar emsal karelerine bağlanır ("hareket 5/5 = 0001'in 6. çekimi").
3. **Kalibrasyon kapısı:** Bilinen iyi ve kötü örneklerden oluşan bir set vardır. Yeni bir eleştirmen sürümü, ancak bu sette insan sıralamasıyla yeterli uyum gösterirse kullanıma girer.
4. **Uzman topluluğu:** Farklı uzmanlıktaki eleştirmenler birlikte çalışır; anlaşamadıklarında iş insan kuyruğuna düşer.
5. **Kör değerlendirme:** Eleştirmen hangi versiyonun yeni olduğunu bilmez.
6. **Tercih kaydı:** Rubrik ve örnekler bu kayıtla güncellenir. Yeterli veri biriktiğinde kendi küçük ödül modelimizi eğitebiliriz.

**Nasıl ölçeriz:** Eleştirmen sıralaması ile insan sıralaması arasındaki uyum.
**Faz:** 1 (temel), 4 (ödül modeli)
**Karar:** Hakem protokolü bağlayıcıdır ([ADR 0053](adr/0053-hakem-protokolu.md)): iki sıra, yazarı görmeyen taze bağlamlı yargıç, çapraz model ailesi, kalibrasyon kapısı, Bradley–Terry, önceden yazılmış istatistiksel güç. Ölçülmüş yanlılıklar (konum, öz tercih) orada kaynağıyla duruyor.

---

## Y8. Paralel ajanlar arasında tutarlılık

**Sorun:** Çekimler ayrı ajanlarca üretildiğinde stil kayabiliyor ve süreklilik kopabiliyor.

**Çözüm: "Sözleşmeli çekimler".**

1. **Stil kilidi** her ajanın önbellekli bağlamında bulunur.
2. **Çekim sözleşmeleri:** Her çekimin giriş ve çıkış sözleşmesi üretimden **önce** tanımlanır. Örnek: "Çekim 5, küreyi (960, 540) konumunda, 120 px yarıçapla, sıfır hızla devreder." Çekim ajanları paralel çalışır ama sözleşmeye uymak zorundadır; linter bunu doğrular. Böylece hem paralel üretim hem kusursuz süreklilik sağlanır.
3. **Bütünleşik eleştirmen:** Filmi baştan sona izler ve stil kaymasını yakalar.
4. **Ortak sözlük:** Primitifler ve token'lar.

**Faz:** 1

---

## Y9. Kullanıcı niyetini doğru anlamak

**Sorun:** "Şunu biraz daha güzel yap" belirsiz bir istek. Yanlış anlaşılan bir düzenleme güveni bitirir.

**Çözüm: "Niyet motoru".**

1. **Referans çözümleme:** Mekânsal (tıklanan nokta → isabet testi → eleman), zamansal (oynatıcının konumu) ve anlamsal (her elemanın insan dostu bir adı vardır: "mor küre", "ana başlık").
2. **Düzenleme taksonomisi:** Metin, zamanlama, stil, yapı, varlık, ses ve global his. Her türün kendi mekanizması ve kapsamı vardır.
3. **His sözlüğü:** "Daha premium", "daha enerjik", "daha sakin", "daha eğlenceli" gibi sıfatlar bir **parametre vektörüne** çevrilir: süre çarpanı, eleman sayısı, kontrast, kesme yoğunluğu, easing sertliği, müzik enerjisi. Sözlüğü tasarımcılar tanımlar, tercih verisi düzeltir.
4. **Belirsizlikte iki yol:** En olası yorum uygulanır, bir alternatif de yan yana gösterilir. Kullanıcı soruya boğulmaz.
5. **Düzenleme hafızası:** Verilen kararlar proje kuralına dönüşür. Mekanizma: editör ajanı yamayla birlikte o yamayı koruyan bir **iddia** yazar; iddia proje kuralı olarak saklanır ve sonraki her derlemede koşar ([ADR 0051](adr/0051-film-yazim-sdk.md)). Aynı düzeltme ikinci kez istenemez, çünkü ikinci seferde derleme durur.

**Faz:** 3

---

## Y10. Yavaş iterasyon

**Çözüm:**
- Telemetri analizi render'sızdır, dolayısıyla kontrollerin çoğu saniyeler içinde biter.
- Proxy önizleme: düşük çözünürlük ve basitleştirilmiş shader'lar, yalnızca değişen çekim için.
- İçerik adresli önbellek ve dağıtık final render.
- Tarayıcıda canlı oynatıcı: doğrudan düzenlemeler anında görünür.

**Faz:** 0–3 arasında kademeli

---

## Y11. Tipografi ve metin ayrıntıları

**Çözüm:**
- Sunucuda gerçek font metrikleriyle metin ölçümü, otomatik sığdırma, satır kırma kuralları (tek kalan kelime yasağı), optik kerning. Çok dilli destek (Türkçe karakterler, sağdan sola diller).
- Okuma süresi kuralı.
- Harf, kelime ve satır bazlı, maske tabanlı kinetik tipografi primitifleri.

**Faz:** 0

---

## Y12. Bağlam ve maliyet

**Çözüm:**
- Katmanlı direktifler ve prompt önbellekleme (bkz. `docs/direktif-mimarisi.md`).
- Ham veri yerine özet: telemetri hareket şartnamesine, ses analizi partisyona dönüşür.
- Çekim başına bağlam; rol bazında effort ayarı; çevrimdışı işler için Batch API.

**Faz:** 0'dan itibaren

---

## Y13. Tek düzelik ("Ev slop'u")

**Sorun:** Primitive kütüphanesi kalite tabanını yükseltir, ama herkes aynı primitifleri aynı şekilde kullanırsa bütün filmler birbirine benzemeye başlar. Kütüphanedeki B çıtalı üç video (0002, 0004, 0005) bunun canlı örneği: farklı markalar, hatta farklı stüdyolar, ama aynı mavi gradyan, cam efekti, parıltı ve dokusuz yüzey. Yan yana konduklarında birbirlerinin yerine geçebiliyorlar. Çıta A olan 0001 ise ilk karesinden kendisi: en iyi anları **kendi logosundan ve motiflerinden** türetilmiş.

**Kök neden:** Şablon mantığı. Kalite ile kimliğin aynı katmandan gelmesi.

**Çözüm: "Ortak gramer, benzersiz ses".**

1. **Katmanları ayır:** Kalite tabanı (zamanlama kuralları, fizik, ölçüm, slop yasakları) ortaktır. Kimlik her markaya özeldir ve ayrı bir katmanda yaşar.
2. **Marka hareket kimliği:** Marka kurulurken bir kez çıkarılır, sonra kilitlenir:
   - **Hareket kişiliği:** Kesin ve sakin mi, oyuncu mu, cesur ve editoryal mi?
   - **Marka eğrileri:** Markaya özel easing ve yay ayarları. Primitive aynı olsa bile hissi farklı olur.
   - **Tempo:** Ortalama çekim süresi, kesme yoğunluğu, nefes uzunluğu.
   - **Motif sistemi:** Logodan ve üründen türetilen şekiller, desenler ve geçişler (0001'in "II" logo morfu ve squircle ızgarası gibi).
   - **İmza geçişi:** Markanın logosundan tasarlanmış, yalnızca o markaya ait bir geçiş.
   - **Tipografi ve renk davranışı:** Metin nasıl girer, renk nasıl değişir.
   - **Ses kimliği:** Sonik logo, SFX paleti, müzik karakteri.
3. **Primitifler şablon değil, gramer:** Parametriktirler ve birleştirilebilirler. Aynı primitive, marka parametreleriyle bambaşka görünür; birleşimlerin sayısı neredeyse sınırsızdır.
4. **İmza anları kütüphaneden gelmez:** Her filmde en az 1–2 "imza anı" bulunur ve bunlar markanın kendi varlıklarından **o markaya özel** tasarlanır. Yapay zekânın gerçek kod yazdığı yer burasıdır: yeni bir primitive, yeni bir shader, yeni bir geçiş.
5. **İçerikten doğan yapı:** "Ürün takası testi" (Y3) her çekimin bu ürüne özgü olmasını şart koşar. Ürün benzersiz olduğu için hikâye de benzersiz olur.
6. **Benzersizlik bekçisi:** Her yeni film bizim **bütün geçmiş çıktılarımızla** (tüm kullanıcılar arasında) karşılaştırılır: yapı, hareket imzası ve görsel benzerlik açısından. Fazla benziyorsa farklılaşma zorunlu tutulur. Aşırı kullanılan primitive ve geçişler, seçimde "çeşitlilik cezası" alır.
7. **Logo testi:** Eleştirmenlerden biri, logo ve marka adı gizlenmiş kareleri görür ve filmin hangi markaya ait olduğunu bulmaya çalışır. Bulamıyorsa film yeterince kimlikli değildir.

**İlk saha testi:** Kütüphanedeki aynı markanın iki filmi (0001 ve 0006, ElevenLabs) karşılaştırılarak bu şablon ilk kez gerçek veriye uygulandı (`references/feature-launch/0006-elevenlabs-image-video/breakdown.md` §11). Ortaya 9 kurallık bir "ElevenLabs hareket kimliği" çıktı. Örnekler: "II" logosu metni yazan ya da silen bir araçtır ve film onunla açılıp tersiyle kapanır; sahneler morf ya da köprü elemanla bağlanır, sert kesme yalnızca anlam sınırında kullanılır; hareket kritik sönümlüdür, zıplama yoktur. Asıl ders şu: kimlik **değerlerde değil davranışlarda ve aralıklarda** yaşıyor. Örneğin zemin iki filmde de açık ve düz ama sıcaklığı farklı. Bu yüzden şablonun her alanı tek bir değer değil, bir aralık ya da bir davranış kuralı olarak tanımlanmalı.

**Nasıl ölçeriz:** Farklı markaların filmleri arasındaki benzerlik dağılımı; logo testi başarı oranı; primitive kullanım çeşitliliği.
**Faz:** 1 (marka hareket kimliği, imza anları), 4 (benzersizlik bekçisi, ölçek)
**Karar:** Marka hareket kimliği tipli bir nesnedir (aralık ve davranış kuralları) ve marka paketinin parçasıdır (`mimari.md` §3.2). Benzersizlik bekçisi ve ikinci derece varsayılan sayacı kapıdır ([ADR 0054](adr/0054-iraksama-kapisi.md)); imza anları kodlu primitif turnuvasıyla doğar ve markanın kütüphanesine terfi eder ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md), [0052](adr/0052-kodlu-primitif-ciktilari.md)).

---

## Özet: kim neyi yapar?

| İş | Program (deterministik) | Claude | İnsan |
|---|---|---|---|
| Hareketi ölçmek | ✔ telemetri, analizör | şartnameyi okur, karar verir | — |
| Sesi ölçmek ve hizalamak | ✔ partisyon, senkron çözücü | seçim ve mikse yön verir | final dinleme |
| Hikâye ve kopya | — | ✔ | onay |
| Stil | token'ları uygular | ✔ önerir | kilitler |
| Animasyon | derler, render eder | ✔ IR yazar | primitifleri imzalar |
| Kalite | linter'lar | ✔ eleştirir, karşılaştırır | kalibre eder |
| Düzenleme | isabet testi, regresyon koruması | ✔ niyeti yamaya çevirir | ister, onaylar |
