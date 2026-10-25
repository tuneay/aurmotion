# 0060. Vello kalır: eğriler CPU'da 0,001 px içinde düzleşir, `fine` gölgelendiricisinin dikey kenarı onarılır; Skia yedeği ölçülmez; işaret ve çokgen kenar kapısını, kayan metin titreme kapısını geçer

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · `fill_path`'in yaması [0077](0077-vello-sizintisi-fine-alani-solda-tam-bir.md) ile üçüncü bir dalla genişledi
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0, §4, §12; [0004](0004-vello-ve-renderer-soyutlamasi.md), [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0039](0039-vello-kapsama-toplami-sabit-noktada.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0056](0056-altin-kareler.md), [0057](0057-kalite-kapilari-ilk-set.md); `crates/atelier-render/src/{flatten,vello_backend}.rs`, `vendor/vello_shaders/shader/fine.wgsl`, `crates/atelier-engine/examples/flatten_gate.rs`, `crates/atelier-engine/tests/frames/golden.rs`

## Bağlam

[0004](0004-vello-ve-renderer-soyutlamasi.md) Vello'yu bir kapıya bağladı: altın karelerde CPU referansına karşı kenar hatası ve kılcal titreme; geçemezse Skia (Graphite). A2.4 ölçtü ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0057](0057-kalite-kapilari-ilk-set.md)): Vello düz kenarda kusursuz 8 bit kapsamayla aynı, eğrilerde en büyük doğrusal hata 0,19–0,49 (eşik 1/255 = 0,0039), kılcal titreme 0,178 (eşik 0,1). Nedeni `flatten.wgsl`'deki sabit 0,25 px düzleştirme toleransı sanılıyordu. Bu adım seçenekleri aynı düzenekle ölçer ve kararı verir.

Ölçüm düzeneği `cargo run --release -p atelier-engine --example flatten_gate`: yedi altın kare ve 4K'ya ölçeklenmiş iki kare (işaret ×3, föy ×2), her biri için kenar hatası, üç render'ın bit eşitliği, kare başına süre (ortanca, release) ve `--features vello/debug_layers` ile Vello'nun çizgi ve karo parçası sayaçları; sonra 121 karelik kılcal titreme. Apple M5 Pro, Metal, macOS 27.0.1.

## Değerlendirilen seçenekler

**(a) `flatten.wgsl`'in toleransını yamamak.** İki `let tol = 0.25;` satırı. Çizgi sayısı `1/√tol` ile büyür; Vello'nun Euler spirali düzleştirmesi en az çizgiyle verir. Bedeli: yama büyür; çizgi sayısı CPU'dan bilinmez, Vello'nun tamponları (2²¹ çizgi) sessizce taşabilir; gölgelendiricide Euler segmenti başına `n ≤ 100` kıskacı büyük yumuşak eğrilerde toleransı sessizce aşar; tolerans render kaydında görünmez.

