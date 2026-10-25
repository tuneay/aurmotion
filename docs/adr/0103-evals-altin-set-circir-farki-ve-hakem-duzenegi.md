# 0103. `evals/`: altın set çift olarak ve bit bit; cırcır farkı emsale uzaklıkla; hakem düzeneğinin koşusu (opak çift, kurayla a/b, iki turda iki sıra, oy pusulası); kalibrasyon kapısı v1 panelin en zayıf üyesine karşı; kanonik dosyalar ve ucuz kontrol; maskeli SVG marka tarafında çözülür

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [0053](0053-hakem-protokolu.md) (hakem protokolü), [0066](0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md) §4 (kalibrasyon düzeneği), [0050](0050-kare-hashi-ve-hash-raporu.md) (kare hash'i), [0082](0082-telemetri-beyinde-yerli-surecte.md) (telemetri), [0100](0100-beyin-v2-pano-fizibilite-ve-kareler.md) §3 (föy ve 1:2 kesit); [`beyin-motion-designer-incelemesi.md`](../beyin-motion-designer-incelemesi.md) §7; [`altin-ornekler-raporu.md`](../altin-ornekler-raporu.md) §5–§6; rapor [`a4.4-elestirmenler-raporu.md`](../a4.4-elestirmenler-raporu.md)

## Bağlam

Cırcır kuralı hakemin yönünde döner (0053). A4.1 hakemin parçalarını kurdu (`directives/calibration`: kör görünüm, iki sıra, Bradley–Terry, τ, güç), ama koşuyu kurmadı: kim neyi hangi sırayla görür, cevap nasıl geri eşlenir, eşik nedir, altın set nerede durur. Beyin incelemesi (§7) ve altın örnekler raporu (§6) altın setin ve hakemin 4.3'ü beklemeden kurulmasını istedi. `evals/` klasörü bu adımla açılır (CLAUDE.md §3).

## Değerlendirilen seçenekler

- **Düzeneği `directives/calibration`'a eklemek:** Direktif CI'ının yanında kalırdı, ama o klasör A4.2b'nin çalışma alanına komşu ve altın setin render'ları, fikstürleri, raporları direktif değil. Seçilmedi; `evals/` onu içe aktarır, değiştirmez.
- **Altın seti yalnızca betik ve hash olarak tutmak:** Ucuz kontrol cargo ve GPU isterdi; CI'da altın set hiç doğrulanmazdı. Seçilmedi.
- **Render'ın PNG ya da video baytlarını sabitlemek:** Kodlayıcıya ve platforma bağlı. Seçilmedi; kare hash'i (0050) sabitlenir.
- **Kalibrasyon eşiği için önceden bir τ sayısı:** Kaynağı olmayan bir sayı olurdu ("Her sayı bir token'a ya da ölçülmüş bir kaynağa bağlanır"). Seçilmedi; eşik panelin kendisinden ölçülür.
- **Seçilen:** aşağıdaki sekiz kural.

## Karar

1. **Yer ve yapı.** `evals/` bir çalışma alanı paketidir (`@atelier/evals`): `src/` (kütüphane), `scripts/` (`reproduce`, `measure`, `verify`, `record`), `test/`, `golden/` (altın set), `fixtures/` (ölçülmüş fikstür filmler, kayıtlı yargılar), `plans/` (önceden yazılmış planlar), `reports/` (türetilmiş dosyalar). Yeni dış bağımlılık yok: `@atelier/directives`, `@atelier/sdk`, `@atelier/types`. Model çağrısı yok.

2. **Altın set çift olarak girer.** Her giriş `golden/<id>/`'dir:
   - `pair.json`: emsalin penceresi (katalog kimliği, çıta, videonun yolu ve `references/sources.sha256`'daki SHA-256'sı, kare hızı, ms ve kare aralığı), brief ve kaynağı, bizim tarafımız (betik, batch'in SHA-256'sı, kabul edilen ve render edilen belgenin durum hash'i, her varlık dosyasının BLAKE3'ü, dokuz kapının sonucu);
   - `document.json`: render edilen belgenin kanonik baytları; `frames.json`: her karenin hash'i ve ait olduğu arka uç (`arka uç · adaptör · işletim sistemi derlemesi`); `telemetry.json`: ölçülmüş hareket şartnamesi; `reference.json`: emsalin karelerinden ölçülmüş değerler, kaynak satırıyla, bizim özniteliklerimizin anahtarlarıyla; özniteliği olmayan ölçüm `unmatched`'te, gerekçesiyle (hiçbir ölçüm kaybolmaz).
   - Emsali olmayan giriş **emsalsiz çapadır** (`anchor: no_reference`; tasarımcı filmi). Henüz yazılmamış bölüm **ayrılmış** yerdir (`status: reserved`; A3.4'ün 0001 bölümü).
   - Motorun çizemediği bir varlığın yerine render'ın okuduğu dosya `render`'da, BLAKE3'üyle ve gerekçesiyle yazılır (0008'in maskesiz türevi); belgenin durum hash'i resmi dosyanınkini taşır.
   - **Bit bit yeniden üretim** `scripts/reproduce.ts`'tir (yerel, GPU): betik → batch → kabul → render (üç render'lı determinizm kapısıyla) → telemetri, hepsi sabitlenene karşı. Kare hash'leri yalnızca aynı arka uçta karşılaştırılır; başka arka uçta "karşılaştırılmadı" diye not düşülür. Set kimliği `golden/manifest.json`'dur: her dosyanın SHA-256'sı ve bunların kanonik SHA-256'sı.

