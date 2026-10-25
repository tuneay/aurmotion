# Kullanıcı iş akışları: workflow'larla motion üretimi

> **Durum:** Öneri. **Onaylanmadı; kurucu inceliyor (2026-10-25).** Hiçbir madde karar değildir. Mevcut belgeler, ADR'ler ve yol haritası değiştirilmedi; taslak ADR yazılmadı.
> **Hazırlayan:** Araştırma oturumu, 2026-10-25. Kod yazılmadı.
> **Kanıt düzeyleri:** **[ölçüm]** biz ya da bağımsız biri ölçtü. **[standart]** yayımlanmış standart ya da hesap. **[öneri]** satıcı sayfası ya da ikincil kaynak. **[görüş]** bu oturumun yargısı; deneyle doğrulanmalı. `FELSEFE.md` ilke 3.
> **Soru:** Kullanıcılar video motion üretimi için kendi iş akışlarını kurabilsin. Hangi hizmetler sunulabilir, aurmotion'da bir iş akışı ne olmalı ve felsefeyle nerede çatışır?
> **Girdiler:** Aynı gün yazılmış dört araştırma notu ([`research_notes/Motion designer gözünden özellik haritası/`](../arastirma/research_notes/Motion%20designer%20gözünden%20özellik%20haritası/): `ai_motion_tools_landscape.md` §5 ve §7, `demand_formats_scale.md` §3, `motion_designer_craft_workflow.md` §3, `aurmotion_internal_inventory.md` §4 ve §6) ve 2026-10-25 tarihli web taraması (düğüm tabanlı araçlar bu notlarda yoktu).

---

## 0. Özet

**Tek cümlede:** Pazarda iş akışı, piksel üreten modelleri zincirleyen bir düğüm tuvali ve bu tuvali basit bir forma çeviren "uygulama modu" demek. aurmotion'da ise iş akışı **niyet belgesi üzerinde çalışan bir operasyon dizisi** olabilir: deterministik, artımlı, kanıt taşıyan, kalite kapılı ve marka kilitli. Şablon galerisi değil.

| # | Öneri | Neden | Kanıt |
|---|---|---|---|
| **İ1** | İş akışı, belge sürümü alıp belge sürümü üreten adımlar dizisidir; her adım sürüm ağacına bir commit ve bir kapı raporu bırakır | Determinizm, artımlılık ve hash kanıtı akışa bedavaya gelir; piksel zincirleri bunu veremez | [görüş] |
| **İ2** | Akış süreci taşır, kimliği taşımaz | Şablon slop'u (`MRK-03/06/09`) ve ürün takası testi (ADR 0054) | [görüş] |
| **İ3** | Kuran ve çalıştıran ayrımı: kuran tam erişimle kurar, çalıştıran yalnızca açılan yuvaları görür | Pazarın asıl değeri burada (ComfyUI App Mode, Weave) | [öneri] + [görüş] |
| **İ4** | Varsayılan yüzey doğal dille kurmak; görünüm düğüm tuvali değil, dikey adım listesi ve yelpaze | Bizde akışlar tek belge üzerinde, çoğu doğrusal | [görüş] |
| **İ5** | Akış CI'ı: akışın yeni sürümü sabit örnek girdilerde eskisini yenmeden yayına çıkmaz | Cırcır kuralı (ilke 1); determinizm bunu mümkün kılar | [görüş] |
| **İ6** | Tetikli akışlar öneri dalında biter; kendiliğinden yayın yok | L3 tabanı, onay ilkesi | [görüş] |

---

## 1. Pazarda ne var

