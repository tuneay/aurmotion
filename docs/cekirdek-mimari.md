# Çekirdek Mimari: Masaüstü Motor (v0.5)

> **v0.5 (2026-10-24, mimari sıçrama):** Claude filmi motorun tiplerinden üretilmiş bir SDK ile yazar, kod belgeye derlenir (§1 S3, §6, §12.8; [ADR 0051](adr/0051-film-yazim-sdk.md)). Motor çekirdeği beyinde de WASM olarak koşar (§6). Gerekçe: [`oneriler/2026-10-mimari-sicrama.md`](oneriler/2026-10-mimari-sicrama.md).
> **v0.4:** Niyet belgesinin bağlayıcı şartnamesi yazıldı: [`spec/`](../spec/README.md) (A1.1). Bu belge ona göre güncellendi:
> - Zaman çözücü fark kısıtlarına bağlandı ([ADR 0018](adr/0018-kisit-dili-fark-kisitlari.md)): §2, §4.
> - Kareye niceleme anlara uygulanır ([ADR 0017](adr/0017-kanonik-kodlama-ve-zaman.md)): §8.1.
>
> **v0.3:** Açık kararlar kapandı (§12): Vello + soyutlama, kendi olay kaynaklı günlüğümüz, önce macOS, ara renderer yok, kredi tabanlı fiyat, MCP S3'te. Render, veri ve tipografi için ayrı belgeler: `docs/render-mimarisi.md`, `docs/veri-mimarisi.md`, `docs/tipografi-stratejisi.md`.
> **v0.2 değişiklikleri:** Araştırma bulguları işlendi. Claude Motion bilgisi doğrulandı (§1). Motorun yerleşik Apple hizalı varsayılanları eklendi (§8.1). Remotion lisans koşulları ve GSAP/Lottie kısıtları eklendi (§4, §10, §12).

> İlk ürün hedefi: **masaüstü uygulaması**, "After Effects'in yapay zekâ yerli halefi" vizyonuyla.
> Bu belge, `docs/mimari.md`'deki katmanların hangi motor üzerinde, hangi dillerle ve hangi temel buluşla çalışacağını tanımlar. Kararlar **öneri** niteliğinde; açık olanlar §12'de.

---

## 0. Konumlandırma

After Effects'i özellik özellik kopyalamaya çalışmıyoruz. Bu, yüzlerce mühendisin on yıllık işi ve kazanılacak bir yarış değil. Figma da Photoshop'un bütün özelliklerini kopyalayarak kazanmadı; **başka bir eksende** kazandı (iş birliği, web, bileşenler).

Bizim eksenimiz şu dört şey:
1. **Niyet tabanlı hareket:** Anahtar kareler değil, kurallar.
2. **Yapay zekâ ortak tasarımcı:** Toplu üretim yapan bir araç değil, aynı belgede birlikte çalışan bir meslektaş.
3. **Ölçen motor:** Algı ve kalite, motorun içine gömülü.
4. **Kusursuz düzenlenebilirlik.**

Hedef alanımız ürün ve marka motion'ı: explainer, lansman filmi, reklam, sosyal medya, arayüz animasyonu.

---

## 1. "Claude kod yazıyor"un ötesi: beş seviye

