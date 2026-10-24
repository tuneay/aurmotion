# Mimari sıçrama: Claude'un yazdığı kod motora nasıl bağlanır

> **İşlendi (2026-10-24, kullanıcı onayı "ne lazımsa yap").** Yedi önerinin hepsi işlendi: ADR [0051](../adr/0051-film-yazim-sdk.md) (Ö1), [0052](../adr/0052-kodlu-primitif-ciktilari.md) (Ö2), [0053](../adr/0053-hakem-protokolu.md) (Ö4), [0054](../adr/0054-iraksama-kapisi.md) (Ö6); Ö3, Ö5 ve Ö7 `mimari.md` §3.2, §3.3, §3.5, §3.6 ve §4'e, yol haritasına A1.5 ve A4.0 adımları olarak. Taslak ADR dosyaları numaralanıp `docs/adr/` altına taşındı. İşleme sırasında iki ek: **hareket şartnamesi tek dil** (plan, ölçüm ve eleştiri aynı Rust şemasında; derleme döngüsü hedef ile ölçüleni otomatik karşılaştırır) ve **marka paketi** (kimlik, ustalaştırılmış bileşenler, imza primitifleri, tarifler ve önbellekli direktif ön eki tek hash'li paket). Bir düzeltme: P5 dalı (ADR 0046) mantık modülüne `content` kanalında vektör çizim vermişti; Ö2'nin "geometri çıkışı" yeni kanal değil, bu kanalın üstüne kurulur. ADR numaraları 0042–0050 paralel oturumların dallarında olduğu için 0051'den başlandı. Aşağıda yalnızca §7'deki taslak ADR bağlantıları numaralı ADR'lere çevrildi. Yol haritası adım numaraları belge yazılırken eski bir kopyaya göreydi; güncel haritada A4.3 yapay zekânın kod yazması, eleştirmenler **A4.4**, kuzey yıldızı **A4.5**. Metindeki "A4.3 eleştirmen" ve "A4.4 kuzey yıldızı" buna göre okunmalı; ADR'ler ve yol haritası doğru numarayla yazıldı.
>
> **Durum (yazıldığında):** Öneri. Hiçbir madde kullanıcı onaylamadan karar değildir. Mevcut belgeler, ADR'ler ve yol haritası değiştirilmedi; benimsenen maddeleri koordinasyon oturumu işler.
> **Hazırlayan:** Fable oturumu, 2026-10-24 ([prompt](../oturumlar/fable-mimari-sicrama.md)). Kod yazılmadı.
> **Kanıt düzeyleri:** Her iddia bir etiket taşır. **[ölçüm]**: biz ya da bağımsız biri ölçtü; n yazılır. **[standart]**: yayımlanmış standart ya da hesap. **[öneri]**: yayımlanmış öneri, satıcı ya da ikincil kaynak. **[görüş]**: bu oturumun yargısı; deneyle doğrulanmalı. **[hedef]**: ulaşılması istenen, henüz ölçülmemiş değer. `FELSEFE.md` ilke 3.
> **Soru:** aurmotion'ı 5–10 kat ileri taşıyacak şey ne? Kat, şu dört ölçütten en az birinde ölçülür: kör testte kazanma oranı (Claude Motion'a ve stüdyo işine karşı); bir filmin brief'ten L3'e süresi ve maliyeti; markalar arası benzersizlik; kullanıcının bir düzeltmeyi yalnızca bir kez söylemesi.

---

## 0. Yönetici özeti

**Cevap tek cümlede:** Claude filmi **kod yazarak** üretsin, tıpkı Claude Motion'daki gibi; ama yazdığı kod serbest bir HTML dosyası değil, **motorun tiplerinden üretilmiş bir TypeScript SDK'sı** olsun. Bu kod niyet belgesine ve kodlu primitiflere **derlenir**; belge tek doğruluk kaynağı kalır. Çözücünün çelişki raporu derleyici hatası gibi, render ve ölçüm test raporu gibi döner. **Kalem kod, kâğıt belge.**

Bugünkü mimaride Claude'un birincil yolu tipli operasyon yazmak, kod ikinci yol (ADR 0002, 0029). Bu belge ikisini yer değiştirmiyor; **aralarına bir derleyici koyuyor.** Operasyonlar makine arayüzüdür, Claude'un en iyi olduğu biçim değildir. Serbest kod Claude'un en iyi olduğu biçimdir, ama ölçülemez ve cerrahi düzenlenemez. SDK ikisinin ortasıdır: Claude kod yazar, motor belge alır. Hiçbir kabul edilmiş karar tersine dönmüyor (§7).

