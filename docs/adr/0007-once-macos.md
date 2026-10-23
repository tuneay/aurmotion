# 0007. Önce macOS

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §10 ve §12.3

## Bağlam

İlk sürümün tek bir platformda kusursuz olması, birden fazla platformda ortalama olmasından değerlidir. Hedef kitle tasarımcılar ve kurucular.

## Karar

- **İlk platform macOS:** Metal, donanım ProRes kodlama, P3/HDR ekranlar ve tasarımcı kitlesi bu tercihi belirliyor.
- **Mimari ilk günden çapraz platformdur** (wgpu, Tauri).
- **Windows** S2'de gelir.
- **Linux** yalnızca render çiftliğinde çalışır.

## Sonuçlar

- **Kazanç:** Cila emeği tek platformda toplanır.
- **Bedel:**
  - Windows kullanıcıları S2'ye kadar bekler.
  - CI şimdilik Linux'ta koşuyor ve platforma özgü kodu yakalamaz. Platforma özgü kod geldiğinde (A2) CI'a bir macOS işi eklenir.
