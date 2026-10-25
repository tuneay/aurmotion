# 0077. Vello'nun sızıntısı: `fine`'da parçanın tamamen solundaki pikselin alanı tam 1, sağındakinin tam 0; üçüncü gölgelendirici yaması; final 4×4

- **Durum:** Kabul edildi (2026-10-25, kurucu onayı; kurucu kararı önce oturuma devretmişti: "kararları kendileri alsınlar")
- **Tarih:** 2026-10-25
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §4, §9, §12; [0039](0039-vello-kapsama-toplami-sabit-noktada.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md), [0063](0063-her-yol-birlesmis-gider.md), [0069](0069-dither-ve-super-ornekleme.md); `vendor/vello_shaders/shader/{fine,path_tiling}.wgsl`, `crates/atelier-engine/examples/leak_probe.rs`, `crates/atelier-engine/tests/frames/leak.rs`

## Bağlam

[0069](0069-dither-ve-super-ornekleme.md) final için 4×4'ü ölçtü: titreme 0,0262'den 0,0077'ye iniyor, ama föy kenar kapısını geçmiyor (en büyük 0,0053, eşik 1/255 = 0,0039). Hatanın yeri, referansta ve birleşmiş geometride kapsaması tam 0 olan pikseller; GPU oraya %0,6 mürekkep koyuyor. Aynı aileden bir hata 1 örnekte de var (föyün en büyüğü 0,00345). A3.1 kaynağı bulamadı; sabit nokta ölçeğini 2¹⁶'dan 2²⁴'e çıkarmak hiçbir biti değiştirmedi. Kurucu final için 4×4'ü seçti; cırcır gereği önce sızıntı kapanır.

Ölçüm düzeneği `cargo run --release -p atelier-engine --example leak_probe`: föyün her vektör düğümü `k × k` örnekte, kompozitörün şeritleriyle çizilip örnek örnek geri okunur ve aynı **kirişlerin** (eğrilerin değil) CPU referansıyla, örnek satırı başına 256 alt satırla karşılaştırılır; fark yalnızca rasterleştiricinindir. Apple M5 Pro, Metal, macOS 27.0.1.

## Ölçüm: sızıntının nedeni

**Yer.** Föyün `tight` düğümü (eksi aralıklı satır), 1×'te (419–427, 901–915), 16 × 16 karolar (26, 56) ve (26, 57). Tek alt yol (608 öğe) tek başına aynı 83 pikseli veriyor. Pikseller hep dört piksellik iş parçacığı grubunun 1–3. pikselleri; 0. pikselde yok.

| Örnek | Mürekkep alan örnek (kapsaması 0 olmalı) | Toplam sızan mürekkep | Yarım düzeyden fazla sapan örnek, bütün düğümler |
|---|---|---|---|
| 1× | 83 (hepsi 1/255) | 0,33 örnek² | 645 |
| 2×2 | 78 | 0,32 | 1 024 |
| 4×4 | 93 | 0,60 | 2 697 |

