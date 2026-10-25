# 0076. Düzeltme döngüsü deneyi: ilk ölçümde SDK denemeyi düşürmedi; araç düzeltilince 22'ye 23 ve doğrulukta önde; 0051 kalır, SDK birincil arayüz

- **Durum:** Kabul edildi (2026-10-25; kurucu kararı oturuma devretti: "kararları kendileri alsınlar")
- **Tarih:** 2026-10-25
- **Kaynak:** [`a4.2-duzeltme-dongusu-raporu.md`](../a4.2-duzeltme-dongusu-raporu.md) §2–§4; [0051](0051-film-yazim-sdk.md) (yeniden açma koşulu), [0062](0062-sdk-esigi-olcume-gore-duzeltildi.md) §3–§4, [0075](0075-arac-yuzeyi-ve-onbellek-duzeni.md); `services/api-brain/src/experiment/`, `services/api-brain/experiment/a4.2/`

## Bağlam

0062 §3 asıl ölçütü A4.2'ye bıraktı:
- Aynı brief ve aynı 10 düzenleme, ajan belgeyi görmeden, (a) ham operasyon ve (b) SDK betiği olarak.
- Ölçüler: kabul hattına kadar deneme, yama boyutu, şartname farkı, duvar saati; gerçek tokenizer.
- SDK deneme sayısını düşürmez ya da yama doğruluğunu bozarsa 0051 yeniden açılır ve kurucuya sorulur.

0062 §4'e göre gerçek tokenizer, tahmin kuralının oranı 1,5×'ten fazla şişirdiğini gösterirse 0051 yine yeniden açılır.

Düzenek raporun §2'sindedir:
- İki kolda aynı girdiler ve aynı sistem istemi. Kolları ayıran tek şey, depodan mekanik olarak alınmış biçim referansıdır.
- Doğruluk ve kapsam denetimleri kollar koşmadan önce commit'lendi.
- Dört tekrar koştu:
  - 1. tekrar iki önyargı taşıdı; ikisi de ham kolun lehineydi.
  - 2. tekrar önyargı bulununca durduruldu.
  - 3. ve 4. tekrar düzeltilmiş düzenekle koştu (d8591c3).

## İlk ölçüm (tekrar 3 ve 4; on düzenleme; hepsi ölçüm)

| | SDK | Ham |
|---|---|---|
| Toplam deneme (önceden yazılmış ölçü) | **44** | **38** |
| İlk denemede kabul | **12** | **7** |
| Medyan deneme | 1 | 2 |
| Kabul hattına gönderim | 29 | 29 |
| Doğru ve kapsamda | 19 / 19 ölçülebilen (biri ölçülemedi: istek o filmde zaten doğruydu) | 18 / 20 (e09 iki tekrarda da yanlış) |
| Düzenleme yaması, katkı veren, iddiasız (token) | 3 408 | 2 915 |
| Duvar saati, medyan (sn) | 22,8 ve 24,0 | 25,7 ve 25,6 |
| Düzenlemelerin maliyeti (USD) | 2,46 | 2,88 |
| Doğuş: deneme | 13 | 5 |
| Doğuş: katkı veren yama (token) | 7 955 ve 5 721 | 11 387 ve 9 362 (1,43–1,64×) |

- **Denemelerin dökümü** (sonradan yapıldı):
  - İddia gürültüsü (boş `because`, kontrol karakteri, kabulden sonra yeniden gönderim) iki kolda eşit: 15'e 14.
  - SDK'ya özgü: `revise`'ın bul/değiştir'i 6 kez ıskaladı. Model Türkçe harfleri iç içe JSON dizesinde kaçışlı yazdı (`değişen`), metin betikte bulunamadı.
  - Ham kola özgü: 3 fazla motor reddi.
- **Ham kolun yanlışı e09'dur** (geçişin bağı):
  - Ham kolun referansında (`spec/04` §3 ve örnek film) `transition_in` hiç geçmiyor.
  - Ham kol uydurduğu yolları denedi, reddedilince başka bir şey yazdı: bir kısıt ya da başka bir katmanın konumu.
- **0062 §4:** gerçek tokenizer okunur biçimde 1,79×, sıkı biçimde 1,36× ölçtü (tahmin kuralı 1,91× ve 1,53×). Tetiklenmedi.

## Okuma

- **Ölçüt tutmadı:** SDK toplam denemeyi düşürmedi; e06 çıkarılsa da 39'a 36. Doğuşta da düşürmedi.
- **SDK doğruluğu bozmadı.** Bozan ham koldu ve yapısal bir düzenlemede iki kez aynı biçimde bozdu.
- **Farkın kaynağı biçim değil, araç:** SDK'nın fazla denemesinin büyük kısmı `revise`'ın metinle adreslemesinden geliyor. Ham kolun ASCII yolları bu gürültüye açık değil.
- **Kanıt düzeyi:** iki temiz tekrar, n = 20 düzenleme. Fark bir yönelimdir, istatistiksel bir sonuç değil.

