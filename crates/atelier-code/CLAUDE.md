# atelier-code

Kodlu primitif çalışma zamanı (P5): TypeScript mantığı, derlenmiş JavaScript olarak QuickJS-ng'de, kum havuzunda çalışır; WGSL naga ile ve shader düğümünün ABI'sine karşı doğrulanır (A3.1). Kararlar: [ADR 0045](../../docs/adr/0045-js-motoru-quickjs-ve-kum-havuzu.md) (motor, kum havuzu, sınırlar), [ADR 0046](../../docs/adr/0046-mantik-modulu-api-ve-yazim-aninda-derleme.md) (mantık API'si, yazım anında derleme, `compiled`, `content` çizimi), [ADR 0047](../../docs/adr/0047-wgsl-modulleri-naga-ile-dogrulanir.md) (WGSL), [ADR 0071](../../docs/adr/0071-shader-dugumu-abi.md) (shader düğümünün ABI'si); üst karar [ADR 0029](../../docs/adr/0029-kodlu-primitifler-birinci-sinif.md).

## Yapı

| Modül | İş |
|---|---|
| `lib` | `evaluate` (pinli modül, `LIMITS`), `run` (pinsiz: aday kod ve testler), `resolve` (kanal anlamları), `verify` (sözleşmenin modülleri), `shader_module` (yalnızca shader'dan oluşan primitifin pinli ve ABI'ye uyan modülü), `ENGINE`, `Limits` |
| `api` | `LogicInput`, `Prop`, `SlotState`, `LogicOutput`, `ChannelValue`, `Drawing`, `Path`, `Seg`, `FillRule`, `Resolved` |
| `sandbox` | QuickJS çalışma zamanı ve context, zehirli adlar, tohumlu `Math.random`, yakıt, emniyet, istisna sınıflandırması |
| `wgsl` | `validate_wgsl` |
| `shader` | Shader düğümünün ABI'si (ADR 0071): `SHADER_ABI`, `SLOTS` (32), `PALETTE_SLOTS` (17), `program` (modül + motorun `atelier_main` girişi), `check_shader` (ABI'ye karşı birlikte doğrulama), `frame_seed` |
| `schema` | Mantık API'sinin JSON Schema'sı → `packages/types/src/code.ts` |
| `error` | `CodeCode`, `CodeError` |

Kim okur: `atelier-eval` (kodlu katmanı değerlendirir, hatayı `code_rejected` yapar), `atelier-render` (kayıttaki `code` alanı, `atelier_eval::CODE_ENGINE` üzerinden).

## Kurallar

