# 0104. Şampiyon/rakip kuralı dört koşulla ve kümeli aralıkla; portföy benzersizlik bekçisi v1 iki eksende, paylarla; ikinci derece varsayılan sayacı MRK-06'nın penceresinde, marka kitine muafiyetle; ikincil ölçüler; v1 ↔ v2 kör A/B'si önceden yazılır, koşusu kurucunun

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [0053](0053-hakem-protokolu.md) §6–§7, [0054](0054-iraksama-kapisi.md) §3–§4, [0103](0103-evals-altin-set-circir-farki-ve-hakem-duzenegi.md); [`beyin-motion-designer-incelemesi.md`](../beyin-motion-designer-incelemesi.md) §5 (G6, G14), §7; araştırma raporu §8 (`GRS-09`, `HRK-21`, `MRK-01`, `MRK-06`, `MRK-09`); rapor [`a4.4-elestirmenler-raporu.md`](../a4.4-elestirmenler-raporu.md)

## Bağlam

0053 cırcırın hakemini, 0054 yakınsamaya karşı kapıları tanımladı; ikisi de A4.4'e "nasıl ölçülür, ne zaman karar verilir" sorusunu bıraktı. Beyin incelemesi §7, beyin v2'nin v1'i yenip yenmediğini kör bir A/B'yle ölçmeyi önerdi ve kararın koşullarını yazdı. Bu ADR kuralı, iki portföy kapısının v1'ini, yargıçsız ikincil ölçüleri ve A/B'nin önceden yazılmış planını kararlaştırır. Hiçbiri model çağırmaz; A/B'nin ücretli koşusu kurucunun kararıdır.

## Değerlendirilen seçenekler

- **Kural:** tek maç, puan ortalaması ya da Bradley–Terry aralığı. 0053 aralığı seçti; burada eklenen, aralığın neyi yeniden örneklediği ve L1, veri, fizibilite koşullarıdır.
- **Bekçi:** gömme modeli seçip ölçmek ya da önce gömmesiz iki ekseni kurmak. Gömme modeli bir bağımlılık ve bir sağlayıcı kararı; ikinci yol seçildi, gömme adıyla ölçülmez.
- **Sayaç cezası:** sabit bir katsayı ya da kalibrasyona kadar ölçüm. Katsayının kaynağı yok; ikincisi seçildi.

## Karar

1. **Şampiyon/rakip kuralı** (`evals/src/champion.ts`). Rakip şampiyonun yerini yalnızca dördü birden tutarsa alır, aksi halde gerekçeleri yazılır:
   1. Kör turnuvanın aralığı eşitliği dışarıda bırakır: rakibin Bradley–Terry aralığı şampiyonunkinin tamamen üstünde (0053 §6, `decide`).
   2. L1'de gerileme yok: hiçbir `error` düzeyi kuralda rakibin filmleri film başına şampiyonunkinden fazla bulgu taşımaz.
   3. Uydurma veri sıfırdır (`GRS-16`'nın kaynaksız veri satırı; 3.2b'ye kadar elle sayılır).
   4. Fizibilite ikamesi sıfırdır (ADR 0100 §2).
   Ölçülmemiş bir sayı (`null`) engeller: hiçbir şey ölçülmeden sıfır sayılmaz. **Aralık kümeleri yeniden örnekler:** aynı çifti birkaç yargıç cevaplar, bir çiftin filmleri aynı brief'i ve tohumu paylaşır; tek tek cevapları yeniden örneklemek aralığı bağımsızmış gibi daraltırdı (test: altı özdeş cevaplı 32 kümede aralık, bağımsız sayılan aynı cevapların aralığının iki katından geniş). Küme = brief × tohum; 2000 yeniden örnekleme, adlandırılmış tohum. Nokta tahmini `directives/calibration`'ın MM uydurmasıdır. Şampiyonların soyu ekle-yalnız bir kayıttır (`Reign`: şampiyon, donmuş commit, tarih, onu taçlandıran karar). Yazar şampiyonu seçmez.

