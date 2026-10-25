# aurmotion: Mimari (v0.4)

> Amaç: Claude'un kod yazarak ürettiği motion videoları emsal seviyesine (bkz. `references/`), sonra da onun ötesine taşımak.
> Bu belge `FELSEFE.md` ile birlikte okunur. Felsefe "neden", bu belge "nasıl".
> Devamı: `docs/urun-akisi.md` (kullanıcı akışları ve sürüm planı), `docs/cekirdek-mimari.md` (motor, diller, masaüstü, kararlar), `docs/render-mimarisi.md`, `docs/veri-mimarisi.md`, `docs/tipografi-stratejisi.md`, `docs/cozumler.md` (yetersizliklerin çözümleri), `docs/direktif-mimarisi.md` (programın "eğitimi").
> Kaynaklar: `docs/arastirma/01-motion-design-ve-ai-slop.md`. Parantez içindeki kural kodları (ör. `HRK-10`) oradaki §8 tablosuna işaret eder.
>
> **v0.4 (2026-10-24, mimari sıçrama):** Claude filmi motorun tiplerinden üretilmiş bir TypeScript SDK'sıyla yazar, kod belgeye derlenir (§2, §4; [ADR 0051](adr/0051-film-yazim-sdk.md)). Kodlu primitifin çıktı türleri (§3.3; [ADR 0052](adr/0052-kodlu-primitif-ciktilari.md)). Hareket şartnamesi tek dil: plan, ölçüm ve eleştiri aynı şemada (§3.5). Hakem protokolü (§3.5; [ADR 0053](adr/0053-hakem-protokolu.md)). Iraksama kapısı (§3.6; [ADR 0054](adr/0054-iraksama-kapisi.md)). Marka paketi (§3.2). Gerekçe: [`oneriler/2026-10-mimari-sicrama.md`](oneriler/2026-10-mimari-sicrama.md).
> **v0.3:** Renderer, veri ve tipografi kararları ayrı belgelere taşındı; ara renderer kaldırıldı; fiyatlandırma kredi tabanlı.
> **v0.2 değişiklikleri:** Araştırma bulguları işlendi. Rakip konumlandırması eklendi (§0.1). IR'a `cause`, `role`, `spring`, `product_truth`, `ui_source`, `reduce_motion` ve `genre` alanları eklendi. Apple hizalı hareket token'ları, profil tabanlı ses kuralları ve standart temelli L1 linter'ları eklendi. Renderer kararı çekirdek mimariye taşındı.

---

## 0. Tek paragrafta

Video **bir programdır**. Ama Claude'un serbestçe yazdığı 3000 satırlık bir dosya değil: **yapılandırılmış bir sahne belgesi (Scene IR)**. Bu belge:
- insan ustaların yaptığı **hareket primitifleri kütüphanesinden** parçaları kullanır,
- **tasarım ve hareket token'larıyla** kilitlenir,
- deterministik bir motorla **kare kare render** edilir.

Her render **gözler ve kulaklar** (ölçüm ve görsel eleştiri katmanı) tarafından incelenir. Sonuç mevcut "şampiyon" versiyonu yenemiyorsa yayına çıkmaz. Kullanıcının istediği her değişiklik bu belgeye **cerrahi bir yama** olarak uygulanır: yamanın dokunmadığı tek bir piksel bile değişmez ve bu, kullanıcıya **kanıtıyla** gösterilir.

```
 Brief + marka kiti + varlıklar + emsaller
            │
            ▼
 ┌──────────────────┐   ┌───────────────────┐
 │ 1 YÖNETMEN       │──▶│ 2 SANAT YÖNETMENİ │   hikâye, storyboard, animatik │ token'lar, stil kareleri
 └──────────────────┘   └───────────────────┘
            │                    │
            ▼                    ▼
 ┌─────────────────────────────────────────┐
 │ 3 HAREKET MOTORU                        │   Scene IR ⇄ Primitive kütüphanesi ⇄ Renderer
 │ 4 SES MOTORU                            │   müzik ızgarası, olay tabanlı SFX, miks
 └─────────────────────────────────────────┘
            │ render (önizleme / final)
            ▼
 ┌─────────────────────────────────────────┐
 │ 5 GÖZLER & KULAKLAR                     │   linter'lar, eğri analizi, görsel eleştirmenler
 └─────────────────────────────────────────┘
            │ puan + somut eleştiri
            ▼
 ┌─────────────────────────────────────────┐
 │ 6 İTERASYON MOTORU (şampiyon/rakip)     │──┐ yenemezse geri dön
 └─────────────────────────────────────────┘  │
            │ yendi                            │
            ▼                                  │
 Kullanıcı ◀─▶ 7 CERRAHİ DÜZENLEME ───────────┘
            │
            ▼
 8 BİLGİ & ZEVK KATMANI ◀── her seçim, ret ve düzeltme buraya akar
```

### 0.1 Konumlandırma: Claude Motion taban, aurmotion muhakeme katmanı

Anthropic'in **Claude Motion**'ı (Team ve Enterprise planlarında beta) bizim kullandığımız modelle ve aynı tezle çalışıyor: animasyon kodla yazılıyor, video modeli kullanılmıyor, tek bir eleman değişince gerisi aynı kalıyor, çıktı yalnızca MP4. Remotion becerileri, HyperFrames, Figma Motion ve Canva'nın satın aldığı Cavalry aynı katmanı dolduruyor. **"Kodla animasyon ve tek kelime düzenleme" artık taban.**

aurmotion'ın farkı beş yerde ve hepsi ölçülebilir:

| # | Fark | Nasıl ölçülür |
|---|---|---|
| 1 | **Zanaat tavanı:** Apple hizalı token'lar, imzalı primitifler, kanıt düzeyli linter | §3.5 kural seti, kör test |
| 2 | **Marka sistemi sadakati:** tasarım sisteminden yeniden kurulan gerçek arayüz, markanın kendi motifinden imza anı | Logo kapalı tanıma testi, markalar arası benzerlik (`MRK-06`, `MRK-09`) |
| 3 | **Ses:** standartlara bağlı, olay tabanlı ses motoru | Senkron raporu, loudness profili |
| 4 | **Çok çekimli anlatı ve ritim:** heyecan eğrisi, vuruş ızgarası, süreklilik grafiği | Eleştirmen ve kör test |
| 5 | **Kanıtlanabilir cerrahi düzenleme:** değişen kare aralıkları ve kapsam dışı hash eşitliği | Her düzenlemede hash raporu |

Claude Motion hem rakip hem de **kör testte yenmemiz gereken taban**. Bu, kalite merdiveninin L5 tanımına girdi.

Not: Kasım 2024'te Fable adlı bir motion aracı, 15 milyon dolarlık yatırıma rağmen kapandı. "Yapay zekâ eklentili motion aracı" tek başına yaşamıyor; güçlü bir kalite ya da dağıtım kaması gerekiyor.

---

## 1. Dürüst öz değerlendirme: Claude bir motion designer olarak nerede?

