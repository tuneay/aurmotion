# 0009. Bulut: AWS (`eu-central-1`) yığını

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`teknoloji-yigini.md`](../teknoloji-yigini.md) §1 ve §2, [`veri-mimarisi.md`](../veri-mimarisi.md) §4

## Bağlam

Bulutta şunlar çalışacak:
- GPU render çiftliği
- Rust senkron sunucusu
- Yapay zekâ beyni ve uzun süren üretim akışları
- Sistem kaydı ve büyük video varlıkları

Veritabanı, depolama ve hesaplamanın birbirine yakın durması gerekiyor. Kullanıcılar Türkiye ve Avrupa'da; KVKK ve GDPR geçerli.

## Değerlendirilen seçenekler

- **Supabase:** Postgres, kimlik, depolama ve gerçek zamanlı özellikler tek pakette. Ama bizde gerçek zamanlı senkron, depolama, ağır işler ve B2B kimlik zaten başka yerde çözülüyor. Supabase'ten yalnızca Postgres'i kullanmış olurduk.
- **Birden fazla satıcıya bölünmüş altyapı:** Bulutlar arası transfer ücreti, birden fazla güvenlik modeli ve her kesintide "sorun kimde?" sorusu.
- **Tek bulut: AWS.**

## Karar

| Bileşen | Seçim |
|---|---|
| Bölge | AWS `eu-central-1` (Frankfurt) |
| Veritabanı | Aurora PostgreSQL + pgvector. Küçük yükte aynı sürümle RDS PostgreSQL; şema düz SQL ve sürümlü migrasyonlar |
| Nesne deposu | S3, içerik adresli anahtarlar; teslim CloudFront ile |
| İş akışları | Temporal Cloud; işçiler ECS'te |
| API ve yapay zekâ beyni | TypeScript, ECS Fargate |
| Render çiftliği | EC2 GPU; sürücü ve motor sürümü sabitlenmiş imajlar |
| Konteyner orkestrasyonu | Başlangıçta ECS; ölçek büyüyünce EKS |
| Geçici durum | ElastiCache (Valkey) |
| Anahtarlar | KMS, Secrets Manager |
| Kimlik | WorkOS |
| Ödeme | Stripe (yalnızca ödeme; [0010](0010-kredi-tabanli-fiyat.md)) |
| Gözlemlenebilirlik | OpenTelemetry, Sentry, PostHog |
| Altyapı kodu ve CI | Terraform (ya da OpenTofu), GitHub Actions |

Belirleyici gerekçe: Postgres; GPU çiftliği, senkron sunucusu ve yapay zekâ servisleriyle aynı bulutta ve aynı özel ağda durur. Bu şunları getirir:
- düşük gecikme
- bulutlar arası transfer ücreti yok
- tek güvenlik ve uyum modeli
- tek fatura

## Sonuçlar

- **Kazanç:**
  - Yıllarca taşınmak zorunda kalınmayacak bir temel.
  - Claude, aynı bulutun içinden de kullanılabilir.
- **Bedel:**
  - İlk kurulum Supabase'e göre daha fazla iş.
  - Video teslimindeki veri çıkış ücreti; gerekirse teslim katmanı Cloudflare R2'ye taşınır.
- **Açık nokta:** KVKK yurt dışı aktarım koşulları hukuken doğrulanacak.
