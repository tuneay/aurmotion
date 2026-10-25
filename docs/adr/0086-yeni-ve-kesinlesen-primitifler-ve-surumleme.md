# 0086. Yeni ve kesinleşen primitifler: `cursor@1`, `focus@1`, `text@2`; `iris@1` ve `solid@1` tanımlandı, `word_swap@1` ve `mark@1`'in yuvaları çiziliyor; `grain_gradient@1`'in yerini `@2` aldı; sözleşme sürümlemesi: ertelenmiş anlam bir kez konur, yerini alan `superseded_by` ile söylenir

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`mimari.md`](../mimari.md) §3.2 (kamera kuralları), §3.3; [`spec/02`](../../spec/02-belge-modeli.md) §0, §10; [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md), [0030](0030-degerlendirici-ve-cozulmus-sahne.md), [0049](0049-gorunum-tokenlari.md), [0058](0058-film-yazim-sdk-bicimi.md), [0071](0071-shader-dugumu-abi.md), [0084](0084-kanallar-ve-render-dugumleri.md), [0085](0085-metin-hareket-modeli.md); `crates/atelier-motion/primitives/*.json`, `crates/atelier-motion/src/{contract,registry}.rs`, `crates/atelier-eval/src/{primitive,cursor,adjust,code}.rs`

## Bağlam

A1.4 altı sözleşme yayımladı: `text@1`, `word_swap@1`, `mark@1` tanımlı (yuvaları çizilmiyordu), `iris@1`, `solid@1`, `grain_gradient@1` taslak ("anlamı A3.3'te"). A3.1 `grain_gradient@2`'yi shader'ıyla getirdi; @1 taslak veri sözleşmesi olarak kaldı. A3.3'ün teknikleri iki yeni şey ister: T06 imleç koreografisi ve T18 odaklama. Şema 1'de film düzeyinde kamera yok, grup ve sahne hareket taşımaz (`spec/02` §1.3).

Kısıtlar:
- Yayımlanmış dosya değişmez (`crates/atelier-motion/CLAUDE.md`); belgeler sürüme bağlı kalır.
- SDK'nın yüzeyi değişmez ([0058](0058-film-yazim-sdk-bicimi.md)): altı kurucu ve parametreleri; `packages/sdk/test/contracts.test.ts` bunları sözleşmelerle karşılaştırır.
- `spec/` ve `atelier-doc`'a dokunulmaz (A1.5): yeni alan gerekirse not.

## Değerlendirilen seçenekler

**Taslak ve çizilmemiş yuvaların anlamı.**
- **Her değişiklik yeni sürüm** (`text@2`, `word_swap@2`…): beynin bugün yazdığı `text@1` belgeleri yine çizilemez; SDK yeni sürümü yazamaz.
- **Ertelenmiş anlam bir kez konur** (seçildi): hiç çizilmemiş bir yuvanın (`unsupported_*`) ya da taslağın anlamı A3.3'te kesinleşir, `does` cümlesi o anlama getirilir, `stage` `defined` olur. Hiçbir piksel değişmez, çünkü önce piksel yoktu. Bundan sonra dosya donar; anlam değişikliği yeni sürümdür.

**Yerini alan sürüm.**
- **@1'i silmek:** belgeler bağlı; olmaz.
- **@1'i @2'ye eşleyip çizmek, sözleşmede `superseded_by` ile söylemek** (seçildi): biçime isteğe bağlı bir alan. Kütüphane kartı (A4.3) yeni belgeyi halefle yazar.

**T18'in kamerası.**
- **Şema 2'de film kamerası (A1.5):** doğru yer, ama bu adımda yok.
- **Grup karesini yeniden örneklemek:** kenarları yumuşatır, vektörün keskinliğini kaybeder.
- **Bir ayar katmanı** (seçildi): `focus@1` ebeveynindeki kendinden önce çizilen katmanların dönüşümüne itişi bileştirir; vektörler yeni ölçeklerinde yeniden çizilir, keskin kalır. Shader zeminleri yerinde kalır: uzak bir zemin itişte büyümez. Kamera gelince `focus@1` onun üstünde bir kısayol olur.

**T14'ün süresi.** `iris@1` bir çıkıştır; düğüm `hug` olunca kapanınca biter ve sahne yeniden görünürdü (beynin `film-1`'inde 1,25 sn). **Kapalı iris ebeveyni bitene kadar kapalı kalır** (seçildi): çıkış geri alınmaz.

**T06'nın imleci.** İşletim sisteminin imleç görseli lisanslı bir varlıktır; ok işaretinin kendisi bir arayüz geleneğidir. Ok bizim çizimimiz: dört köşeli bir çokgen (düz sol kenar, çentikli taban, kuyruk yok; 0001'in dolgu kutusu 46 × 54 px) ve çerçevesi; isimli imleç bir etiket hapı ve adı.