## Seçenekler (kurucuya)

1. **0051 kalır, araç düzeltilir.** SDK hem doğuşta hem düzenlemede. Gerekçe: doğruluk ve ilk denemede kabul SDK lehine; fark aracın adreslemesinde.
   - Bedel: önceden yazılmış ölçüt tutmadan karar verilir.
2. **Karma.** Doğuş SDK betiğiyle, düzenleme ham operasyonla. Gerekçe: düzenleme yaması ham kolda %14 daha kısa, toplam deneme daha az.
   - Bedel: iki yazım biçimi, iki referans, iki kaynak haritası.
   - Ham kol yapısal düzenlemede yanlış yazdı. `spec/04`'ün yol tablosu düzelmeden bu açık kalır.
   - 0051'i değiştiren yeni bir ADR gerekir.
3. **Ham operasyon, 0051 geri alınır.**
   - Bedel: doğuş 1,43–1,64× daha uzun ve bir kez çıktı tavanında kesildi. Kaynak haritası ve çelişki raporunun betik satırına bağlanması kaybolur (0051 §5, 0058 §7).
4. **Aracı düzelt, önceden yazılmış aynı ölçütle yeniden ölç.** 0051 o ölçüme kadar açık kalır.
   - Düzeltmeler:
     - `revise` metin yerine satır aralığıyla adreslenir, ya da kaçışlı biçimi de bulur.
     - İddialar ayrı bir araçla gönderilir.
     - Ham kolun referansına `spec/04`'ün eksik `transition_in` yolu girer. Bu `spec/` değişikliğidir ve bu oturumun dışındadır.
   - Bedel: iki tekrar yaklaşık 11 USD [tahmin; ölçülmüş tekrar başına 5,3–5,7 USD] ve bir oturum.
   - Risk: aynı soruyu "SDK kazanana kadar" sormak. Bu yüzden ölçüt ve on düzenleme aynı kalır, düzeltmeler koşudan önce commit'lenir; ikinci kez tutmazsa 2. ya da 3. seçenek.

**A4.2'nin önerisi: 4.** Ölçülen farkın kaynağı tanımlı ve dar (aracın adreslemesi), doğruluk SDK lehine. Ama önceden yazılmış ölçütü tutmayan bir biçimi ölçüm olmadan kabul etmek cırcıra aykırı.

## Kurucunun ara kararı

**Kurucu 4. seçeneği seçti** (2026-10-25): "ADR 0076 için 4. yolu seçiyorum: revise'ın adreslemesi düzeltilsin ve aynı ölçütle yeniden ölçülsün (yaklaşık 11 USD); 0051 o ölçüme kadar açık."

İkinci ölçüm için kurallar:
- Önceden yazılmış ölçüt ve on düzenleme aynı kalır.
- Düzenek değişiklikleri koşudan önce commit'lenir ve raporda yazılır.
- `spec/04`'ün `transition_in` eksiği bu ölçümün dışındadır. Ham kolun referansı değişmez; bu bilinen ve yazılı bir asimetridir.

Sonuç:
- Ölçüt tutarsa 0051 kalır.
- Tutmazsa 2. ya da 3. seçenek, yine kurucuya.

Bu ADR ikinci ölçümün sonucuyla kapanır.

## İkinci ölçüm (tekrar 5 ve 6; hepsi ölçüm)

Düzenek değişikliği koşudan önce commit'lendi (45170b3; rapor §3.5):
- `revise` aranan metni olduğu gibi tam bir kez bulamazsa `\uXXXX` kaçışlarını harf olarak okur.
- İki kolda da iddialar ayrı bir `claims` aracıyla gönderilir. Yazım araçları yalnızca betiği, düzeltmeyi ya da operasyonu taşır; iddia çağrıları deneme sayılmaz.

Ölçüt, on düzenleme ve ham kolun referansı aynı kaldı.

