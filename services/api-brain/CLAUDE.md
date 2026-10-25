# api-brain (`@atelier/api-brain`)

Yapay zekâ beyni v1 (A4.2): yönetmen, sanat yönetmeni ve hareket tasarımcısı direktif setiyle Opus 5.5'te; derleme döngüsünün dört dönüşü beynin araçlarıdır; motor çekirdeği beyinde WebAssembly, film betiği QuickJS kum havuzunda. Kararlar: [ADR 0074](../../docs/adr/0074-wasm-koprusu-ve-beyin-ici-kabul-hatti.md) (WASM köprüsü, beyin içi kabul hattı, kum havuzu ev sahibi), [ADR 0075](../../docs/adr/0075-arac-yuzeyi-ve-onbellek-duzeni.md) (araç yüzeyi, model, effort, önbellek, şemalar), [ADR 0076](../../docs/adr/0076-duzeltme-dongusu-deneyi-ve-0051in-akibeti.md) (düzeltme döngüsü deneyi). Üst kararlar: ADR 0008, 0051, 0054, 0058, 0062, 0065, 0066.

## Yapı

| Dosya | İş |
|---|---|
| `src/engine/core.ts` | `atelier-core.wasm`'ı yükler; `birth`, `log`, `lint`, `timeline`, `check`, `diff`, `claim`, `hash` |
| `src/engine/bundle.ts` | SDK ile betiği kum havuzunun tek modülüne bağlar; tipler yerinde silinir, satırlar korunur |
| `src/engine/sandbox.ts` | Betiği `atelier-code-run` sürecinde derler: batch ve kaynak haritası, ya da satırına konmuş hata |
| `src/tools/session.ts` | Bir filmin oturumu: `compile`, `revise` (kaçışlı harfi harf olarak da okur), `apply`, `lint`, `telemetry` (dört dönüş), deneyin ikinci ölçümü için ayrı `claim`; model metinleri |
| `src/tools/measure.ts` | Telemetri gelene kadar ölçümün zaman tarafı: çözülmüş zaman çizelgesinden olaylar |
| `src/model/client.ts` | Tek model (`claude-opus-5-5`), rol başına effort, akış, defter ve liste fiyatıyla maliyet, `count_tokens` |
| `src/model/prompt.ts` | Katmanlar: 1–2 tek sistem bloğu (bütün roller aynı bayt), 3 ikinci blok, 4–6 ilk kullanıcı bloğu; her biri bir saatlik önbellek kesiti |
| `src/model/schema.ts` | Üretilmiş `agent.schema.json`'dan strict şema: yalnızca strict modun söyleyemediği kısıtlar düşer |
| `src/agents/` | `director` (rotalar, çekim listesi), `swap` (ürün takası kapısı), `art-director` (görünüş), `motion-designer` (betik + iddialar, araç döngüsü), `structured` (iki kez tutulan yapılandırılmış çıktı), `loop` (araç döngüsü) |
| `src/pipeline.ts` | Brief → rotalar → (⏸ sabit seçim) → çekim listesi + takas kapısı → görünüş → betik → belge, animatik, köken kaydı |
| `src/animatic.ts` | Çözülmüş zamanlamadan SVG animatik |
| `src/ci-author.ts` | Direktif CI'ının model yazarı, kum havuzu derleyicisi, çekirdek uygulayıcısı |
| `src/experiment/` | ADR 0062 §3 deneyi: iki kol (`run.ts`), ham kolun oturumu (`raw.ts`), kollar arası eşit referanslar (`reference.ts`), düzenleme biçimi ve okumaları (`edits.ts`), on düzenleme (`edits-a42.ts`) |
| `scripts/` | `smoke`, `film`, `directive-ci`, `experiment`, `latency`; anahtar `env.ts` ile |
| `experiment/a4.2/` | Deneyin brief'i ve kayıtları |

## Kurallar

- **Anahtar yalnızca ortamdan.** `ANTHROPIC_API_KEY` ortamdan ya da kök `.env`'den (git yok sayar) okunur; hiçbir dosyaya, günlüğe, rapora yazılmaz. Model çağrıları ücretlidir: önce `scripts/smoke.ts`, sonra en küçük ölçekte prova.
- **Model kodu Node'da koşmaz.** Modelin yazdığı betik yalnızca kum havuzunda derlenir; `runScript` (Node ev sahibi) yalnızca depodaki örnekler içindir.
- **Her yapılandırılmış çıktı iki kez tutulur:** API'de strict şemayla, sonra çekirdekte Rust tipiyle ve kapısıyla. Reddedilen cevap gerekçesiyle konuşmaya eklenir; konuşma düzenlenmez, yalnızca büyür (düşünme blokları geçerli kalır).
- **Varsayılan yok.** Model, effort, `max_tokens`, `tool_choice: auto` ve önbellek kesitleri kodda açıkça yazılı; değişikliği ADR 0075'tedir.
- **Rota seçimi kullanıcı durağıdır (⏸).** Boru hattı ve deney sabit seçimle geçer (`fixedChoice`: yönetmenin ilk rotası); ürün kullanıcıya sorar.
- **Motor gerçeği beyinde söylenir, direktif değişmez.** Kabul hattı ajanın kilidini reddeder; hareket tasarımcısı direktifi kilit öğretir. Beyin bunu görev katmanında söyler (`ENGINE_FACTS`); direktif düzeltmesi direktif CI'ından geçer.

## Komutlar

```bash
pnpm --filter @atelier/api-brain build:engine     # atelier-core.wasm ve atelier-code-run
pnpm --filter @atelier/api-brain test             # birim testleri: ağ yok, WASM yok
pnpm --filter @atelier/api-brain test:engine      # motorlu testler (build:engine gerekir)
node services/api-brain/scripts/latency.ts        # düzenleme → dönüşler, model yok
node services/api-brain/scripts/smoke.ts          # tek ücretli prova
node services/api-brain/scripts/film.ts services/api-brain/experiment/a4.2/brief.json <çıktı>
node services/api-brain/scripts/directive-ci.ts <etiket> [--champion <rapor.json>]
node services/api-brain/scripts/experiment.ts <film-çıktısı> <çıktı> [--arms sdk,raw] [--edits N]
```

## Testler

- Birim (`test/unit/`): ürün takası kapısı (kör çağrı yalnızca takaslı cümleyi görür; evet reddeder), model hattı (her rolde Opus 5.5, rol effort'u, katmanların önbellek düzeni, strict şemalar, araç döngüsü), bağlayıcı (satırlar korunur, dilbilgisi dışı betik adıyla reddedilir).
- Motorlu (`test/engine/`): çekirdek altın belgeleri ve 04'ün commit'li reddini verir; kum havuzu beş örnekte Node ev sahibinin batch'ini ve kaynak haritasını birebir verir, saat/ağ/rastgelelik/sonsuz döngüyü kodla reddeder; oturumun dört dönüşü, satırlara bağlı ret, `revise`, `tsc` tanısı.
