# Tarif kütüphanesinin yeri

> [ADR 0051](../../docs/adr/0051-film-yazim-sdk.md) §7 ve [`docs/mimari.md`](../../docs/mimari.md) §3.3: kazanan betik fonksiyonları sürümlü, kullanım sayaçlı tarif kütüphanesine terfi eder; yeri A4.1'de kararlaşır. Karar: [ADR 0066](../../docs/adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md).

**Tarifler koddur, direktif değil.** `leadFollow`, `revealSettle`, `breathThenBeat`, `staggerByContent` gibi her tarif `@atelier/sdk` üstünde yazılmış, ölçülmüş bir emsalden (T kodu) gelen bir TypeScript fonksiyonudur. Bu yüzden kütüphane bu klasörde değil, SDK'nın yanında bir pakette yaşar: **`packages/recipes` (`@atelier/recipes`)**. Paket, ilk tarif terfi ettiğinde açılır (A4.3'ün imza anı turnuvasıyla ya da A4.2'de ilk kazanan betik fonksiyonuyla); boş klasör açılmaz.

**Tek kaynak.** Her tarifin kartı (ne zaman kullanılır, ne zaman kullanılmaz, T kodu, ölçüm kaynağı, sürüm, kullanım sayacı) kodun kendisinde tipli bir dışa aktarımdır; katman 4 kartları oradan okur. Burada kartın kopyası tutulmaz; bu dosya yalnızca yeri söyler. Kart tipi Rust'ta tanımlanıp üretilir (ADR 0016) ve `atelier-motion`'da yaşar (hareket kütüphanesinin evi, [ADR 0028](../../docs/adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md)); ilk tarifle birlikte gelir.

**Kurallar** (tarif yazılınca):
- Her tarif ölçülmüş bir emsalden türer ve ölçümüne bağlanır (`references/<id>/motion-measurements.json` ya da kırılım §8); içerikten türetilmiş ofset verir (`HRK-03`, `HRK-04`).
- Fark kısıtlarına ve yuvalara açılır; SDK'nın varsayılansızlığını korur: tarif, her parametresini ister.
- Sürümlü ve kullanım sayaçlıdır; sık kullanılan tarif turnuvada çeşitlilik cezası alır ([ADR 0054](../../docs/adr/0054-iraksama-kapisi.md) §4). Marka kimliğinden gelen imza tarifleri cezadan muaftır ve başka markaya önerilmez ([ADR 0029](../../docs/adr/0029-kodlu-primitifler-birinci-sinif.md)).