| Seviye | Ne | Durum |
|---|---|---|
| **S1** | Claude serbest kod yazar → render. | Bugünkü genel yaklaşım. Anthropic'in Claude Motion'ı (Team ve Enterprise planlarında beta; resmi destek sayfasıyla doğrulandı) animasyonu kodla yazıyor, tek elemanı gerisine dokunmadan değiştiriyor, yalnızca MP4 veriyor ve ses için bir vaadi yok. Remotion becerileri, HyperFrames ve Figma Motion da aynı katmanda. Bu artık **taban çizgisi** (`docs/mimari.md` §0.1). |
| **S2** | Claude, kürate edilmiş primitiflerle yapılandırılmış belge (IR) yazar; program ölçer; döngü döner. | `docs/mimari.md`'deki plan |
| **S3** | Claude **canlı bir motoru araç olarak kullanır**; bir tasarımcının After Effects'i kullanması gibi. İnsanla aynı belgede, aynı anda çalışır. Kod birinci sınıf bir araçtır: Claude her filme özel primitif, shader ve geçiş yazar; kod motorun sözleşmeleri içinde yaşar ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)). Belgeyi de kodla yazar: motorun tiplerinden üretilmiş SDK ile yazdığı betik operasyona derlenir, belge tek gerçek kalır ([ADR 0051](adr/0051-film-yazim-sdk.md)). | Bu belgenin hedefi |
| **S4** | Belge **niyet ve kısıt** saklar, anahtar kareler çözücünün çıktısıdır (§2). Her değişiklikte film kendini yeniden çözer. | Bu belgenin temel buluşu |
| **S5** | Kendi verimizle öğrenilmiş hareket öncülleri: motor, siz çalışırken zamanlamayı önerir ("hareket otomatik düzeltmesi"). Üretken modeller, düzenlenebilir katmanlar olarak motorun içinde yer alır. | Uzun vade (§11) |

---

## 2. Temel buluş: zaman için Auto Layout ("niyet belgesi")

After Effects'te her şey **mutlak anahtar karedir**. Başlık 1,20 sn'de girer, kart 1,45 sn'de. Başlığı uzattığınızda kartın zamanlamasını elle kaydırmanız gerekir; müziği değiştirdiğinizde bütün kesmeleri yeniden hizalamanız gerekir.

Bizde belge **neden**i saklar, **nasıl** çözücünün işidir:

```
kart.giriş.başlangıç = başlık.oturma.bitiş − 120ms
kart.giriş.easing    = @marka.premium
sahne_4.kesme        = sonraki(müzik.ölçü_başı, sahne_3.bitiş)
başlık.süre          ≥ okuma_süresi(başlık.metin)
kart.konum           = ızgara.merkez + parallax(kamera, z=2)
```

Bu satırların bağlayıcı karşılığı [`spec/03-kisit-dili.md`](../spec/03-kisit-dili.md) §9'da; çalışan hali [`spec/ornekler/02`](../spec/ornekler/README.md).

**Vuruşa yapıştırma yalnızca ileri doğrudur.** Çözücüde her an alabileceği en erken değerdedir, bu yüzden geriye çekilemez. Kesme, sahnenin içeriği bitince gelen ilk ölçü başına düşer. "Daha yakın" bir vuruş istemek içeriği kısaltmak demektir; bu bir tasarım kararıdır.

Çözücü bu ilişkilerden anahtar kareleri hesaplar. Herhangi bir şey değiştiğinde (metin uzunluğu, dil, müzik, süre, en-boy oranı) **film kendini yeniden çözer**. Her şey tutarlı kalır.

**Bunun açtığı kapılar:**
- **Cerrahi düzenleme:** "Kartı biraz geciktir" bir kısıtın değişmesidir; geri kalan her şey kendiliğinden doğru kalır.
- **Varyasyon motoru:** 9:16 versiyon, 15 sn kesim, Almanca versiyon (daha uzun metinler!): hepsi yeniden çözümdür, elle iş değildir.
- **Müzik değişimi:** Kesmeler yeni vuruş ızgarasına kendiliğinden oturur.
- **Yapay zekâ için ideal dil:** Claude "kart başlıktan sonra gelsin, 120 ms örtüşsün" diye düşünür; anahtar kare matematiğiyle uğraşmaz. Niyet seviyesinde konuşmak, en iyi olduğu seviyede konuşmak demek.
- **Uzman kaçış kapısı:** Her özellik istenirse elle anahtar kareye "sabitlenebilir". Kısıt ve elle kontrol yan yana yaşar, tıpkı Figma'da Auto Layout ile mutlak konumun bir arada olması gibi.

---

## 3. Yapay zekâ bir ortak çalışan: canlı belge

