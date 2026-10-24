# 0056. Altın kareler: yedi kare, arka uç başına hash olarak; yenileme bilinçli bir işlem

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §12; [`cekirdek-mimari.md`](../cekirdek-mimari.md) §7 ("Uygunluk testleri", "Dürüst not"); [0033](0033-ci-gpu-testleri-yazilimsal-vulkan.md), [0050](0050-kare-hashi-ve-hash-raporu.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md); `crates/atelier-engine/tests/frames/golden.rs`, `golden.txt`

## Bağlam

Altın kareler iki iş görür:
- **Gerileme bekçisi:** Motorun bu belgeler için verdiği kareler, bilinçli bir karar olmadan değişmez.
- **Ölçüm seti:** Kenar doğruluğu ve kılcal titreme bu karelerde ölçülür ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0057](0057-kalite-kapilari-ilk-set.md)).

Determinizm sözü arka uç başınadır ([0033](0033-ci-gpu-testleri-yazilimsal-vulkan.md), `cekirdek-mimari.md` §7): Metal'in ve lavapipe'ın kareleri birbirinden farklı olabilir. Üç soru: hangi kareler, nasıl saklanır, nasıl yenilenir.

## Değerlendirilen seçenekler

**Saklama:**
- **PNG:** Fark görülebilir. Ama 16 bit 1280 × 720 bir kare yüzlerce KB; arka uç başına bir set depoyu büyütür. Fark zaten testin kendisinde ölçülür: kenar raporu ve hash raporu hangi karenin değiştiğini söyler, kare `target/tmp/`'ye yeniden yazılabilir.
- **Hash:** 64 karakter. Bit bit aynılığı tam ölçer, ama farkın büyüklüğünü söylemez. Büyüklüğü kenar ölçümü söyler.

**Arka uç anahtarı:**
- **Arka uç, adaptör, sürücü ve işletim sistemi derlemesi:** Her işletim sistemi güncellemesi kayıt ister, bitler değişmese bile.
- **Arka uç ve adaptör:** Bir güncelleme bitleri değiştirirse test bunu söyler; değiştirmezse bir şey istemez. Sürücü ve derleme kayda not olarak yazılır.

**Kayıt olmayan arka uç:**
- **Geçmek ya da referansa karşı eşikle karşılaştırmak:** Atlanan test kırılmayı gizler ([0033](0033-ci-gpu-testleri-yazilimsal-vulkan.md)).
- **Başarısız olmak ve nasıl kaydedileceğini söylemek.**

## Karar

**1. Set** (yedi kare, bugünkü test belgelerinden):

| Kare | Neden |
|---|---|
| `first-frame` 0, 51, 59 | Eğri işaret; kapanışın başı, ortası, sonu |
| `polygon-frame` 0 | Aynı film, düz kenarlı yıldız (`polygon.svg`): düzleştirilecek eğri yok, kenar kapısının kontrolü |
| `text-frame` 0, 30 | İki satır Fraunces; dururken ve çeyrek piksel kaymışken |
| `text-sheet` 0 | Föy yoğunluğu, ~700 glif ([0039](0039-vello-kapsama-toplami-sabit-noktada.md)'un karesi) |

Yeni bir düğüm türü (gradyan, görüntü, maske) kendi adımında sete kendi karesini ekler.

**2. Saklama:** `crates/atelier-engine/tests/frames/golden.txt`, satır başına `arka uç | adaptör | kare | hash`. Her arka ucun önünde bir not satırı: sürücü, sürücü bilgisi ve işletim sistemi derlemesi.

**3. Test** (`golden_frames_keep_their_hashes_on_this_backend`):
- Her kareyi render eder, hash'ini kayıtla karşılaştırır.
- Bir hash değiştiyse, değişen kareleri ve yeni hash'lerini yazarak başarısız olur.
- Bu arka uç için kayıt yoksa başarısız olur ve nasıl kaydedileceğini söyler.

**4. Yenileme bilinçli bir işlemdir:**
- `ATELIER_BLESS=1 cargo test -p atelier-engine --test frames golden_frames` yalnızca bu arka ucun satırlarını yeniden yazar; başka arka uçlara dokunmaz.
- Fark commit'te görünür. Commit mesajı nedenini söyler; kenar ve titreme raporları (`target/tmp/edge-accuracy.txt`, `hairline-flicker.txt`) değişimin yönünü gösterir.
- Hiçbir eşik altın kareyi geçirmek için gevşetilmez. Bir değişiklik kenar ya da titreme ölçümünü kötüleştiriyorsa şampiyonu yenemiyordur (cırcır kuralı).

## Sonuçlar

- **Kaydedildi:** `Metal | Apple M5 Pro`, macOS 27.0.1 (26A434), sürücü bilgisi boş (Metal vermez). Yedi karenin yedisi ikinci koşuda aynı hash.
- **Kazanç:**
  - Motorun herhangi bir yerindeki istenmeyen değişiklik (renk tablosu, kompozitör, Vello yaması, metin dizgisi) bir hash olarak yakalanır.
  - Depoya PNG girmez; set 7 satır.
- **Bedel:**
  - **CI'ın ilk koşusu kırmızı olacak.** Lavapipe'ın (CI'ın Vulkan'ı) hash'leri yerelde üretilemez; ilk push'ta test kayıt olmadığını söyleyip başarısız olur. Düzeltme, CI'ın yazdığı ortamda bir kerelik kayıt: hata mesajı yolu söyler. Push kullanıcı kararıdır.
  - Hash farkın büyüklüğünü söylemez; büyüklük kenar ölçümündedir.
  - Bir macOS güncellemesi Metal'in gölgelendirici derleyicisini değiştirip bitleri değiştirirse yerel test kırmızı olur. Bu bilgi istenen şeydir: bitler değişti.
- **Yeniden açma koşulu:**
  - Arka uç sayısı büyüyüp kayıt yükü ağırlaşırsa (render çiftliğinde birden çok GPU, R2): adaptör yerine sürücü ailesi anahtarı.
  - Ev sahipleri arası uygunluk testi (`cekirdek-mimari.md` §7) gelince: farklı arka uçlar arasında algısal eşikle karşılaştırma ayrı bir karardır.
