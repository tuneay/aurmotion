# 0096. Şema 3: filmin kamerası `film.camera` (`x`, `y`, `zoom` anahtar kareleri; kesme, değeri değiştiren `from`'suz anahtar; varış ve kesme aynı anda) ve katmanın derinliği `depth_milli` (iğne delikli paralaks); kamera değerlendiricinin son adımı, shader zemini dahil bütün katmanlara; kesme bulanmaz; telemetri ekran uzayında, kameranın hareketi bir kez sayılır; `atelier.motion@2` üç ölçülmüş eğri; göç tek bayt

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`spec/02`](../../spec/02-belge-modeli.md) §0, §1.1 (Camera), §1.4, §7, §11; [`spec/03`](../../spec/03-kisit-dili.md) §7.6; [`spec/04`](../../spec/04-operasyonlar.md) §3; [`spec/05`](../../spec/05-hash-ve-surumleme.md) §1, §3.4, §3.6; [0087](0087-sema-2-icerik-ve-goc.md) (§Karar 1 ve 7'yi değiştirir), [0070](0070-hareket-bulanikligi.md), [0071](0071-shader-dugumu-abi.md), [0081](0081-hareket-telemetrisi-ve-analizor.md), [0083](0083-l1-linter-paketi-ve-gorunum-metrikleri.md), [0084](0084-kanallar-ve-render-dugumleri.md), [0086](0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md) §12, [0095](0095-sema-2nin-motor-okuyuculari.md), [0097](0097-focus-1-kameranin-kisayolu.md); `crates/atelier-eval/src/camera.rs`, `crates/atelier-doc/src/{model,validate,accept,path}.rs`, `crates/atelier-solver/src/solve.rs`, `crates/atelier-render/src/graph.rs`, `crates/atelier-code/src/shader.rs`, `crates/atelier-perception/src/{sample,analyze,rules}.rs`; [`a3.3c-film-kamerasi-raporu.md`](../a3.3c-film-kamerasi-raporu.md)

## Bağlam

ADR 0087 kamerayı şema 2'nin dışında bıraktı (§Karar 7) ve yeniden açma koşulunu yazdı: "A3.3 film düzeyinde bir kamera ister". A3.3 istedi (0086 §12). 0001'in T18'i ölçüldü: Approve'a itiş bir zoom değil; hızlanan bir pan, 1072. karede kesme, yavaşlayan bir pan; tıklamadan sonra 0,724×'e uzaklaşma ve 1146'da yine kesme. `focus@1` bunları yazamıyor: itişi her zaman bir noktanın çevresinde büyür ve noktayı ortaya getirir; pan, kesme ve uzaklaşma yok. Shader zeminleri itişte büyümüyor, sahneler arası kamera yolu yok.

Kısıtlar:
- Kamerasız belgeler bit bit aynı kalır: altın setin 23 satırı.
- Şema 1 ve 2 baytları sabit; göç A1.5'in düzeneğiyle (0087 §5).
- Aradaki anın sahnesi kesrin yazılışına bağlı (0095): anların kesri değişmez, yeni zaman okuması `Clock`'tan geçer.
- `Op`'a kol eklenmez: masaüstü onu üç kolla eşleştiriyor (0084).
- SDK'nın yüzeyi değişmez (0058); `apps/` ve `services/` bu adımın değil.

## Değerlendirilen seçenekler

**Yer.**
- **Sahne düzeyinde kamera:** sahneler arası kamera yolu yazılamaz; sahne sınırı zaten bir kesme.
- **Yeni düğüm türü:** ağaç, operasyonlar ve masaüstünün düğüm listesi değişir.
- **Film düzeyinde** (seçildi): sahnenin çerçevelemesi, sahnenin çapalarına binen anahtarlarla yazılır (`s2.start`). Kesme sahne içinde de sahne sınırında da aynı biçimdedir.

**Model.**
- **Çerçeve dikdörtgeni** (`x`, `y`, `w`, `h`): en-boy oranı tuvalinkine bağlı, bir serbestlik fazla.
- **Odak noktası çevresinde itiş** (`focus@1`'in modeli): 0001'in yakınlaşmasız pan'ını yazamaz.
- **Bakış noktası ve yakınlık** (seçildi): `x`, `y` karenin ortasındaki tasarım noktası, `zoom` binde bir. Dikdörtgenle aynı serbestlik; neyin ortada olduğunu adıyla söyler.

**Zaman.**
- **Hareket niyeti** (`motions`): kameranın sözleşmesi ve yuvası yok; yay ve süre kuralları sahneye değil katmana göre yazılmış.
- **Elle sabitlenmiş anahtar kareler** (seçildi): `spec/02` §6'nın anlamı aynen. Çapaya biner, çapa kayınca kayar; vuruşa yapıştırma çapanın kendisindedir; çözücü denetler. Yay yasak, eğri bir token'dır (HRK-10).

**Kesme.**
- **Ayrı bir `cuts` listesi:** çerçeveleme iki yerden yazılır.
- **Anahtarda `cut: true` bayrağı:** §6'nın zaten yazdığını ikinci kez söyler.
- **Değeri değiştiren `from`'suz anahtar** (seçildi): §6 "`from` yoksa değer sıçrar" der. Kamera hareket hâlindeyken kesilirse iki anahtar aynı ana düşer: önceki yolun `from`'lu varışı ve `from`'suz kesme. 0001'in pan'ı kesmede bitmez (1071'de 78,7 px, yolun sonu kesme anında 85,4 px), kamera kesmede durmaz (`mimari.md` §3.2).
- **Her `from`'suz anahtar kesme mi:** hayır. Aynı değeri tutan `from`'suz anahtar bir bekleme işaretidir. Ölçüldü: T18'in uzaklaşması 1128'den başlar; onu başlatan bekleme anahtarı kesme sayılsaydı obtüratör ve telemetri orada olmayan bir kesme görürdü.

**Yakınlığın anlamı.**
- **Odak uzaklığı:** her düzlem aynı büyür, yakınlaşmada paralaks yok.
- **Dolly** (seçildi): kamera dinlenmedeki uzaklığının `1 / zoom`'una gelir. Dinlenirken her düzlem tasarlandığı gibi görünür; uzak düzlem daha az büyür ve daha az kayar.
- **Yakın düzlem** (`d < 0`): kamera düzlemi geçebilirdi (tekillik). Öne alınan katman tasarım düzleminde, gerisi arkada yazılır.

**Derinliğin yeri.**
- **Kameranın haritası** (`düğüm → derinlik`): düğüm silinince sarkan başvuru.
- **Grup alanı:** grup şema 1'den beri görselsiz.
- **Katman alanı `depth_milli`** (seçildi): katmanın dünyadaki yeri, `x` ve `y` gibi.

**Alan derinliği.**
- **Kameranın merceği bu adımda:** derinlikle σ arasında ölçülmüş bir ilişki yok; tek ölçüm 0006'nın arka planı (1080'de σ 3,5–4,5, dünya uzayında).
- **P7'ye** (seçildi): promptun kendisi "P7'nin fiziksel kamerası 2.5D optiktir (lens, alan derinliği)" der. Bugünkü derinlik bulanıklığı `focus@1`'in `depth`'idir ([0097](0097-focus-1-kameranin-kisayolu.md)).

