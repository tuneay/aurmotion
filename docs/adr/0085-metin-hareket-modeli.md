# 0085. Metin hareket modeli: `reveal` T70'in yaz ve süzül'ü (ölçülmüş ritim, hareket süresine sıkıştırılır, okuma penceresi tam metinle açılır); T05 vurgunun oturması `text@2`'de; T69 momentum takası tuvalin yüksekliğine göre; T17 ve T01 kenar maskesi; `word_swap@1` en hızlı karede keser

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §8.1 ("Metin hareketi: ölçülmüş iki aile", "Süreksizliği hıza gizle"); [`mimari.md`](../mimari.md) §3.2 (`@ease.glide`, `@ease.exit`); [`spec/03`](../../spec/03-kisit-dili.md) §4 (okuma penceresi); [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §3 (`content_change`), [0036](0036-metin-sekillendirme-ve-text-1.md) §4, [0084](0084-kanallar-ve-render-dugumleri.md); `references/launch-film/0007-openai-introducing-gpt5/motion-measurements.json`, `references/product-explainer/0001-elevenlabs-agents-architect/motion-measurements.json`; `crates/atelier-eval/src/{text,links}.rs`, `crates/atelier-render/src/graph.rs` (`SetText`)

## Bağlam

`text@1`'in yuvaları A2.2'de sözleşmeye yazıldı ama anlamları A3.3'e bırakıldı ([0036](0036-metin-sekillendirme-ve-text-1.md) §4): `reveal`, `bridge_from`, `accelerate_out`, `collapse_edges`. Sözleşmenin `reveal` cümlesi Apple'ın WWDC24 ailesini (opaklık, bulanıklık, alt uzantıdan yükselme) anlatıyordu; `cekirdek-mimari.md` §8.1 iki ölçülmüş aile sayar ve birini seçmez. A3.3'ün promptu `reveal`'dan T05, T09 ve T70'i ister; T70 0007'de kare kare ölçüldü (19 animasyon), Apple'ınki ölçülmedi. Bu adımda 0001'in T05, T09, T13, T17 ve T01'i de kare kare ölçüldü (`references/product-explainer/0001-elevenlabs-agents-architect/motion-measurements.json`); taslağın iki varsayımını düzeltti: T17'nin kenarı glif glif sıçrar, T01'in metni kaynaktan kayar (aşağıda, 6).

Kısıtlar:
- Yayımlanmış dosya değişmez, ama `text@1`'in yuvaları hiç çizilmedi (`unsupported_channel`): anlam bir kez, burada konur ([0086](0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md)).
- SDK'nın yüzeyi değişmez ([0058](0058-film-yazim-sdk-bicimi.md)): `text@1`'e yeni parametre giremez.
- Okuma penceresi `enter.end`'de açılır (`spec/03` §4): metin o anda tam olmalı.
- Yerleşim `atelier-text`'te, fontun baytlarının olduğu yerde (`render`); değerlendirici metni dizmez.

## Değerlendirilen seçenekler

**`reveal`'ın ailesi.**
- **Apple'ınki (sözleşmenin eski cümlesi):** glif başına opaklık, σ = glif yüksekliği/16 bulanıklık, alt uzantıdan yükselme; eleman başına 0,4 sn, eşit kademe. Ölçülmedi; T09'un uyardığı eşit aralık.
- **T70, yaz ve süzül** (seçildi): 0007'de ölçülmüş; glifler tek karede tam, akıcılığı satırın kesintisiz süzülmesi taşır. Apple'ınki markanın seçeceği ikinci aile olarak sonraki bir sürümdedir.

**Yazım ritminin hareketle ilişkisi.**
- **Ritim sabit, yazım `enter.end`'i aşar** (0007'de son iki glif süzülmeden sonra gelir): okuma penceresi yarım metinle açılır; R10'un kenarı yalan söyler.
- **Ritim hareketin süresine sıkıştırılır, hiç uzatılmaz** (seçildi): son glif en geç hareketin sonunda gelir; ritmin oranları (333 : 67 : 133) korunur.

**İlk blok.** T70 "ilk 1–3 kelime". 0007'de blok bir önceki takastan gelir ve satırın %59–67'sidir (M03 11/17, M07 22/33, M16 19/32). Kural: ilk satırın baştaki kelimeleri, en az bir, en çok üç, karakterlerin üçte ikisini aşmadan. Tek kelimelik metin bütünüyle bloktur: yazım ve süzülme yok, ilk karede belirir.