**(b) Eğrileri CPU'da düzleştirip Vello'ya yalnızca çizgi vermek** (`VectorBackend`'in arkasında, gölgelendiriciye dokunmadan). Adım sayısı ikinci türev sınırından, `max|B''| / (8n²) ≤ tol`; yalnızca `+ − × ÷ sqrt ceil`, her platformda aynı bit. Çizgi sayısı önceden bilinir: tampon sınırı adıyla reddedilir. Bedeli: Vello'nun düzleştirmesinden biraz fazla çizgi (sınır tutucu); CPU'da düzleştirme süresi.

**(c) Skia (Graphite) yedeği.** Ölçülmedi. Yükü: C++ Skia'yı ya önceden derlenmiş ikili olarak indirmek ya da kaynaktan derlemek; ayrı bir GPU bağlamı ve wgpu'ya kopya; yeni bir bağımlılık zinciri ve lisans kaydı; ölçmek bile kurucu onayı ister. En ucuz seçenek kapıyı geçince gerekçesi kalmadı.

**(d) Kendi kapsama gölgelendiricimiz.** Erken kod; ölçülmedi.

### Düzleştirme taraması: işaret (`first-frame 0`), föy çizgileri, metin

Kenar hatası doğrusal ışıkta, ortalama / en büyük; eşik 0,5/255 ve 1/255 (0,00196 / 0,00392). Çizgiler Vello'nun sayaçlarından; kapasite 2 097 152.

| Tolerans (px) | (a) işaret | (a) föy / 4K föy çizgi | (b) işaret | (b) föy / 4K föy çizgi |
|---|---|---|---|---|
| 0,25 (Vello'nun) | 0,0552 / 0,1851 | 15 448 / 18 162 | | |
| 0,05 | 0,0131 / 0,0462 | 24 835 / 30 732 | 0,0117 / 0,0357 | 26 735 / 32 810 |
| 0,01 | 0,0027 / 0,0088 | 47 419 / 60 473 | 0,0025 / 0,0083 | 49 983 / 63 593 |
| 0,004 | 0,0014 / 0,0042 | 71 286 / 92 076 | 0,0012 / **0,0036** ✓ | 74 531 / 96 281 |
| 0,002 | 0,0010 / 0,0025 ✓ | 98 568 / 127 192 | 0,0010 / 0,0025 ✓ | 102 314 / 132 928 |
| 0,001 | 0,0009 / 0,0021 ✓ | 136 328 / 176 809 | **0,0009 / 0,0020** ✓ | 141 307 / 184 698 |
| Kusursuz 8 bit kapsama | 0,0009 / 0,0017 | | | |

- İşaret 0,002 px'ten itibaren iki yolda da geçer; 0,001 px'te hata kusursuz 8 bit kapsamanın hatasına iner (ortalama aynı, en büyük 0,0020'ye karşı 0,0017). Polygon ve `first-frame 51/59` her toleransta geçer.
- İki yol aynı toleransta aynı hatayı verir; (b) %4–8 fazla çizgi kullanır. Süre fark etmiyor: işaret 4,6–6,7 ms, föy 14–16 ms, 4K föy 46–53 ms, 4K işaret 41–49 ms; CPU düzleştirmesi ölçülebilir süre eklemiyor.
- Metnin en büyük hatası toleranstan bağımsız 0,318'de, titreme 0,175'te kaldı. Düzleştirme metnin sorunu değildi; iki ayrı kusur çıktı.

### Bulgu 1: `fine.wgsl` dikey kenarda hassasiyet kaybediyor

`fill_path` bir parçanın pikseldeki alanını `(b + ½(d² − c²) − xmin) / (xmax − xmin)` ile hesaplıyor, `xmin`'i 10⁻⁶ geri çekerek (sıfıra bölme olmasın diye). Dikey parçada bu, f32 kareler farkının 10⁻⁶'ya bölünmesidir: kapsama alt piksel konumuna göre 3,6/255'e kadar yanılıyor. Sonda: aynı yönde sarılmış iki ayrık kare 4 saniyede 1 px kayıyor. Kare 25'te sağ kenar sütunu boyunca kapsama 0,014 fazla; titreme 0,0202, kusursuz 8 bit kapsamanınki 0,0034.

**Yama:** `a`, parçanın bu pikseldeki x aralığında "parçanın sağındaki kapsama"nın ortalamasıdır (pikselin solunda 1, içinde `1 − x`, sağında 0); parçalı yazılınca aralığın parçaları tam farklardır, sıfır aralık kendi dalıdır. Sonuç: kayan karelerde her karede en büyük hata 0,00173 (kusursuz 8 bit kapsamanınki), titreme 0,0034 = 0,0034. Metinde kılcal titreme 0,178 → **0,077** (eşik 0,1; kusursuz 8 bit kapsama 0,084); kapıdaki piksel sayısı `text-frame 0`'da 816 → 181.

### Bulgu 2: örtüşen alt yollar çift sayılıyor

Kalan 181 pikselin hepsi referanstan koyu. Vello alt yolların işaretli alanını piksel başına toplayıp kırpar; aynı yönde sarılmış iki kontur bir pikseli birlikte kısmen örtüyorsa örtüşme iki kez sayılır, kusursuz birleşim bir kez. Sonda: örtüşen iki kare, örtüşmenin iki köşe pikselinde 0,2202 koyu = pikselin çeyreği × kontrast 0,881; ayrık karelerde sıfır. Fraunces'in konturları örtüşür (değişken fontlarda olağan). Metin kareleri kenar kapısını yalnızca burada geçemiyor: `text-frame 0` 181, `text-frame 30` 178, `text-sheet 0` 661 piksel (kenar piksellerinin %1,2–1,4'ü); en büyük 0,318–0,414. Çözümü [0061](0061-ortusen-konturlar-cpu-da-birlesir.md) önerir.

## Karar

1. **Vello kalır.** Skia yedeği ölçülmez; [0004](0004-vello-ve-renderer-soyutlamasi.md)'ün kapısı işaret, çokgen ve kayan metin için kapanmıştır. Kapsamanın 8 bitliği yeterlidir ([0031](0031-render-grafigi-ve-dogrusal-kompozitor.md)'in yeniden açma koşulu tutmadı). `VectorBackend` soyutlaması kalır.
2. **Eğriler CPU'da düzleşir, Vello yalnızca çizgi görür** (seçenek b; `atelier_render::flatten`, `FLATTEN_TOLERANCE = 0,001 px`). Tolerans sınırdan: `t` px içindeki bir kiriş pikselin kapsamasını en çok `√2·t` oynatır (pikselin köşegeni boyunca `t` genişliğinde bant); 0,001 px'te bu bir kapsama düzeyinin 0,36'sı, 8 bit kapsamanın kendi yarım düzeyiyle birlikte her kontrastta bir düzeyin altında. Ölçüm de bunu gösterdi. (a) yerine (b): aynı hata ve sayı; çizgi sayısı CPU'da bilinir ve tampon sınırı adıyla reddedilir (`VELLO_CAPACITY`, bir test Vello'nunkiyle karşılaştırır); `n ≤ 100` kıskacı yok; tolerans render kaydında (`vello 0.11.0, curves flattened on the CPU within 0.001 px`); yamalı gölgelendirici büyümez. Düzleştirme `hypot` ve `powf` kullanmaz: kirişler her platformda aynı bit ([`CLAUDE.md`](../../CLAUDE.md) §5).
3. **`fine.wgsl`'in alan formülü yamalanır** (Bulgu 1). [0039](0039-vello-kapsama-toplami-sabit-noktada.md)'un yaması aynı fonksiyonda ikinci bir değişiklikle genişler; yükseltme kuralı aynı: Vello yükseltmesi ikisini de yeniden uygular, `axis_aligned_edges_hold_at_every_subpixel_offset` düşerse yakalar.
4. **Kapı eşikleri değişmez** ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0057](0057-kalite-kapilari-ilk-set.md)). Testler cırcırdır: işaretin üç karesi ve çokgen kenar kapısını, kayan metin titreme kapısını geçer ve bunu artık test de ister. Metin karelerinin kenar kapısı [0061](0061-ortusen-konturlar-cpu-da-birlesir.md) ile kapanır; o güne kadar ölçümü yazılır, sayı düşünce test sıkılaşır.
5. **Altın kareler yenilendi** (`ATELIER_BLESS=1`): yedi hash de değişti, çünkü eğrilerin kirişleri ve her parçanın alan aritmetiği değişti; çokgenin hatası aynı kaldı (0,00174), yuvarlaması bir yerde bir düzey kaydı. Kenar ve titreme raporları önce ve sonra bu kaydın tablolarındadır.
6. **Yukarıya bildirim** (linebender/vello): iki yama da adaydır, özellikle dikey kenar düzeltmesi Vello'nun kendi hatasıdır. Dış bir hizmete veri gönderdiği için kurucu kararıdır; bu kayıt karar vermez.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, macOS 27.0.1 (26A434), 2026-10-24; `target/tmp/{edge-accuracy,hairline-flicker,sliding-squares,encoded-edges}.txt`):

  | Altın kare | Önce ort. / en büyük | Sonra ort. / en büyük | Kapıdaki piksel | Kapı |
  |---|---|---|---|---|
  | `first-frame 0` | 0,0552 / 0,1851 | 0,0009 / 0,0020 | 0 | **geçiyor** |
  | `first-frame 51` | 0,0058 / 0,0193 | 0,0001 / 0,0002 | 0 | **geçiyor** |
  | `first-frame 59` | 0,0002 / 0,0007 | 0,0000 / 0,0000 | 0 | geçiyor |
  | `polygon-frame 0` | 0,0010 / 0,0017 | 0,0010 / 0,0017 | 0 | geçiyor |
  | `text-frame 0` | 0,0345 / 0,3631 | 0,0018 / 0,3183 | 181 | geçmiyor (0061) |
  | `text-frame 30` | 0,0346 / 0,4672 | 0,0018 / 0,3981 | 178 | geçmiyor (0061) |
  | `text-sheet 0` | 0,0402 / 0,4855 | 0,0019 / 0,3678 | 661 | geçmiyor (0061) |
  | Kılcal titreme, `text-frame` | 0,1783 | **0,0774** | | **geçiyor** |
  | Kayan ayrık kareler, 121 kare | en büyük 0,0125; titreme 0,0202 | en büyük 0,0017; titreme 0,0034 | 0 | geçiyor |

