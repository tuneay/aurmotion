# 0065. Direktif biçimi, dili ve sürümleme: ön maddeli Markdown, İngilizce talimat, `rol@sürüm` kimliği ve taze pinler

- **Durum:** Önerildi (A4.1 oturumu, 2026-10-24); dil kararı kurucunun (2026-10-24: İngilizce), kalan maddeler onay bekliyor
- **Tarih:** 2026-10-24
- **Kaynak:** [`direktif-mimarisi.md`](../direktif-mimarisi.md) §1–§4; `FELSEFE.md`; [`spec/04`](../../spec/04-operasyonlar.md) §1 (`actor`), [`spec/01`](../../spec/01-kanonik-kodlama.md) §3.2 (`Source`); ADR [0012](0012-kod-adi-ve-dil-kurallari.md), [0051](0051-film-yazim-sdk.md) §5, [0058](0058-film-yazim-sdk-bicimi.md), [0062](0062-sdk-esigi-olcume-gore-duzeltildi.md); `directives/README.md`

## Bağlam

Direktifler (anayasa, zanaat el kitabı, rol direktifleri) A4.1'de ilk kez yazılıyor. Üç şey yazılı değildi: dosyaların biçimi ve her dosyanın sahibi ile sürümü; `spec/04`'ün `rol@direktif_sürümü` kimliğinin hangi sürüme bağlandığı; direktiflerin dili. ADR 0012 kodu İngilizce, belgeleri Türkçe sayar; direktif ikisi de değildir: bir modele verilen talimattır, ürün ise Türkçe konuşur. Prompt bu soruyu kurucuya bıraktı.

## Değerlendirilen seçenekler

- **Dil:** (a) Türkçe: FELSEFE ile aynı dil, tek kaynağa yakın; ama model talimatı Türkçe ölçülmedi ve SDK yüzeyi, alan adları, kural kodları İngilizce olduğundan karışık dil doğar. (b) **İngilizce:** model talimatı İngilizce daha iyi ölçülür; betiğin yüzeyiyle aynı dil; filmin dili zaten ayrıdır (`film.language`) ve betikteki `because`, `intent`, `product_truth` ile kopya filmin dilinde kalır. Bedel: anayasa FELSEFE'nin çevirisidir; kayma bir testle yakalanır. Kurucu (b)'yi seçti.
- **Biçim:** (a) JSON ya da YAML ön madde ve bağımlılık: yeni ayrıştırıcı; (b) **Markdown, `---` bloğunda düz `anahtar: değer`**: bağımlılıksız, insanın ve modelin okuduğu aynı dosya. Seçilen (b).
- **Kimlik sürümü:** (a) set hash'i: opak, geriye izlenemez; (b) her dosyanın kendi sürümü, ama zanaat değişince rolün kimliği değişmez; (c) **rol dosyasının sürümü, alt katmanların sürümlerine pinli**: `director@3`, rol dosyası `requires: constitution@1 craft-motion@2 …` ile değerlendirildiği sürümleri yazar; pin bayatsa denetim kırmızı, rol yeniden değerlendirilip sürümü artar. Seçilen (c): rolün davranışını değiştiren her şey rolün sürümüne yansır.

## Karar

1. **Dil:** Direktifler İngilizce. Filmin taşıdığı her şey (`narrative_contract`, `intent`, `product_truth`, `because`, kopya) filmin dilindedir; her rol direktifi bunu söyler ve test bunu denetler. `directives/README.md`, kalibrasyon ve tarif README'leri ile ADR'ler Türkçe belgedir (ADR 0012).
2. **Biçim:** Her direktif `---` ön maddesiyle başlar: `id`, `layer` (1 anayasa, 2 zanaat, 3 rol), `version` (pozitif tam sayı, yalnızca artar), `owner`, `source` (türetildiği belge ve bölüm), rolde zorunlu `requires` (`id@sürüm` listesi). Gövde `direktif-mimarisi.md` §3'ün yedi bölümünü aynı sırayla taşır: Identity, Inputs, Output, Quality bar, Principles, Examples, Self-check; her kural gerekçesiyle, sakin ve bağırmadan.
3. **Anayasa türetilir, kopyalanmaz:** `directives/constitution.md` FELSEFE'nin ajan talimatı halidir; test FELSEFE'nin sıfır tolerans listesindeki her kural kodunun ve on üç ilkenin anayasada bulunduğunu denetler. FELSEFE değişince anayasa değişir ve sürümü artar.
4. **Sayılar kaynaklı:** Zanaat dosyasında birimli her sayı aynı satırda bir kural kodu, ADR numarası, bölüm (§) ya da referans kimliği taşır; direktifte geçen her kural kodu araştırma raporunun §8 tablolarında bir satırdır. İkisi de testtir (`unsourcedNumbers`, `unknownCodes`).
5. **Kimlik ve sürüm:** Ajanın operasyon günlüğündeki kimliği `rol@sürüm`dür (`director@1`), sürüm rol dosyasının `version`'ıdır ve `Source` dilbilgisine uyar. Rol, anayasanın ve her zanaat dosyasının o anki sürümünü pinler; bayat pin kırmızıdır. Bir sürüm artışı bir değerlendirme ister (direktif CI, ADR 0066); set hash'i köken kaydına yazılır (A4.2).
6. **Hareket tasarımcısı SDK ile yazar:** direktif SDK'nın yüzeyini derlenen bir örnekle öğretir; örnek `directives/fixtures/` altında bir betik dosyasıdır ve test direktifteki kod bloğunun bu dosyayla bayt bayt aynı olduğunu, `tsc`'den geçtiğini ve derlendiğini denetler. Ham operasyon öğretilmez.

## Sonuçlar

- **Kazanç:** Her direktif tek kaynağa, her sayı bir kanıta, her ajan çağrısı bir sürüme bağlı. Dil kararı ölçüme açık: A4.2'de aynı brief'le Türkçe bir anayasa çevirisi kör karşılaştırılabilir.
- **Bedel:** Anayasa bir çeviridir; FELSEFE'nin üslubu İngilizcede değişir. İki dil bir arada: direktif İngilizce, film ve belgeler Türkçe; ajan direktifte söylendiği gibi filmin dilinde yazar.
- **Yeniden açma koşulu:** Bir ölçüm (A4.2'nin brief'ten yazım deneyi ya da kalibrasyon) Türkçe direktifin aynı setle daha iyi sonuç verdiğini gösterirse dil yeniden açılır. Pinli sürümleme, zanaat dosyalarının sık değiştiği bir dönemde her değişiklikte altı rolün yeniden değerlendirilmesini isterse, pin yalnızca ilgili zanaat dosyasına daraltılır.
