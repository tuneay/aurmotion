# 0026. Tasarım token'ları: tek kaynak `packages/tokens/tokens.json`; TypeScript, CSS ve Rust üretilir

- **Durum:** Kabul edildi (yer kullanıcı onayıyla seçildi, 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`tasarim-sistemi.md`](../tasarim-sistemi.md) §10; [`teknoloji-yigini.md`](../teknoloji-yigini.md) §4.1 ("token'lar tek kaynaktan")

## Bağlam

Token'lar iki tüketiciye gider:

- React panelleri: TypeScript ve CSS.
- Motorun wgpu ile çizdiği tuval ve zaman çizelgesi: Rust ([0006](0006-masaustu-tauri-react-yerli-yuzeyler.md), [0019](0019-mac-kabugu-tauri-kalir.md)).

Yol haritası A6.3 "Swift ve TypeScript" diyordu. 0019 Tauri'yi tuttuğu için doğru hedef Rust ve TypeScript'tir. Değerler elle kopyalanırsa iki taraf ayrışır.

## Değerlendirilen seçenekler

- **`packages/tokens/tokens.json`, bağımlılıksız üretici:**
  - Tasarımcının okuyup düzenleyebileceği tek bir veri dosyası.
  - Bir Node betiği TypeScript, CSS ve Rust yazar.
  - Yeni dış bağımlılık yok.
- **Rust sabitleri kaynak, TypeScript ve CSS Rust'tan:** [0001](0001-motor-cekirdegi-rust.md) ve [0016](0016-rust-tiplerinden-typescript-ve-json-schema.md)'daki tip akışına benzer. Ama değerler veri, tip değil; tasarımcı için düzenlemesi zor.
- **W3C Design Tokens biçimi ve Style Dictionary:** Ekosistem araçları var. Büyük bir bağımlılık getiriyor; bizim üç çıktımız için gereksiz.

## Karar

- **Kaynak:** `packages/tokens/tokens.json`. Renkler OKLCH, uzunluklar CSS pikseli. Her token'ın bir `doc` alanı vardır.
- **Üretici:** `packages/tokens/scripts/generate.mjs`. Kaynağı doğrular ve üç dosya yazar:
  - `packages/tokens/src/index.ts`: TypeScript sabitleri (`@atelier/tokens`).
  - `packages/tokens/tokens.css`: CSS değişkenleri. Açık tema `:root`'ta, koyu tema `prefers-color-scheme` ve `[data-theme]` altında.
  - `crates/atelier-tokens/src/lib.rs`: Rust sabitleri. Değer tipleri (`Oklch`, `Spring`, `TypeStyle`…) elle yazılmış `model.rs`'tedir.
- **Kurallar ölçülür:** `crates/atelier-tokens/tests/rules.rs` her temada şunları denetler:
  - metin 4,5:1, işaret ve halka 3:1
  - nötr çerçeve
  - rol tonu kroma sınırı
  - %18 gri
  - arayüz yaylarının 100–500 ms bandı, zıplama ≤ 0,15, çıkış ≤ giriş
  - azaltılmış hareket solması
  - tip ölçeği
- **Tazelik:** `scripts/check.sh tokens` yeniden üretir, Biome ve rustfmt ile biçimler ve karşılaştırır. CI'da `tokens` işi aynısını çalıştırır. Üretilen üç dosya elle düzenlenmez.

## Sonuçlar

- **Kazanç:**
  - Paneller ve motor aynı değerleri kullanır.
  - Bir değer bir kuralı bozarsa piksel olmadan test kırılır. İlk ölçüm, koyu temada üçüncül metnin 4,44:1'de kaldığını yakaladı.
- **Bedel:**
  - Kaynak biçimi bize özel. W3C biçimine geçiş gerekirse üretici değişir, tüketiciler değişmez.
  - Node betiği Rust kodu yazıyor. Bu yüzden çıktı `rustfmt` ve `cargo clippy` ile denetlenir.
- **Yeniden açma koşulu:** Bir tasarım aracıyla (ör. Figma değişkenleri) iki yönlü eşitleme gerekirse.
