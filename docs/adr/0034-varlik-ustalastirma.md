# 0034. Varlık ustalaştırma: yüklenen her şey en iyi, canlandırılabilir haline getirilir; kaynağına sadık kalır

- **Durum:** Kabul edildi (2026-10-24, kullanıcı yönlendirmesi)
- **Tarih:** 2026-10-24
- **Kaynak:** [`mimari.md`](../mimari.md) §3.9, [`cozumler.md`](../cozumler.md) Y6, [`FELSEFE.md`](../../FELSEFE.md) (`GRS-10`, `GRS-16`, `TYP-10`); [0029](0029-kodlu-primitifler-birinci-sinif.md)

## Bağlam

Kullanıcılar elindekini yükler: arayüzün ekran görüntüsü (PNG, JPG, PDF), Figma bağlantısı, raster bir logo, ekran kaydı, ürün fotoğrafı, marka rehberi, veri tablosu. Bunlar çoğu zaman bizim istediğimiz biçimde değildir. Düşük çözünürlüklü, tek parça, düzenlenemez ve canlandırılamaz olurlar.

Ham görüntüyü sahneye koymak, emsallerin hiçbirinin yapmadığı bir şeydir; hepsinde arayüz yeniden çizilmiş. Kullanıcının yönlendirmesi: Claude yükleneni arkada bileşene dönüştürürse çok daha kaliteli bir sonuç çıkar.

Belgelerde bunun tohumu vardı ("UI yeniden inşa hattı", `cozumler.md` Y6), ama yalnızca arayüz için, kapsamı dar ve hiçbir adım tarafından üstlenilmemişti.

## Değerlendirilen seçenekler

- **Ham varlık, olduğu gibi:** Basit. Ama bulanık, tek parça, canlandırılamaz; kalite tavanı yüklenen dosyanın kendisidir.
- **Serbestçe yeniden çizmek:** Güzel görünebilir. Ama uydurma arayüz riski taşır (`GRS-10`), ürünün gerçeğinden kopar.
- **Ustalaştırma, sadakat kapısıyla:** Varlık en iyi haline getirilir ve kaynağıyla karşılaştırılarak kanıtlanır.

## Karar

**Yüklenen hiçbir varlık sahneye ham girmez. Önce ustalaştırma hattından geçer.**

- **Ne olur:**
  - Arayüz görüntüsü katmanlı bir bileşene dönüşür: düzen, gerçek metin, vektör ikonlar, ayrı görseller.
  - Logo vektöre ve motif parçalarına ayrışır.
  - Ekran kaydı bir durum dizisine dönüşür: ekranlar, etkileşimler, imleç yolu.
  - Fotoğraf konusu ayrılmış, derinliği bilinen bir katman olur.
  - Marka rehberi token'lara, veri tablosu veriye bağlı bir grafiğe dönüşür.

  Ayrıntı: `mimari.md` §3.9.
- **Sadakat kapısı:** Ustalaştırılan varlık, durağan halinde kaynağıyla algısal olarak karşılaştırılır.
  - Metin birebir aynıdır; renkler marka eşiği içindedir.
  - Düzen ve görsel fark eşiğin altında kalmalıdır.
  - Kapıyı geçemeyen varlık ham haliyle kullanılır ve kullanıcıya söylenir.
  - Eksik bir ekran, durum ya da veri uydurulmaz; kullanıcıdan istenir.
  - Kaynakta olmayan bir durum (ör. yükleniyor hali) türetilecekse kullanıcı onayı ister ve öyle işaretlenir.
- **Kanıt kullanıcıya gösterilir:** Ustalaştırılan ve özgün varlık yan yana görünür.
- **Köken:** Ham dosya içerik adresli saklanır. Ustalaştırılan varlık kaynağına, kullanılan modele ve sürüme bağlıdır (`veri-mimarisi.md` §5.1).
- **Bir kez ustalaştır, her yerde kullan:** Sonuç markanın kütüphanesine girer ve sonraki filmlerde hazırdır. Ürün değişince yeniden ustalaştırılır.
- **Determinizm:** Yapay zekâ ustalaştırmada çalışır, render'da çalışmaz. Render, sürümlü ve hash'li sonucu deterministik kullanır.
- **Kod:** Gerektiğinde Claude, bileşenin kendine özgü davranışı için kodlu primitif yazar ([0029](0029-kodlu-primitifler-birinci-sinif.md)).
- **Lisans:** Tanınan font, ikon ve görseller lisans kaydına girer. Kaydı olmayan font render'a giremez (`TYP-10`).
- **Belgedeki biçim:** Ustalaştırılan bileşenin niyet belgesindeki biçimi (alt ağaç mı, bileşen varlığı mı), ilgili adımda şartname değişikliği ve ADR ile kararlaşır.
- **Yol haritası:** P10, v1 kapsamı. Öbür türler sonraki sürümlerde.

## Sonuçlar

- **Kazanç:**
  - Kalite tavanı yüklenen dosya değil, ürünün kendisi olur.
  - Her eleman ayrı canlandırılabilir; 4K'da keskindir.
  - Gerçek arayüz sözü kanıtlanır.
- **Bedel:**
  - Ustalaştırma yapay zekâ ve hesap ister; kredi tahmini gösterilmelidir.
  - Sadakat kapısının eşikleri kalibre edilmelidir.
  - Bileşenin belgedeki biçimi bir şartname değişikliğidir.
- **Yeniden açma koşulu:** Sadakat kapısı gerçek ürün ekranlarında sık başarısız olursa kapsam daraltılır ya da kapı yöntemi yeniden değerlendirilir.
