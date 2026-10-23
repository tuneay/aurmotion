# Young Serif · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), serif başlık ailesi.
- **Karakter ve kullanım:** Kalın, dost canlısı display. Tüketici ürünleri, sıcak markalar.
- **Hareket notu:** Belgede tek ağırlık yazıyordu; doğrulanan 6.002 sürümü değişken (wght 300–700) ve italikli. Hareket artık ağırlıkla da yapılabilir; not A2.2 hareket testinde yeniden yazılacak.
- **Önerilen eşleşme:** Henüz başlangıç eşleşmesi yok (`tipografi-stratejisi.md` §4); kalibre edilecek.

## Notlar

- `tipografi-stratejisi.md` §3'teki "statik" bilgisi eskiydi; doğrulama kaydına göre düzeltildi.
- Değişken fontun varsayılan örneği wght 300 (Light). Motor eksen değerlerini her zaman açıkça vermeli; varsayılan örneğe güvenilmez.
- Temel Yunan ve Kiril alfabesi yok.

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

- **Kaynak:** [noirblancrouge/YoungSerif](https://github.com/noirblancrouge/YoungSerif) @ `8a6c3ceeed5e52bd77b0dfad6b76e99096b9fd4b`
- **Lisans:** `OFL.txt`, SHA-256 `737d8d343b674c6894f373de71a044b6782c130f2aebf180933d63ddf7a3dc19`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2023 The Young Serif Project Authors (https://github.com/noirblancrouge/YoungSerif)

#### `Young-Serif[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `1171a770b099b47fd0af6848d9901bbd6efb02a0953b6ea8ba36facfcbf12700` |
| Ad, stil, sürüm | Young Serif · Light · Version 6.002 |
| Eksenler | `wght` 300–700 (varsayılan 300) |
| Adlı örnekler | 5 |
| Glif sayısı | 1363 |
| Metrikler (UPM 1000) | x-yüksekliği 440, büyük harf 660; typo 930/-275/0, hhea 930/-275/0, win 1150/275, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 4/56 · 0/66 |

#### `Young-Serif-Italic[wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `9dfb28cebf5103710df998f108827a01d17370530285d68113dde3ce9e7b1013` |
| Ad, stil, sürüm | Young Serif · Light Italic · Version 6.002 |
| Eksenler | `wght` 300–700 (varsayılan 300) |
| Adlı örnekler | 5 |
| Glif sayısı | 1518 |
| Metrikler (UPM 1000) | x-yüksekliği 440, büyük harf 660; typo 930/-275/0, hhea 930/-275/0, win 1150/275, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 4/56 · 0/66 |

<!-- verify:end -->
