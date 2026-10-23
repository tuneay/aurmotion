# 0021. Ses çözme symphonia ile; loudness, gerçek tepe ve tempo kendi DSP'mizle

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §4 ("Ses motoru" satırı), [`mimari.md`](../mimari.md) §3.4, [`crates/atelier-audio/CLAUDE.md`](../../crates/atelier-audio/CLAUDE.md)

## Bağlam

P3, `atelier-audio`'da ilk gerçek motor kodunu açıyor: MP4/AAC'yi PCM'e çözmek, EBU R 128 loudness'ını (bütünleşik, LRA, gerçek tepe) ve tempo ile vuruş ızgarasını ölçmek. Çekirdek mimari "symphonia ve kendi DSP'miz" diyor. Kısıtlar: aynı girdi aynı arka uçta aynı biti verir; her bağımlılığın lisansı kapalı kaynak dağıtıma uygun olur; CI videoya ihtiyaç duymaz.

## Değerlendirilen seçenekler

- **Çözme, symphonia:** Saf Rust, `forbid(unsafe_code)`, MPL-2.0. Yalnızca AAC-LC çözer (HE-AAC yok); MP4 okuyucusu gapless değil.
- **Çözme, ffmpeg (süreç ya da FFI):** Her codec'i çözer. Ama LGPL/GPL yükü getirir ve CI ile dağıtımı bir ikiliye bağlar.
- **Çözme, macOS AudioToolbox:** AAC lisansı sistemde. Ama yalnızca macOS'ta çalışır, `unsafe` FFI ister ve Linux'taki render işçisinde yoktur.
- **Loudness, `ebur128` crate'i (libebur128 portu, MIT):** Hazır. Ama çekirdek bir ölçümü dışarıya bağlar; kendi uygulamamız ~250 satır ve standardın test vakalarıyla doğrulanabiliyor.
- **FFT, `rustfft`:** Hızlı ve SIMD'li. Ama onset analizi yalnızca 2'nin kuvveti boyutlu çerçevelerin genlik spektrumunu istiyor; kendi radix-2'miz ~60 satır ve kelebek sırası sabit.

## Karar

- **Çözme symphonia ile:** `symphonia = "=0.6.1"`, varsayılan özellikler kapalı, yalnızca `aac` ve `isomp4`. SIMD özellikleri kapalı kalır, yani `rustfft` gelmez. İndirme 2026-10-23'te kullanıcı onayıyla yapıldı.
- **Loudness, gerçek tepe ve tempo kendi DSP'miz:**
  - ITU-R BS.1770-4 K-ağırlıklama ve kapılama
  - EBU Tech 3342 LRA
  - BS.1770-4 Ek 2'nin 48 katsayılı 4× aradeğerleme filtresi
  - Spektral akı tabanlı onset zarfı, özilinti tempo tahmini ve sabit tempolu vuruş ızgarası
  - Kendi radix-2 FFT'miz
- **Lisans kontrolü** (`cargo tree`, 2026-10-23):

  | Crate | Sürüm | Lisans |
  |---|---|---|
  | symphonia, -core, -common, -metadata, -codec-aac, -format-isomp4 | 0.6.1 | MPL-2.0 |
  | bitflags | 2.13.2 | MIT OR Apache-2.0 |
  | bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
  | lazy_static | 1.5.1 | MIT OR Apache-2.0 |
  | log | 0.4.34 | MIT OR Apache-2.0 |
  | num-complex | 0.4.6 | MIT OR Apache-2.0 |
  | num-traits | 0.2.19 | MIT OR Apache-2.0 |
  | autocfg (derleme) | 1.5.1 | Apache-2.0 OR MIT |
  | regex-lite | 0.1.9 | MIT OR Apache-2.0 |
  | smallvec | 1.16.4 | MIT OR Apache-2.0 |

- **MPL-2.0 dosya düzeyinde copyleft'tir.** Değiştirilmemiş kütüphane kapalı kaynak bir ikiliye bağlanabilir. Yükümlülükler:
  - Dağıtımda MPL kaynağının nerede olduğu bildirilir (üçüncü taraf lisans listesi).
  - symphonia dosyalarını değiştirirsek, o dosyaların kaynağını yayımlarız. Bu yüzden symphonia'yı yamalamıyoruz; gerekirse kendi kodumuzu yazıyoruz.

## Sonuçlar

- **Kazanç:**
  - 0007, ffmpeg'in ebur128 ölçümüne denk yeniden üretildi:

    | | Motor | Hedef | ffmpeg ebur128 |
    |---|---|---|---|
    | Bütünleşik | −17,58 LUFS | −17,6 ±0,1 | −17,6 |
    | LRA | 8,52 LU | 8,5 ±0,2 | 8,5 |
    | Gerçek tepe | −2,32 dBTP | −2,3 ±0,2 | −2,3 |
    | Tempo | 94,00 BPM (0,6383 sn) | 94 ±1 | |

  - Tech 3341 ve 3342 vakaları birim testinde. K-ağırlıklama 48 kHz'te BS.1770 tablosunu 1e-9 içinde veriyor.
  - Çözme `unsafe` içermez; CI'da ek ikili yoktur.
- **Bedel:**
  - Yalnızca AAC-LC ve MP4. MP3, WAV ve FLAC birer özellik bayrağı uzakta; HE-AAC symphonia'da yok.
  - Yalnızca mono ve stereo. Surround ağırlıkları (arka çift 1,41, LFE 0) gerektiğinde eklenecek; o zamana kadar surround açık bir hatayla reddedilir.
  - Encoder'ın baştaki dolgu örnekleri kırpılmaz (gapless değil). Zaman sıfırı ilk çözülen örnektir.
  - Ek 2 filtresi sinüslerde gerçek tepeyi en fazla +0,19 dB fazla okuyor. Bu, Tech 3341 toleransının (+0,2 / −0,4) içinde.
- **Açık soru:** AAC'nin patent lisansı telif lisansından ayrı bir konudur ve doğrulanmadı. Dağıtımdan önce (A5 ya da P1 sonrası) hukuken kontrol edilmeli.
- **Yeniden açma koşulu:**
  - Kullanıcı dosyalarında symphonia'nın çözemediği bir codec (HE-AAC, AC-3) gerçek bir ihtiyaç olursa
  - Bir referans ölçümü ffmpeg'le toleransın dışında ayrışırsa
