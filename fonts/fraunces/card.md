# Fraunces · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), serif başlık ailesi.
- **Karakter ve kullanım:** Yumuşak, ifadeli "eski stil" display; sıcak ve kişilikli. Cesur editoryal, sıcak ve oyuncu markalar.
- **Hareket notu:** SOFT ekseni (sert → yumuşak) canlandırılabilir: bir imza anı adayı.
- **Önerilen eşleşme:** Cesur ve editoryal: Fraunces + Bricolage Grotesque.

## Notlar

- Değişken fontun varsayılan örneği wght 900, opsz 9, SOFT 0, WONK 1 (Black, en küçük optik boyut). Motor eksen değerlerini her zaman açıkça vermeli; varsayılan örneğe güvenilmez.
- Latin Genişletilmiş-A'da yalnızca ŉ (U+0149, Unicode'da kullanımdan kalkmış) ve ſ (U+017F, uzun s; arkaik) eksik.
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

- **Kaynak:** [undercasetype/Fraunces](https://github.com/undercasetype/Fraunces) @ `7ccdec31c6028118dce3e47fe864e3744460371d`
- **Lisans:** `OFL.txt`, SHA-256 `bdf4c22802eaf804f998195871c6b8938aac2ac14b2d78a8bd66a6f1eced833b`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2018 The Fraunces Project Authors (https://github.com/undercasetype/Fraunces)

#### `Fraunces[SOFT,WONK,opsz,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `0776a870a0856b296e11639505ac0cf9be5e7800bb1849dfa21a1bd182455fc0` |
| Ad, stil, sürüm | Fraunces · Black · Version 1.003 |
| Eksenler | `opsz` 9–144 (varsayılan 9), `SOFT` 0–100 (varsayılan 0), `wght` 100–900 (varsayılan 900), `WONK` 0–1 (varsayılan 1) |
| Adlı örnekler | 6 |
| Glif sayısı | 698 |
| Metrikler (UPM 2000) | x-yüksekliği 964, büyük harf 1400; typo 1956/-510/0, hhea 1956/-510/0, win 2340/609, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 126/128 (eksik: U+0149, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 0/56 · 0/66 |

#### `Fraunces-Italic[SOFT,WONK,opsz,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `8a7191f26ca546c39cb9e68cbf66a0a107b9ad6153c718c716a13523ee9cdb0c` |
| Ad, stil, sürüm | Fraunces · Black Italic · Version 1.003 |
| Eksenler | `opsz` 9–144 (varsayılan 9), `SOFT` 0–100 (varsayılan 0), `wght` 100–900 (varsayılan 900), `WONK` 0–1 (varsayılan 1) |
| Adlı örnekler | 6 |
| Glif sayısı | 698 |
| Metrikler (UPM 2000) | x-yüksekliği 940, büyük harf 1400; typo 1956/-510/0, hhea 1956/-510/0, win 2340/609, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 126/128 (eksik: U+0149, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | var |
| Yunan · Kiril (temel, bilgi) | 0/56 · 0/66 |

<!-- verify:end -->
