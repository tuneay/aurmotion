# 0057. Kalite kapılarının ilk seti `atelier-engine`'in `gate` modülünde; her kapı bir ölçüm, bir eşik, bir rapor satırı; çözme ve renk ölçümü `atelier-media`'da

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · sentetik rampa 8 bit H.264'te dither'la 0 bant: [0069](0069-dither-ve-super-ornekleme.md) · bantlaşma testi çubuklu rampayı da ister: [0078](0078-kenarli-gradyan-x264-qpmax.md)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0 (kural 5, 6, 7), §3, §12, §14 (R0); [0040](0040-video-kodlama-ffmpeg-sureci.md), [0041](0041-video-renk-hatti.md), [0050](0050-kare-hashi-ve-hash-raporu.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0056](0056-altin-kareler.md); `crates/atelier-engine/src/gate/`, `crates/atelier-media/src/{decode,color,avfoundation}.rs`

## Bağlam

render-mimarisi §12: her final render kapılardan geçer, geçemeyen çıktı teslim edilmez, sistem nedenini raporlar. R0'ın ilk seti (§14): kenar doğruluğu, kılcal titreme, kodlamadan sonra bantlaşma, marka rengi, renk etiketleri, flaş, kare temposu, siyah ya da boş kare, determinizm, çözülebilirlik. Ses-görüntü ve loudness A5'in işi.

A2.3'ün testleri bu ölçümlerin bir kısmını zaten yapıyordu (çözme, etiketler, marka rengi); FFmpeg yardımcıları iki test paketinde ayrı ayrı yazılıydı. Kapılar onları ürün kodunda paylaşacaktı.

## Değerlendirilen seçenekler

**Kapının yeri:**
- **`atelier-perception`:** Hareket telemetrisi ve linter'ın yeri; render'sız, belge üstünde çalışır. Kapılar render edilmiş kareye ve kodlanmış dosyaya bakar.
- **Yeni bir crate:** Kapıların tek kullanıcısı motorun final render'ı. Erken soyutlama olur.
- **`atelier-engine`'de bir modül:** Motor zaten belgeyi, render'ı ve kodlayıcıyı birleştiriyor; kapılar o birleşimin üstünde.

**Çözme ve ölçüm yardımcıları:** Testlerde kalmaları ürün kapısını imkânsız kılar. `atelier-media`'ya, kodlayıcının yanına taşınırlar.

**Kapı bir hata mı, bir satır mı:** Çalışıp geçemeyen bir kapı bir rapor satırıdır; çalışamayan bir aşama (FFmpeg yok, render yok) bir hatadır.

## Karar

**1. Yer:**
- `atelier_engine::gate`: kapılar, eşikleri ve rapor (`Line`, `Gates`).
- `atelier_media`: libavcodec ile katı çözme (`Ffmpeg::decode_strictly`), kare kare çözme (`Decoder`), ffprobe (`Probe`), macOS'ta AVFoundation (`avfoundation::apple_read`, Swift yardımcısı ilk kullanımda `swiftc` ile derlenir), CIEDE2000 ve Y'CbCr'nin anlamı (`color`). `atelier-media`'nın ve motorun testleri artık bunları kullanır.
- Her satır: kapının adı, ölçülen, eşik, geçti mi. Rapor JSON olarak yazılır (`<çıktı>.gates.json`).

**2. İki tür kapı:**
- **Final render'ın** (`gate::final_video`): her final videoda koşar. `atelier-render-worker` video yazarken bunu kullanır; bir kapı geçemezse çalışma başarısız olur.
- **Motorun** (`edge_line`, `flicker_line`): render'ı yargılar, filmi değil. Altın karelerde ölçülür ([0056](0056-altin-kareler.md)).

**3. Final render'ın kapıları:**

