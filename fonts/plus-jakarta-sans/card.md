# Plus Jakarta Sans · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (2026-10-24, kurucunun isteğiyle eklendi); 5–7. adımlar bekliyor.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden sans: arayüz metni, etiketler.
- **Karakter ve kullanım:** Geometrik, dost canlısı, modern (kurucunun notu, 2026-10-24).
- **Önerilen eşleşme:** Bekliyor; hareket kişiliğine göre kalibrasyonla belirlenir (`tipografi-stratejisi.md` §4).
- **Yaygınlık:** Girişim sitelerinde çok yaygın. Sistem bu aileyi varsayılan yapmaz; portföy sınırı uygulanır (`tipografi-stratejisi.md` §6, `TYP-09`).

## Notlar

- `wght` 200–800, roman ve italik.
- ₺ var. Türkçe eksiksiz, `locl` TRK var, f+i riski yok.
- Latin Genişletilmiş-A 126/128. Yalnızca arkaik ŉ ve ſ eksik.
- Yunan yok, Kiril yok. Glif sayısı 1188.

## Bekleyen alanlar

| Kart alanı | Durum |
|---|---|
| Metrikler ve optik boyut eşlemesi | Font metrikleri ve eksen aralıkları aşağıda ölçüldü. Puntodan eksen değerine eşleme bekliyor (test föyü). |
| İzin verilen ağırlıklar | Eksen aralığı aşağıda. İzinli alt küme bekliyor (hareket testi, tasarımcı onayı). |
| Boyuta göre aralık tablosu | Bekliyor (test föyü). |
| Hareket halindeki en küçük güvenli punto | Bekliyor (hareket testi, kılcal titreme ölçümü). |
| Portföy kullanım oranı | Bekliyor: henüz render edilmiş proje yok. |
| §7.5 statik test föyü | Bekliyor (motorla çizilebilir: `type_sheet` örneği, `fonts/README.md`). |
| §7.6 hareket testi | Bekliyor. |
| §7.7 tasarımcı onayı | Bekliyor. |

## Doğrulama kaydı

Ayrıntı: [`verification.json`](verification.json).

<!-- verify:begin -->

_Bu blok `fonts/_tools/verify.py` tarafından üretilir; elle düzenlenmez._

- **Kaynak:** [tokotype/PlusJakartaSans](https://github.com/tokotype/PlusJakartaSans) @ `18d1cd2f7ea10481919d2f05c1f7064b7307fc26`
- **Lisans:** `OFL.txt`, SHA-256 `995c7199cab65954f545996326755daee7b63cc6b42b06c13da1f9502ab08a99`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2020 The Plus Jakarta Sans Project Authors (https://github.com/tokotype/PlusJakartaSans)

#### `PlusJakartaSans[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `89b3fb38aa0d275d7a731d0d817a4f1622b316b4d7fbdedcf02ee9099ff68bc8` |
| Ad, stil, sürüm | Plus Jakarta Sans · Regular · Version 2.071;gftools[0.9.30] |
| Eksenler | `wght` 200–800 (varsayılan 400) |
| Adlı örnekler | 7 |
| Glif sayısı | 1188 |
| Metrikler (UPM 1000) | x-yüksekliği 536, büyük harf 745; typo 1038/-222/0, hhea 1038/-222/0, win 1296/356, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 126/128 (eksik: U+0149, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 3/56 · 0/66 |

#### `PlusJakartaSans-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `9529eb888668b6a3c6dd75b6341a2fc5263fb6c9e788822e6117c29dd9e8b115` |
| Ad, stil, sürüm | Plus Jakarta Sans · Italic · Version 2.071;gftools[0.9.30] |
| Eksenler | `wght` 200–800 (varsayılan 400) |
| Adlı örnekler | 7 |
| Glif sayısı | 1188 |
| Metrikler (UPM 1000) | x-yüksekliği 536, büyük harf 745; typo 1038/-222/0, hhea 1038/-222/0, win 1296/356, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 126/128 (eksik: U+0149, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 3/56 · 0/66 |

<!-- verify:end -->
