![aurmotion](docs/readme/banner.webp)

# aurmotion

**Filmi anlat, yapılışını izle.** aurmotion, yapay zekâ yerli bir motion üretim stüdyosudur. Ne istediğini anlatırsın; yapay zekâ bir niyet belgesi ve kod yazar, Rust ile yazılmış motor bunu kare kare render eder.

> Geliştirme sürüyor, henüz yayınlanmış bir sürüm yok. Kodda ürün adı geçmez; nötr kod adı `atelier`'dir.

## Fikir

- **Yalnızca dokunduğun değişir.** Bir düzeltme istediğinde yalnızca ilgili kareler yeniden üretilir, gerisi bit bit aynı kalır.
- **Aynı girdi, aynı bit.** Determinizm bir hedef değil, test edilen bir sözleşmedir: aynı belge aynı arka uçta aynı hash'i verir.
- **Zaman için Auto Layout.** Belge, kare numaraları yerine ilişkileri anlatır; zaman çözücü bunları kesin zamanlara çevirir.
- **Her iddia ölçülür.** Kenar, renk, hareket ve ses kapılarından geçmeyen iş bitmiş sayılmaz.

Bu kararların arkasındaki metin: [Kusursuza Yaklaşma Felsefesi](FELSEFE.md).

## Motordan kareler

![Motorla üretilmiş bir filmden altı kare](docs/beyin-incelemesi/tasarimci-filmi-kareler.png)

Film, motorun temel sözünü anlatıyor: 240 karelik bir işte değişiklik yalnızca 22 kareye dokunur, kalan 218 kare bit bit aynı kalır.

## Nasıl çalışır

```text
Anlatım → yapay zekâ beyni → niyet belgesi → zaman çözücü → render motoru → kalite kapıları → film
```

| Katman | Nerede |
|---|---|
| Niyet belgesi ve operasyon günlüğü | `crates/atelier-doc`, [`spec/`](spec/README.md) |
| Zaman çözücü | `crates/atelier-solver` |
| Hareket token'ları ve primitifler | `crates/atelier-motion` |
| Kodlu primitifler ve kum havuzu | `crates/atelier-code` |
| Render, metin, medya, ses | `crates/atelier-{render,text,media,audio}` |
| Hareket telemetrisi ve linter'lar | `crates/atelier-perception` |
| Yapay zekâ beyni ve direktifler | `services/api-brain`, [`directives/`](directives/) |
| Masaüstü uygulaması | `apps/desktop` (Tauri 2, React) |
| Tanıtım sitesi | `apps/site` (Next.js) |

## Durum

| Aşama | Durum |
|---|---|
| Belge ve zaman çözücü | Tamamlandı |
| Başsız render: 4K ProRes 422 HQ, deterministik, hash raporlu | Tamamlandı |
| Tasarım sistemi | Tamamlandı |
| Hareket kalitesi | Sürüyor |
| Yapay zekâ beyni | Sürüyor |
| Masaüstü uygulaması | Sürüyor |
| Bulut | Sürüyor |
| Ses motoru, ürün akışları, kapalı beta | Sırada |

Adım adım ilerleme: [yol haritası](docs/yol-haritasi.md).

## Geliştirme

Gerekenler: `rust-toolchain.toml` içindeki Rust sürümü, Node.js, pnpm ve ffmpeg.

```bash
pnpm install
pnpm --filter @atelier/site dev   # tanıtım sitesi
scripts/check.sh all              # CI'ın çalıştırdığı kontrollerin aynısı
```

Bir belgeden tek kare render etmek için:

```bash
cargo run -p atelier-render-worker -- <belge.json> <kare> <çıktı.png>
```

## Belgeler

- [Belge haritası](docs/README.md): hangi belge neyi anlatır
- [Çekirdek mimari](docs/cekirdek-mimari.md) ve [render mimarisi](docs/render-mimarisi.md)
- [Karar kayıtları](docs/adr/README.md): her mimari kararın gerekçesi
