# 0088. Uzamsal fark kısıtları: konumlar arasında `align` ve `gap`, kanvas ve güvenli alan çizgileri, eksen başına en erken çözüm; yazılı konum alt sınır, `align` yerleştirir; kutu kenarı yok

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`spec/03`](../../spec/03-kisit-dili.md) §10; [`spec/02`](../../spec/02-belge-modeli.md) §10–§11; [0018](0018-kisit-dili-fark-kisitlari.md), [0027](0027-zaman-cozucusu.md), [0052](0052-kodlu-primitif-ciktilari.md) §4, [0087](0087-sema-2-icerik-ve-goc.md); A4.2'nin doğuşları (`services/api-brain/experiment/a4.2/runs/`)

## Bağlam

0052 §4 uzamsal düzen için iki yol açtı:
- Veri primitifleri (`stack@1`, `grid@1`).
- Şema 2'de uzamsal fark kısıtları.

Sıra R2 deneyine bağlıydı: `pin` ve koda kaçış %20'yi aşarsa kısıtlar öne alınacaktı. Kurucu devri bu notu kapattı; karar A4.2'nin ölçümlerine dayanır. Ölçülen: 5 SDK doğuşu, 2 brief (deneyin brief'i dört tekrarda ve film-1).

| | Ölçüm |
|---|---|
| `pin` | 0 |
| Kodlu primitif | 0 |
| Konumlu katman | 82; hepsinde elle yazılmış (x, y) |
| Konumu anahtar kareyle süren katman | 12 (%14,6), 30 anahtar kare |
| Anahtar karelerin özelliği | 40'ın 40'ı x, y ya da scale |

R2'nin ölçütü tetiklenmedi (%0). Ama ölçüt zamanın kaçış kapısını sayıyordu. Uzayda kaçış başka yerden oluyor: her konum bir literal, ilişki hiç yazılmıyor, hareketli düzen anahtar kareye gidiyor. "Kart başlığın altında, güvenli alanda" niyeti belgede yok; kanvas değişince düzen elle yeniden yazılır. Ayrıca şema 2 veri, obtüratör ve gren için zaten açılıyor (0087); uzayı ertelemek ikinci bir göç demekti.

## Değerlendirilen seçenekler

- **Yalnızca veri primitifleri:**
  - Şema değişmez.
  - Ama düzen tek primitifin içinde kalır; iki ayrı katmanın ilişkisi (başlık ve alt başlık) yazılamaz.
  - Çelişkinin açıklaması yok.
  - Bu primitifler yine yazılabilir; kısıtlarla çatışmaz.
- **Genel doğrusal kısıtlar (Cassowary):** Oran ve ortalama yazılır. Ama kayan nokta, ε ve zayıf kısıtlar çelişkiyi gizler (0018'in gerekçeleri).
- **Konumlar arasında fark kısıtları** (seçildi): Aynı matematik, aynı rapor, aynı çözücü makinesi.

Alt seçimler:
- **Kutu kenarı mı, konum noktası mı?** Kutu (sol kenar, genişlik) metnin şekillendirilmesini ister. Çözücü fontsuz ve sunucuda çalışır (0003); bir belgenin kabulü bir varlığın baytlarına bağlanamaz. Seçilen: primitifin `x`/`y` noktası.
- **Yazılı konum ne demek?** Üç yol:
  - Eşitlik: boşluk kısıtı iki literali yalnızca denetler, itemez.
  - Yok sayılır: serbest bir konum tanımsız kalır.
  - Alt sınır (seçildi): katman yazıldığı yerdedir, kısıtlar onu sağa ya da aşağı iter. En erken çözüm tektir.
- **`align`'ın hedefi:** Yalnızca alt sınır olsaydı, `align`'da takipçinin büyük literali lideri sürüklerdi (değer ikisinin en büyüğü olurdu). Seçilen: `align` `to`'yu yerleştirir, parametresi geçersiz olur; anahtar karenin statik değeri geçersiz kılması gibi.
- **Rapor alanı:** SDK'nın `explain`'i `conflict`'i milisaniye diye okur. Seçilen: aynı dil, ayrı alan (`space_conflict`), birim adında (`excess_px`, `bound_px`).

## Karar

1. **Çapalar:** `<katman>.x`, `<katman>.y` ve on film çizgisi: `left`, `center_x`, `right`, `safe_left`, `safe_right` ve y'nin karşılıkları. Güvenli alan başlık güvenli alanı, kenar başına %5 (GRS-12). Eksenler ayrı grafiklerdir; kökleri `film.left` ve `film.top`.
2. **Birim** pikselin 1/20'si: W/2 ve W/20 kesin. Konumlar rasyonel piksel.
3. **Örtük kısıtlar:** kanvas çizgileri eşitlik; yerleştirilmemiş her konum için `konum ≥ kök + yazılı değer`.
4. **Açık kısıtlar:**
   - `align` (`to = from + delta_px`; `to` bir katman konumu, yerleşir).
   - `gap` (`to ≥ from + min_px`; negatif üst sınırdır).
   - Değerler |n| ≤ 65 536.
5. **Yapısal kurallar:** `space_axis`, `space_keyframed` (konumu ya anahtar kareler ya kısıtlar verir), `space_placement` (film çizgisi yerleşmez; her konum bir köke bağlanır), `dangling_reference`.
6. **Çözüm** zamandan sonra, x sonra y; zamana dokunmaz. Aralık ±65 536 px (`space_range`).
7. **Çelişki** `space_infeasible`: en kısa pozitif döngü (§7.3'ün işlemi). Kaynaklar `constraint:` (1), `position:` (2), `canvas:` (3). Öneriler `at_most_px` ve `at_least_px` (alan ya da `px` parametresi) ve kaldırma; kanvas yapısal.
8. **Uygulama:** `atelier-solver::space` zamanın `Graph`, `Search` ve `smallest_positive`'ini kullanır; `Solution::px("title.x")` dinlenme konumunu verir.

**Kim okur:**
- `atelier-eval` katmanın dinlenme konumunu `Solution::px`'ten okur, yoksa `x`/`y` parametresinden; hareketin `translate`'i onun üstüne eklenir (A3.3).
- Masaüstü konumları ve `space_conflict`'i gösterir (A7).
- SDK kurucuları ve beyin `align`/`gap` yazar (A4.3).

## Sonuçlar

- **Ölçüldü (test):**
  - `ornekler/07`'nin sekiz konumu; dikey kanvasta ve 1366 px'te (68,3 px) yeniden çözüm.
  - 76 px'lik çelişki raporu ve iki önerisi, ikisi de döngüyü kırıyor.
  - Rastgele yerleşimler (`tests/solver/space.rs`, proptest): çözülen her yerleşim bağımsız Bellman–Ford'la bit bit aynı, çelişen her biri tutarlı rapor veriyor ve her önerisi döngüyü kırıyor. Üreticinin anlamlı olduğu bir kez sayıldı (geçici sayaç, tohum 12345, depoda değil): 2 000 planın 824'ü geçerli, 447'si çözülüyor, 377'si rapor veriyor.
- **Kazanç:**
  - Hizalama, boşluk ve güvenli alan niyet olarak yazılır.
  - Kanvas değişince düzen kendini yeniden kurar.
  - Çelişki zamanınkiyle aynı dilde açıklanır.
- **Bedel:**
  - Metnin kutusu güvenli alana çözücüde değil, linter'da (GRS-12, A3.2) bağlanır.
  - Bir konum yalnızca itilir, geri çekilmez: taşan konum çelişki raporu verir.
  - Ortalamak için ortayı yazar hesaplar.
- **Yeniden açma koşulu:**
  - Bir primitif sözleşmesi kutusunu parametrelerinden bildirirse (A3.3'ün sözleşme sürümü): kutu çapaları.
  - Oranlı yerleşim (blok ortalama, üçte bir) A4.3'ün ölçümünde tekrar tekrar elle hesaplanırsa: fark kısıtının üstüne bir katman.
  - A4.3'ün doğuşlarında konumların çoğu hâlâ literal kalırsa: dilin değil SDK'nın sorunu; yeniden ölçülür.
