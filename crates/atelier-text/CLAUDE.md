# atelier-text

Metin (A2.2): şekillendirme, `text@1` yerleşimi, hinting'siz glif konturları ve kılcal çizgi ölçümü. Bağlayıcı tanım [`docs/render-mimarisi.md`](../../docs/render-mimarisi.md) §5 ve [`docs/tipografi-stratejisi.md`](../../docs/tipografi-stratejisi.md) §5. Kararlar: [ADR 0036](../../docs/adr/0036-metin-sekillendirme-ve-text-1.md) (crate'ler, `text@1`'in anlamı, testlerde font), [ADR 0037](../../docs/adr/0037-gama-dogru-kapsama-ve-kilcal-cizgi.md) (kılcal çizgi ölçümü), [ADR 0035](../../docs/adr/0035-film-dili-sema-1e.md) (filmin dili).

## Yapı

| Modül | İş |
|---|---|
| `lib` | `Setting`, `Block`, `Line`, `Glyph`, `Align`, hata kodları, `SHAPER` sürümü |
| `shape` | `set`: eksenler, HarfRust ile şekillendirme, yerleşim, konturlar |
| `outline` | `Seg` ve skrifa kalemi |
| `hairline` | `thinnest`: konturdan kılcal çizgi |

Kim okur: `atelier-render` (`compile`, metin katmanı → vektör düğümü), ileride `atelier-perception` (aksan çarpışması, güvenli alan, kılcal çizgi linter'ı; A3.2).

## Kurallar

- **Konumlar ızgaraya yuvarlanmaz; hinting yok.** Konturlar `DrawSettings::unhinted` ile okunur.
- **Her eksen açıkça ayarlanır.** `wght` stilden, `opsz` çıktı boyundan; öbürleri fontun `fvar` varsayılanından. Aralık dışı ağırlık hatadır; kırpılmaz, taklit edilmez.
- **Yedek font yok.** Eksik glif `missing_glyph`'tir.
- **Normalleştirme tek yerden.** Koordinatlar skrifa'nın `location`'ından gelir; HarfRust aynı koordinatlarla şekillendirir (`ShaperInstance::from_coords`).
- **Dil belgeden gelir** (`film.language`). Dilsiz şekillendirme yok.
- **Kılcal çizgide platforma bağlı kayan nokta yok:** yalnızca `+ − × ÷` ve `sqrt`. Açı eşiği bir sinüs sabitidir; `acos` ya da `atan2` kullanılmaz.
- **Sürümler iki yerde:** `SHAPER` ve kök `Cargo.toml`. Bir test ikisini karşılaştırır; harfrust ve skrifa Vello'nun read-fonts sürümüyle birlikte yükselir.

## Testler

- **Birim:** `hairline` sentetik şekillerle (çubuk, H, halka, kama, örtüşen haç).
- **Gerçek fontlar**, `tests/text/`: şekillendirme (`locl` TRK, eksik glif, ağırlık, yön, eksenler), yerleşim (cap-taban kutusu, hizalama, tracking, alt piksel), kılcal çizgi (Bodoni Moda opsz, piksel ölçeği).
- **Fontlar depo dışında** (ADR 0020). Testlerin kullandığı aileler `scripts/check.sh`'taki `TEST_FONTS`'tadır: yeni bir aile kullanan test eklersen oraya da ekle. Font yoksa test başarısız olur, atlanmaz.
- **Test föyü** (P2'nin 5. adımı): `cargo run --release -p atelier-engine --example type_sheet -- <çıktı klasörü> [aile…]`. Her aile için 1920 × 1080 bir föy ve kaydı; altında kılcal çizgi ölçümleri ve notlar (₺ yok, `locl` TRK yok).
