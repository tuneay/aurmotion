# IBM Plex Sans · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden sans: arayüz metni, etiketler.
- **Karakter ve kullanım:** Strateji belgesinde tanımlı değil; A2.2 test föyünden sonra yazılacak.
- **Önerilen eşleşme:** Sıcak ve güvenilir: Newsreader başlık, IBM Plex Sans metin.

## Notlar

- Lisansta saklı font adı (RFN) var: “Plex”. Değiştirilmiş sürüm bu adı taşıyamaz; alt kümeleme notu için Source Serif 4 kartına bakın.
- Fontta `liga` ile f+i ligatürü var ama latn/TRK için `locl` yok. Türkçe metinde ligatür, i'yi ı'dan ayıran noktayı gizleyebilir. A2.2 test föyünde "fi" görsel olarak kontrol edilmeli; gerekirse Türkçe metinde `liga` şekillendirmede kapatılır.
- Genişlik ekseni 85–100.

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

#### `IBM Plex Sans Var-Roman.ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `3ed3ea3b1b3854afdf3306e9ab60773ec03cd7466bf0017131c166d943408713` |
| Ad, stil, sürüm | IBM Plex Sans Var · Regular · Version 3.000 |
| Eksenler | `wght` 100–700 (varsayılan 400), `wdth` 85–100 (varsayılan 100) |
| Adlı örnekler | 16 |
| Glif sayısı | 1025 |
| Metrikler (UPM 1000) | x-yüksekliği 516, büyük harf 698; typo 1025/-275/0, hhea 1025/-275/0, win 1025/275, USE_TYPO_METRICS **hayır** |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | **hayır** |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 56/56 · 66/66 |

#### `IBM Plex Sans Var-Italic.ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `ad691c8be9352a5c024e3d158856b3a073841280347c25bfba2ce75cc349b7ad` |
| Ad, stil, sürüm | IBM Plex Sans Var · Italic · Version 3.000 |
| Eksenler | `wght` 100–700 (varsayılan 400), `wdth` 85–100 (varsayılan 100) |
| Adlı örnekler | 16 |
| Glif sayısı | 1017 |
| Metrikler (UPM 1000) | x-yüksekliği 516, büyük harf 698; typo 1025/-275/0, hhea 1025/-275/0, win 1025/275, USE_TYPO_METRICS **hayır** |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 128/128 |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | **hayır** |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 56/56 · 66/66 |

<!-- verify:end -->
