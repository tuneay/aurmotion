# 0013. TypeScript biçimlendirme ve lint: Biome

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`yol-haritasi.md`](../yol-haritasi.md) A0.1, kökteki `biome.json` ve `tsconfig.base.json`

## Bağlam

TypeScript tarafının (yapay zekâ beyni, paneller, tasarım sistemi, üretilen tipler) tek bir biçimlendirme ve lint aracına ihtiyacı var. Ölçütler:
- tek yapılandırma
- deterministik biçim
- hız
- az bağımlılık

Tip güvenliğini lint değil derleyici taşır: `tsc`, `strict` ve ek sıkı bayraklarla çalışır.

## Değerlendirilen seçenekler

- **ESLint + typescript-eslint + Prettier:** En geniş kural ekosistemi ve tip bilgili kurallar (ör. yüzen promise). Ama iki araç, iki yapılandırma, onlarca eklenti bağımlılığı ve sürüm uyumu derdi. Tip bilgili lint yavaş.
- **oxlint:** Çok hızlı. Ama biçimlendirme için ikinci bir araç gerekir.
- **Biome:** Biçimlendirme, lint ve import düzenleme tek araçta. Tek ikili dosya (Rust), tek `biome.json`, CI için `biome ci`.

## Karar

**Biome**, tam sürümle sabitlenir (2.6.2).

- **Kurallar:** `recommended` setinin üstüne sıkılaştırmalar eklenir; hepsi hata seviyesinde:
  - `noExplicitAny`, `noNonNullAssertion`, `noConsole`
  - `useImportType`, `useExportType`
  - kullanılmayan import ve değişken
- **Kapsam dışı:** Markdown, `docs/`, `references/` ve `pnpm-lock.yaml`. Belgeler bir biçimlendirici tarafından yeniden akıtılmaz; üretilen dosyalara elle dokunulmaz.
- **Tip kontrolü:** TypeScript 7.0.2 ile `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` ve diğer sıkı bayraklar (`tsconfig.base.json`).

## Sonuçlar

- **Kazanç:**
  - Tek araç ve tek yapılandırma; biçim tartışması yok.
  - CI saniyeler içinde biter.
- **Bedel:** typescript-eslint'in tip bilgili kurallarının bir kısmı Biome'da yok. Örneğin `noFloatingPromises` 2.6.2'de hâlâ deneysel (nursery) grupta.
- **Yeniden açma koşulu:** A4.2 (beyin servisi, eşzamansız orkestrasyon yoğun) başlarken yüzen promise denetimi yeniden değerlendirilir. Biome yetersizse yalnızca tip bilgili kurallar için typescript-eslint eklenir ve bu kayıt güncellenir.
