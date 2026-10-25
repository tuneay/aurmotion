# atelier-motion

Motorun hareket kütüphanesi (`atelier.motion@N`) ve primitif sözleşmeleri (A1.4). İkisi de **veridir**: `library/` ve `primitives/` altındaki JSON dosyaları derlemeye gömülür. Bağlayıcı tanım [`spec/02`](../../spec/02-belge-modeli.md) §7, §10, §11 ve [`spec/03`](../../spec/03-kisit-dili.md) §2 (R10, R11), §4, §7.5. Karar: [ADR 0028](../../docs/adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md).

## Yapı

| Yer | İş |
|---|---|
| `library/atelier.motion@<N>.json` | Hareket kütüphanesi. Her token belgedeki yazımının aynısıdır, `source` dahil. `@2` = `@1`'in bütün token'ları aynı değerle + filmin kamerasının üç ölçülmüş eğrisi (`ease.into_cut`, `ease.from_cut`, `ease.pull_out`; ADR 0096) |
| `primitives/<ad>@<sürüm>.json` | Bir primitifin sözleşmesi: parametreler, yuvalar, canlandırılabilir özellikler, okuma penceresi, R11 kuralları, rastgelelik, `behavior` (veri ya da kod) |
| `primitives/<ad>@<sürüm>/` | Kodlu primitifin modülleri: `logic.ts` ve derlenmiş `logic.js` (ADR 0046); `tsconfig.json` denetler, `tsconfig.emit.json` derler |
| `src/contract.rs` | Sözleşme dosyasının tipleri |
| `src/registry.rs` | Gömülü sözleşmeler, kodlu primitiflerin modül dosyaları (`module_file`) ve tutarlılık denetimi |
| `src/library.rs` | Gömülü kütüphane sürümleri |
| `src/check.rs` | `Contracts`: kabul hattının `PrimitiveContracts` kancası |

Kim okur:
- `atelier-solver`: okuma pencerelerini (R10), R11'i ve gevşetmelerini.
- `atelier-perception`: kütüphaneyi (`library_token` kuralı).
- Motor: `Hooks { primitives: &Contracts, solver: &Solver }`.

## Kurallar

- **Yayımlanmış dosya değişmez.** Bir token'ın ya da bir sözleşmenin anlamı değişecekse yeni sürüm yazılır (`atelier.motion@2`, `text@3`). Belgeler eski sürüme bağlı kalır (`spec/02` §0). Tek istisna, bir kez ([ADR 0086](../../docs/adr/0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md)): taslağın ya da hiç çizilmemiş bir yuvanın anlamı konduğunda `does` o anlama getirilir ve `stage` `defined` olur; hiçbir piksel değişmez, çünkü önce yoktu. A3.3 bütün taslakları böyle kesinleştirdi; bundan sonra dosya donar.
- **Yerini alan sürüm** `superseded_by` ile söylenir (`grain_gradient@1` → `@2`): aynı primitif, daha büyük, yayımlanmış sürüm (test). Eski sürüm çizilmeye devam eder; kütüphane kartı yeni belgeyi halefle yazar. Kabulü genişleten değişiklik (bir `uses` listesine halefin eklenmesi) hiçbir belgeyi geçersiz kılmaz.
- **Kütüphane iki belgeyle birebir:** `docs/mimari.md` §3.2 ve `spec/02` §7 en yeni sürümü (`latest`) gösterir. `tests/motion/tables.rs` üçünü karşılaştırır; biri değişirse ötekiler de aynı committe değişir. Yeni sürüm yalnızca ekler: `version_2_keeps_every_token_of_version_1`.
- **Her sayı bir kaynağa bağlıdır.** Yeni bir token ya da aralık, ölçümüyle (`references/…/motion-measurements.json`) ya da araştırma raporundaki kaynağıyla gelir.
- **Yeni primitif:** dosyayı `primitives/` altına yaz, `registry.rs`'teki listeye ekle. Tutarlılık testi her adın tanımlı ve doğru türde olduğunu denetler. Belgelerde kullanılacaksa `spec/ornekler` testleri onunla da geçmeli.
- **Sözleşme alanları:** hepsi zorunlu; yalnızca aralık sınırları, `uses`, `repeat`, `content_change` ve `superseded_by` yazılmayabilir. Belgedeki "varsayılan değer yok" kuralı primitif parametrelerine de uygulanır: isteğe bağlı parametre yoktur.
- **Ret kodları:** `unknown_primitive` (`nodes/<id>/use`), `unknown_slot` (yuva ya da rol), `prop_schema` (parametre, `text_role`, anahtar kare), `reading_window` (`each` penceresi). Eksik token, varlık ya da düğüm burada değil, doğrulamada (`dangling_reference`) raporlanır.
- **Kod destekli primitif birinci sınıftır:** `behavior` = `{"code": {"modules": […]}}`. Sözleşmenin geri kalanı veri primitifleriyle aynıdır. Modül baytları hash'le sabittir; kod değişirse yeni sürüm. TypeScript modülü `compiled: {path, hash}` ile çalışan JavaScript'i de sabitler (ADR 0046). Çalışma zamanı ve hash karşılaştırması `atelier-code`'dadır (ADR 0045). İlk kodlu primitif `burst@1`; yalnızca shader'dan oluşan ilki `grain_gradient@2` (ADR 0071); `grain_gradient@1` onunla çizilir (ADR 0086).
- **Primitifler** (A3.3, ADR 0084–0086): `solid@1`, `mark@1`, `text@1`, `text@2` (T05'in vurgusu), `word_swap@1`, `iris@1`, `grain_gradient@1` ve `@2`, `cursor@1` (T06), `focus@1` (T18), `burst@1`. Hepsi `defined`.
- **Bir özellik tek kanalda hareket eder:** `ambient`, yuva ve enum sembolü bildirimleri aynı adı farklı kanala bağlayamaz.
- **Kanal türleri** (`translate`, `depth`, `scale`, `rotate`, `opacity`, `blur`, `color`, `mask`, `content`) azaltılmış hareket kuralının girdisidir; kural A3.5. Anlamları ve bileşimleri ADR 0084'te: değerlendirici bir yuvanın yalnızca bildirdiği özelliklere, bildirilen kanalda yazar. Bir yuvanın `animates`'i hareket edenin tamamını söylemeli.

## Testler

- **Birim:** her dosya ayrışır ve tutarlıdır; tutarsız sözleşmeler reddedilir; kütüphane kaynak iddiaları.
- **Entegrasyon**, `tests/motion/`:
  - `tables`: kütüphane = `docs/mimari.md` §3.2 = `spec/02` §7.
  - `contracts`: beş örnek sözleşmeden geçer; her ret kodu yolunda; yayımlananlar ve hepsinin `defined` olduğu; `superseded_by`.
