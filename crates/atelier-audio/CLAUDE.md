# atelier-audio

Ses analizi çekirdeği (P3). Kütüphane kararı: [ADR 0021](../../docs/adr/0021-ses-cozme-ve-kendi-dsp.md).

## Yapı

| Modül | İş | Kaynak |
|---|---|---|
| `pcm` | Düzlemsel `f32` tampon; yalnızca mono ve stereo | |
| `decode` | MP4/AAC → PCM (symphonia) | ADR 0021 |
| `loudness` | Bütünleşik LUFS, LRA, gerçek tepe | ITU-R BS.1770-4, EBU Tech 3341/3342 |
| `tempo` | Onset zarfı, tempo, vuruş ızgarası | Müller, *Fundamentals of Music Processing* §6.1–6.2 |
| `fft` | Radix-2 FFT, yalnızca genlik spektrumu | |
| `breath` | 50 ms RMS seviyeleri, kesme etrafında "nefes → vuruş" (çukur ve yükseliş) | 0001 ve 0007 kırılımlarının ölçüm yöntemi |

## Kurallar

- **Her sabit bir kaynağa bağlanır.** Standart bölümü, ölçülmüş bir değer ya da testte ölçülen bir sapma. Sabitlerin yorumunda kaynak yazılıdır.
- **Toplama `f64`'te yapılır.** PCM `f32` olarak saklanır.
- **Çözme katıdır.** Bozuk paket hatadır, sessiz boşluk değil. Bir boşluk sonraki her zaman damgasını kaydırır.
- **symphonia yamalanmaz** (MPL-2.0 yükümlülüğü, ADR 0021). Eksik bir şey varsa kendi kodumuzu yazarız.
- **Zaman birimi saniyedir (`f64`)** ve sıfır, ilk çözülen örnektir. Niyet belgesinin zaman temsiline (A1.1) bağlanmak A5'in işi.

## Testler

- **Birim testleri sentetik sinyallerle çalışır ve CI'da koşar:** sinüsler, Tech 3341/3342 vakaları, tıklama dizileri ve seviye basamakları.
- **Referans testleri** `tests/reference.rs` dosyasındadır. Video yoksa açık bir mesajla atlanır (ADR 0014). Varsa önce `references/sources.sha256` ile doğrulanır. Bir worktree'de videolar yoktur; ana depoyu gösterin:

  ```bash
  ATELIER_REFERENCES_DIR=/Users/tuneay/dev/Studio/references \
    cargo test -p atelier-audio --test reference -- --nocapture
  ```

- **Çapraz kontrol:** `ffmpeg -i <video> -vn -af ebur128=peak=true -f null -`