### İyi yaptıklarım
- **Hareket teorisi:** Zamanlama, aralık, easing, örtüşen hareket, Apple tarzı ölçülülük. Koreografiyi kare düzeyinde matematikle kurabilirim. Ama ölçülülük **bilgisi** yetmez: çerçeve varsayılanları bunu sessizce bozar (Remotion'ın varsayılan yayı ≈%16 taşar). Ölçülülük ancak token'larla kilitlenir.
- **Üretim kodu:** Remotion/React, GSAP, Motion Canvas, Three.js, GLSL/WGSL shader, SVG yol morfu, yay fiziği, metni harflere bölme ve maskeleme.
- **Ekran görüntüsünden arayüz:** Bir ekran görüntüsünden animasyona hazır temiz bileşen yazabilirim. Referanslardaki "arayüzü yeniden inşa et" tekniği tam bu.
- **Hikâye ve kopya:** Kısa, keskin sloganlar, anlatı yayı, çekim listesi.
- **Kare analizi:** Kütüphanedeki referans kırılımlarında yaptığım gibi: kontak föyleri, kompozisyon, tipografi, palet.
- **Kurallara sadakat:** Token'lar ve kurallar verildiğinde onlara tutarlı biçimde uyabilirim.

### Bugün yetersiz kaldığım yerler

Her biri bir mimari ihtiyaç doğuruyor (çözümlerin ayrıntısı `docs/cozumler.md`):

| # | Sınır | Sonucu (slop'un kaynağı) | Mimari karşılık |
|---|---|---|---|
| 1 | **Hareketi görmüyorum.** Kareleri görüyorum ama zamanı algılamıyorum | Takılma, çakışma, yanlış tempo fark edilmiyor | Render döngüsü; film şeritleri, onion-skin; **hareket eğrilerinin veri olarak çıkarılması** (§3.5) |
| 2 | **Duymuyorum.** API'de ses girişine güvenmiyoruz | Ses ya hiç yok ya da rastgele | Sesi veriye çevirmek: vuruş ızgarası, olay-SFX eşlemesi, loudness profili, senkron raporu (§3.4) |
| 3 | **Ortalamaya çekim.** Yönlendirme yoksa "ortalama iyi"ye kayıyorum. Bir varsayılanı yasaklayınca ikincisine kayıyorum (Inter → Space Grotesk) | "Akıcı jeneriklik" | Emsal kırılımları, primitive tabanı, slop linter'ı; **portföy düzeyi benzerlik kontrolü** (`MRK-06`); farklı rotalardan çoklu üretim; bilgi taşımayan düzeltme turu yasağı (§3.5, §3.6) |
| 4 | **Uzun serbest kod kırılgan.** 60 sn'lik tek dosya hem bağlamı hem tutarlılığı zorluyor | Düzenleme bir yeri düzeltip başka yeri bozuyor | Scene IR, modüler çekimler, stabil kimlikler, JSON yama (§2, §3.7) |
| 5 | **İlk taslak final değil.** Tek geçişte en iyiyi bulamam | "İdare eder" sonuç | En iyi N varyant, turnuva, şampiyon/rakip döngüsü (§3.6) |
| 6 | **Varlık üretemem.** Fotoğraf, dokulu gradyan ve 3D kodla sınırlı | Düz, plastik görünüm | Shader kütüphanesi (gren, akış), varlık hattı. **Üretken video yalnızca kum havuzunda bir varlıktır** (b-roll plakası, doku döngüsü); metin ve logo her zaman kodla üstte; hiçbir video modeli sert bağımlılık değildir (`GRS-17`) |
| 7 | **Zevk kalibrasyonu yok.** "Güzel" kararım tutarlı değil | Eleştirmen pohpohluyor | Referansa çapalı rubrik; ikili karşılaştırma; insan tercih verisi. Rubriğe **"marka varlığı"** ve **"görünür iz sayısı"** boyutları: testlerde izleyici yapay zekâyı değil, izi ve markasızlığı cezalandırıyor (§3.5, §3.8) |
| 8 | **Çok ajanlı tutarlılık zor.** Paralel çekimler stil olarak kayabiliyor | Çekimler arası kopukluk | Kilitli token'lar, stil kareleri, çekim sözleşmeleri, global geçiş grafiği (§3.2) |

### Bunların üstüne çıkmak için ihtiyacım olanlar
1. **Gözler:** Her değişiklikten sonra render ve bunu görebilmem. Hareketi resim değil **sayı** olarak okuyabilmem (konum, hız ve ivme eğrileri).
2. **Kulaklar:** Ses analizinin yapılandırılmış veri olarak bana gelmesi.
3. **Eller:** Kalite tabanını insan ustaların belirlediği bir primitive kütüphanesi. Ben besteci olurum, notalar hazır gelir.
4. **Hafıza:** Emsal kırılımları, proje hafızası, kullanıcı tercihleri.
5. **Zevk:** Referansa çapalı eleştirmenler; zamanla bizim tercih verimizle eğitilmiş bir ödül modeli.
6. **Zaman ve bütçe:** Varyant ve iterasyon hakkı.
7. **Disiplin:** Slop'u fiziksel olarak imkânsız kılan kapılar.
8. **Bir insan usta:** Başlangıçta, kıdemli bir motion designer'ın çıtayı koyması ve primitifleri imzalaması.

---

## 2. Temel karar: neden "Scene IR"?

Claude filmi kod yazarak üretir; ama bu kod serbest bir dosya değil, motorun tiplerinden üretilmiş bir SDK'dır ve **tipli bir sahne belgesine** derlenir ([ADR 0051](adr/0051-film-yazim-sdk.md)). Gerektiğinde Claude bu belgeye sözleşmeli kodlu primitif yazar ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)). Çekirdek mimaride bu belge, anahtar kare yerine **niyet ve kısıt** saklayan bir "niyet belgesine" dönüşüyor (`docs/cekirdek-mimari.md` §2).

| Özellik | Serbest kod | Scene IR |
|---|---|---|
| Düzenleme | Dosyayı yeniden yaz, gerileme riski | Yol bazlı yama, kapsamı belli |
| Ölçüm | Pikselden tahmin | Her elemanın eğrisi analitik olarak biliniyor |
| Tutarlılık | Her çekim kendi stilini icat eder | Token referansları (`@palette.sand`) |
| Ses senkronu | Elle zaman damgası | SFX olaylara bağlı; olay kayarsa ses de kayar |
| Sürüm | Metin diff'i | Anlamsal diff ("sh_14'te kelime 3 değişti") |
| Öğrenme | Kod parçaları | Yapılandırılmış örnekler, istatistik |

**Claude belgeyi nasıl yazar? Kalem kod, kâğıt belge.** Operasyon dizisi bir makine arayüzüdür: değişken, döngü, fonksiyon ve ad yoktur; Claude'un en iyi olduğu biçim değildir. Claude bir çekimi ya da bir düzenlemeyi `packages/sdk` ile TypeScript olarak yazar; betik beyinde kum havuzunda çalışır ve bir operasyon `batch`'i üretir. SDK ince ve üretilmiştir: tipleri `packages/types`'tan alır, üstüne yalnızca ergonomi ekler, yeni anlam taşımaz. Betik geçicidir ve köken olarak saklanır; belge tek doğruluk kaynağı kalır, kullanıcının editördeki düzenlemesi aynı belgeye yazılır. Claude dört geri dönüş alır: tip hataları (`tsc`), kabul hattı reddi (çelişki raporu, betikteki satıra bağlı), linter bulguları, test raporu (hareket şartnamesi, kontak föyü, iddialar). Düzeltmeyle birlikte yazılan **iddia** proje kuralı olarak saklanır: aynı düzeltme iki kez istenmez (ilke 9). Ayrıntı: [ADR 0051](adr/0051-film-yazim-sdk.md).

### IR örneği

```json
{
  "film": { "genre": "feature", "narrative_contract": "Kullanıcı bağlantıyı açar, aurmotion aracı tanır, entegrasyon hazır olur", "language": "tr" },
  "id": "sh_17_connect",
  "intent": "Entegrasyon genişliğini ritimle göster",
  "product_truth": "aurmotion 4 aracı yerli olarak bağlar",
  "ui_source": "figma://file/abc/frame/integrations@3x",
  "duration": { "beats": 8 },
  "in":  { "type": "morph_from", "source": "sh_16.tile_main", "bond": "persistent_element" },
  "out": { "type": "iris_close", "target": "sh_18.orb", "sync": "downbeat", "bond": "match_cut" },
  "camera": { "push": 0.04, "spring": "@spring.smooth", "cause": "Dikkati kelime değişimine yoğunlaştır" },
  "reduce_motion": { "camera": "none", "transitions": "crossfade" },
  "layers": [
    { "id": "bg", "use": "GrainGradient",
      "props": { "palette": "@palette.sand", "flow": 0.3, "grain": 0.06 } },
    { "id": "label", "use": "Text",
      "props": { "text": "Connect aurmotion to", "style": "@type.display.light" },
      "motion": { "role": "enter", "spring": "@spring.smooth", "cause": "Cümlenin sabit kısmı; önce yerleşir" } },
    { "id": "target", "use": "WordSwap",
      "props": { "words": ["Claude", "Figma", "Notion", "Slack"],
                 "every": { "beats": 2 }, "bgSync": "bg.palette", "transition": "mask_up" },
      "motion": { "role": "standard", "spring": "@spring.snappy", "cause": "Her vuruş yeni bir entegrasyon" } }
  ],
  "audio": [
    { "on": "target.swap", "sfx": "ui.tick.soft", "variation": "round_robin" },
    { "on": "out", "sfx": "impact.airy", "duck": "@mix.duck.music_under_sfx" }
  ],
  "locks": ["label.text"]
}
```

- `@…` ile başlayan değerler token'dır. Marka değişirse film tek noktadan güncellenir. Hareket **yalnızca** yay token'larından gelir; çerçevenin varsayılan yayı linter hatasıdır (`HRK-10`).
- `cause` her hareket için zorunludur. Boş `cause` linter hatasıdır (`HRK-20`).
- `role`: `enter`, `exit` ya da `standard`. Çıkışlar girişlerden kısa olur.
- `product_truth` ve `ui_source` zorunludur: jenerik çekimi ve uydurma arayüzü yakalar (`GRS-10`).
- `bond`: geçişin bağ türü. Sert kesme serbesttir; bağsız geçiş değildir (`SRK-01`).
- `reduce_motion`: Erişilebilirlik versiyonu için çekim düzeyinde karşılık.
- Metin katmanları bir `role` taşır: `read` (okunması beklenen; okuma süresi kuralına tabi) ya da `texture` (akan yanıt, durum şeridi, kod; kurala tabi değil ama odakta olamaz).
- Süreler saniye **veya** vuruş cinsinden yazılabilir. Vuruş cinsinden olanlar müzik değişince otomatik yeniden hizalanır.
- `audio.on` zaman damgasına değil **olaya** bağlıdır. Kısma miktarları elle yazılmaz, kural tablosundan gelir (§3.4).
- `locks`, kullanıcının "buna dokunma" dediği alanlardır.

---

## 3. Katmanlar

### 3.1 Yönetmen: Brief → hikâye → storyboard → animatik
- **Girdi:** Ürün, hedef kitle, amaç, süre, platform (16:9 / 9:16 / 1:1), marka kiti, varlıklar, seçilen emsaller.
- **Varsayılan süreler:** Özellik filmi 20–45 sn; explainer 60–90 sn (sektör medyanı ~88 sn); kahraman/lansman filmi 60–90 sn; kısa reklam ≤ 40 sn.
- **Çıktılar:**
  1. **Yaratıcı brief ve anlatı sözleşmesi:** "Kullanıcı X yapar, ürün Y'yi değiştirir, Z olur." Bunu ilerletmeyen çekim silinir.
  2. **Tür kararı:** Özellik filmi gerçek arayüzü gösterir; marka filmi metafor gösterir. İki türün kuralları farklıdır.
  3. **Heyecan eğrisi:** Saniye saniye yoğunluk planı (sakin açılış, sonda tutulan kahraman an).
  4. **Müzik önce:** Müzik animatikten **önce** seçilir ve vuruş ızgarası çıkarılır; kurgu ızgaraya göre kurulur.
  5. **Kopya:** Kart başına en fazla beş kelime.
  6. **Çekim listesi:** Her çekim için niyet, `product_truth`, odak elemanı, süre, giriş ve çıkış bağı.
  7. **Animatik:** Kaba yerleşim, gerçek zamanlama, seçilmiş müzik.
- **Animatik kapısı (insan):** Pahalı üretime geçmeden önce kullanıcı onaylar. Kapıdan geçmek için üç soru: Hikâye **sessizde** çalışıyor mu? Ton brief'le uyumlu mu? Anlatı sözleşmesi her çekimde ilerliyor mu?

### 3.2 Sanat yönetmeni: token'lar ve stil kareleri
- **Tasarım token'ları:** Renk, tipografi ölçeği, boşluk, köşe yarıçapı, gölge, gren.
- **Hareket token'ları (yay önce, bezier yedek):** Apple'ın algısal süre (T) ve zıplama (b) modeli kullanılır: `stiffness = (2π/T)²`, `damping = (1 − b)·4π/T`, `mass = 1`. Varsayılan set:

  | Token | T | Zıplama | Taşma | Kullanım |
  |---|---|---|---|---|
  | `@spring.smooth` | 0,50 sn | 0 | %0 | Varsayılan giriş, yer değiştirme, kamera |
  | `@spring.calm` | 0,55 sn | 0 | %0 | Daha sakin varsayılan |
  | `@spring.snappy` | 0,50 sn | 0,15 | ≈%0,6 | Kart, panel, tıklama sonucu |
  | `@spring.momentum` | 0,30 sn | 0,20 | ≈%1,5 | Fırlatılan ve kaydırılan eleman |
  | `@spring.bouncy` | 0,50 sn | 0,30 | ≈%4,6 | Yalnızca ödül ya da kahraman an; sahne başına ≤1 |
  | `@spring.interactive` | 0,15 sn | 0,14 | ≈%0,5 | İmleç takibi, sürükleme |

  Sınırlar: Momentum taşımayan harekette zıplama > 0,15 uyarı, herhangi bir harekette zıplama > 0,4 hata. Küçük genlikli mikro hareketlerde (ör. birkaç piksellik glif yükselişi) taşmanın **mutlak genliğine** bakılır.

  **Ölçülmüş bezier token'ları** (0007'de kare kare ölçüldü; metin ve yerleşim hareketinde yaylardan daha iyi uyuyor):

  | Token | Eğri | Süre | Kullanım |
  |---|---|---|---|
  | `@ease.glide` | `cubic-bezier(0, 0.25, 0, 0.95)` | ~600 ms (360–780) | Giriş, satır süzülmesi, oturma. Başlangıçta dikey teğet: hareket ilk karede başlar, uzun yumuşak kuyrukla oturur |
  | `@ease.exit` | Üstel ease-in, τ ≈ 125 ms | Kesmeye kadar | Momentum takasında çıkış; hiç yavaşlamaz, kesme en hızlı karede |
  | `@ease.layout` | `cubic-bezier(0.92, 0.03, 0.06, 0.98)` | ~630 ms (586–700) | Satır eklenmesi, kutu büyümesi; yeni içerik eğrinin ortasında eklenir |
  | `@ease.into_cut` | `cubic-bezier(0.998, -0.021, 0.838, 0.808)` | ~400 ms (384–416) | Kamerada kesmeye hızlanan pan; kamera kesmede durmaz (0001'in T18'i, `@2`) |
  | `@ease.from_cut` | `cubic-bezier(0.061, 0.022, 0, 0.915)` | ~580 ms (564–597) | Kesmeden çıkan, yavaşlayarak oturan pan (0001'in T18'i, `@2`) |
  | `@ease.pull_out` | Üstel ease-in, τ ≈ 49 ms | ~273 ms (256–289) | Tıklamadan sonra uzaklaşma, kesmeye kadar hızlanır (0001'in T18'i, `@2`) |

  Diğer bezier yedekleri: Apple sistem eğrileri (giriş `(0, 0, 0.58, 1)`, çıkış `(0.42, 0, 1, 1)`, yerinde `(0.42, 0, 0.58, 1)`), 100–500 ms; token adları `@ease.system_enter`, `@ease.system_exit`, `@ease.system_standard`. Lineer yalnızca bilinçli seçimle (ör. T72'deki maske önleri).
- **Süreler kareye oturtulur:** 30 fps'te 100 ms = 3 kare, 300 ms = 9, 500 ms = 15; 60 fps'te 300 ms = 18 kare. Arayüz hareketi 100–500 ms bandında; **çıkış ≤ giriş**.
- **Kademe:** 1 kare ile 150 ms arası ve içerikten türetilir (okuma hızı, öğe önemi). Her dizide aynı ofset ve içerikten bağımsız ritim uyarıdır (`HRK-03`, `HRK-04`). Bir metnin kendi içinde kademesi `text@1`'in `reveal`'ıdır: T70'in ölçülmüş ritmi (blok, 333 ms, kelime içi 67, boşluk sonrası 133 ms), hareketin süresine sıkıştırılır ([ADR 0085](adr/0085-metin-hareket-modeli.md)); katmanlar arası kademe (T09'un listesi) belgenin kısıtlarıdır.
- **Kamera kuralları:** Pan hızı ≤ kadraj genişliğinin %14,3'ü/sn (24–30 fps'te stroboskop sınırı). İtme %1–5, takip %3–10. Kesmede kamera durmaz. Sarsıntı yok. Ya kamera ya ürün döner, ikisi birden değil. **Filmin kamerası** şema 3'tedir (`film.camera`, 3.3c, [ADR 0096](adr/0096-sema-3-film-kamerasi.md)): bakış noktası (`x`, `y`) ve yakınlık (`zoom`) elle sabitlenmiş anahtar karelerle, çapalara biner; **kesme**, değeri değiştiren `from`'suz anahtardır ve hareket hâlindeki kamera bir varış ile bir kesmeyle kesilir (kamera kesmede durmaz); katmanın `depth_milli`'si iğne delikli paralaks verir. Ölçülmüş eğriler `@ease.into_cut`, `@ease.from_cut`, `@ease.pull_out` (0001'in T18'i). Bir çekimin içinde "şuraya bak" itişi `focus@1`'dir: ebeveynindeki önceki katmanlar bir nokta çevresinde büyür, nokta karenin ortasına gider, istenirse arka plan bulanıklığı token'ının σ'sına yumuşar; matematiği kameranın görüşüdür ([ADR 0086](adr/0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md), [0097](adr/0097-focus-1-kameranin-kisayolu.md)). Mercek ve alan derinliği P7'nin.
- **Azaltılmış hareket token seti:** Yaylar sıkılaşır; x/y/z geçişleri solmaya döner; z derinliği ve bulanıklığa girip çıkma canlandırılmaz.
- **Tipografi** (strateji: `docs/tipografi-stratejisi.md`; serif odaklı, OFL lisanslı çekirdek kütüphane): **SF Pro kullanılmaz** (Apple lisansı yalnızca Apple platformları için arayüz maketine izin veriyor). Apple'dan **kurallar** alınır ve lisanslı fonta uygulanır: başlıkta 600 ağırlık, ≥56 px'te satır yüksekliği 1,0–1,07, ≥80 px'te −0,01 ile −0,015em tracking, ince ağırlık yok. Bu değerler her fontta gözle yeniden kalibre edilir. Inter ve Space Grotesk yalnızca marka kitinde varsa kullanılır (`TYP-09`, `TYP-10`).
- **Stil kareleri:** 3–5 anahtar çekimin final kalitede durağan kareleri. Her stil karesi bir **ifade katmanı** taşır: gren, doku, el yapımı varlık. Onaylanınca stil kilitlenir ve tüm ajanlar bunlara referans verir.
- **Marka hareket kimliği:** Hareket kişiliği, marka eğrileri, tempo, motif sistemi ve imza geçişi (`docs/cozumler.md` Y13). Motiflerin rolü tanımlanır: ne zaman öne çıkar, ne zaman destekler, ne zaman kaybolur (`MRK-03`). Kimlik **tipli** bir nesnedir ve her alanı tek bir değer değil, bir aralık ya da davranış kuralıdır; SDK yalnızca kimlik içindeki değerleri kabul eder, dışına çıkmak `because` ister ve linter uyarır.
- **Marka paketi:** Marka kurulumunda bir kez derlenir: kimlik, ustalaştırılmış bileşenler ([ADR 0034](adr/0034-varlik-ustalastirma.md)), markaya özel imza primitifleri, tarifler ve önbellekli direktif ön eki (`docs/direktif-mimarisi.md` §1, katman 5–6) tek bir hash'li paket. Her film ondan başlar; kütüphane marka başına büyür ve bir markanın imza anı başka markaya önerilmez ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)).
- **Global geçiş grafiği:** Hangi elemanın hangi çekime taşındığını gösteren süreklilik haritası. Her geçiş için **bağ türü** kaydedilir: kalıcı eleman, eşleşme kesmesi, kamera hareketi.

