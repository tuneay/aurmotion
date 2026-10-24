# 0035. Filmin dili: `film.language` zorunlu alanı, şema 1'e yayından önce eklendi

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`spec/02`](../../spec/02-belge-modeli.md) §1.1, [`spec/01`](../../spec/01-kanonik-kodlama.md) §3.2, [`spec/05`](../../spec/05-hash-ve-surumleme.md) §1, §3.2; [`render-mimarisi.md`](../render-mimarisi.md) §5; [`tipografi-stratejisi.md`](../tipografi-stratejisi.md) §5.9

## Bağlam

A2.2 metni şekillendirir. Türkçe doğruluğu metnin dilini bilmeye bağlıdır:
- **Yerel biçimler (`locl` TRK):** Fontlar Türkçe için i'nin noktasını koruyan biçimi ve f+i ligatürünün kapatılmasını bu özellikle verir. Dilsiz şekillendirmede "fi" ligatürü i'nin noktasını yutar; bu bir L1 hatasıdır.
- **Büyük/küçük harf ve satır kırma:** Dile göre yapılır (render-mimarisi §5).

Belgede dil alanı yoktu.

[`spec/05`](../../spec/05-hash-ve-surumleme.md) §3.2'ye göre alan eklemek yeni bir şema sürümüdür. Ama şema 1 henüz yayımlanmadı:
- Depo dışında okunacak bir belge yok.
- Altın değerler yalnızca depodaki örneklerin.

## Değerlendirilen seçenekler

- **Şema 1'e şimdi eklemek:** Tek yer, en az kod. Altın hash'ler bir kez yenilenir; §3.2'ye yayın öncesi için bir istisna yazılır.
- **Şema 2, göç işlevleriyle:** Kurala tam uygun. Ama şema 1'in okuma yolu motorda sonsuza dek kalır, ve göçün dil değeri uydurması gerekir (`und`). Bunun karşılığında korunan tek bir dış belge yok.
- **Katman başına, `text@2`'de:** Şema değişmez. Ama her metin katmanına dil yazmak gerekir; bir filmin dili çoğu zaman tektir.

## Karar

- **`film.language`, zorunlu.** Dilbilgisi `Language`: BCP 47 dil, isteğe bağlı yazı ve bölge, her biri tek yazımıyla. Örnekler: `tr`, `en-US`, `sr-Latn`, `es-419`. Aynı dilin iki yazımı olmasın diye büyük/küçük harf sabittir (`tr-TR` doğru, `tr-tr` ret).
- **Anlamı:** Filmdeki metnin dili. Şekillendirme `locl`'u buna göre seçer; büyük/küçük harf dönüşümü ve satır kırma geldiğinde ona bağlanır.
- **Şema 1 kalır.** Beş örnek, `first-frame.json` ve test belgeleri `"language": "tr"` aldı. Altın kanonik baytlar ve durum hash'leri yenilendi (`spec/05` §1, `spec/ornekler/README.md`).
- **İstisna bir kezliktir.** `spec/05` §1 bunu kaydeder. İlk yayından sonra §3.2 istisnasız uygulanır.
- **Karışık dil** (Türkçe filmde İngilizce ürün adı) ileride katman başına geçersiz kılmayla gelir: `text@2`'nin bir parametresi.

## Sonuçlar

- **Kazanç:**
  - Türkçe şekillendirme belge yolundan doğru çıkar.
  - Dil tek yerde ve tek yazımla.
- **Bedel:**
  - Altın hash'ler bir kez değişti. Önceki değerlerle yazılmış bir dış kayıt yok.
  - Her film, metni olmasa bile bir dil taşır.
- **Yeniden açma koşulu:** Bir film birden çok dilde metin isterse, katman başına dil `text@2`'de gelir.