**En küçük yeniden üretim** (`leak.rs`'teki ilk test): sekiz köşeli bir çokgen, bir gövdenin sağ kenarı tam karo sınırında (x = 416 = 26 × 16) ve ondan sağa çıkan bir çubuk. 21 piksel 1/255 alıyor. Kenar 416,01'e kayınca 0; aynı x'te düz dikdörtgen de 0. Eğri, birleşim ya da sıfır uzunluklu kiriş yok.

**Zincir** (Vello 0.11.0 kaynağında okundu, CPU'da f32'de taklit edilerek doğrulandı):
1. `path_tiling.wgsl`, bir çizgiyi karonun üst ya da alt kenarında kırptığında x'i `[tile_x + 1e-3, tile_x + 16]`'ya kıskaçlar. Karo sınırındaki dikey kiriş böylece 11,7 satır boyunca 0,001 px eğik bir parçaya dönüşür: satır başına genişlik ~9 × 10⁻⁵ px.
2. `fine.wgsl`'in yamalı alanı ([0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md)) parçanın tamamen solundaki pikselde `a = left / w`'dir ve tam 1 olmalıdır (`left` ile `w` aynı ifade, `xr − xl`). Metal gölgelendiricileri hızlı matematikle derler (wgpu-hal `MTLCompileOptions::new()`'u değiştirmiyor; varsayılan hızlı matematik). Derleyici `w = (xmax0 − i) − (xmin0 − i)`'yi `xmax0 − xmin0`'a sadeleştirir; `left`'teki `xl = xmin0 − i` ise yuvarlanır. Yuvarlama, x'in ikili basamak değiştirdiği iş parçacıklarında (pikselin 4–8 px solu) `w`'nin %0,3–0,6'sı kadardır: `a = 1 ± 0,006`, satır başına 1/255.

**Kanıt:** sondanın CPU taklidi (`path_count`, `path_tiling`, yamalı `fill_path`; dört piksellik iş parçacıkları, f32) karo (26, 56) için:

| Taklit | GPU'nun 8 bitinden farklı piksel (256'da) |
|---|---|
| `w` yazıldığı gibi (katı IEEE) | 22 |
| `w` hızlı matematiğin sadeleştirdiği gibi | **0** |
| Aday yamayla, hızlı matematik | 0 (GPU da yamalı) |

**Hipotezler, promptun sırasıyla:**
1. **Parçalı alan yamasının kenar durumu (0060):** evet, ama yalnızca hızlı matematikle: katı IEEE'de formül tam 1 verir. Sızıntı formülde doğuyor.
2. **Sabit nokta toplamının yuvarlaması (0039):** hayır. Parça başına hata 2⁻¹⁷; taklitte tam sayı toplamları tam, karonun sargı toplamı satır başına tam 0. A3.1'in 2²⁴ denemesi de bunu göstermişti.
3. **Karo sınırında kırpma ya da backdrop:** tetikleyici bu. Backdrop doğru (taklitte 1, beklenen); `path_tiling`'in 1e-3 px kıskacı ince parçayı üretiyor.
4. **Düzleştirme ve birleşimde sıfır uzunluklu ya da çakışık kiriş:** hayır. En küçük yeniden üretim düz bir çokgen.

**Neden 4×4'te kapıyı geçmiyor:** örnek uzayında dikey kirişin karo sınırına düşmesi `x ≡ 0 (mod 16/k)` px demek: 1×'te 16'nın katı, 4×4'te 4'ün katı. Föyde karo sınırında satır geçen dikey kiriş 1×'te 2, 4×4'te 3 (`leak_probe classes`); 4×4'te sızıntının ağırlığı da iki kat.

**Aynı kusurun öbür yüzü:** karonun sınırından uzakta, karo içinde ikili olmayan bir boyda biten dik kenarlar (0,0011–0,0037 px eğim, `leak.rs`'teki ikinci test) aynı yolla 2/255'e kadar sızdırıyor, şekil başına 48 piksele kadar. Bütün karo satırını geçen parçada `t` ikili kesirdir, x'ler kaba ızgarada kalır ve `x − i` tamdır; bu yüzden genel dik kenarlar çoğunlukla temiz.

## Değerlendirilen seçenekler

- **(A) `fill_path`'te iki dal:** parça pikselin tamamen solundaysa (`xr ≤ 0`) `a = 1`, tamamen sağındaysa (`xl ≥ 1`) `a = 0`; bölme yok. Tanımın kendisi; derleyicinin aritmetiğinden bağımsız. Kalan durumda (parça pikselle kesişiyor) `x − i` tamdır (sonuç x'ten küçük büyüklükte) ya da parça yarım pikselden geniştir; hata 10⁻⁶ mertebesinde. Altı satır, [0039](0039-vello-kapsama-toplami-sabit-noktada.md) ve [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md)'ın yamalarıyla aynı fonksiyonda.
- **(B) Geometri tarafı:** arka uçta, f32'de karonun sol kenarından 1e-3 px içindeki dikey kirişleri karo satırı sınırlarında bölmek; `path_tiling` onları kırpmaz, kıskaç devreye girmez. Ölçüldü (`vello_backend.rs`'te deneme): föy 4×4'te (A) ile aynı sayılar (en büyük 0,00172), sızıntı 0. Ama karo içinde biten dik kenarlar yine 2/255 sızdırıyor (32–48 piksel): neden kalıyor, yalnızca bilinen tetikleyici atlatılıyor. Vello'nun iç sabitine (1e-3) bağlı.
- **(C) Hızlı matematiği kapatmak:** wgpu-hal'i yamamak (ikinci bir vendored crate), bütün gölgelendiricileri etkiler, ölçülmedi.
- **(D) 2×2'de kalmak:** kurucu 4×4'ü seçti; titreme 0,0262'de kalır.

## Karar

1. **(A): `fine.wgsl`'in `fill_path`'ine iki dal** (üçüncü yama; kurucu onayıyla):

   ```wgsl
   if xr <= 0.0 {
       a = 1.0;
   } else if xl >= 1.0 {
       a = 0.0;
   } else if w == 0.0 {
       …
   ```

   (B) seçilmedi: geometri tarafı kusurun yalnızca bir tetikleyicisini kapatıyor; ölçülen ikinci tetikleyici (karo içinde biten dik kenarlar) ona dokunmuyor.
