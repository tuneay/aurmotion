# 0040. Video kodlama: FFmpeg ayrı bir süreç; H.264 libx264, ProRes prores_ks; her ayar açık; çözücüler libavcodec ve AVFoundation

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · CRF 10 [0064](0064-crf-10-kalir-nobet-dirsege-bagli.md) ile ölçümle kalibre edildi · H.264'e `-qmax 13 -psy-rd 1.0:0.25` eklendi: [0078](0078-kenarli-gradyan-x264-qpmax.md)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §0 (kural 7), §1, §10.1, §11, §12 ("Determinizm", "Çözülebilirlik"); [`cekirdek-mimari.md`](../cekirdek-mimari.md) §8.1; [0021](0021-ses-cozme-ve-kendi-dsp.md); [0041](0041-video-renk-hatti.md); `crates/atelier-media`

## Bağlam

A2.3, başsız motorun karelerinden video dosyası yazar: H.264 (web ve sosyal teslim) ve ProRes 422 HQ (profesyonel teslim). Kısıtlar:
- Aynı kod hem Mac'te hem Linux'taki render işçisinde çalışmalı ([0007](0007-once-macos.md), render-mimarisi §11).
- Aynı belge, aynı arka uç ve aynı kodlayıcı aynı baytları vermeli; vermiyorsa ölçülüp yazılmalı.
- Çıktılar bağımsız bir çözücüyle hatasız çözülmeli (yol haritası 2.3).
- Lisans ve patent yükü bilinmeli (render-mimarisi §10.1).

[0021](0021-ses-cozme-ve-kendi-dsp.md), ses çözmede FFmpeg'i lisans ve CI yükü yüzünden reddetti. Orada symphonia ihtiyacı saf Rust'la karşılıyordu. Aynı soru kodlama için yeniden ölçüldü.

## Değerlendirilen seçenekler

- **FFmpeg, ayrı süreç:** Ham kareler standart girdiden verilir; FFmpeg sıkıştırır ve kapsayıcıya yazar.
  - Artı: H.264 ve ProRes, Linux ve Mac'te aynı yol. Bağlama yok, `unsafe` yok, yeni crate yok.
  - Eksi: Bir ikiliye bağımlılık. libx264'lü derleme GPL'dir.
- **FFmpeg, FFI (libav\*):** Aynı kodlayıcılar, süreç içinde.
  - Eksi: bindgen ve `-sys` crate'leri, `unsafe`, LGPL'nin bağlama kuralları, CI'da geliştirme paketleri.
  - Ölçülebilir bir kazanç yok: 1280×720'de 150 karelik film, render dahil 2,3 sn'de ProRes'e yazıldı (Apple M5 Pro, release). Boru darboğaz değil.