**Shader zemini.**
- **Yerinde bırakmak** (`focus@1`): zemin hiç büyümez; adımın tanımı zemini ister.
- **Kareyi yeniden örneklemek:** kenar yumuşar, gren bulanır.
- **Motorun girişi pikselin merkezini katmanın düzlemine çevirir** (seçildi): modül ABI 1'in imzasıyla aynı kalır (0071). Kamera yokken çevirme `(p − 0) / 1`: bitler aynı (altın kareler).
- **`grain_gradient`'in greni:** modül greni kendi düzleminin pikseline çeker. Kamera düzlemi büyütünce gren hücreleri büyür; düzlemin sol ya da üst kenarının ötesi gösterilince WGSL'in `u32` dönüşümü sıfırda doyar ve gren satır satır aynı olur. Yeniden örneklemeden de ABI 2'den de kaçınmak için **kameralı filmde `grain_gradient@1` ve `@2`'nin `grain`'i > 0 adıyla reddedilir** (`unsupported_channel`, `props/grain`); film geneli gren (`film.grain`, 0095) çıktı pikseli başınadır.

**Telemetrinin uzayı.**
- **Dünya:** güvenli alan, kontrast, okunurluk ve flaş ekrandadır; HRK kuralları göze bakar.
- **Ekran** (seçildi), kameranın hareketi **bir kez** sayılarak. Kamera her elemanı birlikte kaydırır: göz bunu karenin hareketi olarak görür, N bağımsız nesne olarak değil. HRK-01 (aynı karede bağımsız girişler), HRK-04 (kademe), HRK-06 (sabit hız) ve ölçülen şartname kameranın penceresindeki hareketi elemanınki saymaz. HRK-16 (çakma) ve HRK-14 (hız sıçraması) ekranı okur: 200 px'lik `ease.glide` pan'ı ilk karesinde çakar (ölçüldü). Kesmeden hiçbir fark okunmaz.

