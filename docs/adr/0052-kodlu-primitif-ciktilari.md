# 0052. Kodlu primitifin çıktı türleri: `content` kanalının üstüne veri varlığı, deterministik benzetim ve uzamsal düzen; film başına kod projeyle taşınır

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı). §2'nin biçimi [0089](0089-tablo-varligi-ve-bicimi.md)'da; §4'ün sırası [0088](0088-uzamsal-fark-kisitlari.md)'de A4.2'nin ölçümüyle kapandı: uzamsal fark kısıtları şema 2'de (2026-10-25)
- **Tarih:** 2026-10-24
- **Kaynak:** [`oneriler/2026-10-mimari-sicrama.md`](../oneriler/2026-10-mimari-sicrama.md) §1.4, §4 Ö2; [`mimari.md`](../mimari.md) §3.3; ADR [0018](0018-kisit-dili-fark-kisitlari.md), [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §4, [0029](0029-kodlu-primitifler-birinci-sinif.md), [0031](0031-render-grafigi-ve-dogrusal-kompozitor.md), [0034](0034-varlik-ustalastirma.md), [0051](0051-film-yazim-sdk.md); [0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md) (mantık modülü API'si: `content` kanalında vektör çizim); `spec/02` §10, `spec/05` §3

## Bağlam

Taban eşitliği şart: Claude Motion'ın serbest kodla yapabildiği her şey bizim yapımızda da yapılabilmeli. P5 (0046) mantık modülünün özellik değeri ve `content` kanalında vektör yol döndürmesini kararlaştırdı; keyfi vektör geometri (grafik, çizim, akış şeması) böylece yazılabilir. Dört boşluk kalıyor:
- veriye bağlı grafik (veri varlığı türü yok),
- kareler arası durum taşıyan prosedürel animasyon (parçacık, zincir),
- uzamsal düzen (hizalama, ızgara; şema 1 dışında),
- film başına yazılan kodun nerede yaşayacağı: 0046 sözleşmeleri derlemeye gömülü tutuyor ve bunu yeniden açma koşulu olarak yazıyor.

Claude Motion'ın üç resmi kullanımından ikisi (rapor → explainer, yönetim kurulu grafiği) veri sınıfında.

## Değerlendirilen seçenekler

- **Boşlukları shader'a bırakmak:** Piksel çizen WGSL her şeyi çizebilir; ama geometri analitik olmaz, linter sayıyı geri okuyamaz (`GRS-16`), kapsama Vello'dan geçmez (0031, 0037).
- **Her grafik türü için bir veri primitifi:** Güvenli; ama kütüphaneyle sınırlı, ev slop'u riski (Y13); Claude'un kod gücü kullanılmaz.
- **Kodlu primitifin çıktılarını 0046'nın üstüne genişletmek:** Tek sözleşme korunur; Claude kod yazar; geometri analitik kalır. Seçilen.

## Karar

1. **Geometri çıkışı `content` kanalıdır (0046).** Yeni kanal açılmaz. Mantık modülü `{ink, paths}` döndürür; render grafiğinin vektör düğümü kapsama olarak çizer, renk kompozitörde ve her zaman token'dan (0031, 0037, 0046). Birden çok mürekkep isteyen primitif 0046'nın yeniden açma koşuludur; bu ADR onu değiştirmez.
2. **Veri varlığı.** `assets/<id>` içinde tablo (CSV ya da JSON), içerik hash'li; şema 2. Primitif parametresi `{"data": {"asset": "<id>"}}`; mantık modülünün girdisine çözülmüş tablo olarak gelir. Veriden geometri üreten primitifte linter sayıyı geometriden geri okuyup kaynakla karşılaştırır: `GRS-16` mekanik olur.
3. **Deterministik benzetim.** Durum taşıyan mantık için `simulate` girişi: kare 0'dan n'e yeniden oynatma; sonuç belge alt ağacı hash'iyle önbellekte. Kare-saflık korunur: n. kare yalnızca (belge, n) fonksiyonudur, hesap yolu farklıdır. 0045'in kum havuzu ve yakıt bütçesi geçerlidir; bütçe ölçümle büyür (0045'in koşulu).
4. **Uzamsal düzen.** v1'de veri primitifi (`stack@1`, `grid@1`: hizalama, boşluk, güvenli alan `GRS-12`, çarpışma); şema 2'de uzamsal fark kısıtları (0018'in uzaya uzantısı). Hangisinin önce geleceği R2 deneyine bağlıdır (öneri belgesi §6): 10 gerçek brief'te `pin` ve koda kaçış %20'yi aşarsa şema 2 kısıtları öne alınır.
5. **Film başına kod derlemeye gömülü değildir.** Yayımlanmış kütüphane primitifleri gömülü kalır (0028). Claude'un bir film ya da marka için yazdığı kodlu primitifin sözleşmesi, kaynağı ve derlenmiş JS'i (`compiled`, 0046) projeyle ya da marka paketiyle taşınır (`mimari.md` §3.2); kayıt `atelier-motion`'ın gömülü kaydını proje kütüphanesiyle birleştirir. Hash'ler köken kaydına girer (`veri-mimarisi.md` §5.1). Terfi eden kod gömülü kütüphaneye yeni sürüm olarak girer (0029).
6. **Tek sözleşme korunur.** Beş madde de `spec/02` §10'un altı yükümlülüğüne uyar; çözücü, linter ve kalite kapıları veri ve kod primitifini ayırt etmez (0029).

## Sonuçlar

- **Kazanç:**
  - Grafik, düzen ve prosedürel brief sınıfı rekabete açılır.
  - Veri doğruluğu yapısal olur; kategorinin en çok şikâyet edilen hatası (yanlış grafik oranı) imkânsızlaşır.
  - 0046'nın açık sorusu kapanır: film başına kod projeyle yaşar.
- **Bedel:**
  - P5 ve P9 büyür. Benzetim önbelleği bellek ister.
  - Yoğun yollar Vello'nun karo sırası sorununu (0039) yeniden tetikleyebilir; altın kare seti genişler.
  - Veri varlığı ve uzamsal kısıt şema 2 ister (`spec/05` §3).
- **Yeniden açma koşulu:** Kum havuzu `simulate` için bit bit determinizm veremezse benzetim kapsam dışı kalır ve yalnızca kapalı biçimli prosedürel animasyon desteklenir.

## Yol haritası

Yeni adım **A1.5 · Şema 2** (veri varlığı, uzamsal kısıt), M3'ten önce; P5 ve P9 kapsamına 3. ve 5. maddeler. İlk deney: Claude Motion'ın beş resmi kullanımını sözleşmeyle kâğıt üstünde yazmak; yazılamayan her nokta kapsama girer.
