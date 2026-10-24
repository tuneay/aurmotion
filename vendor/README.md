# vendor

Yamalı üçüncü taraf kaynaklar. Her biri yayımlanmış bir crate'in kaynağıdır, lisans dosyalarıyla birlikte; kök `Cargo.toml`'da `[patch.crates-io]` ile bağlanır ve workspace dışındadır (bizim lint ve biçim kurallarımız uygulanmaz).

| Klasör | Upstream | Yama | Karar |
|---|---|---|---|
| `vello_shaders` | crates.io `vello_shaders` 0.11.0 (Apache-2.0 OR MIT) | `shader/fine.wgsl`, `fill_path`: kapsama alanı sabit noktada (i32, 1/65 536) toplanır; parça sırası sonucu değiştirmez | [ADR 0039](../docs/adr/0039-vello-kapsama-toplami-sabit-noktada.md) |

Yükseltme: klasörü yeni sürümün kaynağıyla değiştir, yamayı yeniden uygula (yorumu `atelier patch` ile başlar), `scripts/check.sh rust` çalıştır. Belirlenimcilik testi yamanın düştüğünü yakalar.
