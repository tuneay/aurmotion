# atelier-eval

Değerlendirici (A2.1): belge + çözüm + kare → çözülmüş sahne. Bağlayıcı tanım [`spec/01`](../../spec/01-kanonik-kodlama.md) §6.4–§6.5 ve [`spec/02`](../../spec/02-belge-modeli.md) §1, §5, §6; kod ile şartname ayrışırsa hata koddadır. Karar: [ADR 0030](../../docs/adr/0030-degerlendirici-ve-cozulmus-sahne.md).

## Yapı

| Modül | İş |
|---|---|
| `lib` | `evaluate`, `Scene`, `Layer`, `Transform`, `Content`; çizim sırası |
| `primitive` | Veri primitiflerinin anlamı (`solid@1`, `mark@1`) |
| `motion` | Hareket ilerlemesi, yay kuyruğu, `opacity` kanalı |
| `keyframe` | Elle anahtar kareler |
| `error` | Kodlu hatalar |

Kim okur: `atelier-render` (render grafiği), ileride `atelier-perception` (render'sız telemetri, A3.2).

## Kurallar

- **Eğri yeniden yazılmaz.** İlerleme `atelier_solver::Curve::at`'ten, kareler çözümden gelir.
- **Kısmi kare yok.** Anlamı yazılmamış primitif, kanal ya da sağlanmamış varlık kodlu hatadır, sessizce atlanmaz.
- **Primitif anlamı bu crate'te Rust kodudur** (`"behavior": "data"`). Yeni bir veri primitifinin anlamı `primitive`'e, kanalın anlamı `motion`'a yazılır ve ADR'ye bağlanır. Taslak primitiflerin anlamı A3.3'te kesinleşir.
- **Çizim sırası** derinlik önceliklidir, kardeşler `order`'ın bayt sırasıyla, sonraki kardeş üstte (ADR 0030). Şartnamede değildir.
- **Değerler `f64`; sıra ve kareler tam sayı.** Sırasız koleksiyon kullanma.

## Testler

- `tests/eval/`: görünürlük, çizim sırası, hareketler (doğrusal, bezier, çıkış, yay kuyruğu), anahtar kareler, her kodlu hata. Belgeler `common`'daki küçük filmle kurulur.
