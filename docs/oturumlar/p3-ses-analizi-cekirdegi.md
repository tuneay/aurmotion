# P3 · Ses analizi çekirdeği: oturum promptu

> Hazırlandı: 2026-10-23. Bağımlılık: A0 (tamam). A1.1, P1 ve P2 ile paralel yürür; onların dosyalarına dokunmaz.

```
aurmotion (kod adı atelier) için paralel kol P3'ü yap: ses analizi çekirdeği, crates/atelier-audio. Bu, projenin ilk gerçek motor kodu.

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- docs/mimari.md §3.4
- docs/cozumler.md Y2
- FELSEFE.md ilke 6
- docs/cekirdek-mimari.md §4 (yalnızca "Ses motoru" satırı) ve §8.1 (yalnızca "Ses" maddesi)
- docs/adr/0014-referans-videolari-depo-disinda.md
- docs/yol-haritasi.md'de yalnızca P3 satırları (§3 ve §6)
- Kırılımlardan yalnızca ses ölçümleri:
  - grep -n "Ölçüldü" references/launch-film/0007-openai-introducing-gpt5/breakdown.md
  - references/product-explainer/0001-elevenlabs-agents-architect/meta.json içindeki "audio" alanı

GÖREV (en küçük doğru kapsam):
1. Ses çözme: MP4/AAC'den PCM'e.
2. Loudness (ITU-R BS.1770 / EBU R 128): bütünleşik LUFS, LRA ve gerçek tepe (dBTP).
3. Tempo ve vuruş: onset zarfı, tempo tahmini, vuruş ızgarası.

Kütüphane seçimi bir ADR'ye yazılır ve lisans kontrolünü içerir. Örnek: çözme için symphonia; loudness için hazır bir crate ya da kendi BS.1770 uygulamamız. Çekirdek mimari "kendi DSP'miz" diyor.

Modüle özgü notlar crates/atelier-audio/CLAUDE.md dosyasına yazılır; kök CLAUDE.md kısa kalır.

DOĞRULAMA:
- Birim testleri: Sentetik sinyallerle, video gerekmeden. Örneğin bilinen seviyede 1 kHz sinüs beklenen LUFS değerini vermeli; bilinen BPM'li bir tıklama dizisi beklenen tempoyu vermeli. Bunlar CI'da koşar.
- Referans testleri: Gerçek videolarla, yalnızca yerelde.
  - Videolar git'te yok, bu worktree'de de yok. Yolları ana depodan al: /Users/tuneay/dev/Studio/references/<format>/<id>/source.mp4
  - Önce dosyaları doğrula: cd /Users/tuneay/dev/Studio/references && shasum -a 256 -c sources.sha256
  - Video yoksa test açık bir mesajla atlanır (ADR 0014).
- Hedef değerler:
  - 0007 (ffmpeg ebur128 ile ölçüldü): bütünleşik −17,6 LUFS, LRA 8,5 LU, gerçek tepe −2,3 dBTP, tempo yaklaşık 94 BPM (vuruş 0,638 sn).
  - 0001: büyük kesmelerden önce 10–20 dB'lik ses çukurları ve ±120 ms içinde yükselişler.
  - Yerelde ffmpeg 9 kurulu; çapraz kontrol için kullanılabilir.

KAPSAM DIŞI:
- Miks, SFX yerleşimi ve oynatma; bunlar A5'in işi.
- spec/ ve A1.1'in dosyaları.

KURALLAR:
- crates.io dahil her indirmeden önce sor. Bağımlılık sürümleri tam sabitlenir.
- Kendi dalında çalış; commit mesajları İngilizce.
- GitHub'a gönderme.
- Bitince docs/yol-haritasi.md §6'da yalnızca P3 satırını güncelle.

BİTTİ:
- atelier-audio'nun API'si belgeli ve testli.
- 0007 şu sınırlar içinde yeniden üretiliyor:
  - bütünleşik loudness ±0,1 LU
  - LRA ±0,2 LU
  - gerçek tepe ±0,2 dB
  - tempo ±1 BPM
- Kütüphane ADR'si yazıldı.
- scripts/check.sh all yeşil.

Sonunda kısa rapor ver: ölçümler, sapmalar, yapmadıkların.
```
