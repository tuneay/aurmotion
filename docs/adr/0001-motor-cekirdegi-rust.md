# 0001. Motor çekirdeği Rust; tipler Rust'ta tek kaynak

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §5 ve §7, [`teknoloji-yigini.md`](../teknoloji-yigini.md) §5

## Bağlam

Motor dört yerde aynı kodla çalışacak: masaüstü, senkron sunucusu, bulut render çiftliği ve ileride web (WASM). After Effects düzeyinde performans, bellek güvenliği ve bütün GPU API'lerine erişim gerekiyor. Bir masaüstü yaratıcı uygulamasında çökme, en büyük güven kaybıdır.

## Değerlendirilen seçenekler

- **Rust:** Bellek güvenliği, wgpu ile Metal, Vulkan, DX12 ve WebGPU, güçlü WASM desteği. Bazı grafik kütüphaneleri C++ eşdeğerlerinden genç.
- **C++:** Skia ekosistemi; Figma ve Rive'ın tercihi. Mümkün, ama küçük bir ekip için daha riskli.

## Karar

- **Motor çekirdeği Rust'tır** (`crates/atelier-*`) ve sürüm `rust-toolchain.toml` ile sabitlenir.
- **Shader'lar WGSL ile yazılır.**
- **TypeScript:** arayüz panelleri, yapay zekâ beyni ve primitive mantığı için.
- **Python:** yalnızca araştırmada; ürün yolunda değil.
- **Tipler Rust'ta tek kaynaktır:** Belge ve komut tipleri Rust'ta tanımlanır. TypeScript tipleri (`packages/types`) ve şemalar bunlardan üretilir.

## Sonuçlar

- **Kazanç:**
  - Masaüstü, sunucu ve render çiftliği aynı semantiği çalıştırır.
  - Arayüz, beyin ve motor aynı sözleşmeyle konuşur.
- **Bedel:**
  - Anthropic'in resmi bir Rust SDK'sı yok. Motor Claude'u doğrudan çağırmaz, beyinle konuşur ([0008](0008-beyin-bulutta-eller-masaustunde.md)).
  - Rust → TypeScript tip üretimi için bir araç seçilmesi gerekiyor (A1.2).