- Belge, şemaya bağlı **olay kaynaklı bir operasyon günlüğü** üzerinde tutulur (§12, `docs/veri-mimarisi.md`). Yapay zekânın düzenlemeleri, başka bir kullanıcının düzenlemeleri gibi **operasyonlardır**: geçmişte görünür, geri alınabilir, karşılaştırılabilir.
- **Öneri dalları:** Yapay zekâ önerilerini ana belgeye doğrudan yazmaz; bir dal açar. Kullanıcı bunu kod incelemesi gibi görür ve kabul eder, reddeder ya da bir kısmını alır. Önce/sonra karşılaştırması burada doğal olarak oluşur.
- **Paralel çalışma:** Kullanıcı açılış sahnesiyle uğraşırken yapay zekâ kapanışı cilalayabilir. Ekranda yapay zekânın "hayalet imleci" görünür.
- Aynı altyapı, ileride insanlar arası ekip çalışmasını da bedavaya verir.

---

## 4. Motor modülleri

| Modül | Sorumluluk | Teknoloji önerisi |
|---|---|---|
| **Belge** | Sahne grafiği, zaman çizelgesi, niyet/kısıt/anahtar kare, stabil kimlikler, sürüm geçmişi | Rust; kendi tipli, olay kaynaklı operasyon günlüğümüz (§12) |
| **Zaman çözücü** | Kısıtlardan anahtar kare üretimi, artımlı yeniden çözüm | Rust; fark kısıtları, tam sayı aritmetiği ve en erken çözüm, ardından yalnızca ileri vuruş yapıştırma. Çelişki, en küçük döngüsüyle raporlanır ([ADR 0018](adr/0018-kisit-dili-fark-kisitlari.md)) |
| **Değerlendirici** | Belge ve t zamanı → çözülmüş sahne; bağımlılık grafiğiyle yalnızca değişeni yeniden hesaplar | Rust; `atelier-eval` ([ADR 0030](adr/0030-degerlendirici-ve-cozulmus-sahne.md)) |
| **Renderer** | Render grafiği: vektör, metin, görüntü/video, shader, kompozit, renk yönetimi, gerçek hareket bulanıklığı (ayrıntı: `docs/render-mimarisi.md`) | Rust + wgpu (Metal/Vulkan/DX12/WebGPU); 2D vektör için Vello, soyutlama arkasında Skia yedeği (§12) |
| **Metin motoru** | Şekillendirme, değişken fontlar, glif bazlı animasyon, satır kırma, çift yönlü metin | HarfBuzz ailesi (rustybuzz) + parley / cosmic-text sınıfı yerleşim |
| **Ses motoru** | Oynatma senkronu, vuruş/bölüm analizi, SFX yerleşimi, miks, LUFS | Rust: cpal, symphonia ve kendi DSP'miz |
| **Medya G/Ç** | Video çözme/kodlama, donanım kodlayıcılar, içe/dışa aktarım (MP4, ProRes, WebM, GIF, SVG, Figma). Lottie'ye yalnızca "Lottie-güvenli" primitive alt kümesi aktarılır (Lottie efektlerin çoğunu sessizce düşürüyor) | FFmpeg + VideoToolbox / NVENC |
| **Algı modülü** | Hareket telemetrisi, linter'lar, dikkat haritası, kare farkı (`docs/cozumler.md` Y1–Y2) | Rust, motorun içinde, gerçek zamanlı |
| **Primitive çalışma zamanı** | Primitifler **veri** (niyet şablonu) ya da **kod** olabilir: kum havuzlu TypeScript mantığı ve WGSL shader. İkisi aynı sözleşmeye uyar; Claude her filme özel kodlu primitif yazar ([ADR 0029](adr/0029-kodlu-primitifler-birinci-sinif.md)). GSAP kullanılmaz: lisansı kodsuz görsel animasyon araçlarında kullanımı yasaklıyor | Gömülü JS motoru (kum havuzlu, kare-saf) + wgpu |
| **Komut API'si** | Arayüzün, yapay zekânın ve eklentilerin kullandığı **tek** API. Yapay zekâ, kullanıcının yapabildiği her şeyi aynı yoldan yapar | Tipli komutlar; dışarıya MCP sunucusu olarak da açılır |

