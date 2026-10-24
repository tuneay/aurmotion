# 0027. Zaman çözücüsü: artımlı en uzun yol, rapor tipi `atelier-doc`'ta, öneriler yazılabilir yollarda

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`spec/03-kisit-dili.md`](../../spec/03-kisit-dili.md) §5–§7, [`spec/01-kanonik-kodlama.md`](../../spec/01-kanonik-kodlama.md) §6.3–§6.5; [0018](0018-kisit-dili-fark-kisitlari.md); `crates/atelier-solver/CLAUDE.md`

## Bağlam

Şartname çözümün **sonucunu** tanımlar, algoritmasını uygulamaya bırakır (`spec/03` §6, "Uygulama serbestliği"). Ama A1.3'ün vermesi gereken kararlar var:
- Çelişki raporunun Rust tipi nerede yaşar? `Rejection` onu göndericiye taşımalı (`spec/03` §7.7). `packages/types` ise yalnızca `atelier-doc`'tan üretiliyor (ADR 0016).
- Öneri (`remedies`) neye benzer? Şartname yalnızca içeriğini söyler (§7.5).
- Hedef: bir kısıt değişince yeniden çözüm 100 ms'nin altında (`cekirdek-mimari.md` §8).
- Eğriler kayan noktayla değerlendirilir; aynı arka uçta bit bit aynı olmalı (`spec/01` §6.5).

## Değerlendirilen seçenekler

**Rapor tipinin yeri:**
- **`atelier-solver`'da:** Rapor tipi çözücünün yanında durur. Ama `atelier-doc` çözücüye bağımlı olamaz; bağımlılık ters yöndedir. `Rejection` raporu ancak tipsiz bir JSON değeri olarak taşıyabilirdi. Ayrıca `packages/types` ikinci bir şema kaynağı isterdi.
- **`atelier-doc`'ta, `conflict` modülü:** Yalnızca veri tipleri; hesap yok. `Rejection` raporu tipli taşır, TypeScript tek kaynaktan üretilir.

**En erken çözüm:**
- **Her adımda baştan Bellman–Ford:** Basit. Ölçüldü: 1201 düğüm ve 400 yapıştırmalı bir belgede 2,8 sn; çelişki raporu 21 sn.
- **Artımlı, FIFO etiket düzeltme:** Her yapıştırma yalnızca iki kenar ekler. Önceki çözüm bütün eski kenarları zaten karşılar; arama yalnızca yeni kenarların kuyruklarından başlar. Aynı belge 44 ms, raporu 89 ms.

## Karar

**1. Rapor tipi `atelier-doc`'ta.**
- `conflict` modülünde: `Conflict`, `CycleEdge`, `SnapAttempt`, `Remedy`, `Fix`, `Change`, `Rational`.
- `Rejection`'a isteğe bağlı bir alan eklenir: `conflict`.
- `Solvability::check`, `Result<(), Unsolvable>` döner; `Unsolvable` = `{issues, conflict}`.
- Kabul hattının sırası, ret kodları, altın baytlar ve hash'ler değişmez.

**2. Algoritma.**
- **Kısıt grafiği:** Her çapa bir köşe. Aynı yöndeki kenarlardan en sıkısı kalır, o ağırlığı veren bütün kaynaklar listelenir (`spec/03` §7.2). R1, `film.start`'ın kaynak köşe olmasıdır; kenar doğurmaz.
- **En erken çözüm:** FIFO etiket düzeltme. Bir köşe her turda kuyruğa en fazla bir kez girer ve değerler en fazla n turda oturur. Bu yüzden n + 1'den fazla kuyruğa giren bir köşe pozitif döngünün kanıtıdır.
- **Yapıştırma:** §5'teki gibi, her seferinde iki kenar eklenir ve arama önceki çözümden sürer.
- **Raporlanan döngü:** §7.3'ün işlemi harfiyen uygulanır. Hızlandırmanın iki yolu sonucu değiştirmez:
  - Her başlangıç köşesi için yalnızca o köşeye sınır içinde dönebilen köşeler tutulur.
  - Arama, bilinen bir pozitif döngünün uzunluğuyla sınırlanır; bu sınır yanlışsa arama baştan yapılır.
