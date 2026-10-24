# Taslak ADR. Kodlu primitifin çıktı türleri: geometri, veri varlığı, deterministik benzetim; uzamsal düzen

- **Durum:** Taslak öneri, numarasız. Kullanıcı onayıyla numara alır ve `docs/adr/` altına taşınır.
- **Tarih:** 2026-10-24
- **Kaynak:** [`2026-10-mimari-sicrama.md`](2026-10-mimari-sicrama.md) §1.4, §4 Ö2; ADR [0018](../adr/0018-kisit-dili-fark-kisitlari.md), [0028](../adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §4, [0029](../adr/0029-kodlu-primitifler-birinci-sinif.md), [0031](../adr/0031-render-grafigi-ve-dogrusal-kompozitor.md), [0034](../adr/0034-varlik-ustalastirma.md); `spec/02` §10, `spec/05` §3

## Bağlam

Taban eşitliği şart: Claude Motion'ın serbest kodla yapabildiği her şey bizim yapımızda da yapılabilmeli. ADR 0028 §4'te kodlu primitifin `logic` modülü yalnızca özellik değeri döndürür, `shader` modülü katmanı piksel olarak çizer. Bu sözleşmeyle dört şey yazılamaz: keyfi vektör geometri (grafik, çizim, akış şeması), veriye bağlı grafik, kareler arası durum taşıyan prosedürel animasyon (parçacık, zincir) ve uzamsal düzen (hizalama, ızgara). Claude Motion'ın üç resmi kullanımından ikisi bu sınıfta.

## Değerlendirilen seçenekler

- **Boşlukları shader'a bırakmak:** Piksel çizen WGSL her şeyi çizebilir; ama geometri analitik olmaz, linter sayıyı geri okuyamaz (`GRS-16`), kapsama Vello'dan geçmez (ADR 0031, 0037).
- **Yeni veri primitifleri (her grafik türü için bir tane):** Güvenli; ama kütüphaneyle sınırlı, ev slop'u riski (Y13); Claude'un kod gücü kullanılmaz.
- **Kodlu primitife çıkış türleri eklemek:** Tek sözleşme korunur; Claude kod yazar; geometri analitik kalır. Önerilen.

## Karar (öneri)

1. **Geometri çıkışı.** `logic` modülü kare için vektör yol listesi döndürebilir; yeni kanal türü `geometry`. Render grafiğinin vektör düğümü bunu kapsama olarak çizer, renk kompozitörde (ADR 0031 ve 0037 değişmez). Yol biçimi `atelier-render`'ın SVG silueti yoluyla aynı ailedendir.
2. **Veri varlığı.** `assets/<id>` içinde tablo (CSV ya da JSON), içerik hash'li; şema 2. Primitif parametresi `{"data": {"asset": "<id>"}}`. Veriden geometri üreten primitifte linter sayıyı geometriden geri okuyup kaynakla karşılaştırır: `GRS-16` mekanik olur.
3. **Deterministik benzetim.** Durum taşıyan mantık için `simulate` girişi: kare 0'dan n'e yeniden oynatma; sonuç belge alt ağacı hash'iyle önbellekte. Kare-saflık korunur: n. kare yalnızca (belge, n) fonksiyonudur. Tek JS motoru, f64, tohum sözleşmeden.
4. **Uzamsal düzen.** v1'de veri primitifi (`stack@1`, `grid@1`: hizalama, boşluk, güvenli alan `GRS-12`, çarpışma); şema 2'de uzamsal fark kısıtları (ADR 0018'in uzaya uzantısı). Hangisinin önce geleceği R2 deneyine bağlı (ana belge §6).
5. **Tek sözleşme korunur.** Dört ekleme de `spec/02` §10'un altı yükümlülüğüne uyar; çözücü, linter ve kalite kapıları veri ve kod primitifini ayırt etmez (ADR 0029).

## Sonuçlar

- **Kazanç:**
  - Grafik, düzen ve prosedürel brief sınıfı rekabete açılır.
  - Veri doğruluğu yapısal olur; kategorinin en çok şikâyet edilen hatası imkânsızlaşır.
  - Claude'un kod gücü motorun ölçümüyle birleşir.
- **Bedel:**
  - P5 büyür (B). Benzetim önbelleği bellek ister.
  - Geometri çıkışı yoğun yollarda Vello'nun karo sırası sorununu (ADR 0039) yeniden tetikleyebilir; altın kare seti genişler.
  - Veri varlığı ve uzamsal kısıt şema 2 ister (`spec/05` §3).
- **Yeniden açma koşulu:** Kum havuzu `simulate` için bit bit determinizm veremezse benzetim kapsam dışı kalır ve yalnızca kapalı biçimli prosedürel animasyon desteklenir.

## Yol haritası (öneri)

P5 kapsam genişlemesi; yeni adım **A1.5 · Şema 2** (veri varlığı, uzamsal kısıt), M3'ten önce. İlk deney: Claude Motion'ın beş resmi kullanımını sözleşmeyle kâğıt üstünde yazmak; yazılamayan her nokta P5'in kapsamına girer.
