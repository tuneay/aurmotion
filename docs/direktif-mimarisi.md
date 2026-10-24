# Direktif Mimarisi: Programı "Eğitmek"

> Bizim için "eğitmek", Claude'un ağırlıklarını değiştirmek değil, **programın bilgisini temiz, katmanlı, sürümlü ve ölçülen bir yapıda kurmak** demek. Bilgi şu dört yerde yaşar:
> 1. **Direktifler:** Ajanların ne olduğu, ne yaptığı ve nasıl yaptığı.
> 2. **Kütüphaneler:** Primitifler, teknik kartları, referanslar.
> 3. **Şemalar:** IR, yama ve eleştiri formatları.
> 4. **Değerlendirme setleri:** Doğruyu yanlıştan ayırmanın ölçüsü.
>
> Bu dördünü iyileştirdiğimizde ve her iyileştirmeyi ölçtüğümüzde, sistem "öğrenmiş" olur.

---

## 1. Yedi katman

Her ajan çağrısı aşağıdaki katmanlardan **bu sırayla** kurulur. Sıra rastgele değil: en kalıcı katman en başta. Bu hem anlamsal bir hiyerarşi (üstteki katman alttakini bağlar) hem de prompt önbelleklemesi için en verimli dizilim.

| # | Katman | İçerik | Değişme sıklığı | Kaynak |
|---|---|---|---|---|
| 1 | **Anayasa** | Felsefe, 13 ilke, slop tanımı | Çok nadir | `FELSEFE.md` |
| 2 | **Zanaat el kitabı** | Hareket ilkeleri, tipografi, ses, anti-slop kuralları, sayısal varsayılanlar | Ayda bir | `directives/craft/` |
| 3 | **Rol direktifi** | Ajanın görevi, girdileri, çıktı şeması, kalite çıtası, yasakları, örnekleri | Haftada bir | `directives/roles/` |
| 4 | **Kütüphane kartları** | İlgili primitive ve teknik kartları; SDK tarifleri (`mimari.md` §3.3) | Kütüphane büyüdükçe | `references/techniques.md`, primitive kayıtları, tarif kütüphanesi `packages/recipes` (kart kodun içinde; `directives/recipes/README.md`, [ADR 0066](adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md)) |
| 5 | **Proje kilidi** | Marka token'ları, stil kilidi, proje kuralları (düzenleme hafızasından) | Proje boyunca sabit | Proje verisi |
| 6 | **Emsaller** | Seçilen 2–3 referansın kırılımı ve kontak föyü | Proje boyunca sabit | `references/` |
| 7 | **Görev** | Bu çekim veya bu düzenleme; telemetri ve eleştiri özetleri | Her çağrıda | Çalışma anı |

**Önbellek stratejisi:** 1–3 tüm projelerde ortak olduğu için uzun ömürlü önbellek alır. 4–6 bir proje boyunca sabittir ve o proje içinde önbellekten okunur. Yalnızca 7 her çağrıda yeniden işlenir. Maliyet ve gecikmedeki asıl kazanç buradan gelir. 5 ve 6, marka kurulumunda bir kez derlenen **marka paketinin** parçasıdır (`mimari.md` §3.2): kimlik, ustalaştırılmış bileşenler, imza primitifleri, tarifler ve bu katmanların önbellekli ön eki tek hash'le taşınır; her film ondan başlar. Beyin servisinde (A4.2, [ADR 0075](adr/0075-arac-yuzeyi-ve-onbellek-duzeni.md)) 1–2 sistemin ilk bloğudur ve bütün rollerde aynı baytlardır; 3 ikinci bloktur; 4–6 ilk kullanıcı mesajının ilk bloğudur; her biri bir saatlik önbellek kesitiyle kapanır.

**Çatışma kuralı:** Üst katman alttakini bağlar. Proje kilidi (5) zanaat el kitabının (2) bir varsayılanını değiştirebilir; örneğin bir marka gerçekten zıplayan yaylar istiyor olabilir. Ama hiçbir katman anayasayı (1) delemez. Örneğin "dokunulmayan piksel değişmez" kuralı hiçbir projede gevşemez.

---

## 2. Klasör yapısı

