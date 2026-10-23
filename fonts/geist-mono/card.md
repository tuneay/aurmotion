# Geist Mono · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden mono: durum şeritleri (T02), kod, ölçü etiketleri.
- **Karakter ve kullanım:** Strateji belgesinde tanımlı değil; A2.2 test föyünden sonra yazılacak.
- **Önerilen eşleşme:** Kesin ve sakin: Source Serif 4 + Geist + Geist Mono.

## Notlar

- ₺ (U+20BA) glifi yok. Türkçe fiyat metni bu aileyle tek başına dizilemez; ₺ geçen metinde yedek font kuralı gerekir (A2.2).
- Latin Genişletilmiş-A'da 13 kod noktası eksik; Geist'teki eksiklere ek olarak Ĳ ĳ.
- Lisans dosyası Geist ile aynı (`vercel/geist-font` deposundaki `OFL.txt`).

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

- **Kaynak:** [vercel/geist-font](https://github.com/vercel/geist-font) @ `75d647056bcbd9eaba3a14b1b58290d0692685d6`
- **Lisans:** `OFL.txt`, SHA-256 `c683bfbcc7e087f5d37a54ef628f10387c451a83ddc459b151403a164ac46c90`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2024 The Geist Project Authors (https://github.com/vercel/geist-font)

#### `GeistMono[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `87c2aff9723544a9adaea19d92e42a33705c9723624801b6e0224c2206a6af0d` |
| Ad, stil, sürüm | Geist Mono · Regular · Version 1.700 |
| Eksenler | `wght` 100–900 (varsayılan 400) |
| Adlı örnekler | 9 |
| Glif sayısı | 1159 |
| Metrikler (UPM 1000) | x-yüksekliği 530, büyük harf 710; typo 1005/-295/0, hhea 1005/-295/0, win 1088/394, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 115/128 (eksik: U+0114, U+0115, U+012C, U+012D, U+0132, U+0133, U+0138, U+013F, U+0140, U+0149, U+014E, U+014F, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | **hayır** |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | yok |
| Yunan · Kiril (temel, bilgi) | 5/56 · 66/66 |

#### `GeistMono-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `632bed258f849dec44d33b3cd2b0c8399821d530c087ed95ac7131016f7f895f` |
| Ad, stil, sürüm | Geist Mono · Italic · Version 1.700 |
| Eksenler | `wght` 100–900 (varsayılan 400) |
| Adlı örnekler | 9 |
| Glif sayısı | 1148 |
| Metrikler (UPM 1000) | x-yüksekliği 530, büyük harf 710; typo 1005/-295/0, hhea 1005/-295/0, win 1088/394, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 115/128 (eksik: U+0114, U+0115, U+012C, U+012D, U+0132, U+0133, U+0138, U+013F, U+0140, U+0149, U+014E, U+014F, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | **hayır** |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | yok |
| Yunan · Kiril (temel, bilgi) | 5/56 · 66/66 |

<!-- verify:end -->
