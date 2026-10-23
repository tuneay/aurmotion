# Roboto Serif · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), serif başlık ailesi.
- **Karakter ve kullanım:** Teknik, çok eksenli. Yazılım, veri ve mühendislik markaları.
- **Hareket notu:** GRAD (grade) ekseni metin genişliği değişmeden "kalınlık hissi"ni değiştirir: vurgu, satır yeniden akmadan canlandırılabilir.
- **Önerilen eşleşme:** Teknik ve hassas: Roboto Serif + IBM Plex Mono.

## Notlar

- Kaynak `google/fonts`: tasarımcı deposu `googlefonts/roboto-serif`'te font dosyası yok, yalnızca 64 MB'lık sürüm zip'i var. Fontu Google yaptırdı ve yayımlıyor.
- Kütüphanenin en büyük ailesi: iki dosya 8,6 MB.
- Latin Genişletilmiş-A'da yalnızca ſ eksik.

## Bekleyen alanlar

| Kart alanı | Durum |
|---|---|
| Metrikler ve optik boyut eşlemesi | Font metrikleri ve eksen aralıkları aşağıda ölçüldü. Puntodan eksen değerine eşleme bekliyor (A2.2 test föyü). |
| İzin verilen ağırlıklar | Eksen aralığı aşağıda. İzinli alt küme bekliyor (A2.2 hareket testi, tasarımcı onayı). |
| Boyuta göre aralık tablosu | Bekliyor (A2.2 test föyü). |
| Hareket halindeki en küçük güvenli punto | Bekliyor (A2.2 hareket testi, kılcal titreme ölçümü). |
| Portföy kullanım oranı | Bekliyor: henüz render edilmiş proje yok. |
| §7.5 statik test föyü | Bekliyor (A2.2). |
| §7.6 hareket testi | Bekliyor (A2.2). |
| §7.7 tasarımcı onayı | Bekliyor. |

## Doğrulama kaydı (P2)

Ayrıntı: [`verification.json`](verification.json).

<!-- verify:begin -->

_Bu blok `fonts/_tools/verify.py` tarafından üretilir; elle düzenlenmez._

- **Kaynak:** [google/fonts](https://github.com/google/fonts) @ `e7db6ca603fd4862010383ff17ffd6cc4ffac1c0`
- **Lisans:** `OFL.txt`, SHA-256 `34dbfbb43e0b4fdeef445d77b9ac0b988e5ad7a9bbf16808c97b66c66d51f553`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2020 The Roboto Serif Project Authors (https://github.com/googlefonts/RobotoSerif)

#### `RobotoSerif[GRAD,opsz,wdth,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `351ced75f3851806aa6d846b669361521eb1925cfc530396df9c1a1b77061ddb` |
| Ad, stil, sürüm | Roboto Serif · 20pt Regular · Version 1.008 |
| Eksenler | `wdth` 50–150 (varsayılan 100), `opsz` 8–144 (varsayılan 20), `wght` 100–900 (varsayılan 400), `GRAD` -50–100 (varsayılan 0) |
| Adlı örnekler | 9 |
| Glif sayısı | 1264 |
| Metrikler (UPM 1000) | x-yüksekliği 518, büyük harf 710; typo 927/-244/0, hhea 927/-244/0, win 1048/251, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 127/128 (eksik: U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 4/56 · 66/66 |

#### `RobotoSerif-Italic[GRAD,opsz,wdth,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `695ffbe6bfd0893a8de90b1ea13632e7e838bc7427b818584e1daf82b36b99de` |
| Ad, stil, sürüm | Roboto Serif · 20pt Italic · Version 1.008 |
| Eksenler | `wdth` 50–150 (varsayılan 100), `opsz` 8–144 (varsayılan 20), `wght` 100–900 (varsayılan 400), `GRAD` -50–100 (varsayılan 0) |
| Adlı örnekler | 9 |
| Glif sayısı | 1243 |
| Metrikler (UPM 1000) | x-yüksekliği 518, büyük harf 710; typo 927/-244/0, hhea 927/-244/0, win 1048/251, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 127/128 (eksik: U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 4/56 · 66/66 |

<!-- verify:end -->