### 3.3 Hareket motoru
- **Primitive kütüphanesi:** Referanslardan çıkarılan teknikler (`references/techniques.md`) parametrik bileşenler olarak burada yaşar. Her primitive şunlarla gelir:
  - Kıdemli bir motion designer'ın onayı (kalite imzası)
  - Referans klip
  - Parametre aralıkları (dışına çıkılamaz)
  - "Ne zaman kullanılır / ne zaman kullanılmaz" notu
  - **Motif rolü** ve **"Lottie-güvenli" bayrağı** (Lottie'ye aktarılabilecek alt küme)
  - Görsel regresyon testi
- **Bugünkü kütüphane** (A3.3, [ADR 0084](adr/0084-kanallar-ve-render-dugumleri.md)–[0086](adr/0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md)): `solid@1`, `mark@1` (örtme, T15 itişi), `text@1` (T70 yazım ve süzülme, T69 momentum çıkışı, T17 kenardan çöküş, T01'in maskesi), `text@2` (T05 vurgunun oturması), `word_swap@1` (T13, T69, T71), `iris@1` (T14), `grain_gradient@1` ve `@2` (T04), `cursor@1` (T06), `focus@1` (T18), `burst@1` (kodlu). Hepsi çiziliyor; her hareket yuvasının bildirdiği kanaldan geçer (öteleme, ölçek, döndürme, bulanıklık, maske, renk, opaklık, içerik). Her biri emsal klibiyle yan yana ve ölçüm tablosunda ([`a3.3-primitifler-raporu.md`](a3.3-primitifler-raporu.md)); tasarımcı imzası bekliyor. Şekil morfu (T01, T12) P9'un.
- **Kodlu primitifler:** Claude yeni bir şeye ihtiyaç duyarsa kodu kum havuzunda, veri primitifleriyle aynı sözleşme içinde yazar ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)). Mantık modülü özellik değeri ve `content` kanalında vektör çizim döndürür (P5); bunun üstüne veri varlığından geometri, deterministik benzetim ve uzamsal düzen gelir ([ADR 0052](adr/0052-kodlu-primitif-ciktilari.md)). Film başına yazılan kod derlemeye gömülmez; projeyle ya da marka paketiyle taşınır. Kazanan kod insan onayıyla kütüphaneye terfi eder.
- **Tarifler:** Emsallerden çıkan teknikler (T kodları) ölçülmüş parametreleriyle SDK fonksiyonu olur: `leadFollow`, `revealSettle`, `breathThenBeat`, `staggerByContent`. Her tarif referans klibini ve ölçümünü taşır, fark kısıtlarına ve yuvalara açılır; sürümlü ve kullanım sayaçlıdır (çeşitlilik cezasına veri, §3.6).
- **Arayüzü yeniden inşa hattı:** Ekran görüntüsü veya Figma → animasyona hazır vektör bileşenler. Figma kareleri 3× çekilir. **Eksik bir ekran uydurulmaz, kullanıcıdan istenir** (`GRS-10`). Bütün yüklenen varlıklar için genel hat: §3.9.
- **Renderer:** Kendi Rust + wgpu motorumuz; ara renderer yok, motor başsız başlar ve kalite kanıtı da onunla yapılır (`docs/cekirdek-mimari.md` §10, §12). Render boru hattı, kalite profilleri, çıktılar ve kalite kapıları: `docs/render-mimarisi.md`. Araştırmanın bulduğu Remotion lisans koşulları bu kararı destekliyor:
  - Lisans, yapay zekâ ile kod üretip render eden bir servise izin veriyor ("Automators": render başına 0,01 $, aylık en az 100 $).
  - Ama **kullanıcının kendi Remotion kodunu yüklemesini yasaklıyor**.
  - AWS Lambda'da GPU yok; v5 ile telemetri zorunlu oluyor.

  Remotion ve HyperFrames (Apache-2.0) yalnızca kıyas referansı olarak kullanılır. **GSAP'in lisansı kodsuz görsel animasyon araçlarında kullanımı yasaklıyor**; editörümüzde ve çalışma zamanımızda kullanılmaz.
