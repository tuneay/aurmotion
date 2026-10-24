# 0048. Görünüm ölçümü: motorun çıktı dönüşümünün tersiyle doğrusal ışık, codec ayrımı ve kanıt düzeyleri

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** `references/_tools/measure_look.py`; `references/<format>/<id>/look-measurements.json` (0001, 0007, 0006); [`render-mimarisi.md`](../render-mimarisi.md) §3, §8, §8.1

## Bağlam

P7'nin ışığı ve A3.2'nin görünüm ölçütleri, emsallerin ışığını ve dokusunu sayıyla bilmek zorunda. Bu sayılar şunları kapsar: parlaklık dağılımı, vurgu yuvarlanması, gren, nötrlerin sıcaklığı, bulanıklık ve bantlaşma. Emsaller 8 bit 4:2:0 H.264 dosyalarıdır: 0001 0,021, 0007 0,012, 0006 0,026 bit/piksel. Codec greni siler, P ve B karelerde dondurur ve bant üretir. Ölçülen doku ile kaynak doku aynı şey değildir. Aynı ölçüm daha sonra motorun kendi render'ına da uygulanacak. Bu yüzden yöntemin sabit ve yeniden üretilebilir olması gerekir.

## Değerlendirilen seçenekler

- **numpy ile Python:** Hızlı ve FFT var. Ama depo dışı bir bağımlılık getirir ve float toplamları sürüme göre kayabilir.
- **Standart kütüphaneyle Python, kare çözme ffmpeg'de:** Katalog araçlarıyla aynı yaklaşım, bağımlılık yok. Python float'larıyla sabit sırada hesaplanır. 0001 ~45 sn, 0007 ~60 sn sürüyor.
- **Renk dönüşümünü ffmpeg'e bırakmak:** swscale'in matrisi ve aralığı belgede görünmez. Elle yapılan dönüşüm her adımı yazılı tutar.
- **Tüm karede yüksek geçiren gren ölçümü:** İçerik kenarlarını grenden ayıramaz.

## Karar

1. **Doğrusal ışık, motorun varsayılan çıktı dönüşümünün tersidir.** Dönüşüm sırası şöyle:
   - Sınırlı aralık Y'CbCr'den BT.709 matrisiyle R'G'B''ye.
   - Oradan BT.1886 EOTF ile (γ = 2,4, Lw = 1, Lb = 0) görüntü-doğrusal ışığa.
   - Parlaklık Rec.709 katsayılarıyla hesaplanır.

   Burada okunan doğrusal değer, motorun aynı görüntüyü üretmek için yazması gereken değerdir. A3.2'nin görünüm ölçütleri aynı dönüşümü kullanır. Renk etiketleri ffprobe'dan okunur ve kayda yazılır.
2. **Birimler:**
   - Gren şiddeti teslim edilen 8 bit luma koduyla (σ, kod) ve göreli doğrusal değerle (σ_L / L) verilir.
   - Boyutlar 1080p pikseli ve resim yüksekliğinin kesri olarak verilir.
   - Sıcaklık ilişkili renk sıcaklığı (K) ve Duv ile verilir.
3. **Codec ayrımı beş araçla yapılır:**
   - **Sınır anlamı:** Codec gren ekleyemez, yalnızca siler. Bu yüzden ölçülen σ bir alt sınırdır. Codec alçak geçiren gibi davranır; ölçülen boy da bir üst sınırdır.
   - **Sınıflama:**
     - Ölçüme yalnızca 4 pikselde ilintisini yitiren ince doku girer.
     - Merdiven ve çizgi gibi yapılı artıklar "yapılı" sayılır.
     - Yasal beyazın 5 kod altındaki doku "beyaz yakını" sayılır: soluk arayüz izleri ve hareketli metnin codec kalıntısı.
     - Güçlü bir kenarın bir yama yakınındaki doku "kenar yakını" sayılır: halkalanma.
     - Bu üç sınıf, grenden ayrılamadığı için gren sayılmaz.
   - **I kare sondası:** Her I karenin bir öncesiyle kendisi arasında artık ilintisi ölçülür. P ve B kareler öngörülür, I kare kaynaktan yeniden kodlanır. Bu sonda, kaynakta grenin her karede yenilenip yenilenmediğini codec'ten bağımsız söyler.
   - **Blok ızgarası oranı:** 8 ve 4 piksellik dönüşüm sınırlarındaki adımın, diğer yerlerdeki adıma oranı.
   - **Sentetik kalibrasyon:**
     - Filmin bit/piksel değerinde, fps'inde ve GOP biçiminde, libx264 ile (threads=1) bilinen bir gren kodlanır ve aynı analizle okunur.
     - Bundan bir kaynak aralığı çıkar: alt sınır, ölçülen değerden codec tabanının karesel olarak çıkarılmasıdır; üst sınır, kalibrasyonun tersidir.
4. **Kanıt düzeyleri:** Her sayı yöntemini, karelerini ve düzeyini taşır. Düzeyler şunlardır: ölçüm, ölçüm (alt sınır), ölçüm (üst sınır) ve çıkarım. Örnek kare sayısı (n) her istatistikte yazılır.
5. **Yeniden üretilebilirlik bir sözleşmedir:**
   - Kareler indeksle seçilir: her saniyenin ortası ve ardılı, artı I kare sondaları.
   - H.264 çözümü bit bit tanımlıdır.
   - `--check` taze bir ölçümü kayıtla bayt bayt karşılaştırır.
   - ffmpeg sürümü kayda yazılır. Genel bakış ölçeklemesi ve libx264 ona bağlıdır.
   - Betik kaynağın SHA-256'sını `sources.sha256` ile doğrular.

## Sonuçlar

- **Kazanç:** Emsal ile motor aynı cetvelle ölçülür. `measure(src)` herhangi bir MP4'te çalışır, motorun render'ında da. Ölçüm yanlış kesinlik iddia etmez: 0001'in greni için tek bir sayı değil, bir aralık var (0,70–3,8 kod).
- **Bedel:**
  - Sentetik kalibrasyon farklı bir kodlayıcıdır. Emsallerin kodlayıcısı bilinmiyor; 0007 `h264_nvenc` ile yeniden kodlanmış. Aralığın üst ucu bu yüzden çıkarımdır.
  - Beyaz yakınında ve kenar yakınında gren ölçülmez.
  - Bokeh diski (ayrık nokta ışıkları) aranmaz.
- **Yeniden açma koşulu:** Yüksek bit hızlı ya da 10 bit bir emsal gelirse codec tabanı düşer ve aralık daralır. Ayrıca çalışma uzayı ya da çıktı dönüşümü değişirse (render-mimarisi §3, ACEScg kararı) doğrusallaştırma da değişir.
