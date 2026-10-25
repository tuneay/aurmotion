# atelier-core

Render'sız motor çekirdeği, her ev sahibi için (A4.2): kabul hattının tek kablolaması, çözülmüş zaman çizelgesi, linter, ajan çıktılarının tip ve kapı denetimi, şartname farkı, içerik hash'i. Yerelde `atelier-engine` bunu yeniden dışa aktarır; beyin aynı kodu WebAssembly olarak çalıştırır. Karar: [ADR 0074](../../docs/adr/0074-wasm-koprusu-ve-beyin-ici-kabul-hatti.md); kablolamanın kökeni [ADR 0059](../../docs/adr/0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md).

## Yapı

| Modül | İş |
|---|---|
| `accept` | `hooks` (yayımlanmış sözleşmeler + çözücü), `birth` (boş duruma bir kayıt), `log` (dal günlüğünü baştan oynatır, sonucu sonuncunun) |
| `timeline` | Her çapanın tam milisaniyesi ve yapıştırmalar; ya da çözülemezlik raporu |
| `lint` | `atelier_perception::lint` bulguları JSON olarak: kural, seviye, kanıt, yol, açıklama (ADR 0083) |
| `agent` | `AgentOutput`'u Rust tipiyle okur, rota/çekim listesi/görünüş kapısını koşar; `diff`, `claim` |
| `call` | Tek JSON giriş noktası: ad + JSON metin → JSON metin (`FUNCTIONS`) |
| `wasm` | Yalnızca wasm32: `atelier_alloc`, `atelier_free`, `atelier_call`; içe aktarım yok |

## Kurallar

- **Tek kablolama.** Kabul hattı kancaları yalnızca burada kurulur; `atelier_engine::apply` bunları yeniden dışa aktarır. İkinci bir kablolama yazma.
- **Saf fonksiyon.** Saat, G/Ç, rastgelelik, sırasız iterasyon yok; aynı bayt girer, aynı bayt çıkar, her ev sahibinde.
- **Hiçbir girdi paniğe yol açmaz.** Okunamayan girdi `{"invalid": [Issue…]}`, bilinmeyen ad `{"unknown": …}` döner; `every_function_answers_an_unknown_input_with_a_value` bunu tarar.
- **`unsafe` yalnızca `wasm` modülünde,** FFI sınırında, her blok `// SAFETY:` yorumuyla ve modül düzeyinde `#![expect(unsafe_code, …)]` ile.
- **wasm32'ye girmeyen bağımlılık eklenmez.** `atelier-eval` (QuickJS'in C kaynağı) bu yüzden burada değil: telemetri beyinde yerli süreçtedir (`atelier-telemetry`, [ADR 0082](../../docs/adr/0082-telemetri-beyinde-yerli-surecte.md)). `atelier-perception`'ı `eval` özelliği olmadan alır.

## Komutlar

```bash
cargo test -p atelier-core                                                   # JSON giriş noktasının sözleşmesi
cargo clippy -p atelier-core --target wasm32-unknown-unknown -- -D warnings  # dışa aktarımlar wasm32'de
pnpm --filter @atelier/api-brain build:engine                                # .wasm ve kum havuzu ikilisi
scripts/check.sh brain                                                       # beynin motorlu testleri
```

## Testler

`tests/core/`: beş commit'li örnek batch altın belgeleri bit bit verir, 04 200 ms eksikle reddedilir; ajanın doğuşu kilit taşıyamaz (`locked`); günlük doğuşu ve düzenlemeyi oynatır, reddi sırasıyla adlandırır; zaman çizelgesi betiğin ilişkilerini taşır; linter çerçeve yayını yolunda bulur; ajan çıktıları tip ve kapıdan geçer; hash kanonik baytlardandır. Beyin tarafı (`services/api-brain/test/engine/core.test.ts`) aynı sözleşmeyi WebAssembly'de sınar.