| Desen | Kimler | Ne öğretiyor | Kanıt |
|---|---|---|---|
| **Düğüm tuvalleri** | Runway Workflows (Ekim 2025), Figma Weave (eski Weavy), Krea Nodes, Freepik Spaces (Kasım 2025), Flora | Görsel, video ve ses modellerini zincirliyorlar. Bağlantılar tiplidir (Runway: metin, görsel, ses, video). Çıktı pikseldir; aynı akış tekrar çalışınca başka sonuç gelir | [öneri] |
| **Akıştan uygulamaya** | ComfyUI App Mode, App Builder ve ComfyHub (10 Mart 2026); Weave "From Workflow to Tool"; Krea Apps | Kuran hangi girdi ve çıktıların görüneceğini seçer, gerisi grafikte kilitli ve gizli kalır. Tek bağlantı akışı, yerleşimi ve bağları taşır; çalıştıran grafiği görmez | [öneri] |
| **Doğal dille akış** | Runway Agent'ın `/Workflow` becerisi (24 Temmuz 2026) | Akış anlatılarak kurulur, çalıştırılır ve düzenlenir; elle düğüm düzenleme de kalır | [öneri] |
| **Şablon + veri render'ı** | Plainly, Templater Bot (Sheets ya da JSON'u izleyip render alır), Shotstack, Creatomate, Bannerbear (MCP'li), Remotion | Önce birinin After Effects ya da editör şablonu kurması gerekir. Render emtiadır: çıktı dakikası yaklaşık 5¢ ile 6$ arası | [öneri] |
| **Kurumsal yönetişim** | Adobe GenStudio, Celtra, Storyteq, The Brief | Kilitli marka katmanı, adlandırılmış yuvalar, harfiyen yasal metin, onay durumları, çok pazarlı sürümleme | [öneri] |
| **Tek tık uygulamalar** | Higgsfield (80'den fazla uygulama; günde yaklaşık 4 milyon video) | Akışın son kullanıcıya görünen hali çoğu zaman tek düğmeli bir araçtır | [öneri] |

**Ortak zayıflıklar** [görüş]:
1. Piksel zincirleri deterministik değil. Tek satırı değiştirip gerisini bit bit aynı tutmak mümkün değil.
2. Şablonlar yuva değiştirir ama yerleşimi ve zamanlamayı çözmez. Almanca ve Fransızcanın %20–30 uzaması ya da sağdan sola diller kalite kontrolde elle yakalanır ([öneri], `demand_formats_scale.md` §3).
3. Akışın içinde kalite kapısı yok. Kapı varsa (GenStudio) marka sesi, erişilebilirlik ve mevzuat içindir; hareket kalitesi ölçülmez.
4. "Marka" renk, font ve logodan ibaret; hareket kimliği yok (`ai_motion_tools_landscape.md` §5).
5. Kalıp kurmak hâlâ insan işi. Plainly'nin deyişiyle önce birinin şablonu kurması gerekir.

---

## 2. Temel fikir: belge üzerinde operasyon dizisi (İ1)

Akıştaki her adım bir belge sürümü alır, yeni bir sürüm üretir ve bir kapı raporu verir. Pikseller adımlar arasında taşınmaz; render, akışın bir adımıdır. Sonuçları [görüş]:

- **Determinizm:** Aynı akış sürümü, aynı girdiler ve aynı motor her seferinde aynı biti verir. Bu, motorun zaten test edilen sözleşmesidir.
- **Artımlılık:** Veri kaynağında tek satır değişince yalnızca etkilenen çekimler yeniden çözülür ve render edilir. Render grafiğinde düğüm başına önbellek anahtarı zaten var ([`render-mimarisi.md`](../render-mimarisi.md) §2). Farklı en-boy oranları ayrı bir yeniden çözümdür, değişmeyen düğümler önbellekten gelir (§10.2). Hash raporu geri kalanın değişmediğini kanıtlar.
- **Ucuz tekrar:** En-boy, süre ya da dil için yeniden çözmek ve veri yuvası doldurmak yapay zekâ gerektirmez. İlk film tasarımdır ve pahalıdır; akışın sonraki çalıştırmaları yeniden çözümdür ve ucuzdur. Notlardaki fiyat bulgusuyla uyumlu: render neredeyse bedava, para muhakemede ([öneri], `demand_formats_scale.md` §3). Kredi modeli buna göre iki kademeli düşünülebilir.
- **İçeride kalite kapısı:** Her çıktı L3 tabanından geçer. Geçemeyen varyant teslim edilmez, "ilgi bekliyor" listesine düşer.

**Örtük akışlar zaten planda.** [`urun-akisi.md`](../urun-akisi.md)'deki Akış B (yeni film), D (varyasyon motoru), F (yaşayan video), H (çıktı profilleri ve çoklu teslimat) ve I (performans geri bildirimi) birer iş akışıdır. Kullanıcı iş akışları bunları kaydedilebilir, birleştirilebilir ve paylaşılabilir hale getirmek olur; yeni bir motor değil, mevcut olanların genellemesi.

**Altyapı da hazır yönde.** Üretim akışları için Temporal seçili: dayanıklı, yeniden denenebilir, insan onayı bekleyebilen akışlar ([`teknoloji-yigini.md`](../teknoloji-yigini.md); [`veri-mimarisi.md`](../veri-mimarisi.md)'de `jobs` ve `job_steps`). Kullanıcı iş akışının bir çalıştırması, bir Temporal akışına eşlenebilir.

---

## 3. Sunulabilecek hizmetler

| Tür | Örnek | aurmotion'ın farkı [görüş] |
|---|---|---|
| **Veriden seri üretim** | Ürün kataloğu, etkinlik konuşmacıları, haftalık metrik özeti, iş ilanları | Niyet belgesinin kendisi şablondur; ayrı bir şablon kurma adımı yoktur. Sar/doldur zamanlaması uzun metni taşır, okuma penceresi korunur. `GRS-16` kapısı ekrandaki sayıları kaynak satırla karşılaştırır |
| **Paket ve türev** | Tek filmden LinkedIn + Instagram + YouTube; 60/30/15 sn; TR/EN/DE; A/B açılışlar | Kırpma değil yeniden yerleşim; uzayan dilde zamanlama yeniden çözülür. Akış D'nin kaydedilmiş hali |
| **Olay tetikli** | GitHub sürüm notundan özellik filmi taslağı; Figma değişince öneri dalı; yeni blog yazısından tanıtım | Her zaman öneri dalında biter (İ6). Akış F'nin genellemesi |
| **Seri format** | Haftalık ürün güncellemesi, aylık yatırımcı özeti | Yapı ve imza anı kilitli, içerik döner. Kimlik tekrar eder, gramer etmez: çeşitlilik cezası grameri izler |
| **Yaratıcı keşif** | Altı rotalık turnuva; logodan imza anı keşfi (P9); "bu videonun tekniğiyle, bizim markamızla"; brief → moodboard → stil kareleri → hikâye panosu → animatik | Klasik motion hattı, her aşamada insan kapısıyla. Emsalden yalnızca teknik alınır |
| **Gece çalışan yönetmen** | Sistem mevcut bir filmin şampiyonunu geceleri yenmeye çalışır, sabah öneri dalları açar | "Daha iyisi nerede?" sorusunun ürünleşmiş hali. Kredi tavanı kullanıcıdadır |
| **Ajans süreci** | Brief → 3 rota → müşteri seçer → animatik → onay → üretim → en fazla 2 revizyon turu → teslim | Her revizyonda hash raporu; kapsam kayması görünür. Onaylanan sürüm kilitlenir (Akış E) |
| **Teslim ve uyum** | Çıktı profilleri, kodlama sonrası kalite kontrolü, platform güvenli alanları, altyazı, flaş ve kontrast | Teslimden önce otomatik kapı ([`render-mimarisi.md`](../render-mimarisi.md) §12) |

**Bilerek dışarıda bırakılan:** Kişiye özel satış videosu (alıcının adı, şirket logosu). Teknik olarak veriden seri üretimin bir hali, ama üçüncü tarafların logoları lisans kaydı ister; kaydı olmayan varlık filme giremez. Ayrı bir hukuk ve lisans incelemesi olmadan önerilmez.

**Talep tarafı:** Talep tek kahraman videodan çok sayıda kısa varyanta kayıyor; sosyal video ve explainer en çok üretilen türler ([öneri], `demand_formats_scale.md` §1). Bu, veriden seri üretim ile paket ve türev akışlarını öne çıkarır.

---

## 4. Bir iş akışının anatomisi

```
tetik → girdiler → yapay zekâ adımı → kapı → insan onayı → yelpaze (9:16, 1:1, TR, EN) → kapı → teslim
```

| Parça | İçerik |
|---|---|
| **Tetik** | Elle; takvim; veri kaynağı değişimi; dış olay (webhook); S3'te API ya da MCP |
| **Girdiler** | Brief; sabitlenmiş marka kiti sürümü; veri kaynağı; varlıklar (lisans kayıtlı); emsal |
| **Yapay zekâ adımı** | Yönetmen, rota, çekim ajanı, eleştirmen. Kredi harcar; önce tahmin gösterilir, onayla rezerve edilir |
| **Deterministik adım** | Yeniden çözüm (en-boy, süre, dil), veri yuvası doldurma, render, kodlama. Ucuzdur, yapay zekâ gerektirmez |
| **İnsan adımı** | Seç, onayla, yorumla. Temporal'ın bekleme yeteneğiyle |
| **Kapı** | L1–L4; ürün takası testi; marka testi; veri eşleşmesi (`GRS-16`). Geçemeyen dal durur ve insana döner |
| **Akış biçimi** | Doğrusal adımlar; yelpaze (her satır, her format, her dil); toplama (paket); koşul (kapı sonucu) |
| **Çıktı** | Belge sürümleri, render'lar, paket, paylaşım bağlantısı. Dış hedefe (Drive, YouTube vb.) gönderim onay ister |
| **Çalıştırma raporu** | Kredi dökümü, kapı sonuçları, önceki çalıştırmaya göre hash farkı |

---

## 5. Kuran ve çalıştıran ayrımı (İ3)

ComfyUI App Mode ve Weave'in "From Workflow to Tool" özelliği aynı şeyi gösteriyor: Değer, akışı kuranla çalıştıranı ayırmakta. Kuran grafiği kurar ve hangi girdilerin görüneceğini seçer; çalıştıran düğüm öğrenmek istemeyen müşteri ya da ekip arkadaşıdır ([öneri], ComfyUI blogu).

aurmotion'daki karşılığı [görüş]:
- **Kuran** (motion designer, ajans, markanın tasarım lideri): Tam erişimle kurar. Yalnızca bazı yuvaları açan bir form yayımlar: metin, veri, dil, süre, format.
- **Çalıştıran** (pazarlamacı, satış ekibi, müşteri): Formu doldurur, sonucu inceler ve onaylar.
- **Kilitler:** Belge modelinde yol kilitleri zaten var (`spec/02-belge-modeli.md` §9: kilitli yol ya da yol öneki ve kilidin nedeni). Bugün kilit yapay zekâ ajanlarını bağlıyor. Çalıştırana yetki sınırı vermek için kilidin role göre de bağlaması gerekir; bu yeni bir kavramdır ve bir ADR ister. "Kim hangi yolu değiştirebilir" birinci sınıf olur.

**İş modeli:** Ajans markanın hareket sistemini ve akış setini bir kez kurar (retainer); marka ekibi akışları çalıştırır (kredi). Kısacası **hizmet olarak motion sistemi**. Bu, Akış E'deki ekip ve rollerle (sahip, editör, yorumcu) birleşir.

---

## 6. Yüzey (İ4)

- **Varsayılan, doğal dille kurmak.** Örnek: "Her sürüm notunda 30 saniyelik özellik filmi yap, 9:16 ve 16:9, Türkçe ve İngilizce, onaya bana gönder." Beyin bir akış taslağı çıkarır; kullanıcı adımları görür ve düzeltir. Runway aynı yöne Temmuz 2026'da gitti ([öneri]).
- **Görünüm: dikey adım listesi ve yelpaze.** Shortcuts, GitHub Actions ve Linear otomasyonlarına yakın. Rakiplerin grafiğe ihtiyacı var, çünkü farklı modelleri ve medya tiplerini zincirliyorlar. Bizde akış tek belge üzerinde bir dizi; çoğu doğrusal artı yelpaze [görüş]. Sade ve premium arayüz ilkesiyle de uyumlu ([`tasarim-sistemi.md`](../tasarim-sistemi.md)).
- **Uzman yüzeyi:** Akış, film yazım SDK'sında kod olarak yazılabilir (ADR 0051). Uzman modu S2'de.
- **Dış erişim:** API ve MCP; `urun-akisi.md`'de S3.

---

## 7. Felsefeyle çatışmalar ve korkuluklar

**Şablon slop'u (İ2).** Canva tipi "sabit görünüm, metni değiştir" şablonu `MRK-03/06/09` ve ürün takası testine (ADR 0054) aykırı; bir çekim ürün adı değiştirildiğinde hâlâ geçerliyse reddedilir. Önerilen kural [görüş]:
- Akış **süreci** taşır (adımlar, kapılar, yelpaze, onaylar), **kimliği** taşımaz.
- Marka içinde kimlik kilitlenebilir. Markalar arası paylaşılan bir akış, kimliği çalıştıranın marka kitinden yeniden türetir.
- İmza anı ve marka imza primitifleri başka markaya önerilmez (ADR 0029).
- Kullanım sayacı ve çeşitlilik cezası (ADR 0054) akışlara da uygulanır; marka kimliği seçimleri muaftır.

**Cırcır kuralı akışlara (İ5).** Kuran akışı değiştirince sistem eski ve yeni sürümü sabit örnek girdilerde çalıştırır; farkı, kapı skorlarını ve hash raporunu gösterir. Yeni sürüm eskisini kör karşılaştırmada yenemiyorsa yayına çıkmaz. Piksel araçlarında aynı girdi aynı çıktıyı vermediği için bu yapılamaz; bizde yapılabilir [görüş].

**Kendiliğinden yayın yok (İ6).** Tetikli akış öneri dalında biter. Dış bir hedefe gönderim, yayın ve paylaşım kullanıcı onayı ister. "L3'ün altı görünmez" ilkesi otomatik akışlarda da geçerlidir.

**Maliyet.** 1000 satırlık bir iş: önce tahmin, onayla rezerv, akış başına ve dönem başına bütçe tavanı; adım bazında kredi dökümü (`urun-akisi.md` §12).

**Lisans.** Veriyle gelen her görsel, logo ve font lisans kaydı ister. Kaydı olmayan varlıkta adım durur ve insana döner.

**Veri doğruluğu.** `GRS-16` (veriyle uyuşmayan sayı, grafik ya da tarih) veriden üretimde otomatik kapıdır.

**Sadelik.** Düğüm spagettisi sıradan kullanıcıya gösterilmez; tuval varsa uzman modunda kalır.

---

## 8. Terim çakışması

Kullanıcıya görünecek ad henüz yok ve dört terim dolu:

| Terim | Bugünkü anlamı |
|---|---|
| tarif | SDK koreografi fonksiyonu (`leadFollow`, `revealSettle`; `mimari.md` §3.3) |
| düğüm | Belge ağacının ve render grafiğinin düğümü |
| iş akışı | Temporal üretim akışı (`teknoloji-yigini.md`) |
| akış | Ürün akışları A–I (`urun-akisi.md`) |

Aday: **hat** (üretim hattı); adımları **adım**, tek bir çalıştırma **koşu** ya da **çalıştırma**. Karar kurucuda; benimsenirse `CLAUDE.md` §8 sözlüğüne eklenir.

---

## 9. Yol haritasında nereye oturabilir (karar değil)

| Sürüm | İçerik |
|---|---|
| **S1** | Varyasyon motoru ve çıktı profilleri ilk hazır akışlardır. A9 bugün tek satır ve bitti tanımı yok ([`yol-haritasi.md`](../yol-haritasi.md)); ilk iş, Akış B, D ve H'yi tek bir akış soyutlamasında modellemek olabilir |
| **S2** | Kaydedilmiş paketler; veriden seri üretim; onay zincirleri; yaşayan video (tetikli akış); akış CI'ı |
| **S3** | Form yayını (kuran ve çalıştıran); topluluk paylaşımı; API ve MCP; performans döngüsü |

**Benimsenirse dokunulacak yerler:** `urun-akisi.md` (yeni akış ve sürüm etiketleri), `mimari.md`, `veri-mimarisi.md` (`jobs`, `job_steps` ve akış tanımlarının saklanması), `spec/02-belge-modeli.md` §9 (role bağlı kilit), `CLAUDE.md` §8 (terim). Olası ADR'ler: akışın veri modeli ve deterministik çalıştırma sözleşmesi; role bağlı kilit; paylaşılan akışlarda kimlik kuralı (ADR 0029 ve 0054'ün uzantısı). Sıra her zamanki gibi: önce belge, sonra ADR, en son yol haritası.

---

## 10. Açık sorular (kurucuya)

1. **Hedef kim?** Kuran ve çalıştıran yapısındaki ajans mı, tek başına çalışan pazarlamacı mı? Yüzey, fiyat ve sıra buna göre değişir.
2. **Veriden seri üretim S1'e çekilsin mi?** Talep çok sayıda kısa varyanta kayıyor; ama S1 kapsamı zaten geniş.
3. **Kamuya açık akış paylaşımı olsun mu?** Slop riski yüzünden yalnızca marka ve ekip içinde de kalabilir. Primitive pazar yeri (S3) ile birleşip birleşmeyeceği de açık.
4. **Ad:** "hat" mı, başka bir terim mi?

---

## 11. Kaynaklar

Web taraması, 2026-10-25. Satıcı ve ikincil kaynaklar [öneri] düzeyindedir.

- Runway: [Introduction to Workflows](https://help.runwayml.com/hc/en-us/articles/45763528999699-Introduction-to-Workflows) · [VP Land: Runway Launches Node Based Workflows](https://www.vp-land.com/p/runway-launches-node-based-workflows) · [Runway, X: Workflows in Runway Agent](https://x.com/runwayml/status/2080649234672439389) · [Digg](https://digg.com/tech/epc6m2rq)
- ComfyUI: [From Workflow to App](https://blog.comfy.org/p/from-workflow-to-app-introducing) · [GlobeNewswire, 2026-03-10](https://www.globenewswire.com/news-release/2026/03/10/3253141/0/en/ComfyUI-Launches-App-Mode-App-Builder-and-ComfyHub-Enabling-Anyone-to-Run-AI-Workflows-Without-Touching-a-Node-Graph.html) · [App mode belgesi](https://docs.comfy.org/interface/app-mode)
- Figma Weave: [weave.figma.com](https://weave.figma.com/) · [UX Magic incelemesi](https://uxmagic.ai/blog/figma-weave-review)
- Krea: [Nodes belgesi](https://docs.krea.ai/user-guide/features/nodes) · [Top node-based AI workflow apps](https://www.krea.ai/blog/top-node-based-ai-workflow-apps)
- Freepik Spaces: [Spaces'e giriş](https://tr.freepik.com/ai/docs/introduction-to-spaces) · [BetaNews, 2025-11-03](https://betanews.com/2025/11/03/freepik-launches-freepik-spaces-to-power-real-time-ai-visual-creation-and-collaboration/)
- Flora ve tuval karşılaştırması: [Chase Jarvis](https://chasejarvis.com/blog/best-generative-ai-canvas-apps/)
- Higgsfield: [Özellik rehberi (satıcı)](https://geo.higgsfield.ai/higgsfield-ai-features-full-guide-2026) · [OpenAI müşteri hikâyesi](https://openai.com/index/higgsfield)
- Şablon ve veri render'ı, kurumsal yönetişim: `demand_formats_scale.md` §3'teki kaynaklar ([Plainly](https://www.plainlyvideos.com/pricing), [Shotstack](https://shotstack.io/pricing/), [Bannerbear](https://www.bannerbear.com/pricing/), [Adobe GenStudio](https://business.adobe.com/products/genstudio/performance-marketing.html))
