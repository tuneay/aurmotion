# Taslak ADR. Iraksama kapısı: tipiklik tahminli rotalar, ürün takası sert kapı, portföy benzersizlik bekçisi, ikinci derece varsayılan sayacı

- **Durum:** Taslak öneri, numarasız. Kullanıcı onayıyla numara alır ve `docs/adr/` altına taşınır.
- **Tarih:** 2026-10-24
- **Kaynak:** [`2026-10-mimari-sicrama.md`](2026-10-mimari-sicrama.md) §4 Ö6; `FELSEFE.md` ilke 2, 13 ve slop tanımı; `docs/mimari.md` §3.5–§3.6; `docs/cozumler.md` Y3, Y13

## Bağlam

Slop'un asıl kaynağı dağılımsal yakınsama: belirsizlik karşısında en olası çıktı en sıradan çıktıdır; bir varsayılanı yasaklamak modeli bir sonrakine kaydırır (Inter → Space Grotesk). Kütüphanedeki B çıtalı üç film birbirinin yerine geçebiliyor (Y13). Bugünkü belgeler çözümü tarif ediyor (Y3.3, Y3.4, Y13.6, `mimari.md` §3.6) ama kapı olarak tanımlamıyor: hangi adımda, hangi kuralla, neyin reddedileceği yazılı değil.

## Değerlendirilen seçenekler

- **Eleştirmene bırakmak:** Eleştirmen de aynı dağılımdan gelir; yakınsamayı görmez.
- **Yasak listesi:** İkinci derece varsayılana kayar.
- **Yapısal kapılar:** Üretim akışında dört zorunlu kapı. Önerilen.

## Karar (öneri)

1. **Tipiklik tahminli rotalar (A4.2, yönetmen).** Üç rota üretilir; her rotaya yönetmenin kendi tipiklik tahmini yazılır (`low`, `mid`, `high`). En az bir rota `low` olmak zorundadır. Tahminler günlüğe yazılır; kazanan rotaların dağılımı izlenir. `low` rotalar hiç kazanmıyorsa tahmin ya da hakem incelenir.
2. **Ürün takası sert kapı (A4.2, çekim listesi).** Her çekimin `product_truth`'u, ürün adı rastgele başka bir ürünle değiştirilerek kör bir model çağrısına sorulur: "bu cümle bu ürün için de doğru mu?" Evetse çekim reddedilir ve yeniden yazılır. Eleştirmen yargısı değil, kural.
3. **Portföy benzersizlik bekçisi (A4.3 v1, S2 ölçek).** Her yeni film bütün geçmiş çıktılara karşı üç eksende ölçülür: yapı (çekim listesi ve geçiş grafiği), hareket imzası istatistikleri (eğri entropisi, kademe varyansı, aynı karede giriş oranı, yalnız tipografi oranı), görsel gömme. Eşik üstü benzerlikte farklılaşma zorunlu; eşik insan paneliyle kalibre edilir. Gizlilik: yalnızca istatistik ve gömme saklanır, kare saklanmaz; `veri-mimarisi.md`'ye kayıt.
4. **İkinci derece varsayılan sayacı (A4.3).** Font, palet ilişkisi, primitif, geçiş ve tarif kullanım sıklıkları bütün çıktılarda sayılır. Sık kullanılan seçim turnuvada çeşitlilik cezası alır; ceza katsayısı kalibre edilir. Marka kimliğinden gelen seçimler (markanın kendi fontu, imza geçişi) cezadan muaftır: kimlik tekrar eder, gramer etmez.
5. **Logo kapalı tanıma testi L4 kapısı kalır** (`MRK-06`, `MRK-09`); bu ADR onu değiştirmez, önüne kapı koyar.

## Sonuçlar

- **Kazanç:**
  - Yakınsama eleştirmene değil kurala takılır.
  - İkinci derece varsayılanlar portföy düzeyinde görünür ve cezalanır.
  - "Yapay zekâ mı yaptı" oranı ve markalar arası benzerlik ölçülebilir hedef olur.
- **Bedel:**
  - Rota üretimi üç kat çağrı; ürün takası çekim başına bir kör çağrı.
  - Bekçi, kullanıcılar arası istatistik ister; gizlilik kaydı ve kullanım koşulu.
  - Çeşitlilik cezası zevkle çatışabilir; kalibrasyon ister.
- **Yeniden açma koşulu:** İlk deneyde (10 brief × 3 rota) `low` tipiklikli rotalar insan panelinde hiç kazanmazsa 1. kural "en az bir `low`" yerine "en az bir `mid`" olur.

## İlk deney

10 brief × 3 rota, animatik düzeyinde, kod yok. Ölçüm: rotalar arası hareket imzası uzaklığı; panelin filmleri markaya göre gruplayabilme oranı; tipiklik tahmininin kazananla ilişkisi. Maliyet: bir gün.