- **Determinizm:** Her ölçümde üç render bit bit aynı; föy beş render'da aynı (test). Hash'ler değişti, kural değişmedi.
- **Tampon sınırı:** 0,001 px'te föy 141 307 çizgi / 144 573 karo parçası, 4K föy 184 698 / 190 870: kapasitenin %7 ve %9'u. 4K'da yaklaşık on kat yoğun bir metin karesi sınıra gelir; o gün arka uç adıyla reddeder, düğümü bölmek ayrı bir karardır.
- **M1 ölçümü:** `first-frame.json` 4K'ya ölçeklenmiş (her `…px` değeri ×3: 3840 × 2160, işaret 720 px; `flatten_gate`'in `4k` seçeneği aynı türetmeyi yapar), `atelier-render-worker <belge> film <çıktı>.mov sparkle.svg`: 60 kare ProRes 422 HQ, üç render (determinizm kapısı) ve bütün kapılarla **20,7 sn**, en yüksek RSS 1,36 GB, 8,2 MB; dokuz kapının dokuzu geçiyor; kare 0–42 aynı hash (işaret durur), 43–59 ayrı (kapanış). Önceki arka uçla 22,0 sn ve 1,33 GB. Yedi altın karenin ikisi 4K'da da ölçüldü: işaret 0,0008 / 0,0022 geçiyor, föy örtüşme piksellerinde geçmiyor. **M1'in tanımı (4K ProRes, deterministik, hash raporu) karşılanıyor**; eksik olan tanımın değil kalitenin işi: metnin örtüşen konturları ([0061](0061-ortusen-konturlar-cpu-da-birlesir.md)).
- **CRF nöbeti açıldı** ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md)): rasterleştiricinin kenar hatası 7,26'dan 0,61 luma koduna indi. H.264 CRF 10'un hatası 0,58: nöbet kıl payı tutuyor, CRF 10 kalır. ProRes 422 HQ'nunki 1,73: artık kenarların büyük hatası kodlayıcı. ProRes'in CRF'si yok; teslim formatı kararı (422 HQ kalır mı, 4444 mü) kurucunundur; test ProRes satırını ölçer ve yazar, H.264'ü ister. Örtüşmeler düzelince rasterleştiricinin hatası daha da düşer ve H.264 nöbeti de açılır: CRF yeniden ölçümü [0061](0061-ortusen-konturlar-cpu-da-birlesir.md)'in adımına yazıldı.
- **Kazanç:** Vello'nun eğri hatası ve dikey kenar hatası kapandı; titreme kapısı geçiliyor; render kaydı düzleştirme toleransını taşıyor; tampon taşması sessiz değil; iki sonda (kayan kareler, örtüşen kareler) kalıcı test.
- **Bedel:** Vello'nun gölgelendiricisinde iki yamamız var; her Vello yükseltmesi ikisini yeniden uygular. Düzleştirme CPU'da: 4K föyde ölçülebilir süre eklemedi, ama çizgi sayısı Vello'nunkinden %4–8 fazla. `atelier-engine`'e ölçüm için `vello` dev bağımlılığı (zaten workspace'te). Altın hash'ler bir kez daha yenilendi; lavapipe'ınki hâlâ ilk push'ta kaydedilecek ([0056](0056-altin-kareler.md)).
- **Yeniden açma koşulu:**
  - [0061](0061-ortusen-konturlar-cpu-da-birlesir.md) örtüşmeyi kapatınca metin kareleri kenar kapısını geçmeli; geçmezse kalan hata yeniden ölçülür.
  - Bir karede çizgi ya da karo parçası sayısı `VELLO_CAPACITY`'ye yaklaşırsa: düğümü bölmek ya da `vello_encoding`'in tampon boyutlarını da yamamak.
  - Vello yukarıda belirlenimci toplamı ya da parçalı alanı benimserse yama kalkar.
  - A3.1'in süper örneklemesi gelince tolerans örnekleme çözünürlüğünde yeniden okunur (örneklenmiş pikselde `√2·t` aynı kalmalı).
