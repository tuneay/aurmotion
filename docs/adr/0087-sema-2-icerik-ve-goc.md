# 0087. Şema 2: yalnızca ekler; obtüratör ve film geneli gren `film`'de, tablo varlığı ve uzamsal kısıtlarla birlikte; göç tek bayt, iki sürüm okunur

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`spec/02`](../../spec/02-belge-modeli.md) §0, §1.1, §8.1; [`spec/04`](../../spec/04-operasyonlar.md) §2–§4; [`spec/05`](../../spec/05-hash-ve-surumleme.md) §1, §3.4; [0052](0052-kodlu-primitif-ciktilari.md), [0049](0049-gorunum-tokenlari.md), [0070](0070-hareket-bulanikligi.md) §4, [0071](0071-shader-dugumu-abi.md), [0076](0076-duzeltme-dongusu-deneyi-ve-0051in-akibeti.md); [`a4.2-duzeltme-dongusu-raporu.md`](../a4.2-duzeltme-dongusu-raporu.md) §5

## Bağlam

Şema 1'in altın baytları sabit; şema 2'ye istekler birikti:
- Veri varlığı ve uzamsal fark kısıtları (0052; yol haritası 1.5'in tanımı).
- Obtüratör: motor belge taşıyana kadar kapalı render ediyor (0070 §4).
- Film geneli gren: bugün yalnızca `grain_gradient@2`'nin alanında; metnin üstünde gren yazılamıyor (0071).
- `transition_in`'in yol tablosundaki eksiği: A4.2'nin ham kolu e09'u bu yüzden iki tekrarda yanlış yazdı (rapor §5.10).
- Olası `camera`/grup (A3.3'ün T18 odaklaması) ve `simulate` (0052 §3).

Kısıtlar:
- Şema 1 belgeleri ve baytları değişmez; motor iki sürümü okur (spec/05 §3.5).
- Tipler Rust'ta tek kaynak.
- Bu adım `atelier-eval`, `atelier-render`, `atelier-motion` ve SDK'ya dokunmaz. `Token` ve `PropValue` o crate'lerde tam eşleşmeyle okunuyor; yeni bir türleri onları kırar.

## Değerlendirilen seçenekler

**Kapsam:**
- **Yalnızca veri ve uzay:** Yol haritasının asgarisi. Ama obtüratör ve gren için üçüncü bir şema ve ikinci bir göç gerekir.
- **Biriken isteklerin karara bağlanmışları** (seçildi): veri, uzay, obtüratör, gren. Göçün bedeli bir kez ödenir.
- **`camera` ve `simulate` de:** `camera` için somut bir istek ve tasarım yok; A3.3 önce katman grubunu deniyor. `simulate` belgeye alan getirmez; mantık modülünün bir giriş noktasıdır.

**Biçim:**
- **Yeniden düzenlemek** (ör. konumu primitif parametresinden çıkarmak): Göç her belgeyi yeniden yazar; kayıt göçü yolları çevirir.
- **Yalnızca eklemek** (seçildi): Her şema 1 belgesi aynı anlamla şema 2 belgesidir.

**Obtüratör ve grenin yeri:**
- **Görünüm token'ı** (yeni `kind`): Marka kiti onları taşıyabilir. Ama token yeniden kullanılan değerdir. Obtüratör filmin kamerasıdır, gren tohumu filmindir; ikisi de tek bir yerden başvurulurdu. `Token`'ın yeni türü sözleşme biçimini (`atelier-motion`) ve masaüstünü de değiştirir.
- **Sahne başına:** Bugün ölçülmüş bir ihtiyaç yok.
- **`film` alanları** (seçildi).

**Şema 1 belgesinde şema 2 yapısı:**
- **Eski okuyucunun kodu** (`unknown_field`, `wrong_type`): Okuyucu yapıyı tanıyor; bilmiyormuş gibi davranmak yanlış bilgi.
- **`schema_version`, yapının yolunda** (seçildi).

## Karar

1. **Şema 2 yalnızca ekler** (spec/02 §0):
   - `film.shutter` = `{angle_mdeg}`, 1–360 000.
   - `film.grain` = `{sigma_milli, seed}`: σ 1–3 800, tohum 0–2³² − 1.
   - Varlık türü `table` (0089).
   - Kısıtlar `align` ve `gap` (0088).
   - Unicode 16.0.0, kanonik kodlama, hash işlevi ve bağlam dizgesi aynı.
2. **Yokluk anlamdır:** `shutter` yoksa obtüratör kapalı (0070'in bugünkü davranışı); `grain` yoksa gren yok. Motorun varsayılan açısı ya da şiddeti yoktur.
3. **Belge yalnızca filmin seçimini taşır.** Açı, şiddet ve tohum belgede. Bulanıklığın anları ve an sayısı (0070), grenin ölçülmüş modeli (0049: piksel başına beyaz, her kare yeni, `L^0,58`, renk oranı 0,46) motorundur ve render kaydında yazılır; dither gibi (0069).
4. **İki sürüm okunur, güncel olan yazılır:**
   - `SCHEMA` = 2, `SCHEMAS` = [1, 2].
   - Kabul hattı şema 1 doğuşunu da kabul eder: şema 1'le başlamış bir günlük yeniden oynatılabilmelidir.
   - Şema 1 belgesi şema 2 yapısı taşırsa ret `schema_version`, yapının yolunda.
5. **Göç tek bayttır** (spec/05 §3.4):
   - Durum göçü `"schema":1` → `"schema":2`; başka bayt değişmez.
   - Kayıt göçü yalnızca `schema_ver`'i çevirir.
   - `migrate_schema` kaydı göçürülmez.
   - Toplamdır: göçen belge aynı çözümü verir (test).
6. **Yol tablosu** (spec/04 §3) `transition_in`'i ve şema 2'nin yollarını gösterir. A4.2'nin ham kol referansı bundan beslenir.
7. **`camera` ve `simulate` şema 2'de yok.** Koordinatör üzerinden A3.3'ten bir istek gelmedi.

**Kim okur** (bu adım okuyucuları yazmaz):

| Alan | Okuyan | Adım |
|---|---|---|
| `film.shutter` | `atelier-engine` (`exposure::frame_graph`): `Shutter::CLOSED` yerine belgenin açısı (0070'in yeniden açma koşulu) | A3.3 ya da A3.5; koordinatör atar |
| `film.grain` | Render grafiği: çıktı dönüşümünden önce film geneli gren aşaması (0071'in yeniden açma koşulu, `render-mimarisi.md` §1) | A3.3/A3.5; değeri P7 kalibre eder |
| Bütün yeni alanlar | SDK kurucuları, `schema_ver` 2 doğuşu, `explain`'in `space_conflict`'i, `labelPath`'in `position:` ve `canvas:` etiketleri; beynin `pipeline.ts`'i `schema_ver` 1 yazıyor | A4.3 (0058: SDK yüzeyine bu adımda dokunulmadı) |
| Göç | Masaüstünün açık belgesi: eski günlüğe `migrate_schema` kaydı; `edit.rs`'in boş dal yedeği artık `SCHEMA` = 2 | A7.x |

## Sonuçlar

- **Kazanç:**
  - Dört istek tek göçle kapandı.
  - Beş örneğin şema 2 baytları ve hash'leri sabit.
  - Şema 1'in altın baytları aynen.
  - Ham kolun yol tablosu eksiği kapandı.
- **Bedel:**
  - Marka kiti obtüratörü ya da greni token olarak taşıyamaz; değerlerini `film`'e bir operasyonla kopyalar.
  - Şema 1'in okuma yolu motorda kalır.
  - Okuyucular yazılana kadar alanlar yalnızca belgede yaşar. Obtüratör ve gren yazılabilir, ama render etkilenmez.
- **Yeniden açma koşulu:**
  - Bir marka kiti görünümü token olarak taşımak isterse (P7): yeni bir token türü, şema 3.
  - A3.3 film düzeyinde bir kamera ya da grup ister.
  - Bir sahne kendi obtüratörünü ister.