- **Determinizm kuralları:** `Math.random` yasak (tohumlu RNG), zamana bağlı animasyon yasak, her şey `frame`'in saf fonksiyonu. Font, renk uzayı, GPU arka ucu ve motor sürümü sabitlenir.
- **İki hız:** Hızlı önizleme (GPU, yalnızca değişen çekim) ve final (4K/60, deterministik, dağıtık render).

### 3.4 Ses motoru
- **Müzik:** Lisanslı kütüphane (vuruş ızgarası ve stem'lerle) veya yapay zekâ ile üretim. Seçim §3.1'deki heyecan eğrisine göre ve **animatikten önce** yapılır. Bölüm sınırları büyük kesmelerle eşlenir.
- **Kurgu-müzik senkronu: "nefes → vuruş", ikiye ayrılmış hali.** Çukur esnektir (kesmeden 0,1–0,9 sn önce, 10–20 dB). Vuruş keskindir: sesin geçici tepesi görüntüden **en fazla 20 ms önde, 60 ms geride** (`SES-08`). Bu sınır yayın standartlarından türetildi (ATSC IS-191: ses ≤15 ms önde, ≤45 ms geride). **Açık kalibrasyon sorusu:** 0007'de 34 görsel olay vuruşa faz kilitli ve ortalama ~87 ms **önde** düşüyor. Bu, bilinçli bir "öngörü" kurgusu da olabilir, kaynaktaki bir kodlama kayması da. 60 ms'lik pencereyi aşıyor; hangisinin daha iyi hissettirdiği insan paneliyle test edilecek. İki yönlü çalışır: görüntü kesmeleri vuruşa yapışır ya da müzik stem'leri görüntüye göre yeniden kurgulanır.
- **Olay tabanlı SFX:** Her IR olayının anlamsal bir tipi vardır (`type_char`, `click`, `morph`, `cut`, `reveal`, `swap`). Bir kural tablosu bunları SFX ailelerine eşler. Her SFX'in **en az 3 varyantı** vardır; perde ve kazanç hafifçe oynatılır; aynı örnek art arda çalmaz; saniyedeki olay sayısının bir üst sınırı vardır. **Tepe hizalaması:** Dosyanın başı değil, en güçlü anı olaya hizalanır.
- **Seslendirme (opsiyonel):** Kelime/karakter zaman damgası veren bir TTS ile. Metin animasyonu konuşmaya kilitlenir. Kısma **ileriye bakar**: seslendirme başlamadan önce başlar (zaman damgası sayesinde). Müzik 6–12 dB kısılır, konuşma ile müzik arasında ≥15 dB ayrışma (`SES-06`, `SES-07`). Kütüphanedeki 0005 ve 0003 kırılımları, kesmelerin seslendirmenin nefes aralıklarına oturduğunu gösterdi; bu da kurala eklenir.
- **Loudness profilleri** (ölçüm AAC kodlamasından **sonra** yapılır):

  | Profil | Hedef | Not |
  |---|---|---|
  | `web_social` | −14 LUFS ±1 | YouTube'un −14'ü bir topluluk ölçümü, resmi bir şart değil |
  | `podcast` | −16 LUFS | |
  | `broadcast_ebu` | −23 LUFS | EBU R 128 |
  | `streaming_dialog` | −27 LUFS (diyaloğa kapılı) | Netflix benzeri |

  Tüm profillerde: true peak hedefi −1,5 dBTP, sert sınır −1,0 dBTP. Kısa vadeli loudness ≤ I + 5 LU, anlık ≤ I + 8 LU. LRA yalnızca raporlanır. Meta ve TikTok'un davranışı bilinmiyor; kendi testimizle ölçülecek.
- **Telefon bandı kontrolü:** Miks, telefon hoparlörünün frekans bandında da anlaşılır olmalı.
- **Lisans kökeni:** Her müzik ve SFX dosyasının lisans kaydı tutulur; kaydı olmayan kullanılamaz (`SES-17`).
- **Altyazı izi zorunlu bir çıktıdır:** Hikâye sessizde de çalışmalı.
- **Claude'un rolü:** Claude sesi dinlemez. Ses ona tablo olarak gelir (vuruşlar, bölümler, olay-SFX eşleşmesi, senkron sapmaları) ve kararlarını bu veriyle verir.

### 3.5 Gözler ve kulaklar: algı ve eleştiri
Kalitenin asıl motoru bu katman. Üç seviyesi var.

**A. Deterministik linter'lar.** Kod ile çalışır: ucuz, kesin, her render'da. Her kural `docs/arastirma/01-…` §8 tablosuna bağlıdır ve **kanıt düzeyini** taşır (standart, öneri, ev kuralı). Öneri eşikleri insan paneliyle kalibre edilir.
- **L1, standart temelli:** Okuma süresi ≥ max(0,833 sn, karakter ÷ 17), saniyede 20 karakter üstü hata (`TYP-01`). Kontrast (`TYP-07`). %90 başlık güvenli alanı (`GRS-12`). Saniyede en fazla 3 flaş (`GRS-14`). Font yüklenmesi ve yedek font (`TYP-08`). Font lisansı (`TYP-10`). Kare hızı (`HRK-22`). **Veri doğruluğu:** grafik, sayı ve tarihlerin kaynağıyla tutarlılığı (`GRS-16`). Kütüphanedeki 0004 ve 0005'te imkânsız bir saat ve yazım hataları bulundu; bu kontrol gerçek bir ihtiyaç.
- Metin taşması/kırpılması, en küçük punto
- Aynı karede başlayan bağımsız giriş sayısı (>3 hata)
- Yay token'ı dışında hareket, çerçeve varsayılan yayı (`HRK-10`); boş `cause` (`HRK-20`)
- **Analitik hareket eğrileri:** IR'dan her elemanın konum, hız ve ivme (jerk) eğrisi çıkarılır. Ani sıçramalar, beklenmedik duruşlar, çarpışmalar ve kadraj dışına taşma raporlanır.
- Palet dışı renk (ΔE eşiği), boş/siyah kare, titreme
- Ses: kesme-vuruş sapması (−20/+60 ms), SFX-olay sapması, loudness profili, kırpılma

**Hareket şartnamesi tek dildir.** Analizörün telemetriden ürettiği hareket şartnamesi (`docs/cozumler.md` Y1.3) bir Rust tipidir ve TypeScript'e üretilir. Aynı şemayı üç rol kullanır: yönetmen çekimi **planlarken** (hedef şartname), analizör render'ı **ölçerken** (ölçülen şartname), eleştirmen **eleştirirken** (`zaman + eleman + ölçüm + öneri`). Derleme döngüsü hedef ile ölçüleni otomatik karşılaştırır: **şartname farkı** bir kusur listesidir ve Claude'a test raporu olarak döner. Telemetri analitiktir, render istemez; beyinde render'ın derlemesiyle aynı yerli bir süreçte (`atelier-telemetry`) koşar, belge linter'ları ve şartname farkı WASM'da (§4, [ADR 0081](adr/0081-hareket-telemetrisi-ve-analizor.md), [ADR 0082](adr/0082-telemetri-beyinde-yerli-surecte.md)). Telemetrinin ölçemediği (henüz anlamı yazılmamış kanal ya da primitif) adıyla raporlanır. Piksel denetimi (shader, bantlaşma, düz olmayan zeminde kontrast, görünüm metrikleri) yine render ister ([ADR 0083](adr/0083-l1-linter-paketi-ve-gorunum-metrikleri.md)).

**B. Görsel eleştirmenler.** Claude vision ile çalışır, uzmanlaşmış roller halinde:
- **Kompozisyon**, **tipografi**, **hareket** (film şeridi, onion-skin ve eğri grafiklerini birlikte okur), **marka uyumu**, **anlatı**, **slop dedektörü**
- **Slop dedektörü üç katmanlı:**
  1. Deterministik kurallar
  2. Portföy gömme benzerliği: bizim geçmiş çıktılarımıza ve bilinen jenerik görünüme uzaklık
  3. "Bunu ilk bakışta yapay zekâ yaptı der miydin?" sorusu
- **Hareket imzası istatistikleri:** Eğri entropisi, kademe varyansı, aynı karede giriş oranı, yalnız tipografi oranı, marka ekran süresi. İkinci derece varsayılanlar ancak portföy düzeyinde görünür.
- Girdiler: anahtar anların film şeritleri, kontak föyleri, eğri grafikleri, linter raporu, **emsal kırılımı**
- Kural: Her eleştiri somut ve **yeni bilgi taşıyan** olmalı: `zaman + eleman + ölçüm + öneri`.
- **Mutlak puan yerine ikili karşılaştırma:** "v3 mü daha iyi v2 mi, nerede, neden?" Bu çok daha güvenilir.
- Rubriğe **"marka varlığı"** ve **"görünür iz sayısı"** boyutları eklenir.
- **Hakem protokolü** ([ADR 0053](adr/0053-hakem-protokolu.md)): her çift iki sırayla sorulur, uyuşmazsa berabere; yargıç yazarın betiğini, istemini ve gerekçesini görmez, taze bağlamda yalnızca render, telemetri ve brief'i görür; en az bir yargıç farklı model ailesinden; kalibrasyon kapısını (altın sette insan sıralamasıyla uyum) geçmeyen eleştirmen sürümü yayına girmez; şampiyon/rakip kararı Bradley–Terry gücüne ve belirsizlik aralığına dayanır; bir fark iddiası için gereken karşılaştırma sayısı önceden yazılır (%60'a %40 için ≈ 194).

