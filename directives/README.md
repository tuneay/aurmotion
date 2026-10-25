# directives/: direktifler v1

> Ajanların ne olduğu, ne yaptığı ve nasıl yaptığı burada yaşar ([`docs/direktif-mimarisi.md`](../docs/direktif-mimarisi.md)). Bu klasör A4.1'de açıldı; kararlar [ADR 0065](../docs/adr/0065-direktif-bicimi-ve-surumleme.md) (biçim, dil, sürümleme) ve [ADR 0066](../docs/adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md) (şemaların yeri, direktif CI'ı, kalibrasyon düzeneği).

## Harita

```
directives/
  README.md            ← bu dosya: harita, sürümleme, komutlar
  constitution.md      ← katman 1: anayasa, FELSEFE.md'nin ajan talimatı hali
  craft/               ← katman 2: zanaat el kitabı
    motion.md            hareket: süre, easing, yay, kademe, kamera
    typography.md        tipografi ve kopya: hiyerarşi, okuma süresi, kalıp listesi
    sound.md             ses: nefes → vuruş, senkron, loudness, lisans kökeni
    composition.md       kompozisyon: tek odak, güvenli alan, süreklilik, marka varlığı
    anti-slop.md         ölçülebilir yasaklar: sıfır tolerans listesi, seviye ve kanıt düzeyi
  roles/               ← katman 3: rol direktifleri
    director.md          yönetmen
    art-director.md      sanat yönetmeni
    motion-designer.md   hareket tasarımcısı (SDK betiğini yazan)
    editor.md            editör (cerrahi yama ve iddia)
    critic.md            eleştirmen (altı boyut)
    judge.md             yargıç (kör ikili karşılaştırma)
  recipes/README.md    ← katman 4'ün tarif kütüphanesi: yeri ve kart biçimi (kod başka yerde)
  schemas/README.md    ← ajan çıktı şemaları üretilir; burada kopya yok
  ci/                  ← direktif CI'ı (TypeScript): manifest, brief'ler, değerlendirme, cırcır
  calibration/         ← hakem kalibrasyon düzeneği (TypeScript): çiftler, kör görünüm, istatistik, kapı
  drafts/              ← önerilen direktif sürümleri; taslak, sete girmez (drafts/README.md)
  fixtures/  test/     ← testler ve fikstürler
```

Katman 4'ün teknik kartları [`references/techniques.md`](../references/techniques.md) ve primitif kayıtlarındadır; 5 ve 6 (proje kilidi, emsaller) proje verisi ve `references/`'tır; 7 çalışma anıdır. Bunlar bu klasöre girmez.

## Dil

Direktifler İngilizce (kurucu kararı, [ADR 0065](../docs/adr/0065-direktif-bicimi-ve-surumleme.md)): model talimatı İngilizce daha iyi ölçülür ve SDK'nın yüzeyi İngilizcedir. Filmin dili ayrıdır ve betikte kalır: `narrative_contract`, `intent`, `product_truth`, `because` ve kopya `film.language`'de yazılır. Bu klasörün README'leri ve ADR'ler Türkçe belgedir.

## Sürümleme ve ajan kimliği

Her direktif dosyası bir ön madde (`---` bloğu) ile başlar:

| Alan | Anlamı |
|---|---|
| `id` | Dosyanın kimliği; rol dosyasında ajanın rol adı (`director`) |
| `layer` | 1 anayasa, 2 zanaat, 3 rol |
| `version` | Tam sayı, yalnızca artar; bir değerlendirmeye giren her içerik değişikliğinde |
| `owner` | Değişikliği onaylayan |
| `source` | İçeriğin türetildiği yer: `FELSEFE.md`, araştırma bölümü, ADR |
| `requires` | Rol dosyasında zorunlu: değerlendirildiği alt katman sürümleri (`constitution@1 craft-motion@1 …`) |

