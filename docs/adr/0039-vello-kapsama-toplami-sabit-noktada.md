# 0039. Vello'nun kapsama toplamı sabit noktada: `vello_shaders` 0.11.0 yamalı olarak depoda

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · yama [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md) ile aynı fonksiyonda ikinci, [0077](0077-vello-sizintisi-fine-alani-solda-tam-bir.md) ile üçüncü bir değişiklikle genişledi
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0 (kural 7), §12; [0004](0004-vello-ve-renderer-soyutlamasi.md), [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0032](0032-png-cikti-ve-render-kaydi.md); `vendor/vello_shaders`, `crates/atelier-engine/tests/frames/text.rs`

## Bağlam

render-mimarisi §0'ın 7. kuralı: aynı belge, aynı arka uçta her zaman aynı bitleri üretir.

A2.1 bunu basit bir karede ölçtü: bir işaret ve bir renk, üç render bit bit aynı. A2.2'nin test föyleri daha yoğun kareler: 1920 × 1080, yaklaşık 700 glif. Bunlarda kural tutmadı:
- Aynı föy iki koşuda 1–7 pikselde farklı çıktı. 16 föyün 12'si etkilendi.
- Fark, 8 bitlik kapsamada tek bir düzey.
- Föy boyutunda yalnızca Fraunces'li bir kare, her denemede 9–27 kanal değerinde ayrıştı.

**Neden** (Vello 0.11.0 kaynağında doğrulandı):
- `path_count.wgsl`, bir karodaki kenar parçalarının yerini `atomicAdd` ile ayırır. Sıra, iş parçacıklarının sayaca varış sırasıdır ve koşudan koşuya değişir.
- `fine.wgsl`'deki `fill_path`, karonun parçalarının alan katkısını bu sırayla f32'de toplar. Kayan nokta toplamı birleşmeli değildir, yani sonuç sıraya bağlıdır.
- Toplam 8 bitlik bir düzey sınırına yakınsa yuvarlama bir düzey kayar.

## Değerlendirilen seçenekler

- **A2.4 ve A2.5'e devretmek:** Kural 7 o zamana kadar yoğun karelerde açık kalırdı. Cerrahi düzenlemenin kanıtı (hash eşitliği) buna dayanır.
- **Final için kendi CPU rasterleştiricimiz:** Doğru ama büyük bir iş, ve A2.4'ün CPU referansıyla örtüşür.
- **Vello'yu yamamak:** Her parçanın katkısını 1/65 536'ya yuvarlayıp i32'de toplamak. Tamsayı toplamı birleşmelidir: aynı parçalar her sırada aynı biti verir. Yaklaşık on satırlık bir gölgelendirici değişikliği.

## Karar

- **`vello_shaders` 0.11.0 `vendor/vello_shaders`'ta.** Yayımlanmış crate'in kaynağı, lisans dosyalarıyla birlikte (Apache-2.0 OR MIT). Kök `Cargo.toml`'da `[patch.crates-io]` ile bağlanır.
- **Workspace dışında:** `exclude = ["vendor/*"]`. Bizim lint, biçim ve test kurallarımız ona uygulanmaz.
- **Tek değişiklik `shader/fine.wgsl`'deki `fill_path`'tedir; yalnızca alan kenar yumuşatmasında.** Kullandığımız tek mod `AaConfig::Area`.
  - Karonun arka zemini `backdrop × 65 536` ile başlar.
  - Her parçanın alan katkısı ve kenar katkısı `round(v × 65 536)` ile i32'ye eklenir.
  - Sonunda `alan = toplam / 65 536`. Sıfır olmayan ve tek-çift kuralları aynen uygulanır.
- **Hata:** Parça başına en çok 2⁻¹⁷. Kapsama 8 bittir (2⁻⁸).
  - Yamasız çıktıyla fark: Fraunces föyünde 209 piksel, her biri en çok bir düzey.
  - Gama ölçümünde toplam mürekkep 31 936,914'ten 31 936,918 px²'ye değişti.
- **Test:** `a_full_sheet_of_text_is_bit_identical_across_five_renders`, föy yoğunluğunda bir kareyi beş bağımsız render'da karşılaştırır. Yamasız her koşuda kırılıyordu; yamayla geçer.
- **Yükseltme kuralı:** Vello yükseltmesi `vendor/vello_shaders`'ı yeni sürümle değiştirir ve yamayı yeniden uygular. Test, yamanın düşmesini yakalar.
- **Yukarıya bildirim** (linebender/vello) ayrı bir iştir. Dış bir hizmete veri gönderdiği için kullanıcı kararıdır.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, 2026-10-24):
  - 16 föy üç koşuda: 32 karşılaştırmanın 32'si bit bit aynı.
  - Föy karesi beş bağımsız render'da bit bit aynı.
  - A2.1 ve A2.2'nin bütün testleri yeşil.
- **Kazanç:**
  - Kural 7 yoğun karelerde de tutuyor. Hash raporu ve cerrahi düzenleme sözü yeniden dayanaklı.
  - Değişiklik küçük ve tek bir fonksiyonda; bir test onu koruyor.
- **Bedel:**
  - Vello'nun bir parçasının bakımı bizde: her yükseltmede yama yeniden uygulanır.
  - Depoya 544 KB üçüncü taraf kaynak girdi.
  - Lavapipe'ta (CI) ölçüm ilk push'ta görülecek. Atomik sıra orada da değişir; yama orada da aynı biti vermeli.
- **Yeniden açma koşulu:**
  - A2.5'in kapı kararı Vello'yu bırakır ya da Vello yukarıda belirlenimci toplamı benimser. O zaman yama kalkar.
  - Başka bir aşamada (`coarse`, `path_tiling`) sıraya bağlı bir sonuç ölçülür.