**T05'in yeri.** Vurgu rengi bir parametre ister; `text@1`'e eklemek SDK yüzeyini değiştirir. **`text@2`** (seçildi): `reveal` sembolüne `accent` parametresi ve `ink: color` kanalı; vurgu mürekkebe eşitse `text@1`'in `reveal`'ının aynısı. SDK bugün `text@1` yazar; `text@2`'yi A4.3 bağlar.

**T69'un mesafesi.** 0007'nin mesafeleri 4K pikselde; tuvale taşımanın iki yolu: yazının boyuna göre (fontun cap oranı bilinmeden tahmin olur) ya da **tuvalin yüksekliğine göre** (seçildi; ölçüm doğrudan, varsayım yok).

**T15'in aralığı ve T70'in süzülmesi** yerleşim ister: değerlendirici sahneye niyeti (`Glide`, `Parting`) yazar, renderer dizilmiş satırdan mesafeyi çıkarır.

## Karar

1. **`reveal` (T70, T09):**
   - Doğal takvim (0007, `summary.defaults.chunk_then_type`): blok 0'da; ilk yazılan glif 333 ms sonra; kelime içinde 67 ms, boşluktan sonraki ilk glif 133 ms (medyanlar). Boşluk zaman almaz, satır sonu boşluk sayılır.
   - Takvim `k = min(1, D / L)` ile sıkıştırılır (D hareketin süresi, L son glifin doğal anı); son glif en geç hareketin sonunda.
   - Glifler tek karede tam (0007: `glyph_reveal: step`); opaklık kanalı glif başına.
   - Süzülme ilk yazılan glifle başlar (0007: `glide_start_vs_first_glyph` 0) ve hareketin eğrisiyle sonunda biter; bloğun tek başına dizildiği yerden tam satırdaki yerine, yalnız yatay, tek tween. Mesafe renderer'da: `(blok tek başına başlangıç) − (satırdaki başlangıç)`, hizaya göre.
   - T09: eşit kademe yok. Bir listenin satırları arasındaki gecikme belgenin (beynin kısıtları, A4.x'te `staggerByContent` tarifi) işidir. 0001'in listesi okuma hızını desteklemiyor: kelimeler kelime kelime, medyan 83 ms arayla (kelime boyuyla korelasyon r = −0,04 / −0,16), eklenen satırlar önceki satırın boyundan bağımsız 5 / 10 / 10 kare arayla, satırlar eşzamanlı. `references/techniques.md`'nin T09 satırı ("okuma hızına göre") bu emsalde tutmuyor.
2. **`text@2`'nin `reveal`'ı (T05):** her glif `accent` renginde gelir ve kendi geliş anından `SETTLE_MS` = 25 kare (60 fps'te, 417 ms) içinde mürekkebe oturur: hareket kütüphanesinin `exp_in`'i, τ 140 ms, doğrusal ışıkta karışım. 0001 (kare 503–587): glif soluk gelir, açıklığı üstel ease-in'le, τ 118–179 ms (medyan ~140) düşer, +23–28 karede mürekkebin ΔE76 5'i içinde; oturma imleci kovalayan bir cephedir, her glifin kendi anından oturması bunu verir. Aynı karışımdaki komşu glifler tek koşu.
3. **`accelerate_out` ve `swap_out` (T69):** hareketin eğrisiyle (belgede `ease.exit`, üstel, τ 125 ms) okuma yönünün tersine, tuvalin yüksekliğinin %0,83'ü (0007'nin beş çıkışının medyanı 17,98 px / 2160); ölçek 1 → 0,99 (M08: 0,9891). Kesme son, en hızlı karede.
4. **`swap_in` (T69):** yüksekliğin %2,13'ü uzaktan (sekiz girişin medyanı 46 px / 2160) aynı yönden oturur; ölçek 0,963 → 1 (M08: 0,9624).
5. **`word_swap@1` (T13, T71):** 0001'de takaslar her 40 karede (0,667 sn), zemin kelimeyle **aynı karede** keser (0 geçiş karesi); bizde de. Kelime `k + 1`, `swap_out`'un `k`. tekrarının en hızlı karesinde gelir (`exp_in`'de sonu; başka eğride `p(f) − p(f−1)`'in en büyük olduğu ilk film karesi); tekrarlar çapalardan `every` kadar kaydırılıp kareye çapa gibi nicelenir. Ekrandaki kelimenin girişi ve çıkışı çakışırsa kanalları toplanır. `bg_sync` zemini kelimenin paletini aynı karede alır (`grain_gradient@1` ya da `@2`).
6. **`collapse_edges` (T17)** ve **`bridge_from` (T01'in maskesi):** katmanın kendi mürekkep sınırından kesilen kenar maskesi (`Mask::Edges`). Tam açık maske yazılmaz. Şeklin morfu P9'un.
   - Kapanışta iki kenar `into` katmanının çapasına doğru hareketin eğrisiyle kapanır ve **glif sınırlarına oturur**: kenar glif glif sıçrar (0001 kare 103–120: birer karelik sıçramalar, kısalan 2–4 karelik duruşlar). Kalan glifler yerinde ve boyunda kalır (0001: metin maskelenir, kıpırdamaz, ölçeklenmez).
   - Açılışta maske `source`'un çapasından açılır ve **metin oradan kendi yerine kayar**, ikisi de hareketin eğrisiyle (öteleme `(kaynak − yer)(1 − p)`; 0001'in T01'i: metin merkeze 79 px, 595 ms). Ölçeklenmez.
7. **`mark@1`'in `push`'u (T15):** cümle `split_after_word`'den ikiye ayrılır, iki yan işaretin genişliği ve özgün boşluk kadar bir aralığa, işaretin merkezinde, itişin ilerlemesiyle gider.

## Sonuçlar

- **Ölçüldü:** teknik başına emsal ile motorun karşılaştırması [`a3.3-primitifler-raporu.md`](../a3.3-primitifler-raporu.md) §3'te; şeritler `target/tmp/a3.3/*.png`. T70'in süzülen satırının kılcal titremesi 0,0054 (eşik 0,1; kusursuz 8 bit kapsama 0,0055); yazım, momentum, köprü, takas ve kenar maskesinin kareleri kenar kapısını geçiyor (en büyük 0,00174); takvim ve sıkıştırma `text`'in birim testlerinde, anlamlar `tests/eval/primitives.rs`'te.
- **Kazanç:** her sayının kaynağı ölçüm; okuma penceresi tam metinle açılır; beynin `film-1`'i çiziliyor; T05 SDK yüzeyini bozmadan geldi.
- **Bedel:**
  - Uzun bir metin kısa bir harekette hızlı yazılır (0007'nin "yanıt akışı", M19, gibi): beyin uzun metne uzun hareket yazmalı; linter'ın sınırı A3.2'nin.
  - Apple'ın ailesi ve T70'in vurgulu kelime öncesi 600 ms duraklaması yok: biri ikinci aile, öbürü vurgulanan kelimeyi bildiren bir parametre ister (`text@3` ya da kodlu primitif).
  - Çok satırlı bir metnin dikey yeniden ortalaması (0007 M05, `ease.layout`) yok: satırlar son yerlerinde yazılır.
  - T69'un mesafesi yazının boyundan bağımsız; küçük yazıda göreli olarak büyük.
  - **İki emsal iki ölçü veriyor.** 0001'in T13 girişi 1080'de 7–14 px ve ölçeksiz (üstel ease-out, τ 41–112 ms), 0007'ninki (T69) yüksekliğin %2,13'ü ve 0,963 → 1; `word_swap@1` 0007'ninkini kullanıyor. 0001'in yazımı (T05) 28,6 karakter/sn ve boşlukta duraklamasız, liste (T09) kelime kelime 83 ms; `reveal` 0007'nin ritmini (67/133 ms) kullanıyor. İkinci ritim ailesi bir sürüm ya da parametre ister; hangisi hangi türde doğru, A3.4'ün kör karşılaştırması ölçer.
  - T05'in yolu 0001'de üç renkli (soluk → doygun gül → siyah); bizde iki token arasında doğrusal ışık. Ara renk bir üçüncü token ister.
- **Yeniden açma koşulu:** M2'nin kör karşılaştırması (A3.4) bir sayıyı yanlış bulursa; bir marka Apple ailesini seçerse; 0007 dışı bir emsal T69'u başka bir ölçekte ölçerse.
