# Teknik Kataloğu

> Kütüphanedeki referanslardan çıkarılan hareket tekniklerinin global listesi. Her teknik bir **primitive adayıdır**: kalite onayından geçince parametrik bir bileşen olarak hareket motoruna girer (bkz. `docs/mimari.md` §3.3).
> ID'ler kalıcıdır, yeniden kullanılmaz. Yeni teknik sıradaki numarayı alır. Ayrıntılı parametre taslakları, ilgili referansın `breakdown.md` §8 bölümünde.

**"Görüldüğü yer" sütunu** `_tools/build_catalog.py` tarafından `meta.json` dosyalarından otomatik güncellenir; elle düzenlenmez. Yeni teknik eklerken o sütuna `—` yazmak yeterli.

**Durum:** `aday` (gözlemlendi) → `primitive` (bileşen olarak yazıldı ve imzalandı) → `emekli` (kullanımdan kalktı)

**⚠ işareti:** Slop riski taşıyan teknik. Yalnızca belirtilen koşulla kullanılır. Koşulsuz kullanım slop linter'ına takılır.

**Aileler:** Geçiş · Tipografi · Arayüz · Kamera · Doku/Işık · Anlam · Marka · Canlı çekim · Ses · Kutlama

| ID | Teknik | Aile | Ne yapar | Görüldüğü yer | Durum |
|---|---|---|---|---|---|
| T01 | Logo-köprü morfu | Marka | Logo parçaları bir sonraki sahnenin elemanına dönüşür, ya da tersi: sahnedeki bir nesne logonun parçası olur | 0001, 0004, 0005, 0006, 0007, 0008 | aday |
| T02 | Durum şeridi | Arayüz | Monospace etiketlerle "arka planda zekâ çalışıyor" hissi | 0001, 0002, 0007, 0008 | aday |
| T03 | Mercek bükülmeli ızgara | Doku/Işık | Marka deseni, merkezde hafif mercek bükülmesi | 0001 | aday |
| T04 | Grenli gradyan alanı | Doku/Işık | Fotoğrafik, dokulu, akan gradyan (shader). ⚠ Gren zorunlu: grensiz kullanım (0002) bu teknik sayılmaz | 0001, 0006 | aday |
| T05 | Vurgu-oturan yazım | Tipografi | Karakter ya da kelimeler vurgu renginde gelip mürekkebe oturur | 0001, 0002, 0003, 0004, 0005, 0006, 0007, 0008 | aday |
| T06 | İmleç koreografisi | Arayüz | İnsan gibi imleç: yavaşlayarak varış, tıklamada sıkışma; çok oyunculu isimli imleçler | 0001, 0002, 0003, 0004, 0005, 0007, 0008 | aday |
| T07 | Derinlik yığını / parallax | Kamera | Paneller farklı z derinliğinde; kamera hareketiyle parallax; odak devri | 0001, 0002, 0004, 0005, 0006, 0008 | aday |
| T08 | Diff üstü-çizme | Arayüz | Eski değer kırmızı ve üstü çizili, yenisi yanında | 0001 | aday |
| T09 | Okuma hızlı kademeli inşa | Tipografi | Liste ve adımlar okuma hızına göre girer. ⚠ Eşit aralıklı kullanım mekaniktir | 0001, 0002, 0003, 0005, 0006, 0007, 0008 | aday |
| T10 | Bento ritim ızgarası | Kompozisyon | Karolar müzik vuruşuyla değişir | 0001, 0006 | aday |
| T11 | Fotoğraf/kart duvarı akışı | Kompozisyon | Süzülen fotoğraf ve kart duvarı ya da şeridi; uzaklaşmayla ölçek | 0001, 0004 | aday |
| T12 | Şekil → arayüz morfu | Geçiş | Bir şekil ara şekillerden geçerek arayüz elemanına dönüşür (morf zinciri) | 0001, 0002, 0003, 0004, 0006, 0008 | aday |
| T13 | Kelime değişimi + zemin senkronu | Tipografi | Kelime vuruşla değişirken zemin paleti de değişir | 0001, 0005, 0007 | aday |
| T14 | İris / daire maske | Geçiş | Daire maskesiyle açılış ya da kapanış | 0001 | aday |
| T15 | Kelimeler arası nesne itişi | Anlam | Cümlenin ortasında bir nesne (küre, logo, ikon, balon) büyüyüp kelimeleri iter ya da kelimenin yerini alır | 0001, 0002, 0003, 0004 | aday |
| T16 | Nokta küresi üzerinde metin | Doku/Işık | Parçacık/harf küresi önünde slogan | 0001 | aday |
| T17 | Kenardan içe çöküş | Geçiş | Metin ya da şekil kenarlardan maskelenip bir noktaya/logoya çöker | 0001, 0002, 0005, 0007, 0008 | aday |
| T18 | Odaklama (tutamaçlı / tutamaçsız) | Kamera | Tasarım aracı tutamaçlarıyla ya da kamera itişiyle "şuraya bak" | 0001, 0004, 0006, 0008 | aday |
| T19 | Açık/koyu kutup değişimi | Geçiş | Bölüm geçişini zemin kutbunu çevirerek yapmak; kelimeye senkron olabilir | 0001, 0002, 0005, 0006, 0007 | aday |
| T20 | Dikte vurgusu | Tipografi | Yazılan son kelimenin arkasında yumuşak vurgu | 0001, 0008 | aday |
| T21 | Seç-sil-yeniden yaz | Tipografi | Yazılmış metnin bir kısmı seçilir, silinir, değiştirilmiş hali yazılır: "fikir değiştirme" anlatısı | 0002, 0008 | aday |
| T22 | Sayaç tırmanışı | Arayüz | Sayı (ve isteğe bağlı ilerleme çubuğu) hedefe tırmanır; doğrusal ya da ease-out (0004'te τ≈0,37 sn ölçüldü); çoklu metrik senkronu | 0002, 0003, 0004, 0006 | aday |
| T23 | Harf içinden dalış | Geçiş | Kamera bir glifin iç boşluğuna dalar, iç renk sonraki sahnenin zemini olur | 0002 | aday |
| T24 | Odak-ölçek oturması | Tipografi | Metin büyük ve bulanık gelir, netleşir, geri çekilir. ⚠ Filmde en fazla 2–3 kez | 0002 | aday |
| T25 | Harf kademeli yükseliş | Tipografi | Harfler taban çizgisinin altından hareket bulanıklığıyla yükselir | 0002 | aday |
| T26 | Kelime aralığı sıkışması | Tipografi | Kelimeler fazla aralıkla gelir, boşluk kapanarak satır oturur; çıkışta paralaks | 0002, 0004, 0006 | aday |
| T27 | Genişlikten oturma | Tipografi | Metin yatayda gerilmiş / geniş aralıklı gelip normal genişliğe sıkışır | 0002, 0005 | aday |
| T28 | Perspektif arayüz düzlemi | Kamera | Tam ekran arayüz eğik bir 3D düzlem olarak girer, kamera çevresinde döner, düzleşir | 0002 | aday |
| T29 | Kart çevirme geçişi | Geçiş | Nesne kenarını gösterdiği anda içerik ya da sahne değişir | 0002, 0004 | aday |
| T30 | Çevir-çoğalt | Anlam | Kart kenara döner, N kopyaya ayrılır, her kopya bir varyantı taşır: "bir girdi, çok çıktı" | 0004 | aday |
| T31 | Makro odak yakın planı | Kamera | Bir form alanına çok yakın, sığ alan derinlikli takip | 0002 | aday |
| T32 | Gobo ışık bantları | Doku/Işık | Arayüz üstünde çapraz, yumuşak pencere ışığı bantları | 0002 | aday |
| T33 | Tarama çizgisi | Arayüz | Kartın üstünde gidip gelen ince parlak çizgi. ⚠ Klişe: yalnızca gerçek bir "tarama" anlatılırken | 0002 | aday |
| T34 | Konuşmacıyı izleyen portre karuseli | Canlı çekim | Konuşan kişinin karosu sesle senkron büyür (±50 ms), isim ve rol karoda | 0003 | aday |
| T35 | Gezgin çizgi (kitap ayracı) | Marka | Logodan türetilmiş el çizimi kontur filmi taşır, kapanışta logoya götürür | 0003 | aday |
| T36 | Durum ifadeli marka avatarı | Marka | Logo motifi asistanın durumunu şekliyle gösterir | 0003, 0008 | aday |
| T37 | Başlık–cihaz bölünmüş yerleşim | Kompozisyon | Slogan yana kayar, cihaz karşıdan girer; her sloganda taraflar değişir | 0003 | aday |
| T38 | Eleman kaldırma | Kamera | Cihaz söner, seçilen eleman büyüyüp çerçevenin dışına taşınır | 0003, 0006 | aday |
| T39 | Bağlam sarmalama | Anlam | Eleman önce boşlukta gösterilir, sonra cihaz çerçevesi etrafında büyür | 0003, 0006, 0008 | aday |
| T40 | Anlamsal ölçek ayrışması | Anlam | Bir satır büyürken diğeri küçülüp söner; hareket kelimenin anlamını taşır | 0003 | aday |
| T41 | Savurma geçişi (whip) | Geçiş | 2–4 karelik hızlı hareket, yönlü bulanıklık; kaydırma, devrilme ya da pan olarak | 0003, 0004, 0005, 0006 | aday |
| T42 | Vuruşta punch-in | Kamera | Ölçek sıçramalı kesme, vuruşa oturur (0003'te +10 ms ölçüldü) | 0003, 0008 | aday |
| T43 | Tamamlanma vurgusu | Kutlama | Onay çizimi ve parçacık. ⚠ Parçacık varsayılanı 0; açılırsa yalnızca marka paleti, ≤1,5 sn (0003 ve 0004'te palet dışı konfeti) | 0003, 0004 | aday |
| T44 | Diegetik açılış + sessizlik kapısı | Ses | Önce yalnızca arayüz sesleri, sonra kısa tam sessizlik, sonra müzik | 0003, 0007 | aday |
| T45 | Z ekseni kelime takası | Tipografi | Eski kelime geriye küçülür, yenisi önden bulanık gelip oturur (T13 akrabası) | 0004, 0007 | aday |
| T46 | Akan gradyan dolgulu tipografi | Tipografi | Önemli kelimeler kayan gradyanla dolar. ⚠ Hangi kelimenin dolgu alacağı tutarlı bir kurala bağlı olmalı | 0004, 0006, 0007 | aday |
| T47 | Cihaz tüneli | Kamera | Ekranlar metnin çevresinde dönen koridor kurar. ⚠ Ekranlar okunamıyorsa süsten ibarettir | 0004 | aday |
| T48 | Köprü eleman / eşleşme kesmesi | Geçiş | Bir eleman iki sahneyi bağlar: aynı konumda anlık değişim ya da üstte kalıp taşıma | 0004, 0005, 0006, 0007, 0008 | aday |
| T49 | Kameradan gelen örtme | Geçiş | Bir şekil kameranın önünden kadrajı kaplar, dönerek dinlenme boyutuna iner | 0004 | aday |
| T50 | Öncü nesne / karet | Marka | Bir nesne iz bırakarak kelimeleri "bırakır", satır sonunda karet gibi bekler | 0004, 0006 | aday |
| T51 | Plan → küçük resim geri çekilişi | Canlı çekim | Tam kadraj canlı plan, bir arayüz kartının küçük resmine iner | 0005 | aday |
| T52 | İz bırakan çoğaltma | Anlam | Taşıyıcı nesnenin arkasında kaynak kartın varyant kopyaları doğar (T30 akrabası) | 0005, 0006 | aday |
| T53 | Panel → imleç çöküşü | Geçiş | Panel çubuğa çöker, metin imlecine incelir ve yazım başlar (T12 ailesi) | 0005 | aday |
| T54 | İmleç takipli kamera yazımı | Kamera | Yazım sırasında kamera imleci sabit noktada tutar, metin akar | 0005, 0008 | aday |
| T55 | Hayalet yankı başlık | Tipografi | Başlığın arkasında büyük, bulanık, soluk bir kopyası | 0005 | aday |
| T56 | İtmeli bölünmüş ekran | Kompozisyon | Panel kenardan girip canlı plakayı iterek kadrajı böler | 0005 | aday |
| T57 | Kurye nesne | Marka | Marka nesnesi iki dünya arasında (canlı plan → arayüz) iz bırakarak uçar ve varışta içerik doğurur | 0005, 0008 | aday |
| T58 | Plaka üstü arayüz paneli | Canlı çekim | Canlı plakanın üstünde arayüz. ⚠ Doğru hali: takip, perspektif, gölge ve ışık uyumu. 0005'teki takipsiz hali alınmaz | 0005 | aday |
| T59 | Bulanık dalga formu zemini | Doku/Işık | Koyu zeminde bulanık ses dalgası çubukları; ses zarfına bağlanabilir | 0005 | aday |
| T60 | İkon-imleç | Arayüz | Özellik ikonları imleç gibi hedefe gidip "tıklar" | 0005 | aday |
| T61 | Cam zar carousel'i | Arayüz | Liste bir cam zarın arkasından geçer, seçilen öğe çevrilmiş haliyle çıkar. ⚠ Cam efekti: gerekçesiz kullanılmaz | 0005 | aday |
| T62 | Camdan katılaşan CTA | Arayüz | Buton buzlu hap olarak gelip katı marka rengine döner. ⚠ Cam efekti | 0005 | aday |
| T63 | Logo genişliğine kilitli başlık | Marka | Özellik adının punto ve aralığı wordmark ile aynı genişliği verecek şekilde ayarlanır (0006'da ±%0,5 ölçüldü) | 0006 | aday |
| T64 | Slot makinesi seçici | Tipografi | Dikey ad listesi döner, seçim çizgisinde durur; seçilen öne çıkar, liste gri kalır (T13 ailesi). Kısa beklemede ad okunur kalmalı (≥0,4 sn) | 0006 | aday |
| T65 | Toplamsal Venn | Anlam | Küre ikiye, üçe bölünür; daireler toplamsal karışımla örtüşür. ⚠ Etiketsiz kullanım "AI parıltısı" klişesi; dairelerin anlamı açıkça bağlanmalı | 0006 | aday |
| T66 | Ara kare tüpü | Anlam | Klibin ilk ve son karesi çizgilerle bir hacme bağlanır, ortada soğan kabuğu kopyaları "üretilen arayı" gösterir | 0006 | aday |
| T67 | Çözünürlük açılışı + canlı ölçü etiketi | Arayüz | Küçük pikselli görsel kılavuzlu tuvali doldurana kadar büyür, köşe etiketi ölçüyü canlı sayar. Etiket görselin oranıyla tutarlı olmalı ve yuvarlak bir değerde kilitlenmeli | 0006 | aday |
| T68 | Format merdiveni montajı | Kompozisyon | Kılavuzlu ızgarada görsel sabit kadansla değişir, her biri farklı oranda. Kadans kare sayısına değil müziğe kilitlenmeli | 0006 | aday |
| T69 | Momentum takası | Geçiş | Çıkan metin üstel ease-in ile hızlanarak çıkar (τ≈125 ms, 15–45 px), en hızlı karede tek kare kesme olur, giren aynı yönden ~45 px ofsetle 300 ms'de oturur; ölçek çıkışta 1→0,99, girişte 0,963→1. Ayrıntı: 0007 `motion-measurements.json` | 0007 | aday |
| T70 | Blok + yaz + süzül | Tipografi | İlk 1–3 kelime tek karede blok gelir; 333 ms sonra harf harf yazım başlar (kelime içi 67 ms, boşluktan sonra 133 ms, vurgulu kelimede 133–200 ms/harf ve öncesinde 600 ms duraklama, özel ad tek blok). Satır ilk yeni harfle birlikte son ortalanmış konumuna tek tween ile süzülür: `cubic-bezier(0, 0.25, 0, 0.95)`, ~600 ms | 0007, 0008 | aday |
| T71 | Tepe hızda süreksizlik | Geçiş | İçerik değişimi, hareketin hız tepesindeki tek kareye gizlenir; göz değişimi değil hareketi görür (0007'de 105 karakter tek karede değişti) | 0007, 0008 | aday |
| T72 | Maske önü takası | Tipografi | İki doğrusal maske önü (~1900 px/sn): silme önü ~940 px önde gider; açılma kenarı ~127 px, silme kenarı ~400 px yumuşak | 0007 | aday |
| T73 | Işıkla zaman geçişi | Anlam | Saatin ilerlediği zemin ve ekran ışığının renk sıcaklığından okunur: gündüz mavisi → gün batımı ekranı → gece lacivert → şafak → sıcak krem. Kesme yerine sürekli renk geçişi; arayüzdeki saatlerle (8:00 → 8:14 → 8:21) tutarlı olmalı | 0008 | aday |
| T74 | Yarım ton ışık bulutu | Doku/Işık | "Arka planda çalışan zekâ"yı ekran uzayına kilitli yarım ton nokta ızgarası taşır (0008'de 4K'da 35 px aralık); nokta boyu ışık yoğunluğuyla büyür, bulut zemine göre renk değiştirir, kapanışta tek noktaya çöker. ⚠ Grensiz düz parıltıya dönüşürse varsayılan gradyan sayılır; yalnızca gerçek bir "arka planda çalışma" anlatılırken | 0008 | aday |
| T75 | Vurgulu istem = anlatı haritası | Anlam | Kullanıcının uzun isteminde yalnızca komut cümleleri yazıldıktan sonra vurgulanır (yumuşak dolgu soldan sağa ~0,4 sn); her vurgu filmin bir bölümü olur. Okunamayacak hızdaki istemde okuma rotasını vurgu çizer (T20'nin anlatı kullanımı) | 0008 | aday |
