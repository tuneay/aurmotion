# DM Sans · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (2026-10-24, kurucunun isteğiyle eklendi); 5–7. adımlar bekliyor.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden sans: arayüz metni, etiketler.
- **Karakter ve kullanım:** Dengeli, minimal, çok yönlü (kurucunun notu, 2026-10-24). `opsz` ekseni var: optik boyut otomatik bağlanabilir (`tipografi-stratejisi.md` §5, 1. kural).
- **Önerilen eşleşme:** Bekliyor; hareket kişiliğine göre kalibrasyonla belirlenir (`tipografi-stratejisi.md` §4).
- **Yaygınlık:** Girişim sitelerinde çok yaygın. Sistem bu aileyi varsayılan yapmaz; portföy sınırı uygulanır (`tipografi-stratejisi.md` §6, `TYP-09`).

## Notlar

- `opsz` 9–40: Optik boyut puntoya otomatik bağlanabilir (`tipografi-stratejisi.md` §5, 1. kural). Varsayılan örnek opsz 9.
- `wght` 100–1000.
- ₺ var. Türkçe eksiksiz, `locl` TRK var, f+i riski yok.
- Latin Genişletilmiş-A 113/128. Eksikler: Ĉ ĉ Ĝ ĝ Ĥ ĥ Ĵ ĵ ĸ ŉ Ŝ ŝ Ŧ ŧ ſ. Esperanto şapkalı harfleri ve Kuzey Sami Ŧ yok.
- Glif sayısı düşük (511). Yunan yok, Kiril yok.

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

- **Kaynak:** [googlefonts/dm-fonts](https://github.com/googlefonts/dm-fonts) @ `4412393b7d2de9fe7a92064c2dce9b5af5d7fd26`
- **Lisans:** `OFL.txt`, SHA-256 `9af36190332437f5ecd09974de43c1f7c77a310a996cdd8ceb25628b458840e1`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2014 The DM Sans Project Authors (https://github.com/googlefonts/dm-fonts)

#### `DMSans[opsz,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `a023f465d2f26d8f56c6e3cac6aece08b7a66eb75b4d75eeef9df838c53c81f6` |
| Ad, stil, sürüm | DM Sans · 9pt Regular · Version 4.004 |
| Eksenler | `opsz` 9–40 (varsayılan 9), `wght` 100–1000 (varsayılan 400) |
| Adlı örnekler | 9 |
| Glif sayısı | 511 |
| Metrikler (UPM 1000) | x-yüksekliği 526, büyük harf 700; typo 992/-310/0, hhea 992/-310/0, win 1012/310, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 113/128 (eksik: U+0108, U+0109, U+011C, U+011D, U+0124, U+0125, U+0134, U+0135, U+0138, U+0149, U+015C, U+015D, U+0166, U+0167, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 1/56 · 0/66 |

#### `DMSans-Italic[opsz,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `822cdecad823054be9f09811a8bf888b62c8b4aefaf54a41986bcd8e814aaf62` |
| Ad, stil, sürüm | DM Sans · 9pt Italic · Version 4.004 |
| Eksenler | `opsz` 9–40 (varsayılan 9), `wght` 100–1000 (varsayılan 400) |
| Adlı örnekler | 9 |
| Glif sayısı | 511 |
| Metrikler (UPM 1000) | x-yüksekliği 526, büyük harf 700; typo 992/-310/0, hhea 992/-310/0, win 1012/310, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 113/128 (eksik: U+0108, U+0109, U+011C, U+011D, U+0124, U+0125, U+0134, U+0135, U+0138, U+0149, U+015C, U+015D, U+0166, U+0167, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 1/56 · 0/66 |

<!-- verify:end -->
