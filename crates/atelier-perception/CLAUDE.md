# atelier-perception

Algı (A3.2): hareket telemetrisi, analizör, L1 linter paketi, ölçülen hareket şartnamesi ve metni, görünüm metrikleri; ajan çıktı şemaları (A4.1). Kararlar: [ADR 0028](../../docs/adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) (ilk iki belge kuralı), [ADR 0066](../../docs/adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md) (ajan şemaları), [ADR 0081](../../docs/adr/0081-hareket-telemetrisi-ve-analizor.md) (telemetri, analizör, şartname), [ADR 0082](../../docs/adr/0082-telemetri-beyinde-yerli-surecte.md) (beyinde yerli süreç), [ADR 0083](../../docs/adr/0083-l1-linter-paketi-ve-gorunum-metrikleri.md) (L1 kuralları, görünüm). Bağlayıcı tanım `docs/mimari.md` §3.5, `docs/cozumler.md` Y1.

## Yapı

| Modül | İş | Nerede koşar |
|---|---|---|
| `telemetry` | Tipler: film, eleman (ebeveyn, grup, sahne, aralık, okuma penceresi, metin, hareket pencereleri), kare başına örnek (z, `x`, `y`, ölçek, opaklık, çizim, mürekkep, sınır, parmak izi), `Unmeasured` | her yerde |
| `sample` | Örnekleyici: her kare `atelier_eval::evaluate_layers` (filmin kamerası uygulanmış: ekran uzayı); kameranın parçaları her elemanın penceresi (`Source::Camera`), kesmeleri `Telemetry::cuts` ve `Sample::cut`; metnin sınırı `atelier-text` ile, işaretinki `usvg` ile, kodlu primitifinki yollarından; eğrilerin uç noktaları kesin; `Assets` (BLAKE3), `family` (TYP-10 için fontun adı) | `eval` özelliği |
| `analyze` | Hız, ivme, sarsıntı; ekran hızı; ölçülen hareket (çözümün penceresi ya da açıklanmayan koşu), eğri sınıfı yeniden oynatmayla (`ROUND_OFF`), tepe; görünürlük | her yerde |
| `rules` | Telemetri kuralları eleştiri olarak: TYP-01, TYP-07 (WCAG, APCA), GRS-12, GRS-14, TYP-08, HRK-01, HRK-04, HRK-06, HRK-14, HRK-16, `collision`, `unmeasured` | her yerde |
| `spec` | Çekimin ölçülen `MotionSpec`'i (`measure`) ve her şartnamenin metni (`text`) | her yerde |
| `lint` | Belge kuralları (`lint`: HRK-10, `library_token`, HRK-22, HRK-20, TYP-06, GRS-16, SRK-01), teslim (`h264`), lisans (`licenses`, TYP-10) | her yerde, beynin WASM'ı dahil |
| `look` | P6'nın ölçümleri bir resim üstünde: rampalar ve omuz (kırpılmış vurgu), yamalar ve artık σ (plastik ışık, gren), kenar genişlikleri (derinlik ayrımı); eleştirileri | her yerde |
| `color` | sRGB ve doğrusal ışık, WCAG kontrastı, APCA, token'ın 8 bit H.264 rengi | her yerde |
| `report` | Beynin dördüncü dönüşü tek JSON çağrısı olarak; `bin/atelier-telemetry` süreci | `eval` özelliği |
| `agent` | Ajan çıktı şemaları; `diff`, iddialar, kapılar | her yerde |

## Kurallar

- **Linter reddetmez, bulgu verir.** Kabul hattının ret kodları `spec/02` §11'dedir; linter bulgusu kural kodu, seviye, kanıt düzeyi, yol (ya da zaman ve eleman) ve sayılarla açıklama taşır.
- **Her eşik kaynağıyla.** Bir kural kodu `docs/arastirma/01-motion-design-ve-ai-slop.md` §8'deki tabloya, şartnameye ya da ölçülmüş bir emsale (P6, ADR 0048–0049) bağlanır; sayı türetilmişse türetimi bir test yapar (`FRAMEWORK_SPRING`, `reading_ms`, `FLASH_AREA`, APCA'nın test değerleri, ADR 0041'in tablosu, `grain_gradient@2`'nin çarpanı).
- **Ölçülemeyen adıyla.** Değerlendirilemeyen katman `Unmeasured` (kod, yol, söz) taşır ve `unmeasured` eleştirisi olur; hiçbir değer sessizce 0 yazılmaz. Kontrastın altı düz değilse ya da flaşın alanı bilinmiyorsa da öyle.
- **Eğri yeniden yazılmaz, uydurulmaz.** Sınıflama pencerenin kendi eğrisini aynı karelerde yeniden oynatır; tutmazsa `linear` ya da `unclassified`.
- **WASM'a girmeyen bağımlılık yalnızca `eval` özelliğinde.** `atelier-core` crate'i özelliksiz alır; `cargo clippy -p atelier-core --target wasm32-unknown-unknown` bunu sınar.
- **Kütüphane bilgisi `atelier-motion`'dan gelir**; burada token değeri yazılmaz.
- **Telemetri gözündür, ekran uzayındadır** (ADR 0096): konum, sınır ve hız karededir; güvenli alan, kontrast, çakma (HRK-16) ve hız sıçraması (HRK-14) filmin kamerasıyla birlikte okunur. Kameranın hareketi bir kez sayılır: kameranın penceresindeki hareket (`Motion::camera`) HRK-01'e, HRK-04'e, HRK-06'ya ve ölçülen şartnameye elemanın hareketi olarak girmez. Kesmeden hiçbir değişim, hız ya da fark okunmaz.
- **Görünüm P6'nın biriminde:** ışık BT.1886 (γ 2,4), luma sınırlı aralık 8 bit kodu. `measure_look.py` değişirse port da değişir.

## Komutlar

```bash
cargo test -p atelier-perception                                         # birim, lint, telemetri, görünüm, ajan
cargo build --release -p atelier-perception --bin atelier-telemetry      # beynin telemetri süreci
cargo run -p atelier-perception --bin atelier-perception-schema -- <çıktı.json>   # ajan şeması
```

## Testler

- `tests/lint/`: belge kuralları, her biri geçen ve düşen belgeyle (örnek 01'in düzenlenmişleri); H.264 marka rengi ve TYP-10 kayıtları.
- `tests/telemetry/` (`eval`): 1920 × 1080, 30 fps sentetik filmler, Fraunces depo dışında (ADR 0020). `measure`: render'sız ve bit bit aynı, bilinen hız, bilinen eğri, kodlu primitif, ölçülemeyenin adı, fontun aile adı. `camera`: pan karenin tek hareketi (kameranın eğrisiyle sınıflanır, HRK-01 ve HRK-06 yok, HRK-16 var), kesme hareket değil, güvenli alan karede. `rules`: her telemetri kuralı geçen ve düşen filmle. `spec`: ölçülen şartname, metni, plan farkı, ölçülemeyen elemanın farkı, kademeli ilişki. `report`: JSON çağrısı ve retleri.
- `tests/look/`: kırpılan ve yuvarlanan rampa, bilinen σ'lı gren ve plastik gradyan, keskin ve Gauss kenar.
- `tests/agent/`: ajan şemalarının fikstürleri (ADR 0066).
- Motor tarafı (`crates/atelier-engine/tests/frames/`): `telemetry` sınırları render grafiğinin çizdiği geometriyle karşılaştırır; `shader`'ın `the_look_reads_the_grain_in_p6s_units`'i `grain_gradient@2`'nin σ'sını P6'nın biriminde okur.
