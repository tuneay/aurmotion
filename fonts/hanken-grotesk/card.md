# Hanken Grotesk · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden sans: arayüz metni, etiketler.
- **Karakter ve kullanım:** Strateji belgesinde tanımlı değil; A2.2 test föyünden sonra yazılacak.
- **Önerilen eşleşme:** Lüks ve dramatik: Bodoni Moda başlık, Hanken Grotesk metin.

## Notlar

- ₺ (U+20BA) glifi yok. Türkçe fiyat metni bu aileyle tek başına dizilemez; ₺ geçen metinde yedek font kuralı gerekir (A2.2).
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

- **Kaynak:** [marcologous/hanken-grotesk](https://github.com/marcologous/hanken-grotesk) @ `eff37d18946b018ad239cf5fd3992db5d19b82a0`
- **Lisans:** `OFL.txt`, SHA-256 `e02ccb89a86839b22feff7872ff5cc355cc0f58318d29eee20e2cf83a612f16d`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2021 The Hanken Grotesk Project Authors (https://github.com/marcologous/hanken-grotesk)

#### `HankenGrotesk[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `7efbb61ee55ecf02207271500a40b63cf1c4450f3cc924af6ab99d5a4e2b2cf1` |
| Ad, stil, sürüm | Hanken Grotesk · Regular · Version 3.014;Glyphs 3.1.1 (3134) |
| Eksenler | `wght` 100–900 (varsayılan 400) |
| Adlı örnekler | 9 |
| Glif sayısı | 775 |
| Metrikler (UPM 1000) | x-yüksekliği 493, büyük harf 697; typo 1000/-303/0, hhea 1000/-303/0, win 1000/303, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 127/128 (eksik: U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | **hayır** |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 56/56 · 0/66 |

#### `HankenGrotesk-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `f93209e6cd4991dbddc5c58866a53e2238633a19e7f70a8a1b4e2efcb6d84fd0` |
| Ad, stil, sürüm | Hanken Grotesk · Italic · Version 3.014;Glyphs 3.1.1 (3134) |
| Eksenler | `wght` 100–900 (varsayılan 400) |
| Adlı örnekler | 9 |
| Glif sayısı | 775 |
| Metrikler (UPM 1000) | x-yüksekliği 493, büyük harf 697; typo 1000/-303/0, hhea 1000/-303/0, win 1000/303, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 127/128 (eksik: U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | **hayır** |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 56/56 · 0/66 |

<!-- verify:end -->