**C. İnsan.** Kıdemli tasarımcı inceleme kuyruğu. Her yorum §3.8'e veri olarak akar.

**Kalite merdiveni:**

| Seviye | Tanım | Kim kontrol eder |
|---|---|---|
| L0 | Hatasız render | Motor |
| L1 | Doğru: marka, metin, taşma yok; veri, lisans ve erişilebilirlik doğru | Linter |
| L2 | Temiz: zamanlama, hiza, ritim | Linter ve eleştirmen |
| L3 | Akıcı: süreklilik, easing, ses senkronu | Eleştirmen |
| L4 | Etkileyici: anlatı, sürpriz, duygu; marka kimliği (logo kapalı tanıma, markalar arası benzerlik) | Eleştirmen ve insan |
| L5 | Emsal seviyesi: referansla kör testte eşit ya da üstün; **aynı brief'le Claude Motion'ı kör testte yener** | Kör A/B, insan paneli |

**Kullanıcı L3'ün altını asla görmez.**

### 3.6 İterasyon motoru: şampiyon ve rakip
1. Kritik çekimler (açılış, ana an, kapanış) için **N varyant** üretilir. Varyantlar aynı fikrin kopyaları değil, **farklı rotalardır**: model her rotayı olasılığıyla birlikte önerir; düşük olasılıklı ama brief'e uyan bir rota da bilinçli olarak turnuvaya girer (tipiklik yanlılığına karşı). Her rota yönetmenin **tipiklik tahminini** taşır (`low`, `mid`, `high`); en az biri `low` olmak zorundadır ve tahminler günlüğe yazılır ([ADR 0054](adr/0054-iraksama-kapisi.md)).
2. Eleştirmenler ikili turnuvayla en iyisini seçer.
3. Seçilen varyant iyileştirme döngüsüne girer: eleştiri → yama → yalnızca etkilenen kareleri render → yeniden eleştiri.
4. **Yeni bilgi taşımayan düzeltme turu yapılmaz.** "Bunu iyileştir" türü bir tur çıktıyı ortalamaya çeker; her tur bir ölçüm, bir referans ya da bir kısıt getirmelidir.
5. **Cırcır kuralı:** Yeni versiyon mevcut şampiyonu ikili karşılaştırmada yenemiyorsa atılır. Sistem asla geri gitmez.
6. **Durma ölçütü:** Puan platoya ulaştığında veya bütçe dolduğunda durulur. Platoya ulaşan proje "geliştirme notları" ile işaretlenir; bunlar §3.8'e iyileştirme fırsatı olarak gider. Her tur için harcanan kredi ve kazanılan L seviyesi kaydedilir (**kredi başına kalite**).
7. **Iraksama kapısı** ([ADR 0054](adr/0054-iraksama-kapisi.md)): Ürün takası testi (`docs/cozumler.md` Y3.4) eleştirmen yargısı değil, kuraldır; geçemeyen çekim reddedilir. Portföy benzersizlik bekçisi her yeni filmi geçmiş çıktılara karşı yapı, hareket imzası ve görsel gömme eksenlerinde ölçer. İkinci derece varsayılan sayacı font, palet ilişkisi, primitif, geçiş ve tarif kullanım sıklıklarını sayar; sık kullanılan seçim turnuvada çeşitlilik cezası alır. Marka kimliğinden gelen seçimler cezadan muaftır: kimlik tekrar eder, gramer etmez.