3. **Cırcır farkı.** Aynı brief'le yazılmış bir film, altın çiftin özniteliklerine karşı okunur: kesmeler, çekim uzunlukları, katmanların görünüşü ve ilkine göre gecikmesi, giriş ve çıkışların mesafesi, süresi ve τ'su, giriş ve çıkış dışı hareketler, okuma tutuşu (girişin bütün olaylarının bitişinden çıkışın ilk başlangıcına). Çekimler ve katmanlar görünme sırasıyla numaralanır (`s2.e1.enter.x`); iki film kimlik paylaşmadan hizalanır. Her satırın durumu:
   - emsal ölçümü varsa: rakibin emsale uzaklığı, altının uzaklığından bir toleranstan fazla küçükse `closer`, büyükse `farther`, değilse `same`;
   - yoksa: altına tolerans içindeyse `matches`, değilse `differs`;
   - rakipte yoksa `missing`, yalnız rakipte varsa `extra`.
   Tolerans zamanda rakibin bir karesi, mesafede 1 px, ölçekte 1 ‰, sayıda 0. Fark karar vermez; kör karşılaştırma verir (0053), fark nerede olduğunu söyler. Telemetrinin listelemediği (glif takvimi, T70'in süzülmesi, maskeli çıkışlar) iki tarafta da yoktur ve raporda adıyla durur.

4. **Hakem düzeneğinin koşusu** (0053 §1–§3'ün uygulaması):
   - Bir karşılaştırma iki kolun (şampiyon ve rakip, emsal ve bizim) iki klibidir. Çiftin kimliği opaktır (tohumla SHA-256'dan 12 hane); hangi kolun `a` olduğu çift başına kurayla çekilir. Böylece ne kimlik ne `a`/`b` bir kolu adlandırır.
   - Her yargıç her çifti iki sırayla, **iki turda** görür: 1. turda her çift kurayla çekilen bir sırayla, 2. turda öbür sırayla; her tur yargıç başına karıştırılır. Bir çiftin iki cevabı yan yana gelmez.
   - Model yargıcının gördüğü `directives/calibration`'ın `view`'idir (plan ya da eleştiri taşıyan klibi reddeder). İnsan yargıcı bir **oy pusulası** doldurur: opak soru kimliği, brief, `first` ve `second` klipleri, cevap (`first`, `second`, `tie`) ve bir satır gerekçe. Anahtar (hangi çift, hangi sıra, hangi kol) pusulada değil, oturumdadır; pusula bütün okunur, cevapsız soru hatadır. Uyuşmayan iki sıra beraberedir.
   - Model yargıcı bu adımda **çağrılmaz**. Çağrı beynin istemcisiyle olur; beynin `Role`'ünde `judge` yok (A4.2b ya da A4.3 ekler; effort `high`, `mimari.md` §4). Farklı aileden yargıcın sağlayıcısı kurucunun kararıdır (0008'in erişim noktası).
   - Föy ADR 0100'ün tanımıdır: her hareketin başı, ortası, sonu ve her kesmenin iki yanı; döşeme 480 px genişlik (altın örneklerin şeritleri), her föyle bir 1:2 kesit. Föyün ve klibin içerik hash'i PNG baytlarından değil, karelerin motor hash'lerinden türer: kareler aynıysa her yerde aynıdır.

5. **Kalibrasyon kapısı v1** (0053 §5). Ölçü, çiftler üzerinde Kendall τ-b'dir (a = 1, beraber = 0, b = −1; `calibrationGate`'in okuduğu gibi). Her panelist i için referans, öbür panelistlerin çoğunluğudur:
   - **taban** = panelistlerin bu referansa karşı τ'larının en küçüğü;
   - yargıcın τ'su = aynı referanslara karşı τ'larının ortalaması;
   - **anlamlılık** = yargıcın cevaplarının çiftler arasında karıştırıldığı tohumlu permütasyon testi, tek yönlü α = 0,05 (0053 §7'nin α'sı);
   - yargıç geçer: τ ≥ taban ve p < 0,05. Panel üçten azsa kapı ölçer, karar vermez.
   Eşik bir sayı olarak önceden seçilmez: ilk deneyde panelin kendisinden ölçülür ("insanlar birbirine ne kadar uyuyorsa yargıç da en az o kadar"). Konum çevirme oranı raporlanır, kapıya girmez: çevrilen cevap beraberedir ve τ'yu zaten düşürür.

6. **Determinizm.** Bütün türetilmiş dosyalar kanoniktir: sıralı anahtarlar, iki boşluk girinti, sonda tek satır sonu, tam sayı olmayan her sayı altı ondalığa yuvarlanır (bir platformun `Math.exp`'inin son biti dosyaya ulaşmaz). Rastgelelik tohumludur (`mulberry32`, `directives/calibration`'ınkiyle aynı); adlandırılmış tohumlar adın SHA-256'sının ilk 32 bitidir. Sahte yargıcın sigmoidi rasyoneldir (yalnızca doğru yuvarlanan işlemler). BLAKE3 (düz ve `derive_key`) TypeScript'te yazıldı; testi belirtimin vektörleri, motorun varlık hash'leri ve altın belgelerin durum hash'leridir.

7. **Ucuz kontrol.** `scripts/check.sh evals` (CI'da `evals` işi, `all`'da): GPU, cargo, ağ, model yok. Her render belgesinin durum hash'i çiftindir, kare hash'leri aralığını kaplar, telemetri kanoniktir, depodaki (ve `ATELIER_FONTS` altında bulunan) her varlık dosyası BLAKE3'ündedir, commit'li batch SHA-256'sındadır; her türetilmiş dosya iki kez kurulur, iki kurulum bayt bayt aynı ve commit'li dosyaya eşittir. Paketin testleri (`ts`'in `pnpm -r test`'i) aynı bayatlığı ve düzeneğin davranışını sınar.

8. **Maskeli SVG** (altın raporu §5 E1; kural ↔ emsal çelişkisi değil, mimari karar): markanın resmi işareti (`docs/marka/simge.svg`) parıltıyı SVG maskesiyle keser; motor maskeyi `UnsupportedVector` diye reddeder.
   - **Motorun vektör içe aktarımı maske çizmez**; reddi adıyla kalır.
   - Markanın kendi işareti için **marka tarafı maskesiz resmi çizimi** üretir: parıltı ters yönlü alt yol, 0,8 birimlik uç yuvarlaması dahil, A6.4'ün üreticisinden. O gelene kadar altın 0008 `render-only/simge-nomask.svg`'yi okur (yuvarlamasız; marka varlığı değil).
   - **Yüklenen vektörlerde (P10)** ustalaştırma, düz renkli ikili maskeyi içe aktarırken mantıksal geometriye çevirir ve sadakat kapısıyla ölçer (resmi SVG'nin rasterı ↔ çevrilmişinki). Yumuşak ya da parlaklık maskesi adıyla reddedilir.
   - Gerekçe: render yolunda maske, ekran dışı katman ve harmanlama ister; deterministik ve basit kalan yol çizim yoludur. Sadakat, ölçülen yerde aranır (P10, ADR 0034), bir kez ve kapıyla.

## Sonuçlar

- **Kazanç:**
  - Altın set CI'da her commit'te kendini doğrular; render'ı yerelde bit bit yeniden üretilir. Ölçüm: iki bağımsız render 1376 karede aynı hash; 0007 ile 0008'in 506 karesi altın örnekler oturumunun ayrı derlemesiyle de aynı.
  - Cırcırın "nerede" sorusu deterministik bir dosyadır. Hakem koşusu kör olmayı dikkatle değil yapıyla sağlar: opak kimlik, kura, iki tur, pusula ile anahtar ayrı.
  - Kalibrasyon eşiği bir sayı değil, ölçülen bir ilişkidir.
- **Bedel:**
  - Kare hash'leri arka uca bağlıdır: başka bir makinede yeniden üretim, kendi arka ucunun hash'lerini yazar (`--write`) ve farkı gözden geçirir.
  - Emsal ölçümleri elle aktarılmıştır (altın raporunun tablolarından); aktarım hatası, testin anahtar ve birim denetiminden geçen bir değer hatası olabilir.
  - `ClipView.telemetry` tek çekimlik bir `MotionSpec`'tir. Çok çekimli bir film bugün `shot: "film"` altında birleştirilmiş tek ölçümle verilir; tip çekim listesine dönmeli (`atelier-perception::agent`, A4.2b).
  - Kapı üç panelist ister; panel kurulana kadar kararsızdır.
- **Yeniden açma koşulu:**
  - İlk gerçek kalibrasyonda panelistlerin τ tabanı 0'a yakın çıkarsa (panel kendi içinde uyuşmuyorsa), soru ya da rubrik yeniden yazılır; taban ölçü olarak anlamsızlaşır.
  - Telemetri glif olaylarını ve maskeli hareketleri listelediğinde (A3.2'nin izi), cırcır farkı onları öznitelik olarak alır ve `unmatched` satırları özniteliğe döner.