**Eğriler.**
- **Belgenin token'ı** (`source: document`): her film eğriyi yeniden yazar.
- **`atelier.motion@2`** (seçildi): `@1`'in her token'ı aynı değerle, üstüne kameranın üç ölçülmüş eğrisi.

## Karar

1. **Şema 3 yalnızca ekler** (0087 §1'in kuralı 3'te de geçerli; §7'nin "`camera` şema 2'de yok"u bu karara bırakılır):
   - `film.camera` = `{keyframes}`; `CameraKeyframe` = `{property: x | y | zoom, at, value, from?, curve?}`; `x`, `y` `px` (±65 536), `zoom` `milli` (1–1 000 000).
   - `layer.depth_milli`, 0–1 000 000.
   - Yokluk anlamdır: kamera yoksa kare tuvaldir; anahtarı olmayan özellik dinlenir (`x` = W/2, `y` = H/2, `zoom` 1000). Dinlenen kamera kareye dokunmaz.
2. **Görüntü** (`camera::View`): `d = depth_milli / 1000` için düzlemin `q` noktası karede `C + s · (q − A)`'dadır; `s = z (1 + d) / (1 + d z)`, `A = C + (L − C) / (1 + d)`, `C` tuvalin ortası, `L` = (`x`, `y`). `d = 0`'da `C + z (q − L)`.
3. **Değerlendirici:** kamera, bağlardan, katmanlardan ve ayar katmanlarından sonra son adımdır. Her katmanın yerleşimini, bulanıklığını (dünyada: σ · s), maskesini, bir işaretin kelimeleri ayırmasını (`Parting`) ve kırpmaların maskelerini taşır. Tek renkli dolgu (`Content::Fill`) her yerleşimde karenin tamamıdır, yalnızca maskesi taşınır. `Scene`, `Layers`, `Layer`, `Transform` alan kazanmaz.
4. **Kesme:** değeri değiştiren `from`'suz anahtar. Aynı ana yalnızca varış (`from`'lu) ve kesme (`from`'suz) düşebilir; o anda varış önce, kesme sonra gelir; sonraki anahtarın `from`'u kesmedir. Çözücü denetler: filmin aralığı (`keyframe_outside_span`), çarpışma, sıra.
5. **Obtüratör:** kamera katmanların yerini değiştirir; hareket saptaması ve anlar (0070) kendiliğinden gelir. Bir karenin obtüratörü kesmeden geçerse kamera kesmeye kıstırılır: kesme karesinin kesmeden önceki anları kesmeden sonraki çerçevelemeyi görür (`Clock::film_frame`). Katmanların kendi hareketi kıstırılmaz: dünyada süreklidir.
6. **Render:** `Op::Shader::place` = `[x, y, scale]`, katmanın yerleşimi. Motorun girişi `p`'yi `(p − [x, y]) / scale` yapar; anahtar alanı yalnızca kamera yerleştirdiğinde okur (`SHADER_AT_REST`). Döndürülmüş shader adıyla reddedilir. Yeni `Op` kolu yok.
7. **Gren:** kameralı filmde `grain_gradient`'in greni > 0 reddedilir; gren `film.grain`'dendir.
8. **Telemetri** ekran uzayındadır: `evaluate_layers` kamerayı uygular. Her elemanın pencerelerine kameranın parçaları eklenir (`Source::Camera`); kameranın penceresindeki hareket `Motion::camera` ile işaretlenir ve kameranın eğrisiyle yeniden oynatılarak sınıflanır. `Telemetry::cuts` ve `Sample::cut`: kesmeye adımda değişim, hız, sıçrama ve tepe okunmaz; kesmenin bitirdiği pencere kesmeden önceki karede biter.
9. **`atelier.motion@2`** (`spec/02` §7, `mimari.md` §3.2): `ease.into_cut` bezier (998, −21, 838, 808), 384–416 ms; `ease.from_cut` bezier (61, 22, 0, 915), 564–597 ms; `ease.pull_out` `exp_in` τ 49, 256–289 ms. Aralıklar ölçülen süre ± bir kaynak karesi (60 fps); tek bir ölçüm var.
10. **Göç** (`spec/05` §3.4): 2 → 3 tek bayt, kayıt göçü `schema_ver` 2 → 3; şema 1 belgesi iki kayıtla 1 → 2 → 3. `SCHEMA` = 3, `SCHEMAS` = [1, 2, 3]. Kapı: şema 1 ya da 2 belgesinde kamera ya da derinlik, yolunda `schema_version`.
11. **Kim okur, bu adım yazmaz:** SDK kurucuları ve beynin `pipeline.ts`'i (bugün `schema_ver` 1 yazıyor) A4.3'ün (0058); masaüstünün proje paketi manifestosu `SCHEMA`'yı eşitlikle karşılaştırıyor, şema 2 ile yazılmış paket açılmaz (A7: açarken `migrate_schema`).

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal; [rapor](../a3.3c-film-kamerasi-raporu.md)):
  - 0001'in T18'i motorla (`camera-film.json`): kesmeye pan 1048–1072, kare kare RMSE 0,18 px (en kötü 0,54, 1071'de 78,2 / ölçülen 78,7); kesmeden çıkan pan RMSE 0,34 px (en kötü 0,90), toplam 203,6 px (ölçülen 203,4); uzaklaşma RMSE 0,0124 (en kötü 0,040: kaynağın hareketi ızgaranın yarım karesinde biter), sonu 0,724; düğme uzaklaşmada 2 px'ten az kayar; kesmeler 1072 ve 1146.
  - Altın setin eski 23 satırı bit bit aynı; üç kamera karesi eklendi, kenar kapısını geçiyor (en büyük 0,00170, eşik 0,00392).
  - Shader zemini 100 px pan'da bit bit 100 px öteye kayar. Obtüratör kesmeyi geçmez: kesme karesinin anları 20 px'lik komşulukta kalır (kesmeden önceki çerçeveleme 300 px öteydi).
  - Şema 1 ve 2'nin örnekleri göçle açılır, baytlarında yalnızca sürüm değişir.
- **Kazanç:**
  - Çekim dili belgede: pan, itiş, kesme, uzaklaşma, sahneler arası yol.
  - Kamera bütün katmanlarda tek bir dönüşüm. Paralaks ölçüsüz bir sabit değil, iğne delikli kameranın geometrisi.
  - Kesme bir anahtar kare; obtüratör ve telemetri onu tanır.
- **Bedel:**
  - Shader zemini obtüratör anı almaz (0071): kamerayla kayan zemin bulanmaz.
  - Kameralı filmde zeminin kendi greni yazılamaz; gren `film.grain`'den gelir.
  - Kamera dönmez; yakın düzlem yok; mercek ve alan derinliği P7'nin.
  - `x`, `y` ve `zoom` ayrı eğrilerle: aynı anda pan ve yakınlaşmada odak noktasının yolu düz değildir ([0097](0097-focus-1-kameranin-kisayolu.md) ölçtü).
  - Masaüstünün şema 2 paketleri, A7 göçü yazana kadar açılmaz.
- **Yeniden açma koşulu:**
  - Bir emsal kamera dönmesi ya da yakın düzlemden geçiş (dalış) ölçerse.
  - P7 merceği getirince: alan derinliği kameraya mı, katmana mı.
  - Bir shader modülü çıktı pikselini isterse: ABI 2.
  - Bir sahne kendi kamerasını isterse.
