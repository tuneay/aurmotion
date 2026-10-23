# 0014. Referans videoları depo dışında, özetleri depoda

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`references/README.md`](../../references/README.md)

## Bağlam

`references/` altında 7 adet `source.mp4` var; toplam yaklaşık 192 MB. Bunlar üçüncü tarafların telifli işleri.

Aynı klasördeki kırılımlar, `meta.json` dosyaları, kontak föyleri ve hareket ölçümleri ise küçük ve bizim analizimiz.

Kütüphane büyüyecek (P4). CI'ın videolara ihtiyacı yok; katalog doğrulaması yalnızca `meta.json` dosyalarını okur.

## Değerlendirilen seçenekler

- **Git LFS:** Videolar depoyla birlikte gezer. Ama depo uzağa itildiğinde telifli içerik de oraya gider; LFS kotası ve bant genişliği harcanır.
- **Depo dışında, özetler depoda:** Depo küçük kalır. Videoların yedeği ayrıca alınmalıdır.

## Karar

- **Videolar depoya girmez.** `.gitignore` şunları dışarıda bırakır:
  - `references/*/*/source.*`
  - `references/_inbox/*`
- **Özetler depodadır.** Her videonun SHA-256 özeti `references/sources.sha256` dosyasında tutulur. Doğrulama:

  ```bash
  cd references && shasum -a 256 -c sources.sha256
  ```

- **Yeni referans işlenirken** videonun özeti bu dosyaya eklenir.
- **Depoda kalanlar:** kırılım, `meta.json`, kontak föyü ve ölçümler.

## Sonuçlar

- **Kazanç:**
  - Telifli içerik uzak depoya gitmez.
  - Bir ölçümün hangi dosyadan alındığı özetle kanıtlanabilir. P3'teki ses ölçümü doğrulaması bunu kullanır.
- **Bedel:**
  - Videolar şu an yalnızca bu makinede duruyor; yedeği depo dışında alınmalı.
  - Videoya ihtiyaç duyan testler, video yoksa açık bir mesajla atlanmalı.
- **Yeniden açma koşulu:** Bulut kurulduğunda (A8) videolar aynı manifestle özel bir S3 kovasına taşınabilir.