2. **Final 4×4** (`atelier_render::FINAL_SUPERSAMPLE`, Mitchell–Netravali): yedi altın kare kenar kapısını geçiyor ve test bunu istiyor. render-mimarisi §9'un "seçici 4×"ü ve [0069](0069-dither-ve-super-ornekleme.md) §4'ün açık bıraktığı seçim kapanır. Render kaydı `4×4 samples per pixel` der; bir test kaydı sabite bağlar.
3. **Testler** (`tests/frames/leak.rs`): iki küçük şekil tek başına, referansa karşı: hiçbir piksel şeklin vermediği mürekkebi almaz, verdiğini kaybetmez, fark 0,75/255'i geçmez. Yamasız ikisi de kırılıyor (21 piksel 1/255; 32 piksel 2/255), yamayla geçiyor. Vello yükseltmesinde yama düşerse bu testler yakalar.
4. **Kapı eşikleri, düzleştirme toleransı ve ilk iki yama değişmedi.**
5. **Altın kareler iki adımda yenilendi** (`ATELIER_BLESS=1`): yama tek başına (2×2'de) yalnızca `text-sheet 0`'ı değiştirdi, öbür altısı bit bit aynı; 4×4 üç metin karesini değiştirdi, işaret ve çokgen bit bit aynı.
6. **Masaüstünün bit eşitliği** (A2.6'nın `presented` testi, `apps/desktop`) 4×4'te de geçiyor: 150 karelik metin filmi dahil her doku karesinin hash'ini taşıyor.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, macOS 27.0.1; `target/tmp/{edge-accuracy,hairline-flicker}.txt`, `leak_probe`, `supersample_sweep 4k`):

  | | Önce | Sonra |
  |---|---|---|
  | Föy, örnekte mürekkep alan (1× / 2×2 / 4×4) | 83 / 78 / 93 | **0 / 0 / 0** |
  | Föy, yarım düzeyden fazla sapan örnek (1× / 2×2 / 4×4) | 645 / 1 024 / 2 697 | 563 / 938 / 2 563 |
  | `text-sheet 0`, 1× en büyük | 0,00345 | 0,00292 |
  | `text-sheet 0`, 2×2 en büyük | 0,00317 | 0,00184 |
  | `text-sheet 0`, 4×4 ort. / en büyük | 0,00010 / 0,00532 ✗ | **0,00010 / 0,00172** ✓ |
  | `text-frame 0` / `30`, 4×4 en büyük | 0,00174 | 0,00174 |
  | Kılcal titreme, final (`text-frame` 0..=120) | 0,0262 (2×2) | **0,0077** (4×4; kusursuz 8 bit örnekler 0,0073) |
  | Kayan kareler, titreme | 0,0017 (2×2) | 0,0009 (4×4) |
  | İşaret, çokgen (`first-frame` 0/51/59, `polygon-frame 0`) | geçiyor | bit bit aynı |

  Kalan "yarım düzeyden fazla" sapmalar en çok 0,72 düzey: 7 680 px genişlikte f32'nin konum ulp'u (4,9 × 10⁻⁴ px); kapının çok altında.
- **Süre ve bellek** (release; aynı oturumda önce/sonra):

  | | 2×2 (önce) | 4×4 (sonra) |
  |---|---|---|
  | Föy 1080p, kare başına render | 28,1 ms | 62,9 ms |
  | Föy 4K, kare başına render | 93,4 ms | 244,4 ms |
  | Föy 1080p, tek kare işçi (süreç, şekillendirme, PNG) | 0,16 sn, RSS 287 MB | 0,18 sn, RSS 287 MB |
  | Föy 4K, tek kare işçi | 0,37 sn, RSS 973 MB | 0,51 sn, RSS 998 MB |
  | İlk film 4K ProRes, 60 kare, üç render, dokuz kapı | 21,2 sn, RSS 1,38 GB | 21,2 sn, RSS 1,33–1,41 GB; dosya bayt bayt aynı (metin ve hareket yok) |
  | Hareketli metin 4K ProRes (`text-frame` ×3), 150 kare, üç render, dokuz kapı | 65,6 sn, RSS 1,31 GB | 90,9 sn, RSS 1,31 GB; dokuz kapı geçiyor |

- **Şeritler** (karo sınırı `VELLO_TILES` = 2¹⁶): 1080p 4×4'te 7 680 örnek genişlik, şerit 2 176 satır, 2 şerit; 4K 4×4'te 15 360 örnek, şerit 1 088 satır, 8 şerit. Metal'in doku sınırı 16 384: 4K'nın ötesinde (8K 4×4 = 30 720) arka uç adıyla reddeder.
- **Kazanç:** sızıntı kapandı; final 4×4'e çıktı; titreme 0,0262'den 0,0077'ye; föyün en büyük hatası 2×2'dekinden de düşük. Kusur derleyicinin aritmetiğinden bağımsız olarak kapandı.
- **Bedel:** Vello'nun gölgelendiricisinde üç yama (aynı fonksiyonda); her yükseltme üçünü yeniden uygular. Metin karesi 4×4'te 2–2,6 kat yavaş; 4K hareketli metin filmi %39 uzun.
- **Yukarı bildirim** (linebender/vello): `path_tiling`'in 1e-3 kıskacı ve `fine`'ın alanının hızlı matematiğe duyarlılığı yukarıda da geçerli olabilir (yukarının formülü farklı; yamasız ölçülmedi). Dış hizmete veri gönderdiği için kurucu kararı.
- **Yeniden açma koşulu:**
  - Vello yükseltmesi `fill_path`'i ya da `path_tiling`'in kıskacını değiştirirse: `leak.rs` ve `leak_probe` yeniden koşar.
  - wgpu Metal'de hızlı matematiği kapatırsa: yama gereksizleşebilir, ölçülür.
  - 4K'nın ötesinde final (8K, `master`): doku sınırı için yatay bölme ayrı bir karar.
