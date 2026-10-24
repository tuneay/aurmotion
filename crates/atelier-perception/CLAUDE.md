# atelier-perception

Hareket telemetrisi ve linter'lar. Şimdilik yalnızca A1.4'ün iki belge kuralı (`src/lint.rs`, [ADR 0028](../../docs/adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md)); L1 paketi ve telemetri A3.2'nin (`docs/mimari.md` §3.5).

## Kurallar

- **Linter reddetmez, bulgu verir.** Kabul hattının ret kodları `spec/02` §11'dedir; linter bulguları ayrıdır: kural kodu (araştırma tablosundan, ör. `HRK-10`, ya da şartnameden, ör. `library_token`), seviye, yol, sayılarla açıklama.
- **Her eşik kaynağıyla.** Bir kural kodu `docs/arastirma/01-motion-design-ve-ai-slop.md` §8'deki tabloya ya da şartnamenin bir maddesine bağlanır; sayı türetilmişse türetimi bir test yapar (ör. `FRAMEWORK_SPRING`).
- **Kütüphane bilgisi `atelier-motion`'dan gelir**; burada token değeri yazılmaz.
