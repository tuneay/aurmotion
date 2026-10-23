# JetBrains Mono · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden mono: durum şeritleri (T02), kod, ölçü etiketleri.
- **Karakter ve kullanım:** Strateji belgesinde tanımlı değil; A2.2 test föyünden sonra yazılacak.
- **Önerilen eşleşme:** Henüz başlangıç eşleşmesi yok (`tipografi-stratejisi.md` §4); kalibre edilecek.

## Notlar

- ₺ (U+20BA) glifi yok. Türkçe fiyat metni bu aileyle tek başına dizilemez; ₺ geçen metinde yedek font kuralı gerekir (A2.2).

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

- **Kaynak:** [JetBrains/JetBrainsMono](https://github.com/JetBrains/JetBrainsMono) @ `19371302b95d218af43299bce79ddbddd0bc364d`
- **Lisans:** `OFL.txt`, SHA-256 `a76abf002c49097d146e86740a3105a5d00450b1592e820a1109a8c5680cd697`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono)

#### `JetBrainsMono[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `3cfafa86e28b87184d592fef82846e8c10cb48653c62efcda34f082da225ec34` |
| Ad, stil, sürüm | JetBrains Mono · Regular · Version 2.305 |
| Eksenler | `wght` 100–800 (varsayılan 400) |
| Adlı örnekler | 8 |
| Glif sayısı | 1754 |
| Metrikler (UPM 1000) | x-yüksekliği 550, büyük harf 730; typo 1020/-300/0, hhea 1020/-300/0, win 1165/400, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | **hayır** |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | yok |
| Yunan · Kiril (temel, bilgi) | 56/56 · 66/66 |

#### `JetBrainsMono-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `c5c2a1d29297d2a40ec4a0114447c6b7a1477678ab2d9aa4b755356e1a02cead` |
| Ad, stil, sürüm | JetBrains Mono · Italic · Version 2.305 |
| Eksenler | `wght` 100–800 (varsayılan 400) |
| Adlı örnekler | 8 |
| Glif sayısı | 1741 |
| Metrikler (UPM 1000) | x-yüksekliği 550, büyük harf 730; typo 1020/-300/0, hhea 1020/-300/0, win 1165/400, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | **hayır** |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | yok |
| Yunan · Kiril (temel, bilgi) | 56/56 · 66/66 |

<!-- verify:end -->
