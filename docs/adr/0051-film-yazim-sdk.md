# 0051. Film yazım SDK'sı: Claude filmi TypeScript ile yazar, kod operasyona derlenir, belge tek gerçek kalır

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı). Yeniden açma koşulu A4.0'ın ilk deneyinden sonra [0062](0062-sdk-esigi-olcume-gore-duzeltildi.md) ile düzeltildi (2026-10-24). A4.2'nin düzeltme döngüsü deneyinden sonra kalır: [0076](0076-duzeltme-dongusu-deneyi-ve-0051in-akibeti.md) (2026-10-25; ikinci ölçümde SDK 22 deneme, ham 23; doğru 20/20'ye 18/20)
- **Tarih:** 2026-10-24
- **Kaynak:** [`oneriler/2026-10-mimari-sicrama.md`](../oneriler/2026-10-mimari-sicrama.md) §2, §4 Ö1, §5; [`mimari.md`](../mimari.md) §2, §4; [`cekirdek-mimari.md`](../cekirdek-mimari.md) §6, §12.8; ADR [0002](0002-niyet-belgesi.md), [0003](0003-semaya-bagli-operasyon-gunlugu.md), [0008](0008-beyin-bulutta-eller-masaustunde.md), [0016](0016-rust-tiplerinden-typescript-ve-json-schema.md), [0027](0027-zaman-cozucusu.md), [0029](0029-kodlu-primitifler-birinci-sinif.md); [0045](0045-js-motoru-quickjs-ve-kum-havuzu.md) (QuickJS kum havuzu), [0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md) (mantık modülü API'si, yazım anında derleme)

## Bağlam

Kurucunun yönlendirmesi (2026-10-24): Claude, Claude Motion'daki gibi kod yazarak film üretecek; hedef bunun motion için baştan sona özelleşmiş hali. Bugünkü mimaride Claude'un birincil arayüzü niyet belgesine tipli operasyon yazmak (`spec/04`), kod ikinci yol (0029). Operasyon dizisi bir makine arayüzüdür: değişken, döngü, fonksiyon ve ad yoktur; M2 örneği 13 saniyelik bölüm için okunur biçimde 14,7 KB'tır. Serbest kod ise Claude'un en iyi olduğu biçimdir ama ölçülemez, cerrahi düzenlenemez ve deterministik değildir (Y4).

Çözücü zengin bir ret dili zaten üretiyor: döngü, eksik süre, kaynak etiketleri ve yazılabilir yollarda uygulanabilir öneriler (0027). Eksik olan bunu Claude'un yazdığı kodun satırına bağlamak. P5 kum havuzunu (QuickJS-ng, 0045) ve TypeScript'in yazım anında derlenmesini (0046) kararlaştırdı; bu ADR aynı motoru ve aynı derleme kuralını kullanır.

## Değerlendirilen seçenekler

- **Ham operasyonlar (bugünkü):** Doğru ve ölçülebilir; ama Claude'un biçimi değil, token maliyeti yüksek, yeniden kullanım yok.
- **Kod kaynak gerçeği (Claude Motion, Remotion):** Claude'un biçimi; ama belgesiz: hash kanıtı, çözücü, operasyon günlüğü ve kullanıcının doğrudan düzenlemesi dışarıda kalır. Editördeki değişikliği koda geri taşımak çözülmemiş sorun.
- **SDK → belge:** Claude TypeScript yazar; kod operasyon üretir; belge tek gerçek kalır. Seçilen.

## Karar

1. **`packages/sdk` (kod adı `atelier-sdk`).** Tipleri `packages/types`'tan alır; elle tip yazılmaz (0016). Üstüne yalnızca ergonomi: kurucular, çapa aritmetiği, tipli birimler (`ms`, `beats`, `px`, `permille`), tarif fonksiyonları, iddialar. **SDK'da yeni anlam yoktur;** her çağrı bir ya da birkaç operasyona açılır. Anlam belgede ve çözücüdedir.
2. **Film betiği geçicidir.** Beyinde, 0045'in kum havuzunda, bir belge anlık görüntüsüne karşı çalışır; G/Ç, saat ve rastgelelik yoktur; çıktısı bir operasyon `batch`'idir. Betik gerçek değil **köken**dir: `veri-mimarisi.md` §5.1'e göre saklanır, yeniden oynatılabilir. Kullanıcının editördeki doğrudan düzenlemesi aynı belgeye yazılır; iki gerçek yoktur.
3. **Yazım anında derleme, beyinde.** Betik ve film başına yazılan kodlu primitif mantığı TypeScript'tir; depodaki TypeScript sürümüyle, `strict` ve `erasableSyntaxOnly` altında beyinde denetlenip JS'e derlenir (0046'nın kuralı). Motor yalnızca JS çalıştırır; motorda TypeScript derleyicisi yoktur.
4. **Varsayılan yok, kaynaksız sayı yok.** Zorunlu alan eksikse `tsc` durur. Eğri yalnızca token kabul eder; ölçülmüş yeni eğri `measured(...)` ile kaynağını taşır ve kütüphane sürümü ister (0028). `because` zorunludur (`HRK-20`). Marka kimliği dışındaki değer `because` ister ve linter uyarır (`mimari.md` §3.2).
5. **Dört dönüş.** Tip tanıları (`tsc`); kabul hattı reddi (`Rejection`, çelişki raporu) **betikteki satıra bağlı** kaynak haritasıyla; linter bulguları; test raporu: hareket şartnamesi, **şartname farkı** (hedef ile ölçülen aynı şemada; `mimari.md` §3.5), olay tabanlı kontak föyü, iddia sonuçları.
6. **İddialar.** Betikle gelen `expect(...)` cümleleri telemetri üstünde koşar. Kullanıcı düzeltmesinden doğan iddia proje kuralı olarak saklanır ve sonraki her derlemede koşar: aynı düzeltme iki kez istenmez (ilke 9).
7. **Kalıcı kod sözleşmelidir.** Yeniden kullanılacak her şey kodlu primitif olarak sözleşmeye girer (0028 §4, 0029, 0046). Kazanan betik fonksiyonları sürümlü tarif kütüphanesine terfi eder (`mimari.md` §3.3); yeri A4.1'de kararlaşır.
8. **Beyin motor çekirdeğini WASM ile taşır.** `atelier-doc`, `atelier-solver`, `atelier-motion`, `atelier-eval`, `atelier-perception` beyinde WASM olarak koşar; derleme, çözüm, linter ve telemetri masaüstüne gidip gelmez. Render yine işçidedir (`wgpu` WASM'a girmez). 0008 değişmez: Claude'u yalnızca beyin çağırır; motor beyinle konuşur. 0045'in notu geçerlidir: wasm32'de duvar saati emniyeti ev sahibinin saatine bağlanır.
9. **Yuvarlak yolculuk testi.** `spec/ornekler`'deki her belge bir SDK betiğinden altın baytlarla bit bit üretilir; CI tazelik denetimi SDK'nın belgeden sapmasını yakalar.

## Sonuçlar

- **Kazanç:**
  - Claude en iyi olduğu biçimde yazar; token ve deneme sayısı düşer (ölçülecek: A4.0'ın ilk deneyi).
  - Cerrahi düzenleme, hash kanıtı, çözücü ve operasyon günlüğü olduğu gibi kalır; kullanıcı ve ajan aynı belgeye yazar.
  - Kütüphane her filmle büyür: tarif, primitif, kural.
  - Kum havuzu ve derleme kuralı P5 ile ortaktır; ikinci bir motor yoktur.
- **Bedel:**
  - SDK lehçesi riski; yuvarlak yolculuk testi ve üretilen tipler buna karşı.
  - WASM köprüsü yeni iş; `atelier-eval` bütün kanalları değerlendirene kadar (A3.3) telemetri eksik kalır.
  - Direktifler SDK'ya göre yazılır (A4.1).
- **Yeniden açma koşulu:** A4.0'ın ilk deneyinde SDK ham operasyona göre çıktı token'ını 3 kat altına indirmezse ya da deneme sayısını düşürmezse. Kum havuzu bit bit determinizm veremezse betiğin nerede çalışacağı yeniden değerlendirilir (0029'un koşuluyla aynı).

## Yol haritası

Yeni adım **A4.0 · Film yazım SDK'sı**, A4.1 ile paralel, A4.2'den önce; motor değişikliği istemediği için A2.4 ile de paralel yürüyebilir. Bitti tanımı: beş örnek belge SDK betiğinden altın hash'lerle üretiliyor; çelişki raporu betik satırına bağlanıyor; ilk deneyin eşiği ölçülmüş.