2. **Portföy benzersizlik bekçisi v1** (`portfolio.ts`; 0054 §3). Ölçek S1: `evals`'in ölçtüğü bütün filmler (kullanıcılar arası S2 bulutla, A8).
   - **Yapı ekseni:** kesmelerin filmin uzunluğuna oranla konumları (tek boyutlu yer değiştirme uzaklığı) ve bağ türlerinin dağılımı (toplam değişim uzaklığı).
   - **Hareket imzası ekseni:** eğri sınıflarının dağılımı (entropisi de raporlanır), girişlerin özellik kümelerinin dağılımı, aynı karede giriş oranı (`HRK-01`), kademe tekdüzeliği (bir kademenin ofsetlerinin en sık ofsete bir kare içinde eşit olan payı; 1 metronom demektir, `HRK-03/04`), yalnız tipografi karelerinin payı (`GRS-09`).
   - **Görsel gömme ekseni ölçülmez:** gömme modeli seçilene kadar adıyla `null`.
   - Her bileşen bir pay ya da paylar arası uzaklıktır, [0, 1]'de; hiçbir ölçek sabiti seçilmez. Benzerlik = 1 − bileşenlerin ortalama uzaklığı; genel = iki eksenin ortalaması.
   - Bekçi her film için en benzer başka marka filmini (`MRK-09`'un kaygısı) ve en benzer aynı marka filmini (kimlik tekrar edebilir; raporlanır) verir. **Eşik `null`dur:** insan paneli kalibre edene kadar bekçi ölçer, farklılaşma istemez.
   - Gizlilik: yalnızca imza istatistikleri saklanır, kare saklanmaz (0054 §3).

3. **İkinci derece varsayılan sayacı** (`portfolio.ts`; 0054 §4, `MRK-06`).
   - Dört tür belgeden sayılır: font (varlığın BLAKE3'ü), palet ilişkisi (zemin / katmanın mürekkebi), primitif, geçiş (bağ türü ve giriş ya da çıkış stili). Tarif ölçülmez: belgede yok, `packages/recipes` ilk tarifle açılır (0066 §5).
   - Pencere ve eşik `MRK-06`'nındır: son 20 proje, payı %30'u aşan seçim ikinci derece varsayılandır.
   - Bir seçim, onu kullanan **her** projenin marka kiti ona sahipse muaftır (kimlik tekrar eder, gramer etmez).
   - Turnuva cezası `pay − 0,30` ile bir katsayının çarpımıdır; **katsayı `null`dur**, kalibre edilene kadar sıralamayı değiştirmez. Not: herkesin kullandığı temel gramer (`text@1`) bütün adaylara aynı cezayı verir ve sıralamayı değiştirmez; ceza anlamını birbirinin yerine geçebilen seçimler arasında kazanır, kalibrasyon bunu ölçer.

4. **İkincil ölçüler** (`secondary.ts`; inceleme §7'nin tablosu), yargıçsız ve deterministik:
   - yalnız tipografi karelerinin payı (`GRS-09`: kare, tip gösterip ürün, arayüz ya da marka motifi göstermiyorsa);
   - nesne katmanı payı (içerik katmanlarından özne olanların payı: işaret, arayüz);
   - giriş demeti payı (`HRK-21`: en sık (özellikler, eğri, kare sayısı) demetindeki girişlerin payı);
   - beyan edilmiş bağ payı;
   - uydurma veri ve fizibilite ikamesi (elle sayım ya da köken kaydı; yoksa `null`);
   - kabule kadar deneme, çağrı, USD, modelin süresi (köken kaydı ve `calls.jsonl`);
   - L1 bulguları düzey ve kurala göre.
   **Doğrulanmış bağ payı** ve **odak elemanının sınır kutusu** `unmeasured`'dır: telemetrinin raporu sınır taşımıyor; 3.2b'nin işi (rapor §8'deki istek listesi). Duvar saati köken kaydında yok; modelin çağrı süreleri raporlanır.

5. **Önceden yazılmış A/B planı** (`evals/plans/ab-v1-v2.json`, sürüm 1). Plan dosyası yalnızca girdileri taşır; her türetilmiş sayı (film, karşılaştırma ve soru sayısı, güç, maliyet, süre, hazır olma) `readPlan`'ın çıktısıdır (`reports/plan-ab-v1-v2.json`). Commit'ten sonraki her değişiklik planın yeni sürümüdür.
   - **Kollar:** A = beyin v1, `019e723`'te donmuş (beyin kaynakları `d1e8850`'yle aynı); B = beyin v2, A4.2b'nin son commit'i, koşu başlarken sabitlenir; C = tasarımcı filmi, yalnız b2 için çapa, kararın dışında.
   - **Brief'ler (8):** film-1'in brief'i; tasarımcının brief'i; altın 0007 ve 0008'in brief'leri; iki marka brief'i (plan dosyasında yazılı); P10'dan sonra arayüz varlıklı iki özellik brief'i (bugün `ready: false`).
   - **Tohumlar (4):** API tohum almaz; tohum bağımsız bir koşunun sırasıdır. A'nın k. koşusu B'nin k. koşusuyla aynı brief'te eşleşir.
   - **Yargıçlar (6):** `claude-opus-5-5` taze bağlamda, `claude-sonnet-5-5` (aynı ailenin başka sürümü; Fable 5.1 kurucunun seçeneği), başka aileden bir model (sağlayıcı kurucunun), kurucu ve iki tasarımcı.
   - **Soru:** "Hangisi brief'in istediği filmi anlatıyor ve bir motion designer'ın elinden çıkmış gibi?", emsalin aynı türden anıyla yan yana. Kurucunun ikili sorusu film başına ayrıca sorulur.
   - **Güç (hesap gösterilir):** %60'a %40 için 194 bağımsız karşılaştırma gerekir (0053 §7). Plan 32 küme × 6 yargıç = 192 yargı verir. Yargıçlar bağımsızsa 192 ile saptanabilir en küçük tercih %61, küme içinde tam uyuşurlarsa 32 ile %74'tür. İkisi de 194'ün altında: sonuç 0053 §7'ye göre **ön bulgu** etiketi taşır.
   - **Maliyet [tahmin]:** filmler 194–258 USD (A: film-1'in ölçülmüş 2,07 USD'si, tek koşu; B: inceleme §6'nın 4–6 USD tahmini); yargıçlar 27 USD (soru başına görsel token tavanıyla); A/B 221–285 USD; önce yargıçların kalibrasyonu 34 USD; toplam 255–319 USD. Yalnız bugün hazır 6 brief'le: A/B 166–214, toplam 199–247 USD.
   - **Süre [tahmin]:** filmler dört paralel koşuyla 3,7 saat (6 brief'le 2,8); her insan yargıç 96 dakika (72).
   - **Karar:** madde 1'in kuralı, A şampiyon, B rakip.
   - **Koşu:** kurucunun kararıdır; koordinatör üzerinden süre ve maliyetle sorulur. Ön koşullar: A4.2b'nin bitmesi, yargıçların kalibrasyon kapısı (0103 §5), başka aile sağlayıcısının seçimi, sekiz brief için P10 (ya da altı brief'le koşup "ön bulgu" demek).

## Sonuçlar

- **Kazanç:**
  - Cırcır bir koddur ve ölçülmemiş olanı sıfır saymaz.
  - Kümeli aralık, altı yargıcın aynı çifte verdiği cevabı altı bağımsız kanıt saymaz.
  - Bekçi ve sayaç ilk portföyde bile bilgi veriyor: beş filmde `text@1` %100, `reveal` ve `accelerate_out` %80; `#000000/#ffffff` %60, markanın kendi zemini değil (rapor §6).
  - Planın her sayısı kodla türer ve testlidir.
- **Bedel:**
  - Eşikler ve katsayı `null`; bekçi ve sayaç panel kalibrasyonuna kadar karar vermez.
  - Gömme ekseni yok: görsel benzerlik (ev slop'unun en görünür hali) bugün ölçülmüyor.
  - Plan 194'e ulaşmıyor; gerçek bir %60/%40 farkı ön bulgunun ötesine geçemez.
- **Yeniden açma koşulu:**
  - İlk koşuda küme içi uyuşma düşük çıkarsa (etkin örneklem 192'ye yakın), güç hesabı ölçülen tasarım etkisiyle yeniden yazılır.
  - Gömme modeli seçildiğinde bekçinin üçüncü ekseni açılır.
  - Panel eşikleri ve katsayıyı ölçtüğünde `null`'lar sayıya döner.
