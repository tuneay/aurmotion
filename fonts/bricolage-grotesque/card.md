# Bricolage Grotesque · yazı ailesi kartı (taslak)

- **Durum:** Taslak. Doğrulamanın 1–4. adımları tamam (P2); 5–7. adımlar bekliyor (A2.2). Kütüphaneye henüz girmedi.
- **Rol:** Çekirdek kütüphane (katman A), eşlik eden sans: arayüz metni, etiketler.
- **Karakter ve kullanım:** Strateji belgesinde tanımlı değil; A2.2 test föyünden sonra yazılacak.
- **Önerilen eşleşme:** Cesur ve editoryal: Fraunces başlık, Bricolage Grotesque metin.

## Notlar

- Latin Genişletilmiş-A'da 25 kod noktası eksik; en önemlileri Esperanto harfleri (Ĉ Ĝ Ĥ Ĵ Ŝ), Ţ ţ ve Katalanca Ŀ ŀ. Kapsamı en dar aile.
- İtalik yok.
- Değişken fontun varsayılan örneği wght 800, opsz 96, wdth 100. Motor eksen değerlerini her zaman açıkça vermeli; varsayılan örneğe güvenilmez.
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

- **Kaynak:** [ateliertriay/bricolage](https://github.com/ateliertriay/bricolage) @ `84745e5b96261ae5f8c6c856e262fe78d1d6efdd`
- **Lisans:** `OFL.txt`, SHA-256 `4b5a7d8f37f5602621c8a8d7358a6a2e71317e6c231c661e15aef0275d3e07ba`
  - OFL 1.1 metniyle birebir: evet · Saklı font adı (RFN): yok
  - Copyright 2022 The Bricolage Grotesque Project Authors (https://github.com/ateliertriay/bricolage)

#### `BricolageGrotesque[opsz,wdth,wght].ttf`

| Alan | Değer |
|---|---|
| SHA-256 | `413e7357809ddd12fd80a96a8a396de0e401638d4acd3cb3e37532f0472ac682` |
| Ad, stil, sürüm | Bricolage Grotesque · 96pt ExtraBold · Version 1.001;gftools[0.9.33.dev8+g029e19f] |
| Eksenler | `opsz` 12–96 (varsayılan 96), `wght` 200–800 (varsayılan 800), `wdth` 75–100 (varsayılan 100) |
| Adlı örnekler | 7 |
| Glif sayısı | 597 |
| Metrikler (UPM 1000) | x-yüksekliği 528, büyük harf 660; typo 930/-270/0, hhea 930/-270/0, win 1160/400, USE_TYPO_METRICS evet |
| Türkçe (18 harf) | 18/18 |
| Latin Genişletilmiş-A | 103/128 (eksik: U+0108, U+0109, U+0114, U+0115, U+011C, U+011D, U+0124, U+0125, U+012C, U+012D, U+0134, U+0135, U+0138, U+013F, U+0140, U+0149, U+014E, U+014F, U+015C, U+015D, U+0162, U+0163, U+0166, U+0167, U+017F) |
| Temel Latin · Latin-1 harfleri | 95/95 · 62/62 |
| ₺ (U+20BA) | evet |
| `locl` (latn/TRK) | evet |
| `liga` ile f+i ligatürü | yok |
| Yunan · Kiril (temel, bilgi) | 1/56 · 0/66 |

<!-- verify:end -->