```
FELSEFE.md                        ← katman 1, tek kaynak
directives/                       ← A4.1'de açıldı; harita ve sürümleme directives/README.md'de
  constitution.md                 ← katman 1'in ajan talimatı hali (FELSEFE'den türetilir, testle bağlı)
  craft/                          ← katman 2
    motion.md                     hareket ilkeleri, süre/easing/yay varsayılanları
    typography.md                 hiyerarşi, okuma süresi, kinetik tipografi kuralları, kalıp listesi
    sound.md                      nefes→vuruş, SFX ve miks kuralları
    composition.md                tek odak, boşluk, kadraj, süreklilik
    anti-slop.md                  ölçülebilir yasaklar (linter'ın kaynağı; kural kodları ve kanıt düzeyleri docs/arastirma/01-… §8'den)
  roles/                          ← katman 3
    director.md
    art-director.md
    motion-designer.md
    editor.md
    critic.md                     altı boyut tek direktifte; boyut başına ayrılma A4.4'te gerekirse
    judge.md                      kör ikili karşılaştırma (ADR 0053)
    sound-designer.md             A5 ile
  recipes/README.md               tarif kütüphanesinin yeri: packages/recipes, kart kodun içinde
  schemas/README.md               şemalar üretilir, burada kopya yok (packages/types/src/agent.ts)
  lexicon/feel.json               his sözlüğü: "premium" → parametre vektörü (A9, tasarımcılar tanımlar)
  ci/                             direktif CI'ı: manifest, brief'ler, değerlendirme, cırcır (§4)
  calibration/                    hakem kalibrasyon düzeneği (ADR 0053)
references/                       ← katman 4 ve 6 (bkz. references/README.md)
evals/                            ← A4.3; directives/ci onun en küçük halidir
  golden/                         emsaller, en iyi çıktılarımız, slop örnekleri
  suites/                         rol başına test senaryoları ve beklenen davranış
```

**Şemalar** `directives/` altında yaşamaz: ajan çıktılarının tipleri Rust'ta (`crates/atelier-perception/src/agent.rs`) tanımlanır ve `packages/types`'a üretilir ([ADR 0016](adr/0016-rust-tiplerinden-typescript-ve-json-schema.md), [ADR 0066](adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md)). Hareket şartnamesi tek tiptir: yönetmen plan, analizör ölçüm, eleştirmen eleştiri olarak aynı `MotionSpec`'i doldurur; fark bir eleştiri listesidir (`mimari.md` §3.5).

---

## 3. Bir rol direktifinin anatomisi

Her rol direktifi aynı iskeletle yazılır (başlıklar İngilizce: Identity, Inputs, Output, Quality bar, Principles, Examples, Self-check; test sırayı denetler):

1. **Kimlik ve amaç:** Bu ajan kim, hangi sonuçtan sorumlu?
2. **Girdiler:** Neyi alır, hangi formatta?
3. **Çıktı:** Şema bağlantısı. Serbest metin değil, yapılandırılmış çıktı.
4. **Kalite çıtası:** Hangi L seviyesini garanti eder? Hangi linter ve eleştirmenlerden geçecek?
5. **İlkeler:** Ne yapar, ne yapmaz. **Her kural gerekçesiyle yazılır.** Model, gerekçesini bildiği kuralı yeni durumlara doğru genelleyebilir; çıplak bir yasağı ise yalnızca harfiyen uygular.
6. **Örnekler:** En az bir iyi ve bir kötü çıktı, nedenleriyle.
7. **Öz kontrol:** Teslimden önce kendine soracağı kısa liste.

**Dil:** Direktifler İngilizce yazılır; model talimatı İngilizce daha iyi ölçülür ve betiğin yüzeyi İngilizcedir. Filmin dili ayrıdır: `narrative_contract`, `intent`, `product_truth`, `because` ve kopya `film.language`'de yazılır ve her rol direktifi bunu söyler (kurucu kararı, 2026-10-24; [ADR 0065](adr/0065-direktif-bicimi-ve-surumleme.md)). Belgeler ve README'ler Türkçe kalır.

**Yazım üslubu:** Büyük harfle bağırmak ("ASLA!!!") ve aşırı talimat yığmak yeni modellerde kaliteyi düşürür; model katılaşır. Direktifler sakin, net ve gerekçeli yazılır. Kesin sınırlar (anayasa, şema) zaten kod tarafında zorlanıyor. Direktif, bunun yerine **muhakemeyi** şekillendirir.