| | SDK | Ham |
|---|---|---|
| Toplam deneme (önceden yazılmış ölçü) | **22** | **23** |
| Ölçülemeyen e06 (ham 5'te istek zaten doğruydu) iki koldan çıkarılınca | 21 | 21 |
| İlk denemede kabul | 18 | 17 |
| Doğru | **20 / 20** | **18 / 20** (e05 ve e09, ham 5) |
| Kapsamda | 17 / 20 | 16 / 20 |
| İddia çağrısı (ayrı) | 21 | 36 |
| Düzenleme yaması, katkı veren (token) | 4 483 | 2 909 |
| Düzenlemelerin maliyeti (USD) | 2,22 | 2,84 |
| Doğuş: deneme | 8 | 9 |
| Doğuş: katkı veren yama (token) | 7 099 ve 7 001 | 9 333 ve 10 424 (1,31–1,49×) |
| Doğuş: çıktı tavanında kesik | 0 | 2 |
| Kollar, doğuş dahil (çağrı, USD) | 54, 5,23 | 75, 6,82 |

- `find` ıskası ve yazım denemesinde iddia reddi ikinci ölçümde 0. Kalan denemeler iki kolda da motor retleri: SDK 2, ham 2 ve bir ek operasyon.
- Kapsam dışı ama doğru düzenlemeler:
  - Metin uzayınca 11 kısıtlık döngü 100 ms açık verdi ve giriş süresi kısaltıldı (SDK 5, ham 5, ham 6, e07).
  - Filmin süresini vuruşla sabit yazmış bir doğuşta çekimi uzatmak filmi de uzattı (SDK 6, e02 ve e03).
  - Önceden yazılmış kapsam bunlara izin vermez; gevşetilmedi.
- Ham 6'nın e09'u doğru, çünkü o doğuş geçişleri yazmıştı. Asimetri, doğuşun yazdığına göre görünüyor.

**İkinci ölçümün okuması:**
- Önceden yazılmış ölçüt tam olarak tutar: SDK bir deneme az (22 < 23) ve doğruluğu bozmadı (20/20).
- Fark tek bir deneme. Ölçülemeyen adım çıkarılınca eşit, ve iki kol da en düşük olası sayıya (20) yakın.
- Bu ölçüm "SDK denemeyi belirgin biçimde düşürür" demez. "Araç düzeltilince SDK ham operasyondan geri kalmaz, doğruluğu daha iyi korur, doğuşu daha kısa ve kolu daha ucuzdur" der.
- A4.2'nin önerisi: 0051 kalır.

## Karar

Kurucu kararı oturuma devretti (2026-10-25, sabah): "yarım kalan şeyleri bitirelim … kararları kendileri alsınlar. Yarım kalanlar bitsin bitince bana söyle".

1. **0051 kalır: SDK, Claude'un filmi yazdığı birincil arayüzdür.** Doğuş da düzenleme de SDK betiğiyle yazılır.
   - Ham operasyon motorun dilidir ve öyle kalır (`spec/04`); SDK ona derlenir.
   - Gerekçe: ikinci ölçümde önceden yazılmış ölçüt tuttu (22 < 23) ve SDK doğruluğu bozmadı (20/20'ye 18/20). Doğuş 1,31–1,49× daha kısa, kol daha ucuz (5,23'e 6,82 USD), çelişki raporu betik satırına bağlı.
   - Fark tek bir deneme. Bu yüzden karar "SDK ham operasyondan geri kalmaz ve doğruluğu daha iyi korur" okumasına dayanır, "denemeyi belirgin biçimde düşürür" okumasına değil.
2. **0062'nin yeniden açma koşulu bu ölçümle kapandı.**
   - §3'ün ölçütü (deneme ve yama doğruluğu) ikinci ölçümde tuttu.
   - §4'ün koşulu (gerçek tokenizer tahmini 1,5×'ten fazla şişirirse) tetiklenmedi: 1,79× ve 1,36×, tahmin 1,91× ve 1,53×.
3. **Sıradaki karar, bu adımda yapılmadı:** ikinci ölçümün `claims` aracının ürüne alınması.
   - Ürünün araç yüzeyini (ADR 0075, kabul edildi) değiştirir ve yeni bir ADR ister. A4.3 promptunda ve raporda "sıradaki karar" olarak yazılı.
   - `revise`'ın kaçış okuması ürünün `FilmSession`'ındadır; ayrıca karar istemez.

## Sonuçlar

- Ölçüm ve kayıtlar `services/api-brain/experiment/a4.2/runs/` altında (ilk ölçüm `exp3-*`, `exp4-*`; ikinci ölçüm `exp5-*`, `exp6-*`; önyargılı ve durdurulan tekrarlar da). Düzenek yeniden koşturulabilir (`scripts/experiment.ts`, `--from`, `--after`).
- Deneyin dışında görülenler raporun §5'indedir. Örnekler: bağsız bir filmin linter'dan geçmesi (`SRK-01` belgede denetlenmiyor), `spec/04`'ün yol tablosundaki `transition_in` eksiği, strict dizelerde kontrol karakteri.
- **Yeniden açma koşulu:** aynı ölçüt (önceden yazılmış düzenlemelerde kabul hattına kadar deneme ve yama doğruluğu) bir sonraki ölçümde ham operasyon lehine dönerse 0051 yeniden açılır. Bir sonraki ölçüm, örneğin A4.3'ün kodlu yazımında ya da eleştirmen döngüsünde gelir. Ölçümler bugünkü düzenekle ve gerçek tokenizer'la yapılır.
