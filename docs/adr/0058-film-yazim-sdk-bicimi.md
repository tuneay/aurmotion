# 0058. Film yazım SDK'sının biçimi: `@atelier/sdk`, belgenin sözcükleriyle ince kurucular, yol → satır kaynak haritası

- **Durum:** Önerildi (2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [0051](0051-film-yazim-sdk.md) (SDK → belge kararı); [`packages/sdk/CLAUDE.md`](../../packages/sdk/CLAUDE.md); deney [`a4.0-sdk-deney-raporu.md`](../a4.0-sdk-deney-raporu.md); [`spec/02`](../../spec/02-belge-modeli.md), [`spec/03`](../../spec/03-kisit-dili.md) §3, §7.2, [`spec/04`](../../spec/04-operasyonlar.md) §2–§3; [0016](0016-rust-tiplerinden-typescript-ve-json-schema.md), [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md), [0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md)

## Bağlam

0051, Claude'un filmi `packages/types` üstünde ince bir TypeScript SDK'sıyla yazmasına karar verdi ve A4.0'a üç şeyi bıraktı: paketin adı ve sınırı, API yüzeyi, çelişki raporunu betik satırına bağlayan kaynak haritasının biçimi. Kısıtlar: SDK'da yeni anlam yok; tipler yalnızca üretilenlerden; varsayılan yok; `because` zorunlu; örneklerdeki altı primitif ve dört kısıt türü; beş örnek belge altın baytlarla bit bit.

## Değerlendirilen seçenekler

- **Kendi sözlüğü olan SDK** (camelCase alanlar, kısaltmalar, şekil değiştiren yardımcılar): yoğun; ama her ad bir çeviri tablosudur ve belgeden sapma riskini (R1) büyütür.
- **Belgenin sözcükleriyle ince katman:** alan adları belgenin adlarıdır; SDK yalnızca kurucu, çapa aritmetiği ve birim ekler. Seçilen.
- **Primitif tipleri:** (a) sözleşmeden üretim: 0028'in yeniden açma koşulu, bu adımda açılmaz; (b) tipsiz genel katman: eksik parametre ancak kabul hattında yakalanır; (c) elle yazılı seçenek tipleri ve tür tablosu, sözleşme dosyalarına karşı sapma testiyle. Seçilen (c).
- **Kaynak haritası:** operasyon indeksi → konum (kaba; bir `insert_node` on satırdan doğar) ya da **belge yolu → konum** (çözücünün etiketleri ve önerilerin yolları zaten belge yollarıdır). Seçilen ikincisi.

## Karar

1. **Paket:** `packages/sdk`, `@atelier/sdk`, kod adı `atelier-sdk`. Çalışma zamanı bağımlılığı yok; tipler `@atelier/types`'tan. `erasableSyntaxOnly`; Node 24 tipleri yerinde siler, betik dosyası doğrudan koşar. İki giriş: `.` (ev sahibinden bağımsız çekirdek) ve `./node` (Node ev sahibi: betik yükleme, V8 çağrı konumları, zarf).
2. **Yüzey.** `script(build)` bir betik tanımlar; ev sahibi onu bir `Draft` üstünde koşturur ve `compile` tek doğuş `batch`'ini üretir. `Draft`: `color`, `palette`, `type` (kaynak `document`), `lib(...adlar)` (kütüphane dosyasından kopya), `asset`, `film`, `constraint`, `lock`. `Film.shot`, `Shot.layer` ve `Shot.transition`, `Layer.motion`/`enter`/`exit`, `Layer.keyframe`, `Layer.propPath`. Çapalar `after`, `before`, `offset`, `snap`, `pin` ile kısıt, `plus` ile anahtar kare anı verir. Birimler `ms`, `beats`, `px`, `permille`, `mdeg`; zaman boyutu `hug`, `fill`, `fixed`. Altı kurucu: `text`, `wordSwap`, `grainGradient`, `iris`, `mark`, `solid`.
3. **Sözcükler belgenin sözcükleridir.** Tek yeniden adlandırma 0051 §4'ün istediği `because`'dur: hareket, kısıt, geçiş ve kilitte belgenin `cause`'u. `.enter()` ve `.exit()`, adını taşıyan yuva ve rol demektir; başka her yuva `motion(yuva, rol, …)` ile açık yazılır.
4. **Türetilen tek şey kardeş sırasıdır:** `order`, oluşturma sırasından `a`…`z`, `za`…`zz`, `zza`… (bayt sıralı, sonu `0` olmaz). Betik sırayı yazar; anahtar onun kodlamasıdır.
5. **Varsayılan yok; `tsc` birinci dönüştür.** Eksik alan, birimsiz sayı, yayda süre ya da eğride süresizlik, yanlış türde token (eğri yerine renk), sözleşmede olmayan yuva ya da parametre, canlandırılamayan özellikte anahtar kare, kütüphanede olmayan ad: hepsi tip hatası (`test/types.test.ts`, 16 durum). Kütüphane tokenının türü, tokenın alan şeklinden okunur (`duration_ms` → yay, `tau_ms` → `exp_in`…). Geri kalanı (dilbilgisi, aralık, çözülebilirlik) kabul hattınındır; SDK yinelemez.
6. **Primitif kurucuları** elle yazılı seçenek tipleri ve tür tablosudur (`text: "text"`, `align: "enum"`, `x: "px"`…). `test/contracts.test.ts` her tabloyu `crates/atelier-motion/primitives/<ad>.json` ile karşılaştırır: parametreler, türler, yuvalar, roller, enum sembollerinin kendi parametreleri, canlandırılabilirler. Sözleşme TypeScript'e üretildiğinde (0028'in koşulu) kurucular da üretilir.
7. **Kaynak haritası:** `{path, loc}` girdileri; `path` bir belge yolu (`nodes/card/motions/enter`, `constraints/c`), `loc` `{file, line, column}`. Her SDK çağrısı yazdığı en derin yolu kaydeder; arama en yakın atadır (`locate`). Çözücünün kaynak etiketleri (`spec/03` §7.2) kuralın okuduğu alana çevrilir (`labelPath`: `timing:s2` → `nodes/s2/timing`, `reading:closing` → `nodes/closing/props`…); `explain(rejection, map)` her bulguyu, döngü kenarını ve öneriyi betikte yerine koyar. Konumu ev sahibi verir (`Host.locate`): Node'da V8'in çağrı yığını; tip silme konumları koruduğu için JavaScript kaynak haritası gerekmez. A4.2'nin QuickJS ev sahibi kendi `Host`'unu getirir.
8. **Bilinçli kapsam dışı:** marka kiti tokenları (`brand:` kaynağı), `group` düğümü, doğuştan sonraki düzenleme betikleri, iddialar (`expect`, 0051 §6), kum havuzu. A4.1–A4.2'nin işi.

## Sonuçlar

- **Kazanç:** Beş örnek belge birer betikten, gerçek kabul hattıyla altın baytlarla bit bit üretiliyor; 04'ün 8 kenarlı raporu üç öneriyle birlikte betik satırlarına iniyor. On altı yanlış `tsc`'de duruyor. SDK lehçesi yok: bir betiği okuyan, şartnameyi okur.
- **Bedel:** Primitif tipleri elle yazılı; sapma testi var, üretim yok. `because` tek çeviri. Yoğunluk sınırlı: deney raporundaki oran 3×'in altında.
- **Yeniden açma koşulu:** Bu ADR SDK'nın **biçimini** sabitler, varlığını değil; varlık 0051'indir ve ilk deney 0051'in yeniden açma koşulunu tetikledi (rapor §5). Kurucunun kararı: oran kabul edilir ve 0051'in eşiği yeni bir ADR'yle düzeltilir, ya da 0051 yeniden açılır. Primitif sözleşmesi TypeScript'e üretilince 6. madde değişir.
