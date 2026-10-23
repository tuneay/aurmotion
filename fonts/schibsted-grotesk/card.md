# Schibsted Grotesk · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden sans: arayüz metni, etiketler.
- **Karakter ve kullanım:** Strateji belgesinde tanımlı değil; A2.2 test föyünden sonra yazılacak.
- **Önerilen eşleşme:** Henüz başlangıç eşleşmesi yok (`tipografi-stratejisi.md` §4); kalibre edilecek.

## Notlar

- Ağırlık ekseni 400'den başlar.
- Latin Genişletilmiş-A'da yalnızca ſ eksik.
- Kiril yok.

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

- **Kaynak:** [schibsted/schibsted-grotesk](https://github.com/schibsted/schibsted-grotesk) @ `d485f61f105e1b3935f4d21dfb4d371359798603`
- **Lisans:** `OFL.txt`, SHA-256 `3b4f3063b6ac7c1e403e2c4a5e8ef3a58190ff83ed7b15af66511858699139ce`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2023 The Schibsted-Grotesk Project Authors (https://github.com/schibsted/schibsted-grotesk)

#### `SchibstedGrotesk[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `6ceeadf6be8e1fd7687011c7fa38ed0edd1abe967a0b73d97caec183552e823d` |
| Ad, stil, sürüm | Schibsted Grotesk · Regular · Version 1.100;gftools[0.9.25] |
| Eksenler | `wght` 400–900 (varsayılan 400) |
| Adlı örnekler | 6 |
| Glif sayısı | 583 |
| Metrikler (UPM 2048) | x-yüksekliği 1080, büyük harf 1440; typo 2000/-528/0, hhea 2000/-528/0, win 2502/568, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 127/128 (eksik: U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 8/56 · 0/66 |

#### `SchibstedGrotesk-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `b49fedb6f3a2ff9b43e13351888641505dc8e5f300941e597eecbc3f52ba357b` |
| Ad, stil, sürüm | Schibsted Grotesk · Italic · Version 1.100;gftools[0.9.25] |
| Eksenler | `wght` 400–900 (varsayılan 400) |
| Adlı örnekler | 6 |
| Glif sayısı | 583 |
| Metrikler (UPM 2048) | x-yüksekliği 1080, büyük harf 1440; typo 2000/-528/0, hhea 2000/-528/0, win 2502/568, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 127/128 (eksik: U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 8/56 · 0/66 |

<!-- verify:end -->
