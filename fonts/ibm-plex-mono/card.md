# IBM Plex Mono · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden mono: durum şeritleri (T02), kod, ölçü etiketleri.
- **Karakter ve kullanım:** Strateji belgesinde tanımlı değil; A2.2 test föyünden sonra yazılacak.
- **Önerilen eşleşme:** Teknik ve hassas: Roboto Serif başlık, IBM Plex Mono etiket.

## Notlar

- Lisansta saklı font adı (RFN) var: “Plex”.
- latn/TRK için `locl` yok, ama f+i ligatürü de yok; Türkçe için risk görülmedi.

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

- **Kaynak:** [IBM/plex](https://github.com/IBM/plex) @ `71f558992315a12ca1f06a2215d57962a1992162`
- **Lisans:** `LICENSE.txt`, SHA-256 `7e6b2818edbd8f6a01ae80641cc8f16a51080d08fb4e532be3a0b6f74adb07da`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): “Plex”
  - Copyright © 2017 IBM Corp. with Reserved Font Name "Plex"

#### `IBM Plex Mono Var-Roman.ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `7e514ee3a359d82b2f572751dc2184f380a72160299c040b4c978a7093013743` |
| Ad, stil, sürüm | IBM Plex Mono Var · Regular · Version 1.000 |
| Eksenler | `wght` 100–700 (varsayılan 400) |
| Adlı örnekler | 8 |
| Glif sayısı | 1207 |
| Metrikler (UPM 1000) | x-yüksekliği 516, büyük harf 698; typo 780/-220/300, hhea 1025/-275/0, win 1025/275, USE_TYPO_METRICS **hayır** |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | **hayır** |
| `liga` ile f+i ligatürü | yok |
| Yunan · Kiril (temel, bilgi) | 1/56 · 66/66 |

#### `IBM Plex Mono Var-Italic.ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `6242bbf32814be87c33a7f2eeaed2bdc90ea0088dac25be712ba7fe8981bd6d4` |
| Ad, stil, sürüm | IBM Plex Mono Var · Italic · Version 1.000 |
| Eksenler | `wght` 100–700 (varsayılan 400) |
| Adlı örnekler | 8 |
| Glif sayısı | 1187 |
| Metrikler (UPM 1000) | x-yüksekliği 516, büyük harf 698; typo 780/-220/300, hhea 1025/-275/0, win 1025/275, USE_TYPO_METRICS **hayır** |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | **hayır** |
| `liga` ile f+i ligatürü | yok |
| Yunan · Kiril (temel, bilgi) | 1/56 · 66/66 |

<!-- verify:end -->
