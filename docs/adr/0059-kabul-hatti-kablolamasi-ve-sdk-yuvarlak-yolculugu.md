# 0059. Kabul hattının kablolaması motorda: `atelier_engine::apply`, `atelier-doc-apply` ikilisi ve SDK yuvarlak yolculuğunun iki yarımlı CI zinciri

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [0051](0051-film-yazim-sdk.md) §9 (yuvarlak yolculuk testi), [0058](0058-film-yazim-sdk-bicimi.md); [`spec/04`](../../spec/04-operasyonlar.md) §1–§2, §4; [0027](0027-zaman-cozucusu.md), [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md); `crates/atelier-engine/src/apply.rs`, `crates/atelier-engine/tests/sdk/`, `packages/sdk/examples/out/`

## Bağlam

SDK'nın ürettiği `batch`'i yargılayacak olan kabul hattının tamamıdır: ayrıştırma ve yapı `atelier-doc`'ta, sözleşme denetimi `atelier-motion`'da, çözülebilirlik `atelier-solver`'da. `atelier-doc` bu ikisine bağımlı olamaz; kancaları (`Hooks`) bugüne kadar yalnızca testler bağlıyordu. CI'da da bir ayrım var: TypeScript işinde cargo, Rust işinde pnpm yok. Yuvarlak yolculuk (betik → batch → kabul hattı → altın baytlar) iki araç zincirini birden ister.

## Değerlendirilen seçenekler

- **İkilinin yeri:** `atelier-doc` (bağımlılık yönü izin vermez); `atelier-solver` (bağımlılıkları var ama işi çözmek, kablolamak değil); **`atelier-engine`** (motorun API'si; zaten belge, çözücü ve render'ı birleştiriyor; `atelier-motion` dev bağımlılığından bağımlılığa çıkar). Seçilen son.
- **CI:** (a) iki araç zincirli yeni bir iş; (b) `check.sh ts`'e Rust kurmak ya da `rust`'a Node; (c) **iki yarım, commit'li ara ürünler:** TypeScript tarafı betiklerin batch'lerini, Rust tarafı batch'lerin sonucunu denetler. Seçilen (c): hiçbir iş şişmez, her yarım kendi aracıyla koşar.

## Karar

1. **`atelier_engine::apply`:** `hooks()` yayımlanmış sözleşmeler ve çözücüdür; `birth(&Proposal)` kaydı boş duruma uygular ve sonucu tipli bir `Value` olarak verir: `{"accepted": {"canonical", "hash"}}` ya da `{"rejected": Rejection}`. Masaüstü ve senkron sunucusu da bu kablolamayı kullanır; ikinci bir kablolama yoktur.
2. **`atelier-doc-apply`** (`crates/atelier-engine/src/bin/`): stdin'den bir kayıt (`spec/04` §1'in zarfı ve operasyonu), stdout'a sonuç. Kabul, ret ve kayıt olmayan metin (`{"invalid": [Issue…]}`) üçü de çıkış kodu 0'dır; yalnızca kullanım ve G/Ç hatası koşuyu düşürür. Yalnızca doğuş; `--state` yok, gerekince eklenir.
3. **Commit'li ara ürünler:** `packages/sdk/examples/out/<ad>.batch.json`, her örnek betiğin derlediği batch (`pnpm --filter @atelier/sdk build`); `04-celiski.rejection.json`, ikilinin 04 için verdiği sonuç, bayt bayt (`node packages/sdk/scripts/apply.ts packages/sdk/examples/04-celiski.ts --out …`). Biome bu klasöre dokunmaz.
4. **İki yarım, iki test:**
   - TypeScript (`check.sh ts`, `packages/sdk/test/examples.test.ts`): her betik commit'li batch'ini verir; bayat batch hata. 04'ün commit'li reddi, 04'ün kaynak haritasıyla okunur ve 11 kaynak etiketi ile 4 öneri seçeneği beklenen satırlara düşer.
   - Rust (`check.sh rust`, `crates/atelier-engine/tests/sdk`): commit'li batch'ler `birth`'ten geçer; 01, 02, 03 ve 05 `tests/golden`'ın baytlarını ve hash'lerini bit bit verir; 04'ün sonucu commit'li redle bayt bayt aynıdır ve §04'ün raporudur (8 kenar, 200 ms).
   
   Zincir kopmaz: betik değişip batch yenilenmezse TypeScript, batch değişip sonuç değişirse Rust kırmızı.
5. **Zarf:** Örneklerin kayıtları `atelier-doc`'un testlerindeki zarfla gider (`op_id …0001`, kullanıcı `user_1`, sabit HLC); iki taraf aynı sabitleri yazar, böylece commit'li ret aynı `op_id`'yi taşır.

## Sonuçlar

- **Kazanç:** CI'ya iş ya da araç eklenmedi; `check.sh ts` 100 ms'den az, `rust` bir test ikilisi kazandı. Kabul hattının kablolaması tek yerde ve adıyla var. İkili, deneyin ve ileride beyin dışı araçların ortak kapısı.
- **Bedel:** İki yenileme komutu; 03'ün batch'i 26 KB'lık bir JSON kopyası olarak depoda. `atelier-engine` artık `atelier-motion`'a bağımlı (çözücü zaten bağımlıydı; derleme ağacı değişmedi).
- **Yeniden açma koşulu:** Beyin motor çekirdeğini WASM ile taşıdığında (0051 §8) ikili ve ara ürünler gereksizleşebilir: yuvarlak yolculuk tek süreçte, tek araç zincirinde koşar. O zaman bu zincir sadeleşir.