**T06'nın tıklaması.** Taslak bir sıkışma (`squeeze` → `scale`) öngörüyordu. 0001'in iki tıklaması kare kare ölçüldü: imleç **ölçeklenmez ve dönmez** (dönme ±0,5° içinde, ölçek 0,99–1,00), hedefe doğru **dürter** (gönder: 3 karede 14,6 px, 54 px'lik okta; Approve: tam 45°'de 48 px, 133 px'lik okta); basılan düğmedir. **Dürtme** (seçildi): `press` bir ötelemedir. 0002'nin isimli imleçlerinde ok etiketin çevresinde döner (Zory ~0,5 sn'de ~+90°): `turn` yuvası döndürme kanalını kullanır.

## Karar

1. **Sürümleme kuralı** (`crates/atelier-motion/CLAUDE.md`'ye):
   - Taslak ya da hiç çizilmemiş bir yuvanın anlamı bir kez konur; `does` o anlama getirilir; dosya bundan sonra donar.
   - `superseded_by`: yerini alan sürüm. Aynı primitif, daha büyük sürüm, yayımlanmış; bir test denetler. Eski sürüm çizilmeye devam eder.
   - Kabulü genişleten bir değişiklik (ör. bir düğüm parametresinin `uses` listesine halefin eklenmesi) hiçbir belgeyi geçersiz kılmaz; aynı kuralla girer.
2. **`text@1`:** yuvaları çiziliyor ([0085](0085-metin-hareket-modeli.md)). Ölçüm, sözleşmenin bildirdiği üç kanalı düşürdü: `reveal`'ın `blur`'u (T70 bulanıklaştırmaz), `bridge_from`'un ve `collapse_edges`'in `scale`'i (0001'de T01'in metni kaynaktan kayar, T17'ninki kıpırdamaz; ikisi de ölçeklenmez). Kanallar sözleşmenin çıktısıdır, belge yazmaz: hiçbir belge geçersizleşmez.
3. **`text@2`** (yeni): `text@1` ve `reveal`'da `accent` (T05).
4. **`word_swap@1`:** yuvaları çiziliyor; `bg_sync` `grain_gradient@2`'yi de kabul eder.
5. **`mark@1`:** `cover` ve `push` çiziliyor; `push` hedef cümleyi işaretin çevresinde açar (T15).
6. **`iris@1`:** tanımlı. Ebeveynindeki kendinden önceki katmanları tek kare olarak kırpar; daire tuvalin en uzak köşesinden `end_size` çapına kapanır ve ebeveynin sonuna kadar kapalı kalır.
7. **`solid@1`:** tanımlı (anlamı [0030](0030-degerlendirici-ve-cozulmus-sahne.md)'daki).
8. **`grain_gradient@1`:** tanımlı, `superseded_by: grain_gradient@2`. @2'nin shader'ıyla çizilir: `palette` ve `flow` aynı; `grain` 1000‰ = [0049](0049-gorunum-tokenlari.md)'un kaynak aralığının tepesi 3,8 kod, [0048](0048-gorunum-olcumu-yontemi.md)'in biriminde (teslim edilen 8 bit luma kodu, sınırlı aralık). @2'nin `grain`'i başka birimdedir: kanal başına tam aralık kod, luma greni artı bağımsız 0,46 renk greni ([0071](0071-shader-dugumu-abi.md)); bunun Rec. 709 lumasındaki σ'sı `√(1 + 0,46² · Σw²)` kat, sınırlı aralıkta 219/255 ile: **0,9084** (A3.2 render edilmiş karede 0,907 ölçtü). Yani @2'nin `grain`'i = @1'inki × 3,8 / 0,9084 = × 4,18. Ölçüldü (`grain_reads_in_the_look_measurements_unit`, düz orta gri): @1'in 500‰'i 1,9003 kod (hedef 1,9); A3.3'ün test filminde T04'ün zemini @2'de 848, 0049'un 0,77 kod hedefi: 0,7694 kod. Tohum 0 (@1 tohumsuzdu, her @1 katmanı aynı greni taşır: [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md)'in bilinen bedeli). `grain_gradient@2`'nin `stage`'i de `defined`.
9. **`cursor@1`** (yeni, T06): ucu (`x`, `y`)'de duran ok; `size` okun boyu (8–200 px), `color` dolgusu, `rim` çerçevesi (okun boyunun 3/54'ü, 0001); `label` = `name` ile ad, yazı stili, etiket rengi ve yazı rengi. Etiket hapı okun boyunun 1/0,44'ü yüksekliğinde (0002: ok hapın 0,39–0,45'i, medyan 0,44), yanlarda hap yüksekliğinin 0,42'si boşluk; hapın merkezi uçtan (1,17; 0,85) hap yüksekliği uzakta (0002'nin öndeki imleci). Yuvalar:
   - `enter`, `exit`: opaklık.
   - `move`: ucu (`from_x`, `from_y`)'den dinlenme yerine düz çizgide, hareketin eğrisiyle getirir (`tip` → `translate`; 0001: 188 px kirişten en çok 0,41 px sapma).
   - `press`: sol yukarı 45°'de okun boyunun 0,3155'i kadar dürter (iki ölçümün ortalaması: 14,6/54 ve 48/133); hareketin 3/11'inde çıkar, 4/11'ine kadar durur, sonunda döner (0001'in gönder tıklaması, kare 615–626). Ölçek ve dönme yok (`jab` → `translate`).
   - `turn`: oku `by` milidereceyle (±360 000) etiketin merkezi (isimli) ya da ucu çevresinde döndürür; etiket ve ad düz kalır (`heading` → `rotate`).
10. **`focus@1`** (yeni, T18): ayar katmanı. `push` ebeveynindeki önceki katmanları (`x`, `y`) çevresinde 1'den `to_scale`'e (1,001–8) büyütür ve noktayı karenin ortasına taşır; `depth` = `blur` ile o katmanlar itişin ilerlemesiyle arka plan bulanıklığı token'ının σ'sına yumuşar ([0049](0049-gorunum-tokenlari.md), `blur.background`: 1080 px'te 4,7 px, tuvalin yüksekliğine göre; 0006'nın derinlik bulanıklığı 1080'de 3,5–4,5). `release` geri getirir. Keskin kalan öğe ayar katmanının üstünde çizilir. `handles` = `frame` ile noktanın çevresinde `w` × `h` bir tasarım aracı seçimi çizilir ve kamerayla taşınır: köşelerde 12/1080 kare tutamaç (`ink`), 1/1080 kılcal çerçeve, karenin boyunca kesik kılavuzlar (`guide`, kesik periyodu 5,7/1080) (0001).
11. **SDK:** yüzeyi değişmedi; kurucuların tür tabloları değişen sözleşmelerle aynı (`contracts.test.ts` geçer). `text@2`, `cursor@1`, `focus@1`'i beyin, kütüphane kartlarını sözleşmenin `stage`'inden ve `superseded_by`'ından okuyarak A4.3'te bağlar.
12. **A1.5'e not:** film düzeyinde kamera (`camera`) ve bir görünümün (`look`) belgede yeri. `focus@1` kameraya kadar yeter: dönüşümü ve bulanıklığı ölçülmüş, ama 0001'in Approve'a itişi bir zoom değil, hızlanan bir pan, bir kesme (kare 1072) ve yavaşlayan bir pan; tıklamadan sonra 0,724×'e uzaklaşma ve yine kesme. Kesmeden geçen bir çerçeveleme ve sahneler arası bir kamera yolu birden çok sahneye yayılan bir kamera ister.

## Sonuçlar

- **Kazanç:** altı primitifin hepsi ve yeni üçü çiziliyor; beynin `film-1`'i `unsupported` olmadan render oluyor; hiçbir eski kare değişmedi; SDK yüzeyi aynı.
- **Ölçüldü:** imlecin üç karesi (varış, dönen isimli imleç, dürtme) kenar kapısını geçiyor, en büyük hata 0,00202 (kusursuz 8 bit kapsama 0,00157, eşik 0,00392); odaklamanın karesi 0,00183; `film-1` dokuz kapıdan geçiyor ([`a3.3-primitifler-raporu.md`](../a3.3-primitifler-raporu.md) §4–§5).
- **Bedel:** `text@1` ve `word_swap@1`'in `does` cümleleri ve `word_swap@1`'in `uses`'u yayımlandıktan sonra değişti (kural 1'in tek seferlik istisnası, kaydı burada). Basılan düğmenin kendi basılması (0001: 0,893× ve 0,952×) bir `text@1` yuvası değil; düğmeye bir hareket yazacak sözleşme sonraki bir sürümün. `focus@1` bir kamera değil: shader zeminleri itişte büyümez, sahneler arası kamera yolu yok. Kapalı irisin kırpması katmanın kendi aralığının dışına taşar.
- **Yeniden açma koşulu:** şema 2 kamera taşıdığında (`focus@1` onun üstüne kurulur ya da emekli olur); bir emsal imlecin eğri bir yolunu ya da boştaki salınımını ölçerse (`cursor@2`; 0002'nin salınımı ≤ 0,5 sn'lik pencerede ölçülemedi); M2'nin kör karşılaştırması bir anlamı yanlış bulursa.
