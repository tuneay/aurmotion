# evals (`@atelier/evals`)

Altın set, cırcır farkı, hakem koşusu, kalibrasyon kapısı, şampiyon/rakip, bekçi, sayaç (A4.4). Kararlar [ADR 0103](../docs/adr/0103-evals-altin-set-circir-farki-ve-hakem-duzenegi.md), [0104](../docs/adr/0104-sampiyon-rakip-kurali-bekci-sayac-ve-ab-plani.md); yapı ve komutlar [`README.md`](README.md).

## Kurallar

- **Model çağrısı yok.** Ücretli her koşu (yargıç, film, kalibrasyon) kurucunun kararıdır, koordinatör üzerinden. Testler sahte yargıçla ve kayıtlı yargılarla koşar.
- **Türetilmiş dosya elle düzenlenmez:** `golden/manifest.json`, `reports/*`, `fixtures/judging/*`, `golden/*/{document,frames,telemetry}.json`. Yeniden yazan betik `verify --write`, `record` ya da `reproduce --write`'tır; fark gözden geçirilir.
- **Kanonik ve tohumlu:** sıralı anahtarlar, altı ondalık, adlandırılmış tohumlar (`seedOf`), `Math.random` ve duvar saati yok. Sahte yargıçta transandantal fonksiyon yok.
- **Ölçülmeyen adıyla:** bir sayı ölçülmediyse `null` ya da `"unmeasured"`; asla 0. Ölçülmemiş sayı şampiyonu değiştirmez.
- **Emsal ölçümü kaynağıyla:** `reference.json`'daki her değer altın raporunun bir satırından gelir; özniteliği yoksa `unmatched`'e, gerekçesiyle.
- **Yazar gizli yapıyla:** yargıcın gördüğü `ClipView`/pusula; kol, yazar, betik alanı yok. Çift kimliği opak, `a`/`b` kurayla.
- **Kare hash'i arka uca bağlı:** `frames.json` arka ucunu taşır; başka arka uçta karşılaştırılmaz.
