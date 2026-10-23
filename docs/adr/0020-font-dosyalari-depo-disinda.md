# 0020. Font dosyaları depo dışında; manifest, lisans ve kartlar depoda

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`fonts/README.md`](../../fonts/README.md), [`tipografi-stratejisi.md`](../tipografi-stratejisi.md) §7

## Bağlam

P2'de çekirdek kütüphanenin 16 ailesi (8 serif, 5 sans, 3 mono) doğrulandı. Değişken TTF'lerin toplamı 19,9 MB. Bunun 8,6 MB'ı tek başına Roboto Serif.

Fontlar telifli. OFL yeniden dağıtıma izin veriyor, ama yalnızca lisans metniyle birlikte ve saklı font adlarına (RFN) uyarak.

Fontlar uygulamayla birlikte gelecek (ADR 0011), A2.2'nin altın kare testleri de onlara ihtiyaç duyacak. CLAUDE.md §9 depoya büyük ya da telifli dosya eklemeyi yasaklıyor.

## Değerlendirilen seçenekler

- **Doğrudan git'e:** Testler ağsız ve kendi kendine yeter. Ama her sürüm yükseltmesi depoyu kalıcı olarak büyütür ve §9 için istisna gerekir.
- **Git LFS:** Dosyalar izlenir ama depo büyümez. Yeni bir araç ve GitHub LFS kotası gerektirir; ADR 0014 bu yüzden LFS'i reddetti.
- **Depo dışında, manifest depoda:** ADR 0014'teki desenin aynısı. Kimlik hash ile depoda kalır, ikili dosya kalmaz.

## Karar

- **Font dosyaları git'e girmez.** `.gitignore` `fonts/*/*.ttf` dosyalarını dışarıda bırakır.
- **`fonts/manifest.json` tek kaynaktır.** Her dosya için:
  - resmi depo
  - sabit commit
  - upstream yolu
  - boyut ve SHA-256
- **`fonts/_tools/fetch.py` dosyaları geri getirir.** İndirdiği her dosyayı manifestle doğrular; eşleşmeyen dosya yazılmaz. Betik yalnızca Python standart kitaplığını kullanır.
- **Depoda kalanlar:**
  - Lisans dosyaları, upstream'deki haliyle (küçük; OFL fontla birlikte taşınmasını ister).
  - Doğrulama kayıtları (`verification.json`) ve yazı ailesi kartları (`card.md`).
  - `INDEX.md` özeti ve iki betik.
- **`verify.py` fontTools 4.60.1 kullanır** (MIT). Sürüm hash'iyle `fonts/_tools/requirements.txt`'te sabittir ve depo dışında bir sanal ortama kurulur. CI'a girmez, çünkü CI'da font yok.
- **Fontlara ihtiyaç duyan her yer** (A2.2 testleri, uygulama paketi, render işçisi) dosyaları `fetch.py` ile ya da aynı manifestle alır, hash'i doğrular. Font yoksa test açık bir mesajla atlanmaz, **başarısız olur**: altın kare fontsuz geçemez.

## Sonuçlar

- **Kazanç:**
  - Depo küçük kalır; §9'a istisna gerekmez.
  - Hangi font dosyasının kullanıldığı hash'le kanıtlanır; render kaydına yazılan dosya hash'i (ADR 0011) manifestteki hash'tir.
- **Bedel:**
  - İlk kurulum ve CI ağ ister; upstream depo silinirse dosya kaybolur. Hash sayesinde bozuk ya da değişmiş dosya sessizce giremez.
  - Kartlardaki üretilen blokların bayatlığı CI'da kontrol edilmez; `verify.py` yerelde yeniden çalıştırılınca fark görünür.
- **Yeniden açma koşulu:** Bulut kurulduğunda (A8) dosyalar aynı manifestle özel bir S3 kovasına aynalanır ve `fetch.py` oradan okur. Upstream'den bir dosya kaybolursa bu aynalama öne çekilir.
