# EB Garamond · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), serif başlık ailesi.
- **Karakter ve kullanım:** Klasik kitap sesi. Edebi, kültürel, eğitim.
- **Hareket notu:** Uzun metin kartlarında güçlü.
- **Önerilen eşleşme:** Henüz başlangıç eşleşmesi yok (`tipografi-stratejisi.md` §4); kalibre edilecek.

## Notlar

- Roman ve italik dosyaların sürümü farklı (1.002 ve 1.001); ikisi de depodaki aynı commit'ten.
- Ağırlık ekseni 400'den başlar.
- Yunan ve Kiril var.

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

- **Kaynak:** [octaviopardo/EBGaramond12](https://github.com/octaviopardo/EBGaramond12) @ `106a4a6d377987459ae5e68673a4570f13b957fb`
- **Lisans:** `OFL.txt`, SHA-256 `058611bd968817d532cedeab6acaa055e882d365a88523df00e7917ad7a0f704`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2017 The EB Garamond Project Authors (https://github.com/octaviopardo/EBGaramond12); Copyright 2025 Deborah Khodanovich (RCS citation glyphs)

#### `EBGaramond[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `684fcc0db2239b43497341d596d68422ea60ef7522cf2e857071ad84e4ade2a4` |
| Ad, stil, sürüm | EB Garamond · Regular · Version 1.002 |
| Eksenler | `wght` 400–800 (varsayılan 400) |
| Adlı örnekler | 5 |
| Glif sayısı | 3247 |
| Metrikler (UPM 1000) | x-yüksekliği 400, büyük harf 650; typo 1007/-298/0, hhea 1007/-298/0, win 1047/390, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 56/56 · 66/66 |

#### `EBGaramond-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `b76b365299331ddff5f8077648ef3b6fbb67f3bd15bebb955a42c6e57904aed0` |
| Ad, stil, sürüm | EB Garamond · Italic · Version 1.001 |
| Eksenler | `wght` 400–800 (varsayılan 400) |
| Adlı örnekler | 5 |
| Glif sayısı | 3075 |
| Metrikler (UPM 1000) | x-yüksekliği 400, büyük harf 650; typo 1007/-298/0, hhea 1007/-298/0, win 1047/390, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 56/56 · 66/66 |

<!-- verify:end -->