- **Sınama:** Her ikisi küçük grafiklerde kaba kuvvetle ve düz Bellman–Ford'la karşılaştırılır.

**3. Öneriler yazılabilir yollarda.**
- Bir öneri bir kenara aittir ve seçenekler taşır. Her seçenek tek bir değişikliktir: yazılabilir bir yol (`spec/04` §3) ve tipli bir `Change`.
- `Change` türleri:
  - `remove`
  - `set` (ör. `fill` yerine `{"mode":"hug"}`, `bar` yerine `"beat"`, yeni `shift`)
  - `at_most` / `at_least`: bir `Time` alanı için
  - `fixed_at_most` / `fixed_at_least`: `Timing` atomik olduğu için yol `nodes/<id>/timing`'dir
  - `at_most_ms` / `at_least_ms`: `at_ms` için
  - `spring_at_most` / `spring_at_least`: yayda süre token'dan gelir; başka bir token seçilir
  - `shorten_text`
- Sınır değerleri tam ms'ye, gereken yöne yuvarlanır. Alanın aralığı dışına düşen seçenek yazılmaz.
- Okuma kenarı için yalnızca metni kısaltma önerilir. "Pencereyi uzat" tek bir alan değildir: pencere, döngünün öteki kenarlarıdır ve onların önerileri zaten listededir. `spec/ornekler` 04 de böyle.
- Bir test her seçeneği kabul hattından geçirir. Ardından belgeyi yeniden çözer ve raporlanan döngünün gittiğini ölçer.

**4. Raporlarda yol ve sıra.**
- `infeasible` kökte (`""`) raporlanır.
- `snap_blocked`, `constraints/<id>`'de raporlanır.
- `time_range`, aralığı aşan ilk çapanın (bayt sırasıyla) düğümünde raporlanır. Her en erken çözümden sonra denetlenir: başta ve her yapıştırmadan sonra.
- `keyframe_*`, anahtar karenin yolunda raporlanır.
- `keyframe_order`: `from`, zamanca hemen önceki anda (kesin olarak daha erken en geç anda) duran anahtarlardan biri olmalıdır. Aynı andaki iki anahtar zaten `keyframe_collision`'dır.

**5. Eğri değerlendirmesi** (`f64`, kare-saf):
- **Yay:** Apple modelinin kapalı çözümü, ζ = 1 − b. b = 0 kritik sönümdür.
- **Bezier:** x, sabit 64 adımlık ikiye bölmeyle çözülür. Newton'un yakınsama dalları yoktur, sonuç yalnızca girdilere bağlıdır.
- **`exp_in`:** `exp_m1` ile hesaplanır.
- **Doğrusal.**

**6. I-JSON sınırı.** Raporun bir sayısı ±(2⁵³ − 1)'i aşarsa yapılandırılmış rapor verilmez; kodlu ret yine verilir. Bu ancak zaman aralığının çok dışındaki bir belgede olur: tek bir kenar her zaman sığar, yalnızca toplamlar taşabilir.

## Sonuçlar

- **Kazanç:**
  - Ajan ve arayüz, reddin nedenini tipli olarak alır. TypeScript tipi tek kaynaktan üretilir.
  - Ölçülen hız (sürüm derlemesi, Apple M5 Pro, 2026-10-24):
    - 151 düğüm / 50 yapıştırma: 3 ms
    - 601 / 200: 18 ms
    - 1201 / 400: 44 ms
    - Aynı belgelerde çelişki raporu: 4, 29 ve 89 ms
  - Her öneri gerçekten uygulanabilir; bir test bunu ölçer.
- **Bedel:**
  - `atelier-doc` çözmediği bir şeyin tipini taşır.
  - Artımlı arama, "önceki çözüm eski kenarları karşılar" değişmezine dayanır. Bunu bir özellik testi sınar: önceki çözümden sürmek ile baştan çözmek aynı sonucu verir.
- **Yeniden açma koşulu:**
  - Gerçek filmlerde yeniden çözüm 100 ms'yi aşarsa: değişen alt grafiği yeniden hesaplama.
  - Ya da rapor yapısı ajan için yetersiz kalırsa (A4).