- **Her çağrı taze çalışma zamanı.** Modül durumu kareden kareye taşınmaz. Önbellek ya da yeniden kullanım eklenecekse kare-saflık testi (`module_state_does_not_leak_between_frames`) geçmeye devam etmeli.
- **Yalnızca pinli baytlar çalışır.** `evaluate`, sözleşmedeki `compiled.hash` ile eşleşmeyen baytı `module_hash` ile reddeder. Kod değişirse yeni primitif sürümü (`ad@N+1`).
- **İhlal host tarafında kaydedilir.** Zehirli bir ada dokunmak ya da tohumsuz `Math.random` istisnayı yutsa da ret verir. Yeni bir host fonksiyonu eklenirse aynı kalıp kullanılır.
- **Sınırlar belirlenimcidir.** Yakıt yoklama sayısıdır, bellek çalışma zamanının sayımıdır. Duvar saati emniyeti yalnızca canlılık içindir ve yakıtın çok üstündedir. Bir sınırı değiştirmek ölçümle ve ADR 0045'te yapılır.
- **Context'e yeni yerleşik eklemek kararlıdır.** Saati, çöp toplayıcıyı ya da dış dünyayı gözlenebilir kılan bir şey (`Date`, `WeakRef`, `Atomics`…) eklenmez. `the_global_scope_is_the_language_alone` kapsamı denetler.
- **NDEBUG açık** (`disable-assertions`): QuickJS-ng 0.16.2'nin `JSON.stringify` OOM sızıntısı yüzünden. `running_out_of_memory_anywhere_does_not_crash_the_engine` bu özellik kapatılırsa SIGABRT ile düşer.
- **Renk her zaman token'dan gelir.** `content` çiziminin `ink`'i, katmanın renk token'ı parametresinin adıdır.
- **Shader modülü yalnızca fonksiyondur** (ADR 0071). Giriş noktası, genel değişken ve `atelier_` adı yok; girişin imzası `fn(p, size, t, seed, v: array<vec4<f32>, 32>) -> vec4<f32>`, dönüş doğrusal premultiplied. `p` katmanın kendi düzleminin noktasıdır: motorun girişi pikselin merkezini katmanın yerleşimiyle (`place`: `[x, y, scale]`, yalnızca filmin kamerası koyar) çevirir; kamera yokken `(p − 0) / 1`, bitler aynı (ADR 0096). Piksel başına rastgelelik `p`'ye bağlıysa düzleme bağlıdır: kamera düzlemi büyütünce büyür. Değerler parametre adlarının sırasıyla paketlenir (sayı 1, renk 1, palet 17 yuva). ABI'yi değiştirmek `SHADER_ABI`'yi, render kaydını ve yayımlanmış modülleri değiştirir: ADR ister.
- **Tipler Rust'ta.** `api.rs` değişirse `scripts/check.sh types` `packages/types/src/code.ts`'i yeniden üretir; primitiflerin TypeScript'i ona karşı denetlenir.

## Kodlu primitif yazmak

Yalnızca shader'dan oluşan primitif (`grain_gradient@2` gibi): `primitives/<ad>@<sürüm>/draw.wgsl`, sözleşmede `kind: shader`, `entry` imzası ABI'ninki; dosyanın başında değerlerin yuvaları yazılır. Hash'i sözleşmeye ve `registry.rs`'in `MODULES` listesine; `every_code_backed_primitive_verifies` ABI'yi de sınar. Mantık modüllü primitif için:

1. `crates/atelier-motion/primitives/<ad>@<sürüm>.json`: sözleşme; `behavior.code.modules[]`, TypeScript için `compiled`.
2. `primitives/<ad>@<sürüm>/logic.ts`: `export function evaluate(input: LogicInput): LogicOutput`; tipler `@atelier/types/code`'dan `import type` ile.
3. Derle: `scripts/check.sh types` (denetim + derleme + tazelik). `logic.js` commit edilir.
4. Hash'ler: iki dosyanın BLAKE3'ü sözleşmeye yazılır. `every_code_backed_primitive_verifies` uyuşmazlığı gerçek hash'le birlikte söyler.
5. `atelier-motion`'da `registry.rs`: `PRIMITIVES` ve `MODULES` listeleri.

## Testler

- **Birim:** tohumlu üreteç; WGSL doğrulaması ve retleri; ABI'nin retleri (bozuk WGSL, başka imza, kendi bağlaması, kendi giriş noktası, `atelier_` adı) ve kare tohumu; sürüm sabiti.
- **Entegrasyon**, `tests/code/`:
  - `escape`: dosya, ağ, saat, rastgelelik, sonsuz döngü (düzenli ifade dahil), bellek bombası, yığın, kapsam, asenkron iş, bozuk modüller, OOM taraması.
  - `purity`: modül durumu sızmaz; aynı girdi aynı bitleri verir.
  - `output`: kanalların birleşimi, çıktı retleri.
  - `library`: yayımlanmış her kodlu primitif doğrulanır; değişmiş bayt reddedilir.
- **Uçtan uca:** `crates/atelier-engine/tests/frames/burst.rs` (burst@1: kabul, hareketler, tohum, üç render'ın bit eşitliği, pikseller); `crates/atelier-engine/tests/frames/shader.rs` (grain_gradient@2: shader düğümü, gren).
