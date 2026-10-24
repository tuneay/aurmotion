# Şemalar

Ajan çıktılarının şemaları elle yazılmaz; Rust tiplerinden üretilir ([ADR 0016](../../docs/adr/0016-rust-tiplerinden-typescript-ve-json-schema.md), [ADR 0066](../../docs/adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md)). Burada kopya yoktur.

| Ne | Rust kaynağı | Üretilen |
|---|---|---|
| Hareket şartnamesi (plan, ölçüm, eleştiri tek tip), eleştiri, rotalar, iddia, yargıç kararı, yargıcın gördüğü, kalibrasyon çifti | `crates/atelier-perception/src/agent.rs` | `packages/types/schema/agent.schema.json`, `packages/types/src/agent.ts` (`@atelier/types/agent`) |
| Niyet belgesi, operasyonlar, ret ve çelişki raporu | `crates/atelier-doc` | `packages/types/schema/atelier.schema.json`, `packages/types/src/index.ts` |
| Mantık modülü API'si | `crates/atelier-code` | `packages/types/schema/code.schema.json`, `packages/types/src/code.ts` |

Yenileme: `scripts/check.sh types`. Üretilen dosya bayatsa CI kırmızıdır.

Direktifler çıktı şemasına adıyla bağlanır: yönetmen `Routes` ve plan türünde `MotionSpec`, hareket tasarımcısı SDK betiği ve `Claim`, eleştirmen eleştiri türünde `MotionSpec`, yargıç `Verdict`. Beyin servisi (A4.2) bu şemaları `strict` araç ya da yapılandırılmış çıktı olarak verir ([`docs/mimari.md`](../../docs/mimari.md) §4).