### 3.7 Cerrahi düzenleme
Kullanıcının bir noktayı değiştirmek istediği an, platformun güven anıdır.

1. **Hedefleme:** Kullanıcı önizlemede bir yere tıklar veya zaman çizelgesinde bir anı seçer. Kare ve koordinat üzerinden **isabet testi** yapılır ve IR'daki eleman kimliği bulunur.
2. **Niyet ayrıştırma:** Claude'a tüm film değil, yalnızca **ilgili alt grafik** ve kilitler verilir. Belirsizlik varsa en olası yorum uygulanır, alternatif bir tıkla erişilebilir tutulur.
3. **Yama:** Şemaya karşı doğrulanmış bir JSON yaması üretilir. Serbest yeniden yazım yapılmaz.
4. **Dalga etkisi:** Süre değişirse sonraki çekimler kayar mı, örtüşür mü? Kural tablosuna göre karar verilir. Ses olaylara bağlı olduğu için kendiliğinden takip eder; müzik ızgarası yeniden hizalanır.
5. **Regresyon koruması:** Yalnızca etkilenen aralık yeniden render edilir. **Kapsam dışındaki tüm karelerin piksel farkı sıfır olmalıdır.** Değilse yama reddedilir.
6. **Kanıt raporu:** Önce/sonra yan yana, A/B anahtarı, değişen alanın vurgusu ve **"değişen kare aralığı + kapsam dışı hash eşitliği"** raporu. Rakipler bunu vaat ediyor, mekanizmasını göstermiyor; biz kanıtı gösteriyoruz. Bu rapor pazarlamada da kullanılır.
7. **Sürüm ağacı:** Her değişiklik bir commit'tir. Geri al, dallan, karşılaştır.
8. **İki kanal:** Doğrudan düzenleme yapay zekâ gerektirmez; anında ve bedavadır. Yapay zekâ niyet düzeyindeki istekler içindir.
9. **Düzenleme hafızası:** Verilen kararlar proje kuralı olarak saklanır ve bir daha söylenmesi gerekmez.

### 3.8 Bilgi ve zevk katmanı: `references/` → "eğitim"
Önemli: Claude API ile **Claude'un ağırlıklarını eğitmiyoruz**. "Eğitim" bizim için şu kanallardan oluşuyor (ayrıntı: `docs/direktif-mimarisi.md`):

1. **Emsal alım hattı:** Video → sahne tespiti → kontak föyleri ve film şeritleri → metin okuma (OCR) → ses analizi → Claude vision ile **yapılandırılmış kırılım** (`references/README.md` formatında). Metin hareketi öne çıkan referanslarda kare kare **hareket ölçümü** (`motion-measurements.json`). Toplu işlerde Batch API ile maliyet düşürülür.
2. **Emsal ölçüm görevi:** Apple filmleri için yayımlanmış hiçbir ölçüm yok. 5–10 Apple ve 3–5 Linear/ElevenLabs filmi kare kare ölçülecek: ortalama çekim süresi, medyan çekim, metin tutuşu, kart başına kelime, kesme-vuruş ilişkisi. "Öneri" etiketli eşikler bu verilerle kalibre edilir. Aday linkler: `docs/arastirma/01-…` §9.
3. **Teknik kataloğu:** Kırılımlardaki teknikler birleştirilir. Her teknik bir primitive adayıdır.
4. **Bağlam ve geri getirme:** Yeni bir projede en ilgili 2–3 emsalin kırılımı ve teknikleri ajanlara örnek olarak verilir.
5. **Altın set (eval):** Emsaller, en iyi çıktılarımız ve **slop müzesi**. Slop müzesine eklenecekler: varsayılan Claude + Remotion görünümü, kütüphanedeki C çıtalı örnekler, belgelenmiş üretken video süreklilik hataları. İki amaçla kullanılır:
   - Eleştirmenlerin doğru sıralama yaptığını doğrulamak
   - Prompt veya model değişikliklerinde gerileme olup olmadığını yakalamak
