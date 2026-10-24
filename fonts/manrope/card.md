# Manrope · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (2026-10-24, kurucunun isteğiyle eklendi); 5–7. adımlar bekliyor.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden sans: arayüz metni, etiketler.
- **Karakter ve kullanım:** Yumuşak, geometrik, modern (kurucunun notu, 2026-10-24). Tek değişken dosya; italiği yok.
- **Önerilen eşleşme:** Bekliyor; hareket kişiliğine göre kalibrasyonla belirlenir (`tipografi-stratejisi.md` §4).
- **Yaygınlık:** Girişim sitelerinde çok yaygın. Sistem bu aileyi varsayılan yapmaz; portföy sınırı uygulanır (`tipografi-stratejisi.md` §6, `TYP-09`).

## Notlar

- Tek değişken dosya, italiği yok. Vurgu italikle yapılamaz; sahte italik yasak (`tipografi-stratejisi.md` §5, 10. kural). Vurgu ağırlık ya da renkle yapılır.
- `wght` 200–800, varsayılan örnek 200 (ExtraLight). Belgedeki ağırlık her zaman açıkça yazılmalı.
- ₺ var. Türkçe eksiksiz, `locl` TRK var, f+i riski yok.
- Latin Genişletilmiş-A 115/128. Eksikler: Ĕ ĕ Ĭ ĭ Ĳ ĳ ĸ Ŀ ŀ ŉ Ŏ ŏ ſ. Felemenkçe IJ bağlı harfi ve Katalanca orta noktalı L yok.
- Yunan 56/56, Kiril 66/66.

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

- **Kaynak:** [google/fonts](https://github.com/google/fonts) @ `b31870aff700ab7a1d74fa0c6887d95beb9e0037`
- **Lisans:** `OFL.txt`, SHA-256 `58172e0c0fac2cda8a37b348164bb55e44b0e69051e557e92b1d3f6910141f7b`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2018 The Manrope Project Authors (https://github.com/googlefonts/manrope)

#### `Manrope[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `3ae11c49db0455a3cc33e37d380f20fdb8c7f8b41dc07625c177e3d87a9d6ae6` |
| Ad, stil, sürüm | Manrope · ExtraLight · Version 4.505 |
| Eksenler | `wght` 200–800 (varsayılan 200) |
| Adlı örnekler | 7 |
| Glif sayısı | 742 |
| Metrikler (UPM 2000) | x-yüksekliği 1080, büyük harf 1440; typo 2132/-600/0, hhea 2132/-600/0, win 2132/600, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 115/128 (eksik: U+0114, U+0115, U+012C, U+012D, U+0132, U+0133, U+0138, U+013F, U+0140, U+0149, U+014E, U+014F, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 56/56 · 66/66 |

<!-- verify:end -->
