# atelier-eval

Değerlendirici (A2.1): belge + çözüm + kare → çözülmüş sahne. Bağlayıcı tanım [`spec/01`](../../spec/01-kanonik-kodlama.md) §6.4–§6.5 ve [`spec/02`](../../spec/02-belge-modeli.md) §1, §5, §6; kod ile şartname ayrışırsa hata koddadır. Kararlar: [ADR 0030](../../docs/adr/0030-degerlendirici-ve-cozulmus-sahne.md); `text@1`'in anlamı [ADR 0036](../../docs/adr/0036-metin-sekillendirme-ve-text-1.md); kareler arası anlar [ADR 0070](../../docs/adr/0070-hareket-bulanikligi.md); shader katmanı [ADR 0071](../../docs/adr/0071-shader-dugumu-abi.md).

## Yapı

| Modül | İş |
|---|---|
| `lib` | `evaluate`, `evaluate_at` (kareden `Offset` kadar uzakta bir an), `Scene`, `Layer`, `Transform`, `Content` (`Shader` dahil), `ShaderValue`, `TypeSpec`, `Align`; çizim sırası |
| `clock` | `Clock`: çözümün bir anda okunuşu; `Offset { num, den }` anı `den` kat ince ızgarada okur (çapalar, anahtar kareler ve hız ölçeklenir) |
| `primitive` | Veri primitiflerinin anlamı (`solid@1`, `mark@1`, `text@1`) |
| `code` | Kodlu primitifler: girdiyi kurar, `atelier-code`'da çalıştırır; `Content::Vector` ya da `Content::Nothing` (ADR 0046); yalnızca shader'dan oluşan primitif `Content::Shader` (değerler ad sırasıyla, kare tohumu, saniye; ADR 0071) |
| `motion` | Hareket ilerlemesi, yay kuyruğu, `opacity` kanalı |
| `keyframe` | Elle anahtar kareler |
| `error` | Kodlu hatalar |

Kim okur: `atelier-render` (render grafiği), ileride `atelier-perception` (render'sız telemetri, A3.2).

## Kurallar

- **Eğri yeniden yazılmaz.** İlerleme `atelier_solver::Curve::at`'ten, kareler çözümden gelir.
- **Kısmi kare yok.** Anlamı yazılmamış primitif, kanal ya da sağlanmamış varlık kodlu hatadır, sessizce atlanmaz.
- **Kodlu primitifin anlamı kendi kodudur.** Yuva ilerlemesi burada hesaplanır ama kanal anlamı uygulanmaz; değerleri mantık verir. Ret `code_rejected`'tır, mesajı `atelier-code`'un kodunu taşır.
- **Primitif anlamı bu crate'te Rust kodudur** (`"behavior": "data"`). Yeni bir veri primitifinin anlamı `primitive`'e, kanalın anlamı `motion`'a yazılır ve ADR'ye bağlanır. Taslak primitiflerin anlamı A3.3'te kesinleşir.
- **Çizim sırası** derinlik önceliklidir, kardeşler `order`'ın bayt sırasıyla, sonraki kardeş üstte (ADR 0030). Şartnamede değildir.
- **Anlar ince ızgaradadır** (ADR 0070). `evaluate_at` eğriyi yeniden yazmaz: çapaların karesini, kareyi ve hızı `den` ile çarpar; eğriler aynı oranları görür. `Offset::ZERO`'da sahne `evaluate`'inkidir, bit bit (test). Görünürlük karenin kendisinindir. Değerlendiriciye yeni bir zaman okuması eklersen `Clock`'tan geçir.
- **Değerler `f64`; sıra ve kareler tam sayı.** Sırasız koleksiyon kullanma.
- **Metin burada dizilmez.** `text@1` sözcüklere, filmin diline, `type` token'ına (fontun hash'iyle) ve çapaya çözülür. Şekillendirme, fontun baytlarının olduğu yerde, `atelier-render`'da `atelier-text` ile yapılır.

## Testler

- `tests/eval/`: görünürlük, çizim sırası, hareketler (doğrusal, bezier, çıkış, yay kuyruğu), anahtar kareler, kareler arası anlar (`instants`), shader katmanı (`shader`), her kodlu hata. Belgeler `common`'daki küçük filmle kurulur.