6. **Tercih verisi:** Her A/B seçimi, kabul edilen veya reddedilen yama ve tasarımcı yorumu kaydedilir. Yeterli hacimde, **kendi altyapımızda** küçük bir estetik/ödül modeli eğitmek için temel olur.

---

### 3.9 Varlık ustalaştırma: yükleneni en iyi haline getirmek

Kullanıcının yüklediği hiçbir şey sahneye ham girmez ([ADR 0034](adr/0034-varlik-ustalastirma.md)). Claude her varlığı en iyi, canlandırılabilir haline getirir; sonuç kaynağıyla karşılaştırılarak kanıtlanır. Emsallerin hepsinde arayüz yeniden çizilmiş; bu hat en büyük ayrıştırıcılarımızdan biri.

| Yüklenen | Ustalaştırılmış hali | Kazanç |
|---|---|---|
| Arayüz görüntüsü (PNG, JPG, PDF) | Katmanlı bileşen: düzen ağacı, gerçek metin (ürünün kendi fontuyla), vektör ikonlar, ayrı görseller, marka token'larına eşlenmiş renkler | Her eleman ayrı canlanır; metin yazılır, sayı sayar; 4K'da keskin |
| Figma bağlantısı | Doğrudan içe aktarma: otomatik yerleşim → kısıt, bileşen ve varyant → durum; kareler 3× | Tasarımcının yapısı korunur |
| Raster logo | Vektör ve motif parçaları; vektör kaynak yoksa istenir, izleme kullanıcı onayıyla | İmza geçişi ve logo morfu mümkün olur (P9) |
| Ekran kaydı | Durum dizisi: ekranlar, etkileşimler, imleç yolu, geçişler | Gerçek akış, temiz ve 4K olarak yeniden kurulur |
| Ürün ya da insan fotoğrafı | Konusu ayrılmış, derinliği bilinen katman; tek LUT ile renk birliği | Parallax, yeniden ışıklandırma (P7) |
| Marka rehberi (PDF) | Token'lar, kurallar, "yapılmaz" listesi | Marka kiti kurulumu hızlanır |
| Veri (CSV, tablo) | Veriye bağlı grafik bileşeni | Sayılar veriyle birebir (`GRS-16`) |
| Seslendirme | Kelime zaman damgalı transkript, loudness | Kesmeler ve vurgular kelimeye oturur |

**Kurallar:**
- **Sadakat kapısı:** Durağan halinde ustalaştırılan varlık kaynağıyla karşılaştırılır.
  - Metin birebir aynıdır; renkler marka eşiği içindedir.
  - Düzen ve görsel fark eşiğin altında kalmalıdır.
  - Geçemeyen varlık ham kullanılır ve bu kullanıcıya söylenir.
- **Uydurma yok:** Eksik bir ekran, durum ya da veri icat edilmez; kullanıcıdan istenir (`GRS-10`). Kaynakta olmayan bir durum türetilecekse kullanıcı onaylar ve öyle işaretlenir.
- **Kanıt:** Kullanıcı ustalaştırılan ve özgün varlığı yan yana görür.
- **Köken:** Ham dosya içerik adresli saklanır. Sonuç kaynağına, modele ve sürüme bağlıdır (`veri-mimarisi.md` §5.1).
- **Bir kez ustalaştır:** Sonuç markanın kütüphanesine girer ve sonraki filmlerde hazırdır. Ürün değişince yeniden ustalaştırılır.
- **Determinizm:** Yapay zekâ ustalaştırmada çalışır, render'da çalışmaz. Render, sürümlü ve hash'li sonucu kullanır.
- **Kod:** Bileşenin kendine özgü davranışı için Claude kodlu primitif yazabilir ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)).
- **Lisans:** Tanınan font, ikon ve görseller lisans kaydına girer (`TYP-10`).

