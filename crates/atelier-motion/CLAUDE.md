# atelier-motion

Motorun hareket kütüphanesi (`atelier.motion@N`) ve primitif sözleşmeleri (A1.4). İkisi de **veridir**: `library/` ve `primitives/` altındaki JSON dosyaları derlemeye gömülür. Bağlayıcı tanım [`spec/02`](../../spec/02-belge-modeli.md) §7, §10, §11 ve [`spec/03`](../../spec/03-kisit-dili.md) §2 (R10, R11), §4, §7.5. Karar: [ADR 0028](../../docs/adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md).

## Yapı

| Yer | İş |
|---|---|
| `library/atelier.motion@1.json` | Hareket kütüphanesi. Her token belgedeki yazımının aynısıdır, `source` dahil |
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

- **Yayımlanmış dosya değişmez.** Bir token'ın ya da bir sözleşmenin anlamı değişecekse yeni sürüm yazılır (`atelier.motion@2`, `text@2`). Belgeler eski sürüme bağlı kalır (`spec/02` §0).
- **Kütüphane iki belgeyle birebir:** `docs/mimari.md` §3.2 ve `spec/02` §7. `tests/motion/tables.rs` üçünü karşılaştırır; biri değişirse ötekiler de aynı committe değişir.
- **Her sayı bir kaynağa bağlıdır.** Yeni bir token ya da aralık, ölçümüyle (`references/…/motion-measurements.json`) ya da araştırma raporundaki kaynağıyla gelir.
- **Yeni primitif:** dosyayı `primitives/` altına yaz, `registry.rs`'teki listeye ekle. Tutarlılık testi her adın tanımlı ve doğru türde olduğunu denetler. Belgelerde kullanılacaksa `spec/ornekler` testleri onunla da geçmeli.
- **Sözleşme alanları:** hepsi zorunlu; yalnızca aralık sınırları, `uses`, `repeat` ve `content_change` yazılmayabilir. Belgedeki "varsayılan değer yok" kuralı primitif parametrelerine de uygulanır: isteğe bağlı parametre yoktur.
- **Ret kodları:** `unknown_primitive` (`nodes/<id>/use`), `unknown_slot` (yuva ya da rol), `prop_schema` (parametre, `text_role`, anahtar kare), `reading_window` (`each` penceresi). Eksik token, varlık ya da düğüm burada değil, doğrulamada (`dangling_reference`) raporlanır.
- **Kod destekli primitif birinci sınıftır:** `behavior` = `{"code": {"modules": […]}}`. Sözleşmenin geri kalanı veri primitifleriyle aynıdır. Modül baytları hash'le sabittir; kod değişirse yeni sürüm. TypeScript modülü `compiled: {path, hash}` ile çalışan JavaScript'i de sabitler (ADR 0046). Çalışma zamanı ve hash karşılaştırması `atelier-code`'dadır (ADR 0045). İlk kodlu primitif `burst@1`; yalnızca shader'dan oluşan ilki `grain_gradient@2` (ADR 0071; @1 taslak veri sözleşmesi olarak kalır).
- **Bir özellik tek kanalda hareket eder:** `ambient`, yuva ve enum sembolü bildirimleri aynı adı farklı kanala bağlayamaz.
- **Kanal türleri** (`translate`, `depth`, `scale`, `rotate`, `opacity`, `blur`, `color`, `mask`, `content`) azaltılmış hareket kuralının girdisidir; kural yol haritasında ayrı bir adım.

## Testler

- **Birim:** her dosya ayrışır ve tutarlıdır; tutarsız sözleşmeler reddedilir; kütüphane kaynak iddiaları.
- **Entegrasyon**, `tests/motion/`:
  - `tables`: kütüphane = `docs/mimari.md` §3.2 = `spec/02` §7.
  - `contracts`: beş örnek sözleşmeden geçer; her ret kodu yolunda.