---

## 4. Bir direktifin yaşam döngüsü (direktif CI)

```
öneri → eval setinde koş → mevcut sürümle kör karşılaştır → (yendiyse) yayın + sürüm etiketi
```

- Direktifler kod gibi sürümlenir. Her üretim, hangi direktif sürümleriyle yapıldığını kaydeder. Kötü bir sonucun hangi direktif değişikliğinden çıktığını geriye doğru izleyebiliriz.
- **Cırcır kuralı direktiflere de uygulanır:** Yeni sürüm, eval setinde eskisini yenemezse yayına girmez.
- **Kural budaması:** Her kuralın, onu gerekli kılan bir eval vakası olmalıdır. Vakası olmayan kural silinir. Direktifler zamanla şişmez, keskinleşir.
- **Kalibrasyon kapısı:** Eleştirmen direktifleri için cırcır, altın sette insan sıralamasıyla uyumdur; eşiği geçmeyen eleştirmen sürümü yayına girmez. Kör karşılaştırmanın kendisi de protokole bağlıdır: iki sıra, yazarı görmeyen yargıç, önceden yazılmış güç ([ADR 0053](adr/0053-hakem-protokolu.md)).
- **İlk hali (A4.1, [ADR 0066](adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md)):** `directives/ci` beş brief'i (`spec/ornekler`'in belgeleri, beklenen altın hash ya da 04'ün reddi) bir yazardan geçirir: `tsc` tanısı, SDK derlemesi, kabul hattı, beklenti. Yazar A4.2'ye kadar fikstürdür; A4.2'den beri bir de model yazar vardır (yönetmen çekim listesini, hareket tasarımcısı betiği tek geçişte yazar; ölçü kabul, çünkü model altın baytları bilemez; raporlar köken kaydıyla `directives/ci/reports/`'ta, [ADR 0075](adr/0075-arac-yuzeyi-ve-onbellek-duzeni.md) §11). Set hash'i ve rol pinleri manifesttedir; kural kodları araştırma raporuna, zanaat sayıları kaynağına karşı denetlenir. `ratchet` iki raporu `improved`, `tied`, `regressed` okur; `tied` kanıt değildir, kör karşılaştırma karar verir. Düzenek `directives/README.md`'de.

---

## 5. Öğrenme döngüsü: deneyim direktife nasıl dönüşür?

```
Kullanıcı seçimleri / retler / düzeltmeler / tasarımcı yorumları
            │
            ▼
   Tercih kaydı (yapılandırılmış)
            │
            ▼
   Periyodik "direktif retrosu": tekrarlayan desenler bulunur
            │
   ┌────────┼────────────┬───────────────┬──────────────┐
   ▼        ▼            ▼               ▼              ▼
 yeni kural yeni örnek  yeni/iyileşmiş  his sözlüğü    yeni eval
 (craft/)   (roles/)    primitive       güncellemesi   vakası
            │
            ▼
   Direktif CI → yalnızca ölçülen iyileşmeler yayına girer
```

**Referanstan direktife akış:**

```
yeni video → references/_inbox/ → kırılım → teknik kartı
   → çıta A/B ise: primitive adayı + zanaat el kitabına desen
   → çıta C ise: anti-slop kuralı + slop müzesi (eleştirmen kalibrasyonu)
```

---

## 6. Neden bu yapı "çok temiz"?

- **Tek kaynak:** Her bilgi tek bir yerde yaşar. Felsefe `FELSEFE.md`'de, teknikler `references/techniques.md`'de, kurallar `directives/craft/`'ta. Kopya bilgi yoktur, dolayısıyla çelişki de yoktur.
- **Ayrık sorumluluk:** Kesin sınırlar kodda (şema, linter, regresyon koruması), muhakeme direktifte, zevk eval setinde.
- **Ölçülebilirlik:** Ölçülmeyen değişiklik yayına girmez.
- **İzlenebilirlik:** Her çıktının hangi direktif, primitive ve emsal sürümleriyle üretildiği bilinir.
- **Büyüme:** Yeni bir referans, yeni bir rol ya da yeni bir kural eklemek yapıyı bozmaz; yalnızca ilgili klasöre bir dosya eklenir.
