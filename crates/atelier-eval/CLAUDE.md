# atelier-eval

Değerlendirici (A2.1): belge + çözüm + kare → çözülmüş sahne. Bağlayıcı tanım [`spec/01`](../../spec/01-kanonik-kodlama.md) §6.4–§6.5 ve [`spec/02`](../../spec/02-belge-modeli.md) §1, §5, §6; kod ile şartname ayrışırsa hata koddadır. Kararlar: [ADR 0030](../../docs/adr/0030-degerlendirici-ve-cozulmus-sahne.md); `text@1`'in anlamı [ADR 0036](../../docs/adr/0036-metin-sekillendirme-ve-text-1.md).

## Yapı

| Modül | İş |
|---|---|
| `lib` | `evaluate`, `Scene`, `Layer`, `Transform`, `Content`, `TypeSpec`, `Align`; çizim sırası |
| `primitive` | Veri primitiflerinin anlamı (`solid@1`, `mark@1`, `text@1`) |
| `code` | Kodlu primitifler: girdiyi kurar, `atelier-code`'da çalıştırır; `Content::Vector` ya da `Content::Nothing` (ADR 0046) |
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
- **Değerler `f64`; sıra ve kareler tam sayı.** Sırasız koleksiyon kullanma.
- **Metin burada dizilmez.** `text@1` sözcüklere, filmin diline, `type` token'ına (fontun hash'iyle) ve çapaya çözülür. Şekillendirme, fontun baytlarının olduğu yerde, `atelier-render`'da `atelier-text` ile yapılır.

## Testler

- `tests/eval/`: görünürlük, çizim sırası, hareketler (doğrusal, bezier, çıkış, yay kuyruğu), anahtar kareler, her kodlu hata. Belgeler `common`'daki küçük filmle kurulur.
