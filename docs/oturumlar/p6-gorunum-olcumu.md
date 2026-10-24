# P6 · Görünüm ölçümü: oturum promptu

> Hazırlayan: koordinasyon oturumu (2026-10-24). Bağımlılık yok; yalnızca analiz. A2.3, A6.4 ve P5 ile aynı anda yürür; kendi çalışma kopyasında, kendi dalında çalışır, birleştirmeyi koordinasyon oturumu yapar. ADR'ler: 0048–0049.

```
aurmotion (kod adı atelier) için paralel kol P6'yı yap: görünüm ölçümü. Hareketi ölçtüğümüz gibi (0007'nin motion-measurements.json'u) emsallerin ışığını ve dokusunu da ölç. P7 (ışık, malzeme, kamera) ve A3.2'nin görünüm ölçütleri bu sayılara dayanacak.

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- docs/render-mimarisi.md §3, §8 ve §8.1
- references/README.md (yapı ve kurallar)
- Ölçüm biçimine örnek: references/launch-film/0007-openai-introducing-gpt5/motion-measurements.json. Yapısına jq ile bak, tamamını okuma.
- Kırılımlardan yalnızca ışık ve doku geçen yerler: grep -n -iE "gren|grain|ışık|doku|gradyan|bokeh|bulan" ile
- references/techniques.md'de T03, T04, T32, T59 satırları

GÖREV:
1. Önce 0001 ve 0007'yi ölç (A çıtalı emsaller). Sonra seçeceğin 1–2 B çıtalı emsal (ör. 0002'nin gobo bantları, 0006'nın grenli gradyanı) hakkında bana öneri getir.
2. Ölçülecekler. Hepsi doğrusal ışıkta; renk etiketlerini ffprobe'dan oku:
   - parlaklık dağılımı ve kontrast eğrisi
   - vurgu yuvarlanması: beyaza yakın bölgeler kırpılıyor mu, yumuşakça mı yaklaşıyor?
   - gren: düz bölgelerde yüksek geçiren artık; boyu, şiddeti, parlaklığa bağımlılığı, kareler arası ilinti
   - nötr ve beyazların renk sıcaklığı
   - bulanıklık ve bokeh yarıçapı (ölçülebildiği yerde)
   - gradyanlarda bantlaşma var mı
3. Her sayı yöntemini, kullanılan kareleri ve kanıt düzeyini taşır (ör. "ölçüm, n = 3 bölge").
4. Çıktı:
   - references/<format>/<id>/look-measurements.json
   - yeniden çalıştırılabilir bir ölçüm betiği (references/_tools/ altında; aynı girdide aynı sayılar)
   - references/README.md'nin yapı listesine yeni dosya
   - Görünüm token'ları için bir öneri (ör. gren ve vurgu yuvarlanması aileleri). Motor kodu yok; token'ları P7 kullanacak. Biçimi bir ADR'dir.
5. Araçlar: ffmpeg 9 kurulu. Python'da numpy gibi bir paket gerekirse önce bana sor; depo dışında bir sanal ortama kurulur.

DİKKAT:
- Videolar git'te yok ve bu çalışma kopyasında da yok. Yolları ana depodan al: /Users/tuneay/dev/Studio/references/<format>/<id>/source.mp4
- Önce dosyaları doğrula: cd /Users/tuneay/dev/Studio/references && shasum -a 256 -c sources.sha256
- Kodlanmış video sıkıştırmalıdır: gren ve bantlaşma ölçümünde kodlama artefaktını gerçek dokudan ayır; ayıramıyorsan bunu kanıt düzeyinde söyle.

DOKUNMA:
- Motor crate'leri.
- references/_tools/build_catalog.py'nin zorunlu alanları; katalog doğrulaması sıfır hatayla kalmalı.
- docs/yol-haritasi.md §6'da yalnızca P6 satırı.

KURALLAR:
- Her indirme ve kurulum için önce sor.
- Kendi dalında commit at; push yok.
- ADR'ler 0048–0049 (paylaşılan notta `coordinator-adr-ranges.md`).

BİTTİ (yol haritası P6):
- 0001 ve 0007'nin görünüm ölçümleri kayıtlı ve betikle yeniden üretilebiliyor.
- Motorun gren ve gradyanı (T04) bu değerlere karşı test edilebilecek biçimde tanımlı.
- Görünüm token'ı önerisi ve ADR yazıldı.
- scripts/check.sh all yeşil.

Sonunda kısa rapor ver: en önemli sayılar, emin olmadıkların, P7 için notların.
```