---

## 5. Dil kararları ve gerekçeleri

| Katman | Dil | Neden |
|---|---|---|
| **Motor çekirdeği** | **Rust** | After Effects seviyesinde performans, bellek güvenliği (çökme bir masaüstü yaratıcı uygulamasında en büyük güven kaybıdır), wgpu ile tüm GPU API'leri, güçlü **WebAssembly** desteği. Alternatif C++ (Skia ekosistemi, Figma ve Rive'ın tercihi): mümkün ama küçük bir ekip için daha riskli. |
| **Shader'lar** | **WGSL** | wgpu'nun yerli dili; tarayıcıdaki WebGPU ile de birebir aynı. Claude'un yazdığı bir shader her yerde çalışır. |
| **Arayüz** | **TypeScript + React**, **Tauri 2** kabuğu içinde; bileşenler React Aria Components üzerine kendi tasarım sistemimiz | Panelleri en hızlı ve en iyi geliştirebileceğimiz ekosistem. **Tuval ve zaman çizelgesi HTML değil**: Rust motorunun doğrudan GPU'da çizdiği yerli yüzeyler. Ayrıntı ve yedek yollar: `docs/teknoloji-yigini.md` §3 |
| **Primitive mantığı / ifadeler** | **TypeScript** | After Effects'in JS ifadelerinin modern hali. Claude bunu çok iyi yazıyor. |
| **Bulut yapay zekâ beyni** | **TypeScript** (resmi Anthropic SDK) | Ajanlar, direktifler, eleştirmenler, şampiyon/rakip döngüsü. Arayüzle aynı dil, tipler paylaşılır. Not: Anthropic'in resmi Rust SDK'sı yok; motor Claude'u doğrudan çağırmaz, beyinle konuşur. |
| **Senkron sunucusu** | **Rust**: motorla aynı belge crate'i | Sunucu her operasyonu masaüstüyle birebir aynı kodla doğrular; iki tarafın semantiği asla ayrışmaz |
| **Bulut altyapısı** | AWS (`eu-central-1`): Aurora PostgreSQL, S3, Temporal Cloud, EC2 GPU | Gerekçe: `docs/teknoloji-yigini.md` §1–§2 |
| **Render çiftliği** | **Rust**: aynı motor, başsız, Linux + GPU | Bulutta final render, varyantlar ve eleştirmen kareleri. Masaüstüyle aynı motor, aynı çıktı. |
| **ML / araştırma** | **Python** | Ödül modeli eğitimi, ses analizi prototipleri. Ürün yolunda değil. |

**Özet:** Rust (motor) + TypeScript (arayüz, beyin, ifadeler) + WGSL (shader). Ürün yolunda üç dil; Python yalnızca araştırmada.

---

## 6. Beyin bulutta, eller masaüstünde

Motor ve arayüz masaüstünde çalışır; yapay zekâ orkestrasyonu bulutta.

- **Direktifler bizim en değerli varlığımız.** Masaüstü uygulamasının içine gömülürlerse kopyalanabilirler. Bulutta kalırlar.
- **Önbellek ve maliyet merkezde:** Prompt önbellekleme bütün kullanıcılar için ortak çalışır; kullanım ölçümü ve faturalama tek yerde yapılır.
- **Uygulama güncellemesi gerekmez:** Model, direktif ve eleştirmen iyileştirmeleri anında herkese ulaşır.
- **Ağır işler buluta:** Paralel varyantlar ve 4K final render çiftlikte üretilir; kullanıcının bilgisayarı yorulmaz.
- **Çevrimdışı mod:** Elle düzenleme, önizleme ve yerel render tamamen çalışır. Yalnızca yapay zekâ özellikleri bağlantı ister.
- **Motor çekirdeği beyinde de koşar:** `atelier-doc`, `atelier-solver`, `atelier-motion` ve `atelier-perception`'ın linter'ları ve ajan kapıları beyinde WASM olarak çalışır; değerlendirici (`atelier-eval`) ve analitik telemetri beyinde render'ın derlemesiyle aynı yerli bir süreçte (`atelier-telemetry`, [ADR 0082](adr/0082-telemetri-beyinde-yerli-surecte.md)). Claude'un yazdığı betik beyinde derlenir ve kum havuzunda çalışır; kabul hattı, çözücü, linter ve telemetri masaüstüne gidip gelmeden döner ([ADR 0051](adr/0051-film-yazim-sdk.md)). Render (`wgpu`) beyinde yoktur; kare ve klip render işçisinden gelir.