- **macOS sistem kodlayıcıları (VideoToolbox, AVFoundation):** H.264 ve ProRes donanımda, lisansları işletim sistemiyle gelir.
  - Eksi: Linux'taki render işçisinde yok; `unsafe` FFI ister.
  - Ölçüldü (FFmpeg'in `*_videotoolbox` kodlayıcılarıyla): ProRes iki koşuda bayt bayt aynı. H.264'te her koşuda tek bir bayt (bir SEI alanı) değişiyor; çözülmüş pikseller aynı.
- **Saf Rust kodlayıcılar:** Üretim kalitesinde H.264 ya da ProRes kodlayıcısı yok. ProRes'in açık tanımı var (SMPTE RDD 36), yazılabilir; ama bu adımın işi değil, Apple'ın lisans sorusunu da çözmez. H.264'ü kendimiz yazmayız.

0021'den farkı: orada saf Rust bir seçenek ihtiyacı karşılıyordu. Burada iki codec'i Linux'ta karşılayan tek seçenek FFmpeg. CI yükü bir sistem paketi; crate yok.

## Karar

**1. `atelier-media`, FFmpeg'i ayrı bir süreç olarak çalıştırır.**
- Renk dönüşümü ve kroma indirgeme bizdedir ([0041](0041-video-renk-hatti.md)). FFmpeg'e bitmiş Y'CbCr düzlemleri `pipe:0`'dan gider; FFmpeg yalnızca sıkıştırır ve kapsayıcıya yazar.
- Giriş ve çıkış piksel biçimi aynıdır; FFmpeg araya ölçekleyici koymaz. Test bunu doğrular: düz alanlarda çözülen örnekler bizim düzlemlerimizle birebir aynı.
- Program `PATH`'teki `ffmpeg`'dir. Sürümü ve libavcodec'i kayda yazılır.

**2. Codec'ler ve ayarlar.** Hiçbiri FFmpeg'in ya da kodlayıcının varsayılanına bırakılmaz:

| | H.264 | ProRes |
|---|---|---|
| Kodlayıcı | libx264 | prores_ks |
| Profil | High, 8 bit 4:2:0 | 422 HQ, 10 bit 4:2:2 |
| Kapsayıcı | MP4, `+faststart+write_colr` | QuickTime |
| Hız | `-preset slow` | |
| Kalite | `-crf 10` (öneri, ölçüm aşağıda) | profilin kendisi |
| İş parçacığı | 8, sabit | sonucu değiştirmiyor (ölçüldü) |
| Anahtar kare | 2 sn'de bir (Apple HLS Authoring Specification) | her kare (yalnızca iç kodlama) |

Ortak ayarlar:
- Taramalı değil: `-field_order progressive`.
- `-fflags +bitexact -flags:v +bitexact -map_metadata -1`: sürüm dizgesi, oluşturma zamanı ve taşınan meta veri yok.
- ProRes'in satıcı alanı FFmpeg'inkidir. Apple'ın kimliğini (`apl0`) taşımayız; AVFoundation dosyayı bu hâliyle çözüyor (test).

**3. CRF ölçümü:** `text-frame.json` (Fraunces, 5 sn, x anahtar kareleriyle kayan satır). Referans dosyanın 8 bit 4:2:0 hâli; aynı ayarlar, yalnızca CRF değişiyor.

| CRF | kbit/sn | Y PSNR | En kötü luma pikseli (kod) |
|---|---|---|---|
| 6 | 928 | 60,9 dB | 13 |
| 8 | 792 | 59,5 dB | 13 |
| **10** | **699** | **58,6 dB** | **17** |
| 12 | 644 | 57,6 dB | 34 |
| 14 | 462 | 53,1 dB | 46 |
| 16 | 394 | 52,2 dB | 46 |
| 18–23 | 350–192 | 51,7–48,4 dB | 46–47 |

- 14 ve üstünde serif kenarındaki en kötü piksel 46 koda kadar kayıyor; dirsek 10 ile 12 arasında.
- VMAF bu içerikte ayırt etmiyor: CRF 10'dan 23'e kadar 97,3–96,4.
- CRF 10 bir öneridir. A2.4'ün ve A2.5'in kenar kapısı onu kalibre eder; platform ön ayarları (bit hızı tavanı, render-mimarisi §10.1) ayrı bir iştir.

**4. Belirlenimcilik** (Apple M5 Pro, FFmpeg 9.0.2, 2026-10-24):

| Kodlayıcı | Aynı girdi, iki koşu | Not |
|---|---|---|
| libx264, sabit iş parçacığı | bayt bayt aynı | 8 ve 4 iş parçacığı farklı bayt verir; varsayılan iş parçacığı sayısı makinenin çekirdeğine bağlıdır, bu yüzden sabit 8 |
| prores_ks | bayt bayt aynı | 8 ve 2 iş parçacığı aynı bayt |
| prores_videotoolbox | bayt bayt aynı | ürün yolunda değil |
| h264_videotoolbox | tek bayt farklı (SEI) | çözülmüş kareler aynı; ürün yolunda değil |

- Uçtan uca da ölçüldü: aynı belge iki kez render edilip H.264'e yazıldığında dosyalar ve kayıtlar aynı (test).
- Kodlanmış dosyanın hash'i kayda girmez. Kare hash'i A2.4'ündür; dosyanın tekrarı burada yalnızca ölçülür.
- Farklı CPU mimarilerinde (x86 ile ARM) aynı bayt ölçülmedi. libx264'ün kendi testleri SIMD yollarını C ile birebir tutar, ama bu bizim ölçümümüz değil. CI'daki Linux koşusu ilk push'ta kendi içinde tekrarı gösterir.

**5. Bağımsız çözücüler.**
- **libavcodec (her platformda):** `ffmpeg -xerror -err_detect explode` ile baştan sona hatasız çözme. ffprobe ile kare sayısı, profil, piksel biçimi ve etiketler (akışta ve ilk karede).
  - H.264'te kodlayıcı (x264) ile çözücü (libavcodec `h264`) ayrı kod tabanlarıdır.
  - ProRes'te ikisi de FFmpeg'indir. Bu yüzden ProRes için asıl bağımsız çözücü Apple'ınkidir.
- **AVFoundation (macOS):** `tests/video/avfoundation.swift`, testte `swiftc` ile derlenir. Bütün kareleri çözer; AVFoundation'ın okuduğu etiketleri ve renk yönetimli bir oynatıcının sRGB ekranda gösterdiği rengi yazar.
- **CI:**
  - Linux işine `apt` ile FFmpeg (Ubuntu paketi).
  - Yeni macOS işi: `brew install ffmpeg`, `scripts/check.sh media`. GPU istemez, çünkü `atelier-media`'nın testleri sentetik kare kullanır.
  - Araç yoksa test başarısız olur, atlanmaz.

**6. Kayıt.** Video için render kaydının yanına bir `VideoRecord` yazılır:
- FFmpeg ve libavcodec sürümü
- kodlayıcı ve kendi sürümü (x264'ün akışa yazdığı `core 165 r3222 …`)
- FFmpeg'in bütün argümanları
- renk dönüşümü, etiketler, dither ("yok, A3.1")
- kare sayısı ve kare hızı

Render kaydının fontları bütün karelerin fontlarının birleşimidir; çıktı alanı codec'in adıdır.

**7. render-worker:** `atelier-render-worker <belge> <kare | ilk..son | film> <çıktı> [varlık…]`. Tek kare PNG yazar. Aralık ya da film video yazar: `.mp4` H.264, `.mov` ProRes 422 HQ.

**8. Ses yok.** Video sessizdir; ses akışı eklenmez. Miks ve multipleks A5'in işidir.

**9. Lisans ve patent** (render-mimarisi §10.1):
- **Telif lisansı:**
  - FFmpeg LGPL-2.1+'tır. libx264'lü derleme GPL'dir. Homebrew'daki 9.0.2 `--enable-gpl --enable-version3` ile GPL-3'tür.
  - Biz bağlamıyoruz; ayrı bir süreçle boru üzerinden konuşuyoruz. GPL yükümlülüğü yalnızca FFmpeg ikilisini dağıtırsak doğar: kaynak teklifi ve lisans metni.
  - Bulut işçisi ikiliyi dağıtmaz. GPL, AGPL değildir; sunucuda çalıştırmak dağıtım sayılmaz.
  - x264'ün ticari lisansı da vardır (x264 LLC). GPL'li dağıtım istenmezse yol budur.
- **Patent, telif lisansından ayrıdır:**
  - H.264 patentli bir standarttır (Via LA AVC havuzu). Kodlayıcı dağıtımı ve ticari kullanım telif ödemesi gerektirebilir.
  - ProRes Apple'ındır. FFmpeg'in prores_ks'i Apple lisanslı değildir. Apple üçüncü taraf ürünlere ProRes'i kendi lisans programıyla verir. macOS'ta sistem kodlayıcısı (VideoToolbox) işletim sistemiyle lisanslıdır.
- **Hukuki doğrulama kullanıcıdadır**, ürün dağıtılmadan önce (P1 ve A8). Bu ADR hukuki görüş değildir.
- **Dağıtım derlemesi açık karardır:**
  - Mac uygulamasında LGPL FFmpeg ile VideoToolbox (H.264 ve ProRes, OS lisanslı).
  - Render çiftliğinde sunucu tarafı GPL derleme, x264 ticari lisansı ya da AV1.

  Seçim, aynı `Encoder` arayüzünün arkasına başka bir uygulama koymaktır; renk hattı değişmez.

## Sonuçlar

- **Kazanç:**
  - İki codec, iki platform, tek yol.
  - Renk bilimi bizim, tamsayı ve testli; FFmpeg'in ölçekleyicisine ve varsayılanlarına bağlı değiliz.
  - Dosyalar bayt bayt tekrar ediyor; her ayar kayıtta.
  - Apple'ın çözücüsü H.264'ü ve ProRes'i hatasız çözüyor, etiketleri doğru okuyor.
- **Bedel:**
  - Bir dış ikiliye bağımlılık. Sürümü kayıtta, ama bayt tekrarı yalnızca aynı FFmpeg ve x264 içinde geçerli.
  - CI'da iki kurulum (apt, brew). Homebrew'un sürümü sabit değil.
  - `atelier-media` testleri 1280×720'de 30 kareyi birçok kez kodluyor; debug derlemede ~25 sn.
  - ProRes için Apple dışındaki bir kodlayıcıyı kullanıyoruz; Apple lisansı açık bir soru.
- **Yeniden açma koşulu:**
  - Hukuki inceleme GPL'li ikilinin ya da prores_ks'in dağıtımını reddederse: VideoToolbox, LGPL derleme ya da kendi ProRes kodlayıcımız.
  - Farklı mimaride (x86 render çiftliği) aynı ayarlar farklı bayt verirse.
  - Kenar kapısı (A2.4, A2.5) CRF 10'u yetersiz bulursa.
  - Boru, 4K `final` profilinde ölçülebilir bir darboğaz olursa: FFI.
