# 0097. `focus@1` emekli olmaz, kameranın kısayolu olur: itişi filmin kamerasının görüşüyle (`camera::View`) hesaplanır, kapsamı ebeveynindeki önceki katmanlar, derinlik bulanıklığı P7'ye kadar onun; itişin sonu filmin kamerasıyla bit bit aynı, ortası değil (yol farkı ölçüldü); 0001'in T18'i filmin kamerasıyla yazılır

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [0086](0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md) §1, §10, §12 ve yeniden açma koşulu; [0096](0096-sema-3-film-kamerasi.md); `crates/atelier-eval/src/{adjust,camera}.rs`, `crates/atelier-motion/primitives/focus@1.json`; `crates/atelier-eval/tests/eval/camera.rs`, `crates/atelier-engine/tests/frames/camera.rs` (`a_focus_push_against_the_film_camera`, `target/tmp/camera-focus.txt`); [`a3.3c-film-kamerasi-raporu.md`](../a3.3c-film-kamerasi-raporu.md) §5

## Bağlam

ADR 0086 `focus@1`'i kameraya kadar yeten bir ayar katmanı olarak yazdı: itişi ebeveynindeki önceki katmanları bir nokta çevresinde büyütür ve noktayı karenin ortasına taşır, `depth` = `blur` ile onları arka plan bulanıklığı token'ının σ'sına yumuşatır, shader zeminlerini atlar; `handles` = `frame` ile bir tasarım aracı seçimi çizer. Yeniden açma koşulu: "şema 2 kamera taşıdığında (`focus@1` onun üstüne kurulur ya da emekli olur)". Sözleşme dosyası dondu; `not_when`'i "A schema 2 film camera replaces it when it comes" der. Promptun sorusu: aynı T18 karesi iki yolla aynı mı?

## Ölçüm

A3.3'ün T18 sahnesi (`primitives-film.json`, s8): `focus@1` bağlamı 516–537 karelerinde `ease.glide` ile (640, 300) çevresinde 1,3×'e iter, bağlamı yumuşatır; keskin satır odağın üstündedir. Aynı itiş filmin kamerasıyla: odak katmanı yalnızca tutamaçlarıyla kalır, kamera `y` 360 → 300 ve `zoom` 1000 → 1300'ü aynı karelerde aynı eğriyle yazar, sonraki sahneyle dinlenmeye döner.

| Kare | Bağlamın yerleşimi | Odak noktasının farkı | Farklı piksel (921 600'de) |
|---|---|---|---|
| 525 (A3.3'ün altın karesi, itişin ortası) | `focus@1`: (640, 351,685) ×1,2584; kamera: (640, 349,537) ×1,2584 | 2,149 px | 70 011 |
| 537 (itişin sonu) | ikisi de (640, 360) ×1,3, bit bit | 0 | 48 418 |

- **İtişin sonu aynı matematik:** `focus@1` noktayı `F + (C − F) · a`'ya, katmanı `s = 1 + (to − 1) a` ölçeğine taşır; kamera `F`'ye `s` yakınlıkla bakınca `C + s (q − F)` verir. `a` = 1'de ikisi bit bit aynı (değerlendiricinin testi: pan, ölçek, üç kare).
- **İtişin ortası farklı yol:** `focus@1` odak noktasını ekranda düz bir çizgiyle ortaya götürür; kameranın `x`, `y`, `zoom`'u ayrı eğrilerdir, nokta ekranda `C + z (F − L)` yolunu izler. Fark `|F − C| · a (1 − a) (to − 1)`; 525'te 2,149 px ölçüldü, formülün değeri aynı (`a` = 0,8614, `to` = 1,3, `|F − C|` = 60). En büyüğü `a` = ½'de `|F − C| (to − 1) / 4` = 4,5 px.
- **Kalan pikseller kapsam farkıdır:** filmin kamerası bütün katmanları taşır, odağın üstündeki keskin satırı da; derinlik bulanıklığı kamerada yoktur (P7'nin merceği, 0096). `focus@1` ikisini de yapar.
- **0001'in T18'i `focus@1`'le yazılamaz:** yakınlaşmasız pan, kesme, kesmeden geçen çerçeveleme ve 0,724×'e uzaklaşma (`release` 1×'e döner) yok. Filmin kamerasıyla yazıldı (0096).
- **Tutamaçlar dünyadadır:** odak katmanının çizimi tuvalin pikselinde; filmin kamerası 0,675×'e çekilince 12 px'lik kareler 8,1 px olur (0001: 12 → 8 px).

## Değerlendirilen seçenekler

- **Emekli** (`superseded_by`): 0086'nın kuralı `superseded_by`'ı aynı primitifin daha büyük sürümüne ayırır; filmin kamerası bir primitif değil. Daha önemlisi, kamera `focus@1`'in iki işini bilerek yapmaz: kapsamlı itiş (keskin öğe üstte kalır) ve derinlik bulanıklığı. Emekli edilirse T18'in odaklaması P7'ye kadar yazılamaz.
- **`focus@2`, filmin kamerasına yazan bir katman:** kamerayı iki yerden yazılan bir şey yapar (anahtar kareler ve katmanlar); ölçülmüş bir ihtiyaç yok.
- **Kısayol** (seçildi): `focus@1` kalır, itişi kameranın görüşüyle (`View`) hesaplanır. Tek bir görüş matematiği var; altın karesi bit bit aynı.

## Karar

1. **`focus@1` emekli değil;** sözleşmesi değişmez. İtişi `camera::View { from: F, to: F + (C − F) a, scale: 1 + (to − 1) a }`'dir: filmin kamerasının görüşü, ebeveynindeki önceki katmanlarla sınırlı. Altın karesi `focus 525` bit bit aynı.
2. **Görüş katmanın her şeyini taşır:** yerleşim, ölçek ve bulanıklık (dünyada) gibi maske ve kelimelerin ayrılması (`Parting`) da itişle taşınır. Önce taşınmıyordu: itilen maskeli bir katmanın maskesi yerinde kalırdı. Hiçbir altın kare bunu kullanmıyordu; değişen kare yok.
3. **İki araç, iki iş:** filmin çerçevelemesi (pan, itiş, kesme, uzaklaşma, sahneler arası yol) filmin kamerasıdır. `focus@1` bir çekimin içinde "şuraya bak"tır: kapsamlı itiş, keskin öğe üstte, derinlik bulanıklığı, seçim tutamaçları. Filmin kamerası altında itiş dünyadadır, kamera onun dışındadır.
4. **Tutamaçlar için `focus@1` itişsiz kullanılır:** filmin kamerası altında dünyadadırlar ve kamerayla ölçeklenir.
5. **Kütüphane kartı** (A4.3) kameranın dilini filmin kamerasıyla, odağı `focus@1`'le yazar; sözleşmenin `not_when` cümlesi kartta bu kararla okunur (dosya donmuş, değişmez).

## Sonuçlar

- **Kazanç:** `focus@1` ile yazılmış belgeler aynı kareyi verir; tek görüş matematiği; T18'in odaklaması derinlik bulanıklığıyla yazılmaya devam eder.
- **Bedel:** kameranın iki yolu var; beyin hangisini seçeceğini karttan öğrenmeli. `focus@1`'in `not_when` cümlesi artık kararı tam söylemiyor.
- **Yeniden açma koşulu:** P7'nin merceği alan derinliğini getirince `focus@1`'in `depth`'i kameranın merceğine taşınabilir mi; bir kör karşılaştırma (A3.4) kamerayla yazılmış odaklamayı `focus@1`'inkinden üstün bulursa emeklilik.