Masaüstü motor, gerektiğinde buluta belge anlık görüntüsünü, telemetriyi, hareket şartnamesini ve seçili kareleri gönderir; bulut, motora operasyon `batch`'leri, öneri dalları ve köken (betik) döner.

---

## 7. Tek motor, üç ev sahibi

Rust çekirdek üç yerde aynı kodla çalışır:
1. **Masaüstü:** Yerli, tam GPU gücüyle.
2. **Web (ileride):** WebAssembly + WebGPU. Paylaşım bağlantıları, inceleme ve hafif düzenleme. Figma'nın izlediği yol bu.
3. **Bulut:** Başsız render çiftliği.

**Uygunluk testleri:** Her ev sahibi aynı "altın kare" setini render eder. Farklar eşik içinde olmalı.

> ⚠️ **Dürüst not:** Farklı GPU ve sürücülerde bit-bit aynı çıktı garanti edilemez. Bu yüzden "dokunulmayan piksel değişmez" sözü, **aynı render arka ucu içinde** belge hash'i ve kare hash'iyle garanti edilir. Ev sahipleri arasında ise algısal bir eşikle karşılaştırma yapılır.

---

## 8. Performans hedefleri (taslak)

- Tipik bir ürün motion sahnesinde (yüzlerce katman, gren, bulanıklık) **4K zaman çizelgesinde 60 fps** gerçek zamanlı ileri-geri sarma
- Bir kısıt değişikliğinden sonra yeniden çözüm ve ilk karenin görünmesi: algılanamayacak kadar kısa (hedef <100 ms)
- Bir yapay zekâ düzenlemesinin önizlemeye yansıması: saniyeler mertebesinde (çoğu düzenleme kısmi render)
- Telemetri ve linter: render'sız, gerçek zamanlı

### 8.1 Motorun yerleşik varsayılanları

Araştırmanın en önemli bulgusu: **slop, sayısal varsayılanların boş bırakıldığı yerde, modelin ve çerçevenin varsayılanlarıyla doluyor.** Örneğin Remotion'ın ve Core Animation'ın varsayılan yayı ≈%16 taşıyor; Apple'ın kendi "abartılı" sınırının üstünde. Bu yüzden kendi motorumuzda varsayılanlar boş bırakılmaz; Apple hizalı değerler motorun içine gömülür (kaynaklar: `docs/arastirma/01-…` §7).

