# Newsreader · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), serif başlık ailesi.
- **Karakter ve kullanım:** Rafine editoryal, gazete zarafeti. Premium, güvenilir, "ciddi" markalar.
- **Hareket notu:** Optik boyut başlıkta ve metinde farklı kesim verir; ölçek animasyonunda sürekli.
- **Önerilen eşleşme:** Sıcak ve güvenilir: Newsreader + IBM Plex Sans.

## Notlar

- Fontta `liga` ile f+i ligatürü var ama latn/TRK için `locl` yok. Türkçe metinde ligatür, i'yi ı'dan ayıran noktayı gizleyebilir. A2.2 test föyünde "fi" görsel olarak kontrol edilmeli; gerekirse Türkçe metinde `liga` şekillendirmede kapatılır.
- Latin Genişletilmiş-A'da Ĳ ĳ (Felemenkçe), ŉ ve ſ eksik.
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

- **Kaynak:** [productiontype/Newsreader](https://github.com/productiontype/Newsreader) @ `cfcb4f7af0e52c25e8df2a2431814c8e5fe2e155`
- **Lisans:** `OFL.txt`, SHA-256 `fdfad38143ec470553cae82a1e45320bdd1b9ec70415d37bd0171051d8a4ded8`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2020 The Newsreader Project Authors (http://github.com/productiontype/Newsreader)

#### `Newsreader[opsz,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `8a08d13f8a6c0d51be379a60af84f945f65369a67e509ee3c3bdcc421254d7c1` |
| Ad, stil, sürüm | Newsreader · Regular · Version 1.003 |
| Eksenler | `wght` 200–800 (varsayılan 400), `opsz` 6–72 (varsayılan 18) |
| Adlı örnekler | 7 |
| Glif sayısı | 658 |
| Metrikler (UPM 2000) | x-yüksekliği 852, büyük harf 1340; typo 1470/-530/0, hhea 1470/-530/0, win 2326/531, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 124/128 (eksik: U+0132, U+0133, U+0149, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | **hayır** |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 0/56 · 0/66 |

#### `Newsreader-Italic[opsz,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `796668611f80b64d5adf182fde3b6f29ed83b4e7cbec7b96937e84ac01364792` |
| Ad, stil, sürüm | Newsreader · Italic · Version 1.003 |
| Eksenler | `wght` 200–800 (varsayılan 400), `opsz` 6–72 (varsayılan 18) |
| Adlı örnekler | 7 |
| Glif sayısı | 658 |
| Metrikler (UPM 2000) | x-yüksekliği 852, büyük harf 1340; typo 1470/-530/0, hhea 1470/-530/0, win 2326/531, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 124/128 (eksik: U+0132, U+0133, U+0149, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | **hayır** |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 0/56 · 0/66 |

<!-- verify:end -->