- **Ajan kimliği** operasyon günlüğünde `rol@direktif_sürümü`dür ([`spec/04`](../spec/04-operasyonlar.md) §1): `director@1`. Sürüm, rol dosyasının `version`'ıdır.
- **Pinler tazedir.** Rol, anayasanın ve her zanaat dosyasının o anki sürümünü pinler. Zanaat değişir de rol yeniden değerlendirilip sürümü artmazsa `checkSet` kırmızıdır: bir rolün davranışını değiştiren her şey o rolün sürümüne yansır, geriye izlenebilir kalır.
- **Set hash'i.** `loadSet` bütün dosyaların yol ve içeriğinden tek bir SHA-256 üretir; köken kaydına yazılır (A4.2).
- **Kural kodları.** Direktifteki her `HRK-10` biçimli kod araştırma raporunun §8 tablolarında bir satır olmalıdır; olmayan kod uydurma kuraldır ve test kırmızıdır. Zanaat dosyalarında birimli her sayı bir kural kodu, ADR ya da bölüm göndermesi taşır (`unsourcedNumbers`).
- **Cırcır.** Yeni sürüm eval setinde eskisini yenemezse yayına girmez ([`docs/direktif-mimarisi.md`](../docs/direktif-mimarisi.md) §4): `ratchet` iki raporu `improved`, `tied` ya da `regressed` okur; `tied` kanıt değildir, kararı kör karşılaştırma verir ([ADR 0053](../docs/adr/0053-hakem-protokolu.md) §6).

## Komutlar

```bash
pnpm --filter @atelier/directives test        # node --test: manifest, kurallar, düzenek, kalibrasyon, istatistik
pnpm --filter @atelier/directives typecheck   # tsc
node directives/ci/run.ts                     # beş brief, fikstür yazar, gerçek kabul hattı (cargo gerekir)
node directives/ci/run.ts --out champion.json # raporu sakla
node directives/ci/run.ts --champion champion.json   # cırcır: gerileme varsa çıkış kodu 1
node services/api-brain/scripts/directive-ci.ts <etiket> [--champion directives/ci/reports/<etiket>.json]   # model yazar (anahtar gerekir)
```

## Direktif CI'ının ilk hali

`ci/` beş brief'i ([`ci/briefs.ts`](ci/briefs.ts): `spec/ornekler`'in beş belgesi, beklenen altın hash ya da 04'ün beklenen reddi) bir **yazar**dan geçirir: yazar, brief'ten bir SDK betiği yazar. Yazar ya fikstürdür (commit'li örnek betikler, `run.ts`) ya da modeldir (A4.2: beyin servisinin yönetmeni ve hareket tasarımcısı, tek geçişte, `services/api-brain/scripts/directive-ci.ts`). Her betik dört dönüşten geçer: `tsc` tanıları, SDK derlemesi, kabul hattı ve beklentiyle karşılaştırma. Fikstür yazar için beklenti altın hash'tir; model altın baytları bilemeyeceği için onun ölçüsü kabuldür (`match: accepted`); 04'ün beklentisi ikisinde de `infeasible`, 200 ms. Model yazarın betiği yalnızca beynin kum havuzunda derlenir, kabul hattı beynin çekirdeğidir (WASM), doğuş kaydının aktörü `motion-designer@1`'dir; rapor set hash'i ve ajanların `rol@sürüm`'üyle `ci/reports/<etiket>.json`'da saklanır. Bir ret betik satırlarına bağlı açıklanır. Hareket şartnamesi farkı (`atelier_perception::agent::diff`) telemetri gelince (A3.2) beşinci karşılaştırma olur.

## Bilinçli olarak burada olmayanlar

- `lexicon/feel.json` (his sözlüğü): tasarımcılar tanımlar ([`docs/cozumler.md`](../docs/cozumler.md) Y9.3); A9'un düzenleme taksonomisiyle gelir.
- Ses tasarımcısı rolü: A5 ses motoruyla.
- `evals/`: tam hali A4.3'te; buradaki CI onun en küçük halidir.
- Hakem koşturması: A4.4. Düzenek burada kurulu ve testli, henüz hiçbir modele sorulmadı.