- **Hareket modeli:** Yaylar Apple'ın algısal modeliyle tanımlanır: süre T ve zıplama b. Fizik `k = (2π/T)²`, `c = (1 − b)·4π/T`, `m = 1`. Motorun varsayılan yayı `T = 0,5 sn, b = 0` (taşma yok). "Config verilmemiş yay" diye bir şey yoktur; her hareket bir token'a bağlanır (`docs/mimari.md` §3.2'deki set).
- **Zıplama sınırı genliğe duyarlı:** Linter yalnızca b değerine değil, **taşmanın mutlak genliğine** bakar. Apple'ın WWDC24 metin tarifi yüksek zıplamalı bir yay kullanıyor, ama genlik birkaç piksel olduğu için kabul edilebilir.
- **Zaman kareye oturur:** Çözücü anları hedef kare hızının karelerine yuvarlar. Süreleri ayrı ayrı yuvarlamaz; aksi halde eşitlik zincirleri (`çıkış.bitiş = düğüm.bitiş`) karede bozulurdu.
  - Kare süresinin tam katı olan süreler aynı kalır: 30 fps'te 300 ms = 9 kare.
  - Diğerleri başlangıca göre bir kare oynayabilir: 24 fps'te 300 ms, 7 ya da 8 kare.
  - Ayrıntı: `spec/01-kanonik-kodlama.md` §6.4.
- **Metin hareketi: ölçülmüş iki aile.** Tek bir varsayılan yok. Markanın hareket kişiliği hangisini (ya da hangi karışımı) kullanacağını seçer.
  1. **"Belirme" ailesi** (Apple, WWDC24 tarifi; resmi):
     - Toplam 0,9 sn, eleman başına 0,4 sn
     - Glif opaklığı easeIn
     - Bulanıklık glif yüksekliği ÷ 16'dan 0'a
     - Dikey konum alt uzantıdan 0'a, yayla
     - Yalnızca vurgulanan kelimeler canlandırılır
  2. **"Yaz ve süzül" ailesi** (0007, GPT-5; 19 animasyon kare kare ölçüldü, T70):
     - Glifler tek karede tam opak belirir: fade, bulanıklık ve ofset yok
     - Akıcılığı harfler değil, satırın **hiç kesilmeyen konum hareketi** taşır: satır, ilk yeni harfle birlikte tam cümlenin son ortalanmış konumuna **tek bir tween** ile süzülür (`cubic-bezier(0, 0.25, 0, 0.95)`, ~600 ms)
     - Yazım ritmi: ilk 1–3 kelime blok halinde gelir, ardından kelime içinde 67 ms, boşluktan sonra 133 ms aralıklarla devam eder; vurgulu kelimeden önce 600 ms duraklama
- **Ölçülmüş ev eğrileri** (0007): Giriş ve süzülmelerde en iyi uyan aile, **başlangıçta dikey teğeti olan** cubic-bezier'dir (`x1 ≈ x2 ≈ 0`). Bu eğri 11 girişe 0,06 px medyan hatayla oturuyor. easeOutExpo, Quint ve Circ ise 3–20 kat daha kötü uyuyor. Çıkışlar üstel ease-in (τ ≈ 125 ms), yerleşim değişimleri güçlü bir in-out bezier (`0.92, 0.03, 0.06, 0.98`, ~630 ms). Bu eğriler `docs/mimari.md` §3.2'de token olarak tanımlı. Ayrıntı: `references/launch-film/0007-openai-introducing-gpt5/motion-measurements.json`.
- **Süreksizliği hıza gizle** (T71): İçerik değişimi, hareketin hız tepesindeki tek kareye yerleştirilir. Çözücü, takas ve yerleşim değişimlerinde içerik değişim karesini otomatik olarak eğrinin en hızlı noktasına koyar.
- **Kamera:** Pan hızı kadraj genişliğinin %14,3'ü/sn ile sınırlı. Çözücü daha hızlı bir kamera yolunu ya yavaşlatır ya da hareket bulanıklığı ekler.
- **Erişilebilirlik:** Her belgenin bir "azaltılmış hareket" çözümü vardır: x/y/z geçişleri solmaya döner, z derinliği ve bulanıklık geçişleri kapanır. Flaş eşiği (saniyede ≤3) çözücü seviyesinde kontrol edilir.
- **Ses:** Loudness profilleri ve true peak sınırı (−1,5 dBTP hedef, −1,0 sert) dışa aktarımın parçasıdır; ölçüm kodlamadan sonra yapılır.
- **Determinizm sabitleri:** Font dosyaları, renk uzayı, GPU arka ucu ve motor sürümü her belgeyle birlikte kaydedilir.

---

## 9. After Effects'e karşı

| Alan | After Effects | aurmotion |
|---|---|---|
| Zamanlama | Mutlak anahtar kare, elle kaydırma | Niyet ve kısıt; otomatik yeniden çözüm |
| Değişikliğin dalga etkisi | Elle | Çözücü |
| İfadeler | Zor JS | Yapay zekâ yazar; çoğu zaman gerek bile kalmaz |
| Anlam | Katman sadece katmandır | "Bu bir başlık, bu ürün arayüzü"; motor ne olduğunu bilir |
| Ön izleme | RAM önizleme bekleme | GPU gerçek zamanlı |
| En-boy / süre / dil varyantları | Her biri ayrı proje | Tek belge, yeniden çözüm |
| Ses senkronu | Elle işaretleme | Yerli vuruş ızgarası |
| Kalite kontrolü | Göz | Ölçen motor |
| İş birliği | Dosya gönder | Canlı belge, öneri dalları |
| Web çıktısı | Eklentilerle (Lottie) | Yerli: video ve etkileşimli web bileşeni |

**Bilinçli olarak yarışmadığımız alanlar:** Rotoskop, kamera takibi, keying, VFX kompoziti, karakter rig'leme. İhtiyaç olursa içe aktarım ve eklentiyle çözülür.

---

## 10. Aşamalama: motor önce, başsız başla

1. **Önce niyet belgesi şartnamesi:** şema, kısıt dili ve çözücünün anlamsal kuralları. Ürünün kalbi bu belge; motor onun yorumlayıcısı. Yazıldı: [`spec/`](../spec/README.md).
2. **Ara renderer yok; gerçek motor başsız başlar.** İlk kilometre taşı arayüzsüz bir çıktı: belge → çözücü → render grafiği → 4K ProRes/MP4 ve hash raporu. Kalite kapıları `docs/render-mimarisi.md` §12'de.
3. **Kuzey yıldızı testleri** (`docs/mimari.md` §6) bu başsız motorla yapılır. Kanıtladığımız şey ürünün kendisi olur.
4. Ardından Tauri içinde gerçek zamanlı **görüntüleyici**, ardından **düzenleyici**, ardından **yapay zekâ ortak çalışma** (öneri dalları).
5. **Hiçbir şey iki kez yazılmaz:** Primitifler veri ya da sözleşmeli koddur (TypeScript mantığı, WGSL). Remotion ve HyperFrames yalnızca kıyas referansı olarak kullanılır.
6. Önce macOS, sonra Windows.

---

## 11. Geleceğe açılan kapılar

- **Hareket otomatik düzeltmesi:** Telemetri ve tercih verimizle eğitilmiş küçük modeller, siz çalışırken önerir: "Bu giriş diğer üçüyle aynı karede başlıyor, 80 ms kaydırayım mı?"
- **Üretken katmanlar:** Görüntü ve video üreten modeller, motorun içinde **düzenlenebilir bir katman** olarak yer alır. Prompt ve seed katman özelliğidir, istenince yeniden üretilir. Deterministik vektör/UI katmanları ile üretken piksel katmanları aynı belgede birleşir.
- **Kişiselleştirilmiş video:** Tek belgeden binlerce kişiye özel versiyon (isim, ürün, dil), bulut çiftliğinde.
- **Etkileşimli çıktı:** Aynı belge, hover ve scroll'a tepki veren bir web bileşeni olarak dışa aktarılır.
- **Ajanlarla birlikte çalışabilirlik (S3):** Motor MCP sunucusu olarak dışarı açılır; Claude Code gibi ajanlar motoru doğrudan kullanabilir.

---

## 12. Kararlar

Bu sorular v0.1'de açıktı. Ölçüt "en yüksek kalite standardı" olarak belirlendi ve buna göre karar verildi.

1. **2D vektör renderer: Vello (wgpu üzerinde) birincil, bir renderer soyutlamasının arkasında.**
   - **Gerekçe:** Video kalitesini asıl belirleyen şey boru hattıdır: doğrusal ışıkta float kompozit, süper örnekleme, gerçek hareket bulanıklığı, gren ve dither. Bunların hepsi her durumda bizim wgpu kompozitörümüzde yaşar (`docs/render-mimarisi.md`). Vello aynı GPU API'si içinde kalır (kopya yok), analitik kenar yumuşatma ve f32 hassasiyet verir, Rust yerlidir ve metin için aynı ekosistemin font ve yerleşim kütüphaneleriyle bütünleşiktir.
   - **Kalite kapısı:** Vello, altın kare setinde yüksek örneklemli bir CPU referans render'ına karşı ölçülür: kenar hatası, ince serif çizgilerinde titreme, gradyan bantlaşması, 4K akıcılığı. A2.5'te ölçüldü: Vello kalır, eğriler CPU'da düzleşir ([ADR 0060](adr/0060-vello-kalir-egriler-cpu-da-duzlesir.md)); örtüşen konturlar açık ([ADR 0061](adr/0061-ortusen-konturlar-cpu-da-birlesir.md)).
   - **Yedek:** Kapıyı geçemezse aynı soyutlamanın arkasında Skia (Graphite) devreye girer.
2. **Belge altyapısı: kendi tipli, olay kaynaklı operasyon günlüğümüz.**
   - **Yapı:** Figma tarzı. Özellik düzeyinde son yazan kazanır; çocuk sıralaması kesirli indekslemeyle tutulur; çevrimiçiyken sıralamayı sunucu belirler; çevrimdışıyken yerel öncelikli çalışır.
   - **Gerekçe:** Genel CRDT'ler şemadan habersizdir; birleşmeden sonra anlamsal olarak geçersiz durumlar (kırık kısıt, döngü) üretebilir. Bizim günlüğümüz her operasyonu şemaya ve çözücüye karşı doğrular. Deterministik yeniden oynatma ve hash'leme verir; yapay zekânın öneri dallarını doğal olarak taşır.
   - **Kapsam:** İş birliği altyapısı ilk günden içinde; çok kullanıcılı arayüz S2'de. Ayrıntı: `docs/veri-mimarisi.md`.
3. **Platform: önce macOS.** Metal, donanım ProRes kodlama, P3/HDR ekranlar ve tasarımcı kitlesi. Mimari ilk günden çapraz platformdur (wgpu, Tauri). Windows S2'de. Linux yalnızca render çiftliğinde.
4. **Kalite kanıtı: ara renderer yok, gerçek motor başsız başlar** (§10).
   - **Bedeli:** İlk kanıt biraz daha geç gelir.
   - **Kazancı:** Çöpe gidecek hiçbir şey yazılmaz ve kanıtlanan şey ürünün kendisidir.
5. **Fiyatlandırma: kredi tabanlı, video başına.** Kredinin karşılığı, ilerleyen günlerde gerçek maliyet ölçümleriyle (token, GPU-saniye, depolama) belirlenecek. Ölçüm altyapısı ve çift girişli kredi defteri ilk günden vardır (`docs/veri-mimarisi.md` §6).
6. **Çevrimdışı yapay zekâ: hayır.** Elle düzenleme, önizleme ve yerel render çevrimdışı çalışır; yapay zekâ çevrimiçidir.
7. **MCP / ajan erişimi: S3.** İlk aşamada yok. Komut API'si zaten tek ve tipli olduğu için ileride dışarı açmak kolaydır.
8. **Claude'un yazdığı kod: SDK → belge** ([ADR 0051](adr/0051-film-yazim-sdk.md), 2026-10-24).
   - **Gerekçe:** Operasyon dizisi makine arayüzüdür, Claude'un biçimi değildir; serbest kod Claude'un biçimidir ama belgesizdir. `packages/types` üstüne ince, üretilmiş bir TypeScript SDK'sı ikisini birleştirir: Claude kod yazar, motor belge alır. Betik köken olarak saklanır; belge tek gerçek kalır; kullanıcının doğrudan düzenlemesi ve yapay zekânın betiği aynı günlüğe yazar.
   - **Yeniden açma koşulu:** A4.0'ın ilk deneyi ölçtü ve 3× tutmadı; eşik ölçüme göre düzeltildi ([ADR 0062](adr/0062-sdk-esigi-olcume-gore-duzeltildi.md), 2026-10-24): hacim cırcırla korunur, asıl ölçüt A4.2'nin düzeltme döngüsü deneyidir; SDK orada deneme sayısını düşürmez ya da yama doğruluğunu bozarsa karar yeniden açılır.