| Kapı | Ölçüm | Eşik |
|---|---|---|
| `determinism` | Aynı aralık iki kez daha, her biri yeni bir cihazla; hash raporları karşılaştırılır | Üç render'da bütün kare hash'leri aynı |
| `empty_frames` | Render edilen kare düz mü; grafikte şekil ya da metin var mı; zemin siyah mı. Çözülen kare düz mü | Bir şey çizilmişken düz kare, siyah olmayan zeminde siyah kare, çözülünce düzleşen kare: hiç |
| `cadence` | ffprobe'un saydığı kareler ve zaman damgaları; çözülen kare sayısı; çözülünce bir öncekiyle aynılaşan kare | Her kare bir kez, filmin hızında, 0'dan |
| `decodable` | libavcodec `-xerror -err_detect explode`; macOS'ta AVFoundation bütün kareleri çözer | Hatasız, eksiksiz |
| `color_tags` | ffprobe akışta ve ilk karede; macOS'ta AVFoundation | 1-13-1, sınırlı aralık; H.264'te kroma `left` ([0041](0041-video-renk-hatti.md)) |
| `banding` | Aşağıda | Görünür bant yok |
| `flash` | Aşağıda | Saniyede ≤ 3 (WCAG 2.3.1) |
| `brand_color.png` | Belgenin renk token'ları birer düz kartta, renderer'ın kendi yolundan | 8 bit kod birebir |
| `brand_color.video` | Aynı kartlar videoya, libavcodec çözer | ProRes: ΔE2000 < 0,5 ve kod birebir; H.264: ≤ 1,56 ([0041](0041-video-renk-hatti.md)) |

**4. Bantlaşma** (kodlamadan sonra; ev kuralı, panelle kalibre edilecek):
- **Gradyan koşuları**, render edilmiş 16 bit karede: satır ya da sütun boyunca kodların tek yönde ve yumuşak değiştiği en az 32 px. Piksel başına en çok bir 8 bit kod, toplamda en az iki. Kenar yumuşatması daha dik, düz alan hiç değişmediği için ikisi de koşu değildir.
- **Bantlar**, çözülen karede bu koşular boyunca. Çözülen luma platolarda durur ve basamaklarla atlar; kaynak orada her pikselde değişir.
- **Görünür bant:** İki yanındaki platolar en az 8 px ve basamak en az bir 8 bit sRGB kodu. Ekranın tam kod olarak gösterdiği bir merdiven budur. 10 bitin basamağı çeyrek koddur; dither platoları kırar.
- **CIEDE2000 eşik değil, bilgi.** Karanlıkta açıklık farkını küçültür (`S_L`, orta gri çevrede yüzey renkleriyle uydurulmuş). Koyu bir rampada 8 bitlik tek basamak 0,37 ölçülüyor, oysa ders kitabındaki bant budur. 0,5 eşiği onu kaçırırdı.

**5. Flaş** (WCAG 2.3.1'in genel ve kırmızı flaş eşikleri):
- **Geçiş:** Göreli parlaklıkta en az 0,1 değişim, koyu taraf 0,8'in altında. **Flaş:** zıt yönlü iki geçiş.
- **Alan:** 10° görüş alanının dörtte biri, 1024 × 768'de 341 × 256 px, karenin `87 296 / 786 432`'si.
- **Kırmızı flaş:** Doygun kırmızıya ya da kırmızıdan, `R / (R + G + B) ≥ 0,8` ve `max(0, R − G − B) · 320`'deki değişim > 20.
- Her piksel kendi parlaklığını izler; geçiş, son geçişten beri ulaşılan uca göre sayılır. Böylece yavaş bir kapanış tek geçiştir.
- **Sadeleştirme, WCAG'den katı:** Alan tek bir 10° alanda değil, bütün karede sayılır.

**6. Motorun kapıları (eşikler öneri):**
- **Kenar doğruluğu:** Doğrusal ışıkta en büyük ≤ 1/255, ortalama ≤ 0,5/255 ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md)).
- **Kılcal titreme:** Yatay kayan metinde her satırın toplam ışığı korunmalı; alan kapsaması mürekkebi sütunlar arasında taşır, satırlar arasında değil. Ölçüm, ardışık iki karede bir satırın ışığının en büyük değişimi (parlaklık × px). Eşik ≤ 0,1: kusursuz 8 bit kapsama `text-frame.json`'da 0,084 ölçüyor. Dikey harekette aynı ölçüm sütunlarda; başka hareket, hareketin kendisini ister (A3.2'nin telemetrisi).