Claude Motion'ı yenmek için gereken asıl fark kodun kendisi değil, **kodun etrafındaki döngü**: Claude'un her denemede gördüğü (telemetri, kare, kısa klip), ölçtüğü (linter, kalibre eleştirmen) ve geri döndüremediği (cırcır) bir ortam. Anthropic'in kendi rehberi bunu tek cümleyle söylüyor: Claude'a çalıştırabileceği bir kontrol ver, döngü kendi kendine kapanır; verme, doğrulama döngüsü sen olursun ([Claude Code best practices](https://code.claude.com/docs/en/best-practices)) [öneri, resmi]. Claude Motion'da bu döngü yok: kullanıcı doğrulama döngüsünün kendisi (§1.3).

### Yedi öneri, etkiye göre

| # | Öneri | Hangi ölçüt | Kat tahmini | Kanıt | İlk deney | Yol haritası |
|---|---|---|---|---|---|---|
| **Ö1** | **Film yazım SDK'sı ve derleme döngüsü.** Claude filmi TypeScript ile yazar; kod operasyona derlenir; çelişki raporu derleyici hatası, ölçüm test çıktısı | Süre ve maliyet; tek düzeltme | Yazım token'ında 3–8 kat azalma; reddedilen deneme sayısında düşüş | [görüş] | Beş örnek belgeyi ham operasyon ve SDK ile yazdır; token, deneme, süre ölç; altın hash'ler bit bit tutmalı | Yeni adım **A4.0**, A4.2'den önce; P5 ile kum havuzu ortak |
| **Ö2** | **Taban eşitliği paketi.** Kodlu primitife geometri çıkışı, veriye bağlı geometri, deterministik benzetim; uzamsal düzen | Kazanma oranı (kaybedilen brief sınıfı kalmaz) | Grafik, düzen ve prosedürel brief'lerde sıfırdan rekabete | [görüş] | Claude Motion'ın beş resmi kullanımını sözleşmeyle kâğıt üstünde yaz; çıkamayan her nokta bir boşluk | P5 kapsamı büyür; yeni adım **A1.5** şema 2 |
| **Ö3** | **Gözler saniyeler içinde.** Render'sız telemetri ve hareket şartnamesi, olay tabanlı kontak föyü, kısa proxy klip; hepsi beyinde araç | Süre; kazanma oranı | L3'e tur sayısında 2–5 kat azalma | [öneri] + [görüş] | 20 düzenleme görevi, telemetri metniyle ve metinsiz; "istenen değişti, başka yer bozulmadı" oranı | A3.2, A2.6; `atelier-eval` ve `atelier-perception` WASM hedefi |
| **Ö4** | **Dürüst hakem protokolü.** Kör, iki sıralı, yazarı görmeyen, çapraz aileli, kalibrasyon kapılı, Bradley–Terry'li eleştirmen; insan paneli ve istatistiksel güç | Hepsi (ön koşul) | Cırcırın yönünü belirler; ölçülemeyen kat yoktur | [ölçüm] yanlılık; [standart] güç | 50 çiftlik kalibrasyon seti; insanla uyum ve konum çevirme oranı | A4.3; A4.4'ün güç hesabı |
| **Ö5** | **Hareket grameri ve imza üreteci.** Primitiflerin üstünde koreografi tarifleri, tipli marka hareket kimliği, logodan imza anı üreten kodlu primitif turnuvası, yenilik puanı | Benzersizlik; stüdyoya karşı kazanma | Logo kapalı tanıma testinde ölçülür | [ölçüm] n = 2 (Y13 saha testi) | ElevenLabs kimliğinin 9 kuralıyla 3 imza anı yazdır; kütüphane varsayılanıyla kör karşılaştır | P9, A4.3 |
| **Ö6** | **Iraksama kapısı.** Tipiklik tahminli rota çeşitliliği, ürün takası testi sert kapı, portföy benzersizlik bekçisi, ikinci derece varsayılan sayacı | Benzersizlik; "yapay zekâ mı yaptı" oranı | Markalar arası benzerlik dağılımında ölçülür | [görüş] | 10 brief × 3 rota; hareket imzası uzaklığı ve panelin markaya göre gruplama testi | A4.2, A4.3 |
| **Ö7** | **Saniyelik iterasyon.** Çekim düzeyinde içerik adresli derleme ve render, paralel çekim ajanları, katmanlı önbellek, rol bazlı model yönlendirme, kredi başına kalite | Süre ve maliyet | Düzenleme → telemetri < 1 sn, → proxy kare < 3 sn | [ölçüm] çözücü 44 ms; [hedef] | Çok çekimli belgede tek çekim değişince önbellek isabeti ve kare süresi | A2.6, A3, A4, A8.4 |

### En etkili üç öneri ve ilk deneyleri

1. **Ö1, SDK ve derleme döngüsü.** Motor değişmeden, yalnızca `packages/types`'ın üstüne elle yazılmış ince bir TypeScript katmanıyla beş örnek belgeyi ([`spec/ornekler`](../../spec/ornekler/README.md)) Claude'a iki biçimde yazdır: ham operasyon ve SDK. Ölçütler: çıktı token'ı, kabul hattına kadar deneme sayısı, altın baytlarla hash eşitliği. Bir gün, birkaç dolar.
2. **Ö3, gözler.** Var olan render edilebilir bir belgede 20 düzenleme görevi; bir kolda yalnızca belge, öbüründe belge + hareket şartnamesi metni + kontak föyü. Ölçüt: isteneni değiştirip başka yeri bozmama oranı, tur sayısı. Telemetri `atelier-eval` üstünde analitik hesaplanır; GPU gerekmez.
3. **Ö4, dürüst hakem.** 50 çift (emsal kütüphanesinden A ve C çıtalı klipler, kendi erken çıktılarımız), her çift iki sırayla, iki yargıç kurgusu (yazarla aynı bağlam / yalnızca render gören taze bağlam). Ölçüt: insan sıralamasıyla uyum, sıra çevirince karar çevirme oranı.

---

## 1. Taban çizgisi: Claude Motion ve serbest kod yolu

### 1.1 Ne yapıyor (resmi kaynaklar)

- 8 Ekim 2026'da Claude Dashboards ile birlikte beta; Team ve Enterprise planlarında. Team'de varsayılan açık, Enterprise'da sahip "Organization settings › Artifacts" altında açana kadar kapalı ([Anthropic](https://claude.com/resources/articles/dashboards-and-motion), [Claude Help](https://support.claude.com/en/articles/17454997)) [resmi].
- "Claude, metnini, grafiklerini, şekillerini ve görsellerini canlandıran kod yazar." Video üretim modeli kullanmaz; gerçekçi görüntü ve insan üretmez [resmi].
- Her animasyon **Motion şablonundan** üretilmiş bir artifact'tir. Düzenleme sohbetten ("ikinci sahneyi yavaşlat", "Q3 sayısını %18 yap") ya da editörden yapılır; "bir kelime, bir sayı ya da zamanlama gibi tek bir ayrıntıyı değiştirirsin, gerisi olduğu gibi kalır" [resmi].
- Dışa aktarma yalnızca MP4. MP4 Adobe, Descript, HeyGen, Higgsfield, invideo, Luma AI ve Runway'de açılabilir; Canva ve Captions "yakında" [resmi].
- Uzun ya da karmaşık animasyonlar plan kullanım limitinden tipik bir mesajdan fazla düşer; animasyon başına yayımlanmış fiyat yok. Süre, çözünürlük, kare hızı ve ses için yayımlanmış sınır yok; yalnızca istemde kaba bir hedef süre yazılması öneriliyor [resmi].
- Hedef kullanım: üç aylık raporu 30 saniyelik all-hands explainer'ına çevirmek, yönetim kurulu sunumundaki grafiği canlandırmak, onboarding için ürün turu [resmi]. Anthropic'in konumlandırması: başka araçlarda "bitirilecek" bir başlangıç noktası (araştırma raporu §0.1) [türetilmiş].

### 1.2 Nasıl bir kod yazıyor

Anthropic kodun dilini, çalışma zamanını ve render yolunu yayımlamıyor [resmi, boşluk]. Elimizdeki kanıtlar:

- Artifact "Motion şablonundan" kurulur; Claude artifact'leri tarayıcıda çalışan HTML/JS belgeleridir. Topluluk yeniden üretimleri aynı yaklaşımı Claude Code'da kurar: Canvas ya da SVG, başsız tarayıcı, FFmpeg ile MP4 ([iArt](https://www.iart.ai/blog/claude-motion-alternative)) [ikincil].
- Serbest kod yolunun en iyi belgelenmiş örneği Claude Code + Remotion ([Wireflow](https://www.wireflow.ai/blog/claude-motion-graphics), tek deney) [ölçüm, n = 1]:
  - 12 sn, 1920×1080, 30 fps klip; 22 tur; 8 dk 56 sn; API liste fiyatıyla 1,00 $; 11.528 çıktı token'ı; 99,5 sn model süresi.
  - Sürenin çoğu kurulum: `npm install` 57 sn, ilk önizleme 3 dk 43 sn (283 MB Chrome indirmesi), bir kabuk tırnak hatası 2 dk 50 sn. Tek kare 4 sn, yeniden render 13,7 sn.
  - 274 satırlık tek bileşen; girişler Remotion `spring()` ile damping 14, stiffness 120 (kütüphane varsayılanına yakın; `HRK-10` sınıfı). Inter font yığında yazılmış ama kurulu değil: Windows'ta Segoe UI'ya düştü (`TYP-08`). Kartlar belirince başlık istenmeden kaldırıldı.
  - Claude kare çıkarıp ezilmiş bir rozeti fark etti ve kartları büyütüp yeniden render etti. Yazar bunu "çoğu iş akışının atladığı adım" diye not düşüyor.
- "Varsayılan Claude + Remotion görünümü": mor-maviye kayan gradyan üstünde ortalanmış başlık, ~0,67 sn'de 20 px yukarı solma. Adı konan nedenler: belirsiz sıfatlar, tek sahnede özellik tween'lemek (çekim ve kesme yok), **ajanın kendi render'ını hiç izlememesi** ([snapcn](https://snapcn.dev/why-ai-motion-graphics-look-the-same), bileşen satan bir satıcı) [görüş, satıcı].
- Tek seferde çalışmıyor: Remotion videoları 3–100 istem, HyperFrames intro'ları ~26 istem alıyor (bir X derlemesinin DEV.to aktarımı) [ikincil].
- HyperFrames'te kural ihlalleri (duvar saati, tohumsuz rastgelelik) "hata vermez, yalnızca yanlış çıktı üretir"; bayt aynılığı yalnızca Linux'ta (araştırma notları, `code_ai_motion_tools.md`) [ikincil].

### 1.3 Nerede takılıyor

| Takıldığı yer | Kanıt | Düzey |
|---|---|---|
| Ses yok: resmi sayfalar ses için hiçbir şey vaat etmiyor; ikincil kaynaklar dışa aktarmada ses olmadığını yazıyor | Claude Help; eesel; dev.to | [resmi] boşluk; [ikincil] |
| Yalnızca MP4; ProRes, alfa, 4K, Lottie, API sözü yok | Claude Help | [resmi] |
| Anahtar kare ve zaman çizelgesi yok; bir motion designer çıktıyı "başlangıç seviyesi" diye nitelemiş; "animasyonlu slayt, film değil" | dev.to aktarımı | [ikincil, ikinci el] |
| Süre tahmini 1–4 dk, gerçekleşen 12–15 dk; aynı anda en fazla 3 render | Tek kullanıcı (16 video), blog aktarımı | [ikincil, doğrulanmadı] |
| İnce brief'te jenerik sonuç; marka kiti özelliği yok, marka kuralları brief'e elle yazılıyor | Aynı kaynak | [ikincil] |
| "Gerisi aynı kalır" iddiasının mekanizması yayımlanmamış | Claude Help | [resmi] boşluk |
| Yalnızca Team/Enterprise; en sık şikâyet erişim | eesel, X | [ikincil] |
| Veri doğruluğu: aynı kategoride Hera'da yanlış pasta grafiği oranı şikâyetleri | Product Hunt yorumları (araştırma notları) | [ikincil] |
| Kesin düzenlemede iyi, yaratıcı fikirde zayıf | r/motiongraphics aktarımı | [ikincil] |
| Beta: "performans ve güvenilirlik değişebilir" | Anthropic beta sayfası | [resmi] |

Araştırma raporunun sonucu değişmedi: "kodla animasyon ve tek kelime düzenleme" taban oldu; açık alan bunun üstündeki katman (araştırma raporu §0.1, `mimari.md` §0.1).

### 1.4 Taban eşitliği: serbest kodun yapabildiği her şey

Kural: hiçbir yetenek kaybı olmayacak. Tablo, serbest HTML/JS kodunun verdiği her yeteneği, bugünkü karşılığını ve boşluğu listeler.

| Serbest kodun yeteneği | Bizde karşılığı (bugün) | Boşluk | Kapanış |
|---|---|---|---|
| Metin, şekil, görsel canlandırma | `text@1`, `mark@1`, `solid@1`, varlıklar; dokuz kanal türü | Yok | A3.3 kanalları |
| Keyfi vektör geometri (grafik, çizim, ikon, akış şeması) | Kodlu primitifin `logic` modülü yalnızca özellik değeri döner; `shader` piksel çizer (ADR 0028 §4) | **Geometri çıkışı yok** | Ö2: `geometry` çıkış türü |
| Veriye bağlı grafik | "Veri tablosu → grafik" fikri ADR 0034'te | **Veri varlığı türü ve veriden geometri yolu yok** | Ö2: `data` varlığı + geometri |
| CSS düzeni (flex, grid, akış, hizalama) | Konum ve boyut primitif parametresi; uzamsal kısıt şema 1 dışında (`spec/README.md`) | **Uzamsal düzen yok** | Ö2: düzen primitifi (v1), şema 2'de uzamsal kısıt |
| Prosedürel ve durum taşıyan animasyon (parçacık, fizik, zincir) | Kare-saf mantık; tohumlu rastgelelik | **Kareler arası durum yok** | Ö2: deterministik benzetim |
| Keyfi easing ve yay | Yalnızca token eğrileri; `HRK-10` linter | Bilinçli çit, boşluk değil; yeni eğri kaynağıyla token olur (ADR 0028) | Var |
| Filtre, maske, bulanıklık, karışım | `blur`, `mask` kanalları; kompozit düğümleri | A3.1'de | A3.1 |
| Görsel ve video varlık | Varlıklar; A2.3 çözme | Ustalaştırma P10 | P10 |
| 3D (three.js) | Yok | **3D yok** | P7–P8; bilinçli olarak sonra |
| Kurulumsuz ilk sonuç, dakikalar içinde | Yok (A4 yazılmadı) | Ürün akışı | A4, A9 |
| Ses | Claude Motion'da yok | Biz öndeyiz | A5 |
| Düzenlemede "gerisi aynı kalır" | Hash raporu, kapsam dışı kare eşitliği | Biz kanıtlıyoruz | A3, A7.3 |

Boşlukların dördü (geometri, veri, benzetim, düzen) tek bir pakette kapanır (Ö2). 3D takvim kararıdır (P7–P8, S1/S2 kararı kullanıcıda).

---

## 2. Merkez soru: Claude film yazarken ne yazmalı?

### 2.1 Üç yol

- **Yol A, bugünkü: tipli operasyonlar.** Claude niyet belgesine `insert_node`, `set`, `batch` operasyonları yazar (`spec/04`). Kodlu primitif ikinci yoldur (ADR 0029).
- **Yol B: motion SDK'sı.** Claude filmi TypeScript ile yazar; kısıtlar, token'lar ve primitifler API'dir. Kod belgeye ve kodlu primitiflere derlenir.
- **Yol C: kod kaynak gerçeği.** Claude Motion'ın ve Remotion'ın yolu: kod saklanır; belge yoktur ya da koddan türetilir.

### 2.2 Beş ölçütte karşılaştırma

| Ölçüt | A: ham operasyon | B: SDK → belge | C: kod gerçek |
|---|---|---|---|
| **Claude'un en iyi olduğu biçim** | Hayır. JSON yama bir makine arayüzüdür: değişken, döngü, fonksiyon, ad yok; her başvuru elle yazılır; hata yerelliği zayıf. M2 örneği (`03`) 13 saniyelik bölüm için okunur biçimde 14,7 KB [ölçüm] | Evet. Tipli kod ve derleyici döngüsü; soyutlama ve yeniden kullanım. `mimari.md` §1: üretim kodu (Remotion/React, shader, yay fiziği) Claude'un güçlü yanı | Evet, ama uzun dosya kırılgan: bir yeri düzeltirken başka yer bozulur (Y4) |
| **Cerrahi düzenleme ve hash kanıtı** | Evet; tasarımın kendisi | Evet: betik küçük bir operasyon yaması üretir, belge hash'lenir, kapsam dışı kareler eşit kalır | Hayır: metin diff'i, kapsam belirsiz; "gerisi aynı kalır" kanıtsız |
| **Determinizm** | Evet | Evet: betik G/Ç'siz, saatsiz, rastgeleliksiz; aynı girdiyle aynı operasyonlar; köken olarak saklanıp yeniden oynatılabilir | Kırılgan: duvar saati ve tohumsuz RNG sessizce yanlış çıktı verir |
| **Ölçülebilirlik** | Evet; IR analitik | Evet; aynı belge | Hayır; pikselden tahmin |
| **Kütüphanenin her filmle büyümesi** | Zayıf: operasyon dizisi yeniden kullanılmaz | Güçlü: kazanan fonksiyon tarif, kazanan kod primitif, kazanan iddia kural olur | Zayıf: kod parçası kopyalanır, anlam taşımaz |
| Kullanıcının elle düzenlemesiyle birlikte yaşama | Evet | Evet: belge tek gerçek, kod kalem | Hayır: editördeki değişikliği koda geri taşımak çözülmemiş sorun |
| Çok ajanlı paralellik | Evet; kabul hattı birleştirir | Evet; çekim betikleri paralel, kabul hattı birleştirir | Zayıf (Y8) |

### 2.3 Öneri: kalem kod, kâğıt belge

**Yol B, üç kuralla:**

1. **SDK ince ve üretilmiştir.** Tipleri `packages/types`'tan (Rust'tan üretilen) alır; üstüne yalnızca ergonomi ekler: kurucular, çapa aritmetiği, tipli birimler, tarif fonksiyonları. SDK'da yeni anlam yoktur; her çağrı bir ya da birkaç operasyona açılır. Anlam belgede ve çözücüdedir (ADR 0001, 0002, 0016). Böylece "SDK lehçesi" belgeden sapamaz; sapma yuvarlak yolculuk testiyle yakalanır (§6 R1).
2. **Betik geçicidir, belge kalıcıdır.** Claude'un yazdığı film betiği bir belge anlık görüntüsüne karşı kum havuzunda çalışır; çıktısı bir operasyon `batch`'idir. Betik gerçek değil **köken**dir: hangi değişikliğin nasıl yazıldığını saklar, yeniden oynatılabilir. Kullanıcının editördeki doğrudan düzenlemesi aynı belgeye yazılır; iki gerçek yoktur.
3. **Kalıcı kod sözleşmelidir.** Yeniden kullanılacak her şey (yeni primitif, shader, marka geçişi) kodlu primitif olarak sözleşmeye girer (ADR 0028 §4, 0029); hash'le sürümlenir, kütüphaneye terfi eder.

Benzetme: AWS CDK → CloudFormation, JSX → React eleman ağacı, SwiftUI → görünüm ağacı. Yazım dili güçlü, saklanan biçim bildirimsel ve diff'lenebilir. Fark şurada: CDK'da şablon türetilmiş bir artifact'tir ve elle düzenlenmez; bizde belge **birincil** nesnedir, kullanıcı ve çözücü onun üstünde çalışır, betik ona yazan kalemlerden yalnızca biridir.

Örnek biçim (adlar ve imzalar A4.0'da kararlaşır; burada yalnızca yoğunluğu göstermek için):

```ts
const shot = film.shot("connect", {
  intent: "Entegrasyon genişliğini ritimle göster",
  productTruth: "Ürün dört aracı yerli olarak bağlar",
  duration: beats(8),
});
const bg = shot.layer("bg", grainGradient({ palette: brand.palette.sand, grain: permille(60), flow: permille(300) }));
const label = shot
  .layer("label", text({ text: "Connect your tools to", style: brand.type.display, role: "read" }))
  .enter({ style: "reveal", curve: brand.spring.smooth, because: "Cümlenin sabit kısmı; önce yerleşir" });
const target = shot.layer("target", wordSwap({ words: ["Claude", "Figma", "Notion", "Slack"], every: beats(2), bgSync: bg }));
shot.constrain(target.start).after(label.enter.end, ms(120), "Başlık oturmadan takas başlamaz");
expect(label.readingWindow).atLeast(readingTime(label.text));
```

Her satır bir ya da birkaç operasyona açılır (`insert_node`, `set constraints/<id>`). Sayı sabitleri tiplidir (`ms`, `beats`, `px`, `permille`); kaynaksız eğri yazılamaz (`curve` yalnızca token kabul eder; ölçülmüş yeni eğri `measured(...)` ile kaynağını taşır ve kütüphane sürümü ister). Varsayılan yoktur: zorunlu alan eksikse `tsc` durur. `because` zorunludur (`HRK-20`).

### 2.4 Derleme döngüsünün dört dönüşü

Claude bir betik yazdıktan sonra dört geri dönüş alır, en ucuzdan en pahalıya:

| Dönüş | Ne | Kaynak | Gecikme |
|---|---|---|---|
| 1 | **Tip hataları:** eksik alan, yanlış tür, aralık dışı sabit, kaynağı yazılmamış sayı, kimliği olmayan markaya ait token | `tsc` + SDK tipleri | ms [hedef] |
| 2 | **Kabul hattı reddi:** ayrıştırma, yapısal doğrulama, sözleşme ihlali (`prop_schema`, `reading_window`…), **çelişki raporu** (döngü, eksik süre, kaynak etiketleri, uygulanabilir öneriler; ADR 0027) derleyici tanısı olarak, **betikteki satıra bağlanmış** | `atelier-doc` + `atelier-solver` | 1201 düğümde 44 ms, rapor 89 ms [ölçüm, ADR 0027] |
| 3 | **Linter raporu:** kural kodu, seviye, yol (`HRK-10`, `TYP-01`, `HRK-01`, `GRS-12`…) | `atelier-perception` | ms [hedef] |
| 4 | **Test raporu:** hareket şartnamesi metni, koreografi şeridi, olay tabanlı kontak föyü, Claude'un yazdığı iddiaların sonucu, isteğe bağlı proxy klip | `atelier-eval` telemetrisi (render'sız) + render işçisi | telemetri < 1 sn; kare < 3 sn; klip < 15 sn [hedef] |

Satıra bağlama: SDK her operasyona onu üreten çağrının kaynak konumunu iliştirir (kaynak haritası). Çözücü `constraints/card_after_title` için 8 kenarlı, 200 ms eksik süreli bir döngü raporladığında (`04` örneğinin raporu [ölçüm]) Claude "betik, satır 42" ve üç uygulanabilir öneri görür; yolu değil. İkinci dönüşün bu zenginliği zaten var; eksik olan onu Claude'un diliyle sunmak.

### 2.5 Üç kod türü

| Tür | Ömür | Nerede yaşar | Örnek |
|---|---|---|---|
| **Film betiği** | Geçici; köken olarak saklanır | Beyin kum havuzu (P5'in JS motoru) | Çekim 5'i kuran 60 satır; "kartı 60 ms geciktir" diyen 3 satır |
| **Kodlu primitif** | Kalıcı; hash'le sürümlü | `atelier-motion` kütüphanesi, marka kapsamlı (ADR 0029) | Logodan türetilmiş imza geçişi; grenli gradyan shader'ı; veriden çubuk grafik |
| **İddia (assertion)** | Geçici ya da kalıcı | Betikle gelir; kazanan proje kuralı ya da linter kuralı olur | `expect(card.enter.start).after(title.settle.end)`; "kesme vuruştan en fazla 20 ms önde" (`SES-08`) |

İddialar "bir düzeltmeyi bir kez söyleme" ölçütünün mekanizmasıdır: kullanıcı bir şeyi düzeltince editör ajanı yalnızca yamayı değil, **o yamayı koruyan iddiayı** da yazar; iddia proje kuralı olarak saklanır (Y9.5, `FELSEFE.md` ilke 9) ve sonraki her derlemede koşar. Aynı hata iki kez yapılamaz, çünkü ikinci seferde derleme durur.

### 2.6 Neden kod kaynak gerçeği olmamalı

- Uzman kaçış kapısı ve doğrudan düzenleme (ADR 0002, M4) belgeye yazar; kodla çift gerçek sürüklenir. Kod-öncelikli hiçbir aracın çözemediği sorun budur (Framer'ın kod bileşenleri, Figma'nın dev mode'u tek yönlüdür).
- Hash kanıtı belge ve çekim önbelleği düzeyinde matematikseldir (Y4.5); kod diff'i bunu vermez.
- Operasyon günlüğü iş birliğini, öneri dallarını ve yeniden oynatmayı taşır (ADR 0003).
- Çözücü döngünün içindedir: derleme hatası kabul hattından gelir.

### 2.7 Boşluklar ve kapanış sırası

§1.4'teki boşluklar üç başlıkta kapanır: (1) kodlu primitif çıktı türleri (geometri, veri, benzetim) P5'te (Ö2); (2) uzamsal düzen önce veri primitifi, sonra şema 2 kısıtı (A1.5); (3) 3D P7–P8'de, bilinçli olarak sonra.

---

## 3. Özelleşmiş kod ortamı: hangi özellik hangi yetersizliği kapatır

Kod yazan bir modeli motion'da kat kat iyi yapan şey modelin kendisi değil, ortamıdır. Altı ortam özelliği, kapattığı yetersizlik (`cozumler.md` Y1–Y13) ve kapanış tahmini:

| Özellik | Kapattığı yetersizlik | Ne kadar | Kanıt |
|---|---|---|---|
| **Anında görsel geri bildirim:** telemetri metni, olay tabanlı kontak föyü, kısa klip (Ö3) | Y1 hareketi görmüyorum; Y5 ilk taslak final değil; Y10 yavaş iterasyon | Y1'in büyük kısmı: telemetri analitik ve render'sız; piksel denetimi kalan kısmı (shader, bantlaşma). Ajanın render'ını izlememesi varsayılan görünümün adı konmuş nedeni | [öneri] Anthropic rehberi; [görüş] snapcn; [ölçüm n = 1] Wireflow'daki öz denetim |
| **Alan API'leri:** hareket, tipografi, ses için tipli SDK; token'lar ve kısıtlar fonksiyon (Ö1) | Y4 uzun kod kırılgan; Y11 tipografi ayrıntısı; Y12 bağlam ve maliyet | Çekim düzeyi bağlam; tip sistemi "varsayılan yok" kuralını derlemede zorlar; okuma süresi, kontrast, güvenli alan API'nin içinde | [görüş] |
| **Emsallerden çıkan tarifler:** teknik kodları (T01, T69, T71…) ölçülmüş parametreleriyle SDK fonksiyonu (Ö5) | Y3 ortalamaya çekim; Y7 zevk | Emsal çapalama kod düzeyine iner; her tarif referans klibini ve ölçümünü taşır | [ölçüm] 0001 ve 0007 kare kare ölçümleri var |
| **Marka kimliği kilidi:** marka hareket kimliği tipli nesne; SDK yalnızca markanın token'larını kabul eder (Ö5) | Y13 ev slop'u; Y3 | Kimlik değerlerde değil aralıklarda ve davranışlarda yaşar | [ölçüm n = 2] Y13 saha testi |
| **Eleştirmen döngüsü:** kör, iki sıralı, taze bağlamlı hakem; cırcır (Ö4) | Y5; Y7 | Yanlılıklar ölçülmüş; mitigasyonsuz cırcır yanlış yöne döner | [ölçüm] akademik |
| **Sürümlü kod kütüphanesi:** kazanan betik parçaları tarif, kazanan kod primitif, kazanan iddia kural (Ö1, Ö5) | Y13; Y9 niyet; Y5 | Kütüphane her filmle büyür; kullanım sayısı çeşitlilik cezasına veri olur (Ö6) | [görüş] |

Y2 (duyamıyorum), Y6 (varlık) ve Y8 (paralel tutarlılık) bu listede yok; çözümleri A5, P10 ve çekim sözleşmelerinde (Ö7) duruyor ve bu belge onları değiştirmiyor.

---

## 4. Öneriler

### Ö1. Film yazım SDK'sı ve derleme döngüsü

**Fikir.** `packages/sdk` (kod adı `atelier-sdk`): `packages/types`'tan üretilen tiplerin üstünde ince bir TypeScript katmanı. Claude bir çekimi ya da bir düzenlemeyi bu SDK ile yazar; betik beyinde kum havuzunda çalışır, operasyon `batch`'i üretir; kabul hattı (doğrulama + çözücü), linter ve telemetri sonucu derleyici tanısı ve test raporu olarak döner (§2.4). Üç kod türü §2.5'te.

**Neden 5–10 kat.** Ölçüt: brief'ten L3'e süre ve maliyet; tek düzeltme. Tahmin: aynı belgeyi yazmak için çıktı token'ı 3–8 kat azalır; kabul hattına kadar reddedilen deneme sayısı düşer, çünkü hataların çoğu birinci ve ikinci dönüşte yakalanır. M2 belgesi 13 sn için 14,7 KB [ölçüm]; aynı içeriğin SDK karşılığı §2.3'teki yoğunlukta 2–3 KB [görüş]. Asıl kazanç Claude Motion'a karşı ilk taslak hızında değil, **düzeltme döngüsünde**: her düzeltme küçük bir betik ve bir iddiadır; ikinci kez söylenmesi derlemede engellenir. Kanıt düzeyi: [görüş]; ilk deney ölçer.

**Mevcut mimariyle ilişkisi.**
- *Değiştirdiği:* Claude'un birincil arayüzü "operasyon yazmak"tan "operasyon üreten kod yazmak"a geçer. `mimari.md` §4'teki "yapılandırılmış çıktı ile IR üretimi" tekniği betiğin ürettiği operasyonlara kayar; yapılandırılmış çıktı yine kullanılır (betiğin kendisi ve iddiaları şemalı döner).
- *Eklediği:* `packages/sdk`; beyinde `atelier-doc`, `atelier-solver`, `atelier-motion`, `atelier-eval` ve `atelier-perception`'ın WASM derlemesi (derleme döngüsü masaüstüne gidip gelmez; `cekirdek-mimari.md` §5 Rust'ın WASM desteğini zaten gerekçe sayıyor); operasyon → kaynak satırı haritası; betiğin köken olarak saklanması (`veri-mimarisi.md` §5.1'e alan).
- *Korunan:* ADR 0002, 0003, 0017, 0018, 0027, 0028, 0029 olduğu gibi. ADR 0008'e ek: beyin TypeScript kalır ama motor çekirdeğini WASM olarak taşır; Claude'u yine yalnızca beyin çağırır; render yine işçide.

**Maliyet ve risk.** SDK'nın belgeden sapması (§6 R1). Betik kum havuzu P5'in JS motoruyla aynı olmalı; iki motor iki determinizm demektir. WASM derlemesinde `wgpu` yok; telemetri analitik olduğu için sorun değil, kontak föyü işçiden gelir. Boyut: O (SDK) + O (WASM köprüsü) + direktiflerin SDK'ya göre yazılması (A4.1 ile birlikte).

**İlk deney.** Motor değişmeden, bir gün. `packages/types` üstüne elle yazılmış ~200 satırlık SDK taslağı (yalnızca örneklerdeki altı primitif ve dört kısıt türü). Claude'a beş örnek belgeyi (a) ham operasyon `batch`'i, (b) SDK betiği olarak yazdır; betik çıktısı altın baytlarla bit bit tutmalı (`crates/atelier-doc/tests/golden/`). Ölç: çıktı token'ı, kabul hattına kadar deneme sayısı, duvar saati. **Eşik:** token 3 kat altına inmezse ya da deneme sayısı düşmezse öneri düşer. Ek ölçüm: 10 düzenleme isteğini iki biçimde yazdır; yama boyutu ve doğruluk.

**Yol haritası.** Yeni adım **A4.0 · Film yazım SDK'sı**: A4.1 direktiflerle paralel, A4.2'den önce. Bitti tanımı önerisi: beş örnek belge SDK betiğinden altın hash'lerle üretiliyor; çelişki raporu betik satırına bağlanıyor; ilk deneyin eşiği ölçülmüş. P5 ile kum havuzu ortak.

### Ö2. Taban eşitliği paketi: kodlu primitifin çıktı türleri

**Fikir.** ADR 0028 §4'teki `logic` modülü bugün yalnızca özellik değeri döndürür. Dört ekleme:

1. **Geometri çıkışı.** `logic` modülü kare için vektör yol listesi döndürebilir (`geometry` kanalı). Render grafiğinin vektör düğümü bunu kapsama olarak çizer; renk kompozitörde (ADR 0031 ile uyumlu: Vello yalnızca kapsama çizer). Grafik, ikon, çizim, akış şeması, veri görselleştirme buradan.
2. **Veri varlığı.** `assets/<id>` içinde tablo (CSV ya da JSON, içerik hash'li). Primitif parametresi `{"data": {"asset": "q3"}}`. Veriden geometri üreten kodlu primitif `GRS-16` denetimini (grafik, sayı ve tarihin kaynağıyla tutarlılığı) mekanik kılar: geometri veriden türediği için linter sayıyı geometriden geri okuyup kaynakla karşılaştırır. Aynı kategorideki en çok şikâyet edilen hata (yanlış pasta oranı) yapısal olarak imkânsızlaşır.
3. **Deterministik benzetim.** Durum taşıyan mantık (parçacık, yay zinciri, kalabalık) için `simulate` girişi: kare 0'dan n'e yeniden oynatma; sonuç belge alt ağacı hash'iyle önbellekte. Determinizm: tek JS motoru, f64, tohum sözleşmeden; kare-saflık korunur çünkü n. kare yalnızca (belge, n) fonksiyonudur, hesap yolu farklıdır.
4. **Uzamsal düzen.** v1'de veri primitifi (`stack@1`, `grid@1`: hizalama, boşluk, güvenli alan `GRS-12`, çarpışma); şema 2'de uzamsal fark kısıtları (ADR 0018'in uzaya uzantısı; ADR 0028'in yeniden açma koşulu "fark kısıtıyla anlatılamayan ilişki" zaten yazılı).

**Neden 5–10 kat.** Ölçüt: kazanma oranı. Bugünkü sözleşmeyle grafik, düzen ve prosedürel brief'ler yazılamaz; kör testte bu brief sınıfı sıfır kazanır. Claude Motion'ın üç resmi kullanımından ikisi (rapor → explainer, yönetim kurulu grafiği) bu sınıfta. Parite bu sınıfı rekabete açar [görüş].

**Mimariyle ilişkisi.** ADR 0028 §4 ve 0029'un uzantısı; şema 2 (veri varlığı, uzamsal kısıt). ADR 0031 ve 0039 değişmez.

**Maliyet ve risk.** P5 büyür (B). Benzetim önbelleği bellek ister. Geometri çıkışı yoğun yollarda Vello'nun karo sırası sorununu (ADR 0039) yeniden tetikleyebilir; altın kare seti genişler. Veri varlığı şema değişikliğidir (`spec/05` §3).

**İlk deney.** Yarım gün, kod yok. Claude Motion'ın beş resmi kullanım örneğini (rapor → 30 sn explainer, çubuk grafik canlandırma, ürün turu, akış şeması, sayı sayacı) sözleşmeyle kâğıt üstünde yaz: her örnek için gereken primitif, parametre, kanal ve çıkış türünü listele. Yazılamayan her nokta bir boşluk; liste P5'in kapsamı olur.

**Yol haritası.** P5 kapsam genişlemesi; yeni adım **A1.5 · Şema 2** (veri varlığı, uzamsal kısıt), M3'ten önce.

### Ö3. Gözler saniyeler içinde

**Fikir.** Derleme döngüsünün dördüncü dönüşü (§2.4) beyinde birinci sınıf araç olur:

- **Telemetri ve hareket şartnamesi.** `atelier-eval` her kare için çözülmüş sahneyi verir; `atelier-perception` bundan hız, ivme, sarsıntı, easing sınıfı, aynı karede giriş sayısı, dikkat çatışması, okuma penceresi ve süreklilik çıkarır ve metne çevirir (Y1.2–Y1.3): "0,40–0,95 sn: kart 0,92→1,00 ölçekleniyor, `spring.snappy`, tepe hız 0,45 sn'de; 0,60 sn'de 4 eleman aynı karede başlıyor, `HRK-01`." **Render gerekmez**; beyinde WASM ile koşar.
- **Olay tabanlı kontak föyü.** Her hareketin başı, en hızlı karesi ve sonu; her kesmenin bir kare öncesi ve sonrası. Eşit aralıklı kare değil (Y1.4).
- **Koreografi şeridi** ve **hız eğrisi** görselleri; emsalle yan yana (Y1.6).
- **Proxy klip.** Yalnızca değişen çekim, düşük çözünürlük, 2–3 sn; render işçisinden.
- **İddia sonuçları.** Claude'un yazdığı testler geçti mi.

**Neden 5–10 kat.** Ölçüt: L3'e tur sayısı ve kazanma oranı. "Göremediğini düzeltemezsin" (ilke 3). Anthropic'in rehberi: Claude'a çalıştırabileceği bir kontrol verilince "döngü kendi kendine kapanır", verilmeyince "sen doğrulama döngüsü olursun" [öneri, resmi]. Varsayılan görünümün adı konmuş nedeni ajanın render'ını izlememesi [görüş, satıcı]. Wireflow deneyinde Claude'un kare bakıp ezilmiş rozeti düzeltmesi tek örnek [ölçüm n = 1]. Tahmin: L3'e tur sayısı 2–5 kat düşer [görüş].

**Mimariyle ilişkisi.** A3.2'nin işi (telemetri, analizör, şartname metni) olduğu gibi; eklenen, bunların **beyinde araç olarak** sunulması ve WASM taşıması. `mimari.md` §3.5 ve `cozumler.md` Y1 ile birebir. Y2'nin ses partisyonu aynı yoldan beyne gelir (A5).

**Maliyet ve risk.** Telemetri `atelier-eval`'in bütün kanalları değerlendirmesini ister (A3.3'e kadar yalnızca `opacity`). Kontak föyü için beyin render işçisine erişir (A8.4 çiftliği ya da kullanıcının masaüstü). Vision token maliyeti: föy başına bir görsel, çekim başına.

**İlk deney.** Bir gün, birkaç dolar. Var olan render edilebilir bir belgede (`02` ya da `03`) 20 düzenleme görevi yaz ("kartı biraz geciktir", "başlık kartla aynı karede girmesin", "takası vuruşa oturt"…). İki kol: yalnızca belge; belge + şartname metni + kontak föyü. Ölç: isteneni değiştirme ve kapsam dışını bozmama oranı; tur sayısı. Şartname metni ilk deneyde elle ya da küçük bir betikle `atelier-eval` çıktısından üretilebilir.

**Yol haritası.** A3.2 (var), A2.6 (görüntüleyici), A4.2 (araç yüzeyi). Yeni: `atelier-eval` ve `atelier-perception` WASM hedefi, A4.0 ile.

### Ö4. Dürüst hakem protokolü

**Fikir.** Eleştirmen ve ikili karşılaştırma için bağlayıcı protokol (taslak ADR):

1. **Kör ve iki sıralı.** A–B ve B–A; kararlar uyuşmazsa berabere (Y7.1).
2. **Yazarı görmeyen yargıç.** Yargıç betiği, istemi ve yazarın gerekçesini görmez; yalnızca render'ı, telemetriyi ve brief'i görür; taze bağlamda çalışır. Anthropic: taze bağlam incelemeyi iyileştirir, çünkü model az önce yazdığı koda yanlı olmaz [öneri, resmi].
3. **Çapraz aile.** En az bir yargıç farklı model ailesinden ya da sürümünden; öz tercih yanlılığına karşı.
4. **Çapalı rubrik.** Her boyut bir emsal karesine bağlı ("hareket 5/5 = 0001'in 6. çekimi"); "marka varlığı" ve "görünür iz sayısı" boyutları (`mimari.md` §3.5).
5. **Kalibrasyon kapısı.** Altın set (emsal A/C, kendi çıktılarımız, slop müzesi) üzerinde insan sıralamasıyla uyum eşiği; eşiği geçmeyen eleştirmen sürümü yayına girmez (direktif CI, `direktif-mimarisi.md` §4).
6. **Bradley–Terry puanı.** Şampiyon/rakip kararı tek maça değil, çiftler havuzundan tahmin edilen güce dayanır; belirsizlik aralığı raporlanır.
7. **İstatistiksel güç.** İki filmin farkını iddia etmek için gereken çift sayısı önceden yazılır:

| Hedeflenen tercih farkı | Gereken bağımsız karşılaştırma (α = 0,05 çift yönlü, güç 0,80) |
|---|---|
| %60'a %40 | ≈ 194 |
| %65'e %35 | ≈ 85 |
| %70'e %30 | ≈ 47 |

Binom testi için normal yaklaşımlı güç hesabı [standart]. Sonuç: "kör testte Claude Motion'ı yener" iddiası için 10 kişilik bir panelin bir film çiftine tek bakışı yetmez; kuzey yıldızı testi (A4.4) brief başına en az 50, iddia başına en az 200 karşılaştırmayla tasarlanmalı.

**Neden 5–10 kat.** Ölçüt: hepsi, çünkü cırcır hakemin yönünde döner. Kanıt: konum yanlılığı 15 yargıç ve 150 binden fazla değerlendirmede ölçüldü; rastlantı değil, yargıca ve göreve göre değişiyor, iki çözümün kalite farkına güçlü bağlı (Shi vd., "Judging the Judges", IJCNLP-AACL 2025, [arXiv 2406.07791](https://arxiv.org/abs/2406.07791)) [ölçüm]. Öz tercih yanlılığı ArenaHard'da −%38 ile +%90 arasında (UDA, [arXiv 2508.09724](https://arxiv.org/pdf/2508.09724)) [ölçüm, ikincil özetten]. Modeller kendi çıktılarını tanıyor ve kayırıyor (Panickssery, Bowman, Feng 2024, [arXiv 2404.13076](https://arxiv.org/abs/2404.13076)) [ölçüm]. Yakın çiftlerde sıra değişince kararların %20–40'ı dönüyor [anekdot, blog]. Mitigasyonsuz hakem "ev slop'u"nu ödüllendirir: kendi yazdığına benzeyeni seçer.

**Mimariyle ilişkisi.** Y7 ve `mimari.md` §3.5–§3.6'yı sertleştirir; `direktif-mimarisi.md` §4'e kalibrasyon kapısı. Kabul edilmiş ADR değişmez; yeni ADR taslağı.

**Maliyet ve risk.** Yargıç çağrısı iki katına çıkar (iki sıra). İnsan paneli maliyeti ve tekrarlanabilirliği. Çapraz aile için ikinci sağlayıcı; ADR 0008'in "Claude erişim yolu" açık noktasına ek bir soru.

**İlk deney.** 50 çift: 20'si emsal kütüphanesinden (A ve C çıtalı aynı tür anlar: açılış, logo kilidi, UI demosu), 30'u kendi erken çıktılarımız (M2 denemeleri, A3.4). Her çift iki sırayla, iki yargıç kurgusu. Ölç: insan sıralamasıyla uyum (Kendall τ), sıra çevirince karar çevirme oranı, öz tercih (kendi yazdığıyla taze bağlam arasındaki fark). Maliyet: ~200 çağrı, bir hafta sonu paneli (5 tasarımcı).

**Yol haritası.** A4.3; A4.4'ün güç hesabı; A10'daki "öneri eşiklerinin kalibrasyonu" aynı altyapıyı kullanır.

### Ö5. Hareket grameri ve imza üreteci

**Fikir.** Primitiflerin üstünde üç katman:

1. **Koreografi tarifleri (SDK fonksiyonları).** `leadFollow(a, b)`, `revealSettle(x)`, `breathThenBeat(cut)`, `staggerByContent(items)`: her biri ölçülmüş emsalden (T kodu) gelir, içerikten türetilmiş ofset verir (`HRK-03`, `HRK-04`), fark kısıtlarına ve yuvalara açılır. Kütüphane sürümlü ve kullanım sayaçlı (`directives/recipes/` ya da `packages/sdk/recipes`; yer A4.1'de kararlaşır).
2. **Marka hareket kimliği, tipli.** Y13.2'nin alanları (kişilik, marka eğrileri, tempo, motif sistemi, imza geçişi, tipografi ve renk davranışı, ses kimliği) **aralık ve davranış kuralı** olarak; SDK yalnızca kimlik içindeki değerleri kabul eder; dışına çıkmak `because` ister ve linter uyarır (`MRK-03`).
3. **İmza üreteci.** Ustalaştırılmış logonun parçalarından (ADR 0034) 3–5 hareket motifi adayı türetilir (morf, maske, yol, bölünme, kapanış); her aday kodlu primitif olarak yazılır; turnuva (Ö4) seçer; kazanan markanın kütüphanesine terfi eder, başka markaya önerilmez (ADR 0029). **Yenilik puanı:** hareket imzası istatistiklerinin (eğri entropisi, kademe varyansı, aynı karede giriş oranı, yalnız tipografi oranı; `mimari.md` §3.5) portföye uzaklığı.

**Neden 5–10 kat.** Ölçüt: markalar arası benzersizlik (`MRK-06`, `MRK-09`), stüdyoya karşı kazanma. Y13 saha testi: ElevenLabs'in iki filminden 9 kurallık kimlik çıktı; kimlik değerlerde değil aralıklarda ve davranışlarda [ölçüm n = 2]. Stüdyo işini yenmek için her filmde markadan doğmuş imza anı şart (ilke 13).

**Mimariyle ilişkisi.** P9 (imza hareket motorları) ve A4.3'ün içeriği; ADR 0029'un terfi kuralı. Yeni: tarif kütüphanesi ve kimlik tipi (şema 2'ye marka kimliği kaydı ya da proje verisi; A1.5'te kararlaşır).

**Maliyet ve risk.** P5 olmadan imza üreteci kâğıtta kalır. Tariflerin kendisi "ev stili"ne dönüşebilir (ilke 13'ün uyarısı); kullanım sayacı ve çeşitlilik cezası (Ö6) buna karşı.

**İlk deney.** İki gün. ElevenLabs kimliğinin 9 kuralıyla (`references/feature-launch/0006-elevenlabs-image-video/breakdown.md` §11) Claude'a 3 imza anı tasarlat: P5 yoksa şartname düzeyinde ve elle render. Kütüphane varsayılanı bir geçişle kör karşılaştır; logo kapalı tanıma testi.

**Yol haritası.** P9, A4.3; tarifler A4.1 direktifleriyle.

### Ö6. Iraksama kapısı

**Fikir.** Yakınsamayı yapısal olarak önleyen dört mekanizma:

1. **Tipiklik tahminli rotalar.** Yönetmen 3 rota üretir ve her rotaya kendi tipiklik tahminini yazar; en az biri düşük tipiklikli olmak zorundadır (Y3.3, `mimari.md` §3.6). Tahmin günlüğe yazılır; kazanan rotaların tipiklik dağılımı izlenir.
2. **Ürün takası testi sert kapı.** Her çekimin `product_truth`'u ürün adı değiştirilince hâlâ geçerliyse çekim reddedilir (Y3.4); eleştirmen yargısı değil, kural: ikinci bir model çağrısı "bu cümle başka ürün için de doğru mu" sorusunu kör cevaplar.
3. **Portföy benzersizlik bekçisi.** Her yeni film bütün geçmiş çıktılara karşı yapı, hareket imzası ve görsel gömme benzerliğiyle ölçülür; eşik üstü farklılaşma zorunlu (Y13.6).
4. **İkinci derece varsayılan sayacı.** Font, palet ilişkisi, primitif, geçiş ve tarif kullanım sıklıkları bütün çıktılarda sayılır; sık kullanılan seçim çeşitlilik cezası alır. Inter yasaklanınca Space Grotesk'e kayma ancak portföy düzeyinde görünür (`FELSEFE.md`, slop tanımı).

**Neden 5–10 kat.** Ölçüt: "yapay zekâ mı yaptı" oranı, markalar arası benzerlik. Dağılımsal yakınsama slop'un asıl kaynağı (Y3) [görüş]; varsayılan görünüm belgelenmiş [görüş, satıcı]; kütüphanedeki B çıtalı üç film birbirinin yerine geçebiliyor (Y13) [ölçüm, nitel].

**Mimariyle ilişkisi.** Y3 ve Y13'ün uygulaması; A4.2 ve A4.3'te. Kabul edilmiş ADR değişmez; kapı tanımı taslak ADR.

**Maliyet ve risk.** Portföy karşılaştırması bütün kullanıcılar arasında bir gizlilik sorusu: yalnızca istatistik ve gömme saklanır, kare saklanmaz; `veri-mimarisi.md`'ye kayıt. Çeşitlilik cezası zevkle çatışabilir; eşik insan paneliyle kalibre edilir.

**İlk deney.** Bir gün, kod yok. 10 brief × 3 rota, animatik düzeyinde. Ölç: rotalar arası hareket imzası uzaklığı; panelin filmleri markaya göre gruplayabilme oranı; tipiklik tahmininin kazananla ilişkisi (düşük tipiklikli rotalar hiç kazanmıyorsa tahmin ya da hakem sorunludur).

**Yol haritası.** A4.2 (rotalar, kapı), A4.3 (bekçi v1), S2 (bekçi ölçek).

### Ö7. Saniyelik iterasyon

**Fikir.** Döngünün her dönüşünü saniyelerin altına indiren altı mekanizma:

1. **Artımlı çözüm.** Var; 1201 düğüm ve 400 yapıştırmada 44 ms [ölçüm, ADR 0027].
2. **Çekim düzeyinde içerik adresli derleme.** Çekim alt ağacının (düğümler, kısıtlar, bağlı token ve varlıklar) hash'i → telemetri, geometri ve kare önbelleği anahtarı (render grafiğinde BLAKE3 anahtarları var, ADR 0031). Değişmeyen çekim yeniden hesaplanmaz; bu aynı zamanda hash kanıtıdır (Y4.5).
3. **Proxy profil.** Düşük çözünürlük, basit shader, yalnızca değişen çekim (`render-mimarisi.md` kalite profilleri).
4. **Paralel çekim ajanları, çekim sözleşmeleriyle** (Y8); kabul hattı birleştirir, çelişki raporu çözer.
5. **Katmanlı önbellek.** Direktif katmanları 1–6 prompt önbelleğinde (`direktif-mimarisi.md` §1); çekim düzeyi bağlam; Files API ile emsal kareleri bir kez.
6. **Rol bazlı model yönlendirme ve kredi başına kalite.** `mimari.md` §4'teki tablo korunur; ucuz modele geçiş yalnızca altın sette kalite kaybı ölçülmeyince; eleştirmen ve final hakemi için premium katman. Her tur için harcanan kredi ve kazanılan L seviyesi kaydedilir; durma ölçütü buna bakar (Y5.6).

**Hedefler** [hedef, ölçülecek]: düzenleme → telemetri raporu < 1 sn; → proxy kare < 3 sn; → 3 sn proxy klip < 15 sn; brief → ilk L3 önizleme < 5 dk.

**Neden 5–10 kat.** Ölçüt: süre ve maliyet. Taban: Claude Motion'da video başına 12–15 dk [ikincil]; Remotion yolunda 12 sn için 9 dk ve 22 tur, çoğu kurulum [ölçüm n = 1]. Bizde kurulum yok (tek motor, önceden kurulu), çözüm 44 ms, render önbellekli, telemetri GPU'suz [görüş].

**Mimariyle ilişkisi.** A2.6, A3, A4, A8.4'ün içinde; yeni karar yok. Eklenen: kredi başına kalite kaydı (`veri-mimarisi.md` kullanım olayı).

**Maliyet ve risk.** Önbellek doğruluğu: anahtar çekim alt ağacını ve ona bağlı bütün token ve varlıkları kapsamalı; eksik anahtar bayat kare demektir, bu da hash kanıtını yalanlar. Paralel ajan maliyeti.

**İlk deney.** Yarım gün, motor var. Çok çekimli belgede (`03`) tek çekim değiştirilince: yeniden çözüm süresi, önbellek isabeti, yeniden render edilen kare sayısı, kare başına süre (Metal ve lavapipe).

**Yol haritası.** A2.6 (proxy), A3.2 (telemetri hızı), A4.2 (paralel ajan), A8.4 (çiftlik), A8.5 (kredi).

---

## 5. A4 döngüsü: yönetmenlik protokolü taslağı

### 5.1 Araç yüzeyi (beyin → motor)

| Araç | Girdi | Çıktı | Nerede koşar |
|---|---|---|---|
| `compile(script)` | film betiği, belge anlık görüntüsü | operasyon `batch`'i, tip tanıları, kaynak haritası | beyin kum havuzu |
| `apply(batch)` | operasyonlar | kabul ya da `Rejection` (çelişki raporu, öneriler) | beyin, WASM `atelier-doc` + `atelier-solver` |
| `lint(doc)` | belge | bulgular (kod, seviye, yol) | beyin, WASM `atelier-perception` |
| `telemetry(doc, shot)` | belge, çekim | hareket şartnamesi metni, koreografi şeridi, iddia sonuçları | beyin, WASM `atelier-eval` |
| `render(doc, shot, profile)` | belge, çekim, proxy ya da final | kontak föyü, klip, hash raporu | render işçisi (çiftlik ya da masaüstü) |
| `compare(a, b)` | iki render | kör, iki sıralı yargı; Bradley–Terry güncellemesi | beyin, taze bağlamlı yargıç |
| `promote(primitive)` | kazanan kodlu primitif | kütüphane sürümü, marka kapsamı | beyin + kütüphane |

Hepsi `cekirdek-mimari.md` §4'teki tek komut API'sinin üstünde durur; kullanıcı ve ajan aynı yoldan yazar (ADR 0008).

### 5.2 Döngü

```
brief → yönetmen: anlatı sözleşmesi, 3 rota (tipiklik tahminli, Ö6) → ⏸ kullanıcı rota seçer
  → sanat yönetmeni: marka hareket kimliği (Ö5) doğrulanır, stil kareleri
  → müzik önce: vuruş ızgarası (A5)
  → çekim ajanları (paralel, çekim sözleşmeleriyle, Ö7):
        betik → compile → apply → lint → telemetry        (Ö1, Ö3)
        ↺ tanı varsa düzelt; çekim düzeyi bağlam
  → render(proxy) → compare(şampiyon, rakip) → cırcır     (Ö4)
  → imza anı turnuvası (Ö5), ürün takası ve benzersizlik kapısı (Ö6)
  → ses tasarımcısı (A5) → render(final) → hash raporu
  → kullanıcı düzeltmesi → editör: 3 satırlık betik + iddia → yalnızca etkilenen çekim → hash kanıtı
```

### 5.3 Bütçe, önbellek, yönlendirme

Ö7'nin altı mekanizması. `mimari.md` §4'teki rol ve model tablosu korunur; iki ek satır: **Derleyici** (deterministik kod, model yok) ve **Yargıç** (taze bağlam, çapraz aile seçeneği). Kredi başına kalite her tur kaydedilir; plato ya da bütçe durma ölçütüdür.

### 5.4 Claude Motion'ı yenmek için asıl fark

Fark modelde değil (aynı model), kodda da değil (ikisi de kod yazar). Fark beş şeyde:

1. **Döngü insansız kapanır.** Claude görür, ölçer, düzeltir; kullanıcı doğrulama döngüsü değildir.
2. **Slop fiziksel olarak imkânsız.** Tip sistemi varsayılanı reddeder, linter ihlali render'a girmez, ürün takası kapısı jeneriği eler, iddialar aynı hatayı iki kez yaptırmaz.
3. **Cırcır.** Hiçbir sürüm şampiyonu yenmeden çıkmaz; hakem kalibre ve kör.
4. **Kimlik.** Markanın kendi motifinden kodla yazılmış imza anı; kütüphane markaya özel büyür.
5. **Kanıt.** Hash raporu, ölçüm raporu, köken.

Claude Motion bunların hiçbirini yapmıyor; yatay bir ürün olarak 2–5'i yakın vadede yapması zor. 1'i Anthropic de kurabilir (§6 R6). Bu yüzden 1 tek başına hendek değildir; 2–5 ile birlikte hendektir.

---

## 6. Kör noktalar: beş risk ve en ucuz deney

| # | Risk | Belirti | En ucuz deney | Eşik |
|---|---|---|---|---|
| **R1** | **SDK lehçesi:** SDK belgeden sapar, iki anlam oluşur | SDK ile yazılamayan geçerli belge, ya da SDK'nın ürettiği geçersiz operasyon | **Yuvarlak yolculuk testi:** beş örnek belgenin her biri bir SDK betiğinden altın baytlarla bit bit üretilsin; SDK tipleri yalnızca üretilsin, elle yazılmasın; CI'da `check.sh types` gibi tazelik denetimi | Tek bir bayt farkı red |
| **R2** | **Kısıt dili dar:** fark kısıtları Claude'un istediğini anlatamaz; Claude `pin`'e ve koda kaçar; "niyet" kazancı erir (ADR 0018'in bilinçli sınırı) | Belgede `pin` ve kodlu primitif oranı yüksek; çelişki raporları anlaşılmaz | 10 gerçek brief'in çekim listesini kısıt olarak yaz (kod yok); kaçış sayısını ve türünü say | Kaçış > %20 ise şema 2 kısıtları (uzamsal, koşullu) öne alınır |
| **R3** | **Hakem kalibre değil / öz tercih:** cırcır hakemin zevkine yakınsar, ev slop'u ödüllenir | Eleştirmen-insan uyumu düşük; sıra çevirince karar dönüyor; kazananlar birbirine benziyor | Ö4'ün 50 çiftlik deneyi | Uyum eşiği altında eleştirmen sürümü yayına girmez |
| **R4** | **Kum havuzu determinizmi ve hızı:** JS motoru kare başına yavaş ya da arka uçlar arasında bit farkı; WGSL shader'lar Metal ve Vulkan'da farklı (ADR 0039'un gösterdiği gibi) | Altın kare testi arka uçta düşer; kare süresi bütçeyi aşar | **P5 öncesi spike:** aynı `logic` modülü iki JS motorunda (ör. QuickJS, V8) 10 bin karede karşılaştırılır; kare süresi ölçülür; bir shader iki arka uçta | Tek bit farkı: tek motor seçilir, ADR'ye yazılır; süre > 1 ms/kare: önbellek zorunlu |
| **R5** | **Döngü gecikmesi:** render'lı tur dakikalar sürerse tur sayısı düşer, kalite ve kredi birlikte bozulur | Tur başına süre, L3'e tur sayısı, kredi başına kalite düşüşü | Ö7'nin ölçüm deneyi; Ö3'ün render'sız telemetrisi döngünün çoğunu GPU'suz tutar | Ö7'nin hedefleri |

**R6, pazar riski (not):** Claude Motion'a ses, marka kiti ya da API gelirse §5.4'ün 2–5. farkları kalır; 1. fark Anthropic'in de kurabileceği bir şey. Kuzey yıldızı testi (A4.4) aylık koşar; kaybedilen her test ürün sorunudur. Claude Motion'ın API'ye ve Pro/Max'e açılması izlenir (araştırma notları, "Gaps").

---

## 7. Yeniden tartışılan kararlar

| ADR / belge | Ne değişiyor | Neden | Yerine ne |
|---|---|---|---|
| ADR 0002, 0029: "Claude niyet belgesine tipli operasyon yazar; kod ikinci yol" | Çelişmiyor, inceliyor: Claude **operasyon üreten kod** yazar; kod primitif olarak da birinci sınıf kalır | Operasyon makine arayüzü; kod Claude'un biçimi | [ADR 0051](../adr/0051-film-yazim-sdk.md) |
| ADR 0008: beyin TypeScript, motor masaüstünde | Ek: beyin motor çekirdeğini (`atelier-doc`, `solver`, `motion`, `eval`, `perception`) WASM olarak taşır | Derleme döngüsü masaüstüne gidip gelemez; telemetri GPU istemez | Aynı taslak ADR; Claude'u yine yalnızca beyin çağırır |
| ADR 0028 §4: `logic` modülü özellik değeri döner | Uzantı: geometri çıkışı, veri varlığı, benzetim | Taban eşitliği | [ADR 0052](../adr/0052-kodlu-primitif-ciktilari.md) |
| ADR 0018: fark kısıtları | Değişmiyor; yeniden açma koşulu R2 deneyine bağlanır | Uzamsal düzen boşluğu | A1.5 · Şema 2 |
| `mimari.md` §3.5–§3.6, `cozumler.md` Y7 | Sertleşiyor: kör, iki sıralı, yazarı görmeyen, çapraz aileli, güç hesaplı hakem | Yanlılık ölçümleri | [ADR 0053](../adr/0053-hakem-protokolu.md) |
| `mimari.md` §3.6, `cozumler.md` Y3, Y13 | Kapı oluyor: tipiklik tahmini, ürün takası sert kapı, portföy bekçisi, varsayılan sayacı | Yakınsama | [ADR 0054](../adr/0054-iraksama-kapisi.md) |
| `mimari.md` §4: yapılandırılmış çıktı ile IR üretimi | Yapılandırılmış çıktı betiğin ürettiği operasyonlara kayar; model tablosu korunur, Derleyici ve Yargıç satırları eklenir | Ö1, Ö4 | A4.0, A4.3 |
| Yol haritası A1, A4, P5 | Yeni adımlar A4.0 (SDK), A1.5 (şema 2); P5 kapsamı büyür; A4.4 güç hesabıyla | Ö1, Ö2, Ö4 | Koordinasyon oturumu işler |

Hiçbir kabul edilmiş karar tersine dönmüyor. Üç ADR uzuyor (0008, 0028, 0029), iki belge sertleşiyor (`mimari.md`, `cozumler.md`).

---

## 8. Kaynaklar

**Depo içi:** `FELSEFE.md`; `docs/mimari.md` §0–§4; `docs/cozumler.md` Y1–Y13; `docs/direktif-mimarisi.md`; `docs/cekirdek-mimari.md` §1–§4, §11; `docs/yol-haritasi.md` §1–§3, §6; `spec/README.md`, `spec/02` §10, `spec/03` §7, `spec/04` §2–§4, `spec/ornekler/README.md`; ADR 0002, 0003, 0008, 0018, 0027, 0028, 0029, 0031, 0034, 0039; `docs/arastirma/01-motion-design-ve-ai-slop.md` §0.1 ve Claude Motion satırları; `docs/arastirma/research_notes/Motion tasarımı ve AI slop/code_ai_motion_tools.md`.

**Claude Motion, resmi:** [Build live dashboards and animate explainers with Claude](https://claude.com/resources/articles/dashboards-and-motion); [Get started with Claude Motion](https://support.claude.com/en/articles/17454997).

**Claude Motion ve serbest kod, ikincil:** [eesel: how it works](https://www.eesel.ai/blog/claude-motion), [eesel: review](https://www.eesel.ai/blog/claude-motion-review); [dev.to: I asked for a video](https://dev.to/dishant0406/i-asked-for-a-video-claude-motion-gave-me-an-html-file-459o); [maximusmediascape: early users](https://maximusmediascape.com/blogs/claude-motion-review-early-user-experience/); [Wireflow: one prompt, 12 seconds](https://www.wireflow.ai/blog/claude-motion-graphics); [snapcn: why AI motion graphics look the same](https://snapcn.dev/why-ai-motion-graphics-look-the-same); [iArt: alternatives](https://www.iart.ai/blog/claude-motion-alternative); [remotion-dev/skills](https://github.com/remotion-dev/skills); [HyperFrames](https://github.com/hyperframes/hyperframes).

**Doğrulama döngüsü:** [Claude Code best practices: Give Claude a way to verify its work](https://code.claude.com/docs/en/best-practices).

**Hakem yanlılığı:** Shi vd., "Judging the Judges: A Systematic Study of Position Bias in LLM-as-a-Judge", IJCNLP-AACL 2025, [arXiv 2406.07791](https://arxiv.org/abs/2406.07791); "UDA: Unsupervised Debiasing Alignment for Pair-wise LLM-as-a-Judge", [arXiv 2508.09724](https://arxiv.org/pdf/2508.09724); Panickssery, Bowman, Feng, "LLM Evaluators Recognize and Favor Their Own Generations", 2024, [arXiv 2404.13076](https://arxiv.org/abs/2404.13076).

**Kıyas çerçeveleri:** [Remotion: Motion Canvas karşılaştırması](https://www.remotion.dev/docs/compare/motion-canvas) (Remotion'ın kendi sayfası; taraflı).
