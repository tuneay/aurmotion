# evals

Altın set, cırcır farkı, hakem düzeneğinin koşusu, kalibrasyon kapısı, şampiyon/rakip kuralı, portföy benzersizlik bekçisi, ikinci derece varsayılan sayacı, ikincil ölçüler ve önceden yazılmış A/B planı (A4.4). Kararlar: [ADR 0103](../docs/adr/0103-evals-altin-set-circir-farki-ve-hakem-duzenegi.md), [ADR 0104](../docs/adr/0104-sampiyon-rakip-kurali-bekci-sayac-ve-ab-plani.md); üst kararlar [0053](../docs/adr/0053-hakem-protokolu.md), [0054](../docs/adr/0054-iraksama-kapisi.md). Rapor: [`docs/a4.4-elestirmenler-raporu.md`](../docs/a4.4-elestirmenler-raporu.md).

**Burada model çağrılmaz.** Düzenek kayıtlı yargılarla ve sahte yargıçla sınanır; ücretli koşu kurucunun kararıdır.

## Yapı

| Yol | Ne |
|---|---|
| `golden/<id>/pair.json` | Bir çift: emsalin penceresi (katalog kimliği, video SHA-256'sı, kare aralığı), brief, bizim betik, batch, belge ve render hash'leri, varlık BLAKE3'leri, kapılar |
| `golden/<id>/document.json` · `frames.json` · `telemetry.json` | Render edilen belgenin kanonik baytları; her karenin hash'i ve arka ucu; ölçülmüş hareket şartnamesi |
| `golden/<id>/reference.json` | Emsalin karelerinden ölçülenler, kaynağıyla, özniteliklerin anahtarlarıyla; karşılığı olmayanlar `unmatched`'te |
| `golden/manifest.json` | Setin her dosyasının SHA-256'sı ve set hash'i (türetilmiş) |
| `fixtures/challenger-0007` · `film-1` | Ölçülmüş fikstür filmler: 0007'nin brief'ine elle yazılmış jenerik rakip; beyin v1'in film-1'i |
| `fixtures/judging/dry-run.json` | A/B kuru koşusunun kayıtlı yargıları (sahte yargıçlar; simülasyon) |
| `plans/ab-v1-v2.json` | v1 ↔ v2 kör A/B'nin girdileri (sürüm 2, yalın: 4 brief, 7 yeni film, yargıç kurucu; koşulmadı) |
| `reports/` | Türetilmiş dosyalar: altın set okuması, cırcır farkı, portföy, ikincil ölçüler, plan okuması, iki kuru koşu |
| `src/` | `golden` (set), `film` (belge + telemetri → çekim, katman, hareket), `ratchet` (fark), `protocol` (oturum, pusula, eşleme, föy), `tournament` (kümeli Bradley–Terry), `gate` (kalibrasyon kapısı v1), `champion` (kural ve soy), `portfolio` (bekçi, sayaç), `secondary`, `plan`, `fake` (sahte yargıç), `dryrun`, `reports`, `blake3`, `canonical`, `random` |

## Altın set

| Giriş | Emsal | Bizim | Durum |
|---|---|---|---|
| `0007-launch-titles` | 0007, 5,800–15,933 sn, 30 fps (A) | `packages/sdk/examples/golden/0007-launch-titles.ts`, 306 kare | hazır |
| `0008-closing-lockup` | 0008, 74,000–80,667 sn, 24 fps (A) | `…/0008-closing-lockup.ts`, 200 kare; render maskesiz türevle | hazır |
| `designer-feature-film` | yok: emsalsiz çapa | `packages/sdk/examples/tasarimci-ozellik-filmi.ts`, 870 kare, 60 fps | hazır |
| `0001-a3.4` | 0001'in A3.4 bölümü | yazılmadı | ayrılmış |

## Komutlar

```bash
node evals/scripts/verify.ts             # ucuz kontrol: set kendini sabitler, türetilmişler taze ve deterministik
node evals/scripts/verify.ts --write     # türetilmişleri yeniden yazar; farkı gözden geçir
node evals/scripts/reproduce.ts          # bit bit yeniden üretim: betik → kabul → render → telemetri (yerel, GPU)
node evals/scripts/reproduce.ts --write  # setin motor çıktılarını yazar (ilk kez ya da bilinçli değişiklikte)
node evals/scripts/measure.ts <betik | belge.json> <çıktı> [id=dosya…]   # render'sız ölçüm (fikstürler)
node evals/scripts/record.ts             # kuru koşunun yargılarını yeniden kaydeder
pnpm --filter @atelier/evals test
scripts/check.sh evals
```

`reproduce` ve `measure` derlenmiş ikilileri ister (`cargo build --release --locked -p atelier-engine --bin atelier-doc-apply`, `-p atelier-render-worker`, `-p atelier-perception --features eval --bin atelier-telemetry`) ve fontları (`ATELIER_FONTS`, depo dışında, ADR 0020).