**Aşamalar:**
- **v1 (P10):** arayüz görüntüsü, Figma ve raster logo.
- **Sonra:** ekran kaydı, fotoğraf (P7'den sonra), marka rehberi, veri, seslendirme.

Bileşenin niyet belgesindeki biçimi, P10'da şartname değişikliği ve ADR ile kararlaşır.

---

## 4. Ajan rolleri ve Claude API kullanımı

| Rol | İş | Model / effort (başlangıç) |
|---|---|---|
| Prodüktör (orkestratör) | İş akışı, bütçe, kapılar | Kod (deterministik), gerektiğinde Opus 5.5 |
| Yönetmen | Brief, anlatı sözleşmesi, çekim listesi, kopya | `claude-opus-5-5`, effort `high` |
| Sanat yönetmeni | Token'lar, stil kareleri, marka hareket kimliği | `claude-opus-5-5`, effort `high` |
| Hareket tasarımcıları (paralel) | Çekim başına IR ve özel bileşen | `claude-opus-5-5`, effort `medium` |
| Ses tasarımcısı | Müzik seçimi, SFX kuralları, miks kararları | `claude-opus-5-5`, effort `medium` |
| Eleştirmenler | Vision ile eleştiri, ikili karşılaştırma | `claude-opus-5-5`, effort `high` |
| Editör | Cerrahi yama (3 satırlık betik + iddia) | `claude-opus-5-5`, effort `medium` |
| Derleyici | Betik → operasyon; kabul hattı, linter, telemetri, şartname farkı | Kod (deterministik), model yok |
| Yargıç | Kör, iki sıralı ikili karşılaştırma; Bradley–Terry | Taze bağlam; en az biri farklı aile ya da sürüm ([ADR 0053](adr/0053-hakem-protokolu.md)) |

**Model stratejisi:** Önce her rolde Opus 5.5 kullanılır ve effort seviyesi ayarlanır. Daha ucuz modellere (`claude-sonnet-5-5`, `claude-haiku-5-5`) yalnızca altın sette **kalite kaybı olmadığı ölçüldükten sonra** ve rol bazında geçilir. En zor yaratıcı kararlar ve final hakemliği için `claude-fable-5-1` premium bir katman olarak denenebilir (daha pahalı; ölçerek karar verilmeli).

**API teknikleri:**
- **Prompt önbellekleme:** Sabit ve uzun ön ek (FELSEFE, tasarım sistemi, primitive kataloğu, emsal kırılımları) önbelleğe alınır; değişken kısım (çekim veya düzenleme isteği) sona konur.
- **Film yazım SDK'sı** ([ADR 0051](adr/0051-film-yazim-sdk.md)): Claude IR'ı doğrudan değil, `packages/sdk` ile yazdığı betik üzerinden üretir. Betik beyinde derlenir (TypeScript, depodaki sürümle) ve kum havuzunda çalışır; çıktısı operasyon `batch`'idir. Çelişki raporu betiğin satırına bağlı derleyici tanısı olarak döner. A4.2'nin düzeltme döngüsü deneyinden sonra SDK birincil arayüz olarak kalır ([ADR 0076](adr/0076-duzeltme-dongusu-deneyi-ve-0051in-akibeti.md)): araç düzeltilince SDK 22, ham operasyon 23 denemede kabule ulaştı ve SDK doğruluğu bozmadı.
- **Yapılandırılmış çıktı ve `strict: true` araçlar:** Betik, iddialar, rota tipiklik tahmini ve eleştiri şemaya karşı garanti altında olur. Opus 5.5'te zorunlu `tool_choice` (any/tool) desteklenmiyor; `auto` ile birlikte `strict` araçlar veya yapılandırılmış çıktı kullanılır. Strict şema üretilmiş ajan şemasından kesilir; her çıktı ayrıca çekirdekte Rust tipinden ve kapısından geçer; effort'lar ve önbellek düzeni [ADR 0075](adr/0075-arac-yuzeyi-ve-onbellek-duzeni.md)'te.
- **Motor çekirdeği beyinde (WASM):** `atelier-doc`, `atelier-solver`, `atelier-motion`, `atelier-eval` ve `atelier-perception` beyinde WASM olarak koşar; derleme, çözüm, linter ve telemetri masaüstüne gidip gelmez. Render yine işçidedir. [ADR 0008](adr/0008-beyin-bulutta-eller-masaustunde.md) değişmez: Claude'u yalnızca beyin çağırır. A4.2'de ([ADR 0074](adr/0074-wasm-koprusu-ve-beyin-ici-kabul-hatti.md)) çekirdek `atelier-core` olarak derlenir (belge, çözücü, sözleşmeler, linter, ajan denetimleri; masaüstüyle aynı kablolama); film betiği QuickJS kum havuzunda yerel bir süreçte koşar. `atelier-eval` (telemetri) kodlu primitifleri QuickJS'te değerlendirdiği için WASM'a girmez: A3.2'de ([ADR 0082](adr/0082-telemetri-beyinde-yerli-surecte.md)) telemetri beyinde render'ın derlemesiyle yerli bir süreçte koşar, çünkü wasm32'nin libm'i eğri değerlerinin %2,7'sinde başka bit veriyor ve yalnızca aynı derleme bit eşitliğini kuruluştan sağlıyor.
- **Vision:** Film şeritleri ve kontak föyleri görsel olarak gönderilir. Emsal kareleri Files API ile bir kez yüklenip tekrar kullanılır.
- **Batch API:** Emsal alımı ve gece koşan eval'ler için (yaklaşık %50 daha ucuz).
- **Adaptive thinking ve effort:** Derin düşünme gerektiren roller yüksek effort'ta, mekanik roller düşük effort'ta çalışır.
- **Orkestrasyon:** Render çiftliği ve IR bizim olduğu için akışı **kendi kodumuzla** yönetiyoruz: Claude API ve tool use. Çok adımlı, uzun süren üretim akışları Temporal iş akışları olarak çalışır (`docs/veri-mimarisi.md` §4). Managed Agents'ın "outcomes" özelliği ileride alternatif olarak değerlendirilebilir.

---

## 5. Teknoloji yığını

Ayrıntı ve gerekçeler `docs/cekirdek-mimari.md` §4–§5'te. Özet:

| Katman | Seçim | Not |
|---|---|---|
| Motor | Rust + wgpu | Masaüstü, web (WASM) ve bulut (başsız) için tek motor |
| Kalite kanıtı | Aynı motor, başsız | Ara renderer yok; Remotion ve HyperFrames yalnızca kıyas referansı |
| Sahne belgesi | Rust tipleri; TypeScript tipleri ve JSON Schema bunlardan üretilir | Tek kaynak Rust'ta ([ADR 0001](adr/0001-motor-cekirdegi-rust.md)); ajanlar üretilen şemaya yazar |
| Ses analizi | ffmpeg ve Rust/Python DSP | Vuruş, bölüm, onset, loudness. ffmpeg `loudnorm` varsayılanları kullanılmadan önce dokümantasyondan doğrulanmalı |
| Ses üretimi (opsiyonel) | TTS (zaman damgalı), SFX ve müzik üretim API'leri | Lisanslı kütüphane birincil; her dosyanın lisans kökeni kayıtlı |
| Yasaklı | GSAP (editör ve çalışma zamanı), SF Pro | Lisans |
| Arayüz | Tauri 2 + React/TypeScript paneller; tuval ve zaman çizelgesi yerli GPU yüzeyleri | Ayrıntı: `docs/teknoloji-yigini.md` §3 |
| Bulut | AWS: Aurora PostgreSQL, S3 + CloudFront, Temporal Cloud, EC2 GPU render çiftliği; kimlik WorkOS, ödeme Stripe | Ayrıntı: `docs/teknoloji-yigini.md` §1–§2 |
| Veri | Masaüstünde SQLite proje paketi; bulutta Aurora PostgreSQL, içerik adresli nesne deposu, Temporal iş akışları | Ayrıntı: `docs/veri-mimarisi.md` |

---

## 6. Yol haritası

| Faz | Hedef | Bitti sayılması için |
|---|---|---|
| **0, Temel** | IR şeması; **Apple hizalı hareket token'ları**; 10 primitive (T01, T04, T05, T06, T09, T12, T13, T14, T17, T18); render; **standart temelli L1 linter paketi** (`HRK-10`, `TYP-01`, `TYP-07`, `TYP-08`, `TYP-10`, `GRS-12`, `GRS-14`, `GRS-16`); lisanslı font stratejisi | Bir IR'dan deterministik 1080p60 video çıkıyor; L1 kapısı otomatik |
| **1, Gözler** | Eğri analizi, film şeridi, eleştirmenler, şampiyon/rakip döngüsü, emsal alım hattı; **slop dedektörü ve portföy benzerliği**; emsal ölçüm görevi | L3 kapısı otomatik çalışıyor |
| **2, Kulaklar** | Vuruş ızgarası, olay-SFX, nefes → vuruş kuralı, loudness profilleri, miks | Kesme-vuruş sapması −20/+60 ms penceresinde (`SES-08`) |
| **3, Cerrahi düzenleme** | İsabet testi, yama, regresyon koruması, **hash raporu**, sürüm ağacı, editör arayüzü | Kapsam dışı piksel farkı her düzenlemede 0 |
| **4, Zevk** | Tercih verisi, altın set, rubrik kalibrasyonu, **"öneri" eşiklerinin kalibrasyonu** | Eleştirmen ve insan sıralaması yüksek oranda örtüşüyor |

### Kuzey yıldızı testleri
1. **Emsali yeniden üretebiliyor muyuz?** ElevenLabs referansının (0001) 54–67 sn arasındaki bölümünü (Connect → Improve → Elevate → logo kilidi) kendi hattımızla, kendi markamızla ve aynı teknik kalitede yeniden üret; tasarımcılardan oluşan bir panelle kör A/B testi yap.
2. **Tabanı yenebiliyor muyuz?** Aynı brief'le aurmotion'ın ve Claude Motion'ın ürettiği filmler kör A/B testine girer. Rakip artık tanımlı; geçemediğimiz her test bir ürün sorunudur.

> Etik not: Emsaller **teknik ve zanaat** öğrenmek içindir. Başka bir markanın kimliği (logo, renk, motif, font) müşteri işlerine kopyalanmaz.

---

## 7. Açık sorular ve riskler

**Cevaplananlar:**
- **Remotion lisansı:** Koşullar belli (§3.3). v5'teki telemetri ve taşeron şartları izlenmeli.
- **SF Pro:** Müşteri videolarında kullanılamaz.
- **Bulutta GPU:** AWS Lambda'da yok. Shader sahneleri için sabitlenmiş bir Linux GPU havuzu gerekiyor.

**Açık riskler:**
- Claude Motion, Figma Motion ve Canva/Cavalry'nin taban katmanı emtialaştırması
- Meta ve TikTok'un loudness davranışı bilinmiyor; −10, −14 ve −20 LUFS'lik dosyalarla kendi testimiz yapılacak
- Yapay zekâ ile üretilmiş müziğin lisans durumu parçalı
- "Öneri" etiketli eşiklerin kalibrasyonu (insan paneli gerektiriyor)
- Bulanıklık ve gren yoğun sahnelerde render maliyeti
- Video başına yapay zekâ maliyeti: önbellekleme ve effort ayarı ile ölçülmeli. Referans olarak, bir satıcı testinde Claude + Remotion ile 12 saniyelik bir klip 22 tur ve yaklaşık 9 dakika sürdü
- Eleştirmenlerin pohpohlama eğilimi: ikili karşılaştırma ve kör testle dengelenecek
- Kıdemli insan motion designer ihtiyacı: başlangıçta kritik, sonra azalan oranda