**7. Test süresi:** CPU referansı, kapıların piksel döngüleri ve kare hash'i debug'da 40 kat yavaş. Kök `Cargo.toml`'da `atelier-engine`, `atelier-render` ve `blake3` debug profilinde de optimize derlenir. Bitler değişmez: Rust kayan noktayı birleştirmez, yeniden sıralamaz.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, FFmpeg 9.0.2, 2026-10-24):
  - İlk film (`first-frame.json`, 60 kare), H.264 ve ProRes: dokuz satırın dokuzu geçiyor. Üç render'da 60 kare aynı; 0 gradyan koşusu; flaş 0; H.264'te marka rengi en kötü #f2efe8 → #f2eee8 (0,850), ProRes'te üç token birebir (en kötü ΔE2000 0,238). İkisi de ADR 0041'in ölçümüyle aynı.
  - Sentetik koyu rampa (#101418 → #2a3440, 640 px): 8 bit H.264'te basamak 1,16 kod, plato 24 px, üç karede 4 992 görünür bant (ΔE2000 0,372). ProRes'te en geniş plato 6 px, bant yok. Dithersiz 8 bit bantlaşıyor: beklenen sonuç, A3.1'in girdisi.
  - Kılcal titreme, `text-frame.json` (1 px / 4 sn, 121 kare): Vello 0,178 (geçmiyor), kusursuz 8 bit kapsama 0,084, tam kapsama 0,000004.
  - Kenar doğruluğu: [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md).
- **Süre:** İlk filmin kapıları iki codec'te debug'da 115 sn'den 18 sn'ye indi (optimize profil). Bütün Rust testleri 85 sn (245 test; önceki 220). Motorun kare testleri 19 sn. CI'daki lavapipe süresi ilk push'ta görülecek; yazılımsal render, üç kat render eden determinizm kapısıyla orada uzun sürebilir.
- **Kazanç:**
  - §12'nin R0 seti otomatik koşuyor; render işçisi geçemeyen videoyu başarısız sayıyor.
  - FFmpeg yardımcıları ve CIEDE2000 tek yerde; testler ürünün ölçümünü kullanıyor.
  - Bantlaşmanın ölçümü dither gelmeden kuruldu: A3.1 neyi düzeltmesi gerektiğini sayıyla görür.
- **Bedel:**
  - Final render üç kat render eder (determinizm). R0'ın kısa filmlerinde saniyeler; 4K `final`'de pahalı. Örnekleme ayrı bir karardır.
  - AVFoundation kapısı macOS'ta `swiftc` ister; Linux işçisinde yalnızca libavcodec var.
  - Bantlaşmanın ve flaşın parametreleri (32 px, 8 px, bir kod, tüm kare alanı) ev kuralıdır.
  - Kılcal titreme yalnızca yatay ya da dikey kaymada anlamlı.
- **Yeniden açma koşulu:**
  - A3.1 dither'ı getirince: 8 bit bant ölçümü ve H.264 marka rengi yeniden ölçülür.
  - R1'in gradyan düğümü geldiğinde: bantlaşma kapısı gerçek filmlerde ilk kez koşu bulacak; eşik o karelerle panelde kalibre edilir.
  - Bir flaş ölçüm aracıyla (PEAT, Harding) karşılaştırma farklı sonuç verirse.
  - A2.5 rasterleştiriciyi değiştirince: kenar ve titreme eşikleri yeniden okunur.
