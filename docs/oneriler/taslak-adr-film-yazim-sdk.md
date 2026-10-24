# Taslak ADR. Film yazım SDK'sı: Claude filmi TypeScript ile yazar, kod operasyona derlenir, belge tek gerçek kalır

- **Durum:** Taslak öneri, numarasız. Kullanıcı onayıyla numara alır ve `docs/adr/` altına taşınır.
- **Tarih:** 2026-10-24
- **Kaynak:** [`2026-10-mimari-sicrama.md`](2026-10-mimari-sicrama.md) §2, §4 Ö1, §5; ADR [0002](../adr/0002-niyet-belgesi.md), [0003](../adr/0003-semaya-bagli-operasyon-gunlugu.md), [0008](../adr/0008-beyin-bulutta-eller-masaustunde.md), [0016](../adr/0016-rust-tiplerinden-typescript-ve-json-schema.md), [0027](../adr/0027-zaman-cozucusu.md), [0029](../adr/0029-kodlu-primitifler-birinci-sinif.md)

## Bağlam

Kurucunun yönlendirmesi (2026-10-24): Claude, Claude Motion'daki gibi kod yazarak film üretecek; hedef bunun motion için baştan sona özelleşmiş hali. Bugünkü mimaride Claude'un birincil arayüzü niyet belgesine tipli operasyon yazmak (`spec/04`), kod ikinci yol (ADR 0029). Operasyon dizisi bir makine arayüzüdür: değişken, döngü, fonksiyon ve ad yoktur; M2 örneği 13 saniyelik bölüm için okunur biçimde 14,7 KB'tır. Serbest kod ise Claude'un en iyi olduğu biçimdir ama ölçülemez, cerrahi düzenlenemez ve deterministik değildir (Y4).

Çözücü zengin bir ret dili zaten üretiyor: döngü, eksik süre, kaynak etiketleri ve yazılabilir yollarda uygulanabilir öneriler (ADR 0027). Eksik olan bunu Claude'un yazdığı kodun satırına bağlamak.

## Değerlendirilen seçenekler

- **Ham operasyonlar (bugünkü):** Doğru ve ölçülebilir; ama Claude'un biçimi değil, token maliyeti yüksek, yeniden kullanım yok.
- **Kod kaynak gerçeği (Claude Motion, Remotion):** Claude'un biçimi; ama belgesiz: hash kanıtı, çözücü, operasyon günlüğü ve kullanıcının doğrudan düzenlemesi dışarıda kalır. Editördeki değişikliği koda geri taşımak çözülmemiş sorun.
- **SDK → belge:** Claude TypeScript yazar; kod operasyon üretir; belge tek gerçek kalır. Önerilen.

## Karar (öneri)

1. **`packages/sdk` (kod adı `atelier-sdk`).** Tipleri `packages/types`'tan alır; elle tip yazılmaz (ADR 0016). Üstüne yalnızca ergonomi: kurucular, çapa aritmetiği, tipli birimler (`ms`, `beats`, `px`, `permille`), tarif fonksiyonları, iddialar. **SDK'da yeni anlam yoktur;** her çağrı bir ya da birkaç operasyona açılır. Anlam belgede ve çözücüdedir.
2. **Film betiği geçicidir.** Beyinde, P5'in kum havuzunda, bir belge anlık görüntüsüne karşı çalışır; G/Ç, saat ve rastgelelik yoktur; çıktısı bir operasyon `batch`'idir. Betik gerçek değil **köken**dir: `veri-mimarisi.md` §5.1'e göre saklanır, yeniden oynatılabilir.
3. **Varsayılan yok, kaynaksız sayı yok.** Zorunlu alan eksikse `tsc` durur. Eğri yalnızca token kabul eder; ölçülmüş yeni eğri `measured(...)` ile kaynağını taşır ve kütüphane sürümü ister (ADR 0028). `because` zorunludur (`HRK-20`).
4. **Dört dönüş.** Tip tanıları (`tsc`); kabul hattı reddi (`Rejection`, çelişki raporu) **betikteki satıra bağlı** kaynak haritasıyla; linter bulguları; test raporu (telemetri, kontak föyü, iddia sonuçları).
5. **İddialar.** Betikle gelen `expect(...)` cümleleri telemetri üstünde koşar. Kullanıcı düzeltmesinden doğan iddia proje kuralı olarak saklanır ve sonraki her derlemede koşar: aynı düzeltme iki kez istenmez.
6. **Kalıcı kod sözleşmelidir.** Yeniden kullanılacak her şey kodlu primitif olarak sözleşmeye girer (ADR 0028 §4, 0029). Kazanan betik fonksiyonları sürümlü tarif kütüphanesine terfi eder.
7. **Beyin motor çekirdeğini WASM ile taşır.** `atelier-doc`, `atelier-solver`, `atelier-motion`, `atelier-eval`, `atelier-perception` beyinde WASM olarak koşar; derleme, çözüm, linter ve telemetri masaüstüne gidip gelmez. Render yine işçidedir (`wgpu` WASM'a girmez). ADR 0008 değişmez: Claude'u yalnızca beyin çağırır; motor beyinle konuşur.
8. **Yuvarlak yolculuk testi.** `spec/ornekler`'deki her belge bir SDK betiğinden altın baytlarla bit bit üretilir; CI tazelik denetimi SDK'nın belgeden sapmasını yakalar.

## Sonuçlar

- **Kazanç:**
  - Claude en iyi olduğu biçimde yazar; token ve deneme sayısı düşer (ölçülecek: ilk deney).
  - Cerrahi düzenleme, hash kanıtı, çözücü ve operasyon günlüğü olduğu gibi kalır; kullanıcı ve ajan aynı belgeye yazar.
  - Kütüphane her filmle büyür: tarif, primitif, kural.
- **Bedel:**
  - SDK lehçesi riski; yuvarlak yolculuk testi ve üretilen tipler buna karşı.
  - WASM köprüsü ve kum havuzu (P5 ile ortak) yeni iş.
  - Direktifler SDK'ya göre yazılır (A4.1).
- **Yeniden açma koşulu:** İlk deneyde SDK ham operasyona göre token'ı 3 kat altına indirmezse ya da deneme sayısını düşürmezse öneri düşer. Kum havuzu bit bit determinizm veremezse betiğin nerede çalışacağı yeniden değerlendirilir (ADR 0029'un koşuluyla aynı).

## Yol haritası (öneri)

Yeni adım **A4.0 · Film yazım SDK'sı**, A4.1 ile paralel, A4.2'den önce. Bitti tanımı: beş örnek belge SDK betiğinden altın hash'lerle üretiliyor; çelişki raporu betik satırına bağlanıyor; ilk deneyin eşiği ölçülmüş.
