# Cormorant · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), serif başlık ailesi.
- **Karakter ve kullanım:** Zarif, çok yüksek kontrastlı Garamond türevi display. Zarif, sakin, rafine.
- **Hareket notu:** ⚠ Kılcal riski yüksek; yalnızca büyük başlıkta.
- **Önerilen eşleşme:** Henüz başlangıç eşleşmesi yok (`tipografi-stratejisi.md` §4); kalibre edilecek.

## Notlar

- Değişken fontun varsayılan örneği wght 300 (Light). Motor eksen değerlerini her zaman açıkça vermeli; varsayılan örneğe güvenilmez.
- Depoda Garamond, Infant, SC, Unicase ve Upright alt aileleri de var; kütüphaneye yalnızca temel Cormorant alındı.
- Kiril var; temel Yunan alfabesi yok.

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

- **Kaynak:** [CatharsisFonts/Cormorant](https://github.com/CatharsisFonts/Cormorant) @ `016784836d2ad47bc4c62b7f504a0a5875d85aeb`
- **Lisans:** `OFL.txt`, SHA-256 `60700d351cac4650c51f3f9db318d2a420f8b45052dba2715eb5fec41f0f6956`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2015 the Cormorant Project Authors (github.com/CatharsisFonts/Cormorant)

#### `Cormorant[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `7a3143ca31cb6a2ef2a4c3c73197ff743c75a42a93f69af380cece1cb2a587cb` |
| Ad, stil, sürüm | Cormorant · Light · Version 4.001 |
| Eksenler | `wght` 300–700 (varsayılan 300) |
| Adlı örnekler | 5 |
| Glif sayısı | 3241 |
| Metrikler (UPM 1000) | x-yüksekliği 386, büyük harf 625; typo 924/-287/0, hhea 924/-287/0, win 1097/283, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 4/56 · 66/66 |

#### `Cormorant-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `0855673a2d0d67e77bb1924e04cb699365e471a2d0627936e055fd84f0970047` |
| Ad, stil, sürüm | Cormorant · Italic · Version 4.001 |
| Eksenler | `wght` 300–700 (varsayılan 300) |
| Adlı örnekler | 5 |
| Glif sayısı | 1895 |
| Metrikler (UPM 1000) | x-yüksekliği 386, büyük harf 625; typo 924/-287/0, hhea 924/-287/0, win 1097/283, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 4/56 · 66/66 |

<!-- verify:end -->
