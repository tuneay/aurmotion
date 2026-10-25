# atelier-sdk (`@atelier/sdk`)

Film yazım SDK'sı (A4.0): Claude filmi bu paketle TypeScript olarak yazar; betik bir `Draft` kurar, ev sahibi onu tek doğuş `batch`'ine ve kaynak haritasına derler, motorun kabul hattı yargılar. Kararlar: [ADR 0051](../../docs/adr/0051-film-yazim-sdk.md) (SDK → belge), [ADR 0058](../../docs/adr/0058-film-yazim-sdk-bicimi.md) (biçim), [ADR 0059](../../docs/adr/0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md) (yuvarlak yolculuk), [ADR 0062](../../docs/adr/0062-sdk-esigi-olcume-gore-duzeltildi.md) (eşik ve cırcır). İlk deney: [`docs/a4.0-sdk-deney-raporu.md`](../../docs/a4.0-sdk-deney-raporu.md).

## Yapı

| Dosya | İş |
|---|---|
| `src/film.ts` | `script`, `Draft`, `Film`, `Shot`, `Layer`; `compile` → `{op, map}` |
| `src/primitives.ts` | Altı kurucu (`text`, `wordSwap`, `grainGradient`, `iris`, `mark`, `solid`), tür tabloları, değer sarma |
| `src/refs.ts` | Çapa aritmetiği (`after`, `before`, `offset`, `snap`, `pin`, `plus`); token, varlık, katman, anahtar kare, hareket referansları |
| `src/units.ts` | `ms`, `beats`, `px`, `permille`, `mdeg`; `hug`, `fill`, `fixed` |
| `src/library.ts` | `atelier.motion@1` dosyasından kütüphane tokenları; türü alan şeklinden |
| `src/source-map.ts` | `locate`, `labelPath`, `explain`, `format` |
| `src/host.ts` | `Host.locate`: konumu ev sahibi verir |
| `src/node.ts` | Node ev sahibi: `runScript`, `v8Host`, `proposal` |
| `examples/` | Beş örnek belgenin betikleri; `out/` commit'li batch'ler ve 04'ün reddi |
| `examples/golden/` | Altın örnekler: emsal bölümlerinin elle yazımı (0007'nin başlıkları, 0008'in kilidi); batch'leri `out/golden/`'da ([rapor](../../docs/altin-ornekler-raporu.md)) |
| `scripts/` | `build` (batch'leri yazar), `apply` (ikiliden geçirir ve açıklar), `golden` (kabul edilen belgeyi yazar), `engine` (cargo köprüsü) |
| `experiment/` | İlk deney: elle yazılmış ham batch'ler (`raw/`), `check` (bir deneme), `density` (ölçüm kitaplığı), `measure` (tablo) |

## Kurallar

- **SDK'da anlam yok.** Her alan belgenin kendi adıyla yazılır; tek çeviri `because` → `cause`. Türetilen tek şey kardeş sırası (`orderKey`). Dilbilgisi, aralık, çözülebilirlik denetimleri burada yinelenmez; kabul hattınındır.
- **Tipler üretilenlerden.** `@atelier/types` dışında belge tipi yazılmaz; `Px`, `Ms`, `FilmFields` gibi tipler oradan türetilir (`Extract`, `Omit`). Primitif seçenek tipleri ve tür tabloları elle yazılıdır ve `test/contracts.test.ts` onları sözleşme dosyalarıyla karşılaştırır.
- **Varsayılan yok.** Eksik alan `tsc` hatasıdır; `test/types.test.ts`'teki `@ts-expect-error` satırları bunun testidir. Bir kurucuya isteğe bağlı alan ekleme.
- **Konum ev sahibinden.** Çekirdek (`src/index.ts`) Node'u bilmez; V8 ve `import()` yalnızca `src/node.ts`'te. A4.2'nin QuickJS ev sahibi kendi `Host`'unu getirir.
- **Betik dosyası doğrudan koşar.** Node 24 tipleri yerinde siler; `erasableSyntaxOnly` açık: enum, namespace, parametre özelliği yok. Göreli içe aktarmalar `.ts` uzantılı.

## Komutlar

```bash
pnpm --filter @atelier/sdk typecheck            # tsc; types.test.ts'in tip testleri dahil
pnpm --filter @atelier/sdk test                 # node --test: compile, contracts, examples, types
pnpm --filter @atelier/sdk build                # examples/out/*.batch.json ve out/golden/'ı yeniler
node packages/sdk/scripts/apply.ts <betik.ts>   # ikiliden geçirir, reddi satırlarla açıklar (cargo gerekir)
node packages/sdk/scripts/apply.ts packages/sdk/examples/04-celiski.ts --out packages/sdk/examples/out/04-celiski.rejection.json
node packages/sdk/experiment/measure.ts         # deney tablosu
```

## Testler

- `compile`: birimler, çapa aritmetiği, sıra anahtarları, batch'in biçimi, kaynak haritası, `labelPath`, `explain`, SDK hataları.
- `contracts`: tür tabloları sözleşme dosyalarıyla birebir.
- `examples`: her betik commit'li batch'ini verir (bayatsa `pnpm --filter @atelier/sdk build`); 04'ün commit'li reddi betik satırlarına düşer.
- `golden`: her altın örnek commit'li batch'ini verir, her yolu betikte bir satıra düşer. Render ve ölçüm `docs/altin-ornekler/_tools/render.sh`'ta (cargo ve GPU ister).
- `types`: `tsc`'nin reddettiği on altı durum.
- `density`: ADR 0062'nin cırcırı; beş örnekte SDK betikleri ham batch'lere karşı ilk ölçüm kadar yoğun kalır (tabanlar okunur 2,2× bayt / 1,9× token, sıkışık 1,2× / 1,5×). Oran yükselirse taban yükseltilir.
- Rust yarısı `crates/atelier-engine/tests/sdk`: commit'li batch'ler altın baytları verir; 04'ün reddi commit'li olanla bayt bayt aynı.
