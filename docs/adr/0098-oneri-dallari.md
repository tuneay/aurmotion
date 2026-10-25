# 0098. Öneri dalları: yönetmenin önerisi ana dalın bir `seq`'inden ayrılan bir daldır, kayıtları yazarınındır ve her kayıt bir değişikliktir; kabul ve kısmi kabul seçilen kayıtların ana dalın güncel başına sırayla, hepsi ya da hiçbiri yeniden uygulanmasıdır, tek geçmiş girdisi, geri alması tek kayıt; denerken her değişikliğin tek başına ve hepsinin birlikte kareleri hash'lenir; ret pakette kalır; paket biçimi 3

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.4-yapay-zeka-paneli-raporu.md`](../a7.4-yapay-zeka-paneli-raporu.md) §3, §4.1–§4.3; [`urun-akisi.md`](../urun-akisi.md) §5 ("Öneri dalları", "Her düzenlemeden sonra", "Sürüm ağacı"); [`tasarim-sistemi.md`](../tasarim-sistemi.md) §3.3, §14.3 ("Öneri dalı ve yönetmen anı"); [`spec/04`](../../spec/04-operasyonlar.md) §1, §4, §6–§7; [`veri-mimarisi.md`](../veri-mimarisi.md) §3.3; [0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md), [0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md), [0094](0094-surum-agaci-once-sonra-ve-hash-raporu.md), [0099](0099-masaustu-ile-beyin-tikla-soyle-ve-his.md); `apps/desktop/src-tauri/src/{suggest.rs,edit.rs,session.rs,package.rs,shell/director.rs}`

## Bağlam

Ürün akışı yapay zekânın belgeye doğrudan yazmamasını istiyor: önerisi bir daldır; kullanıcı onu kod incelemesi gibi görür, kabul eder, reddeder ya da bir kısmını alır. Tasarım sisteminin his prototipi aynı anı tarif ediyor: "Dal olarak dene": şampiyon ve dal perdeyle yan yana, kare kaydırıcısı, değişiklikler tek tek seçilebilir, her birinin kaç kareyi değiştireceği hesaplanmış. A7.1 yönetmenin önerisini eleştiri dosyasından tek bir `set` olarak getirdi ([0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md) §5); birden çok değişiklikli öneri bu adıma kaldı. Sabit olanlar: belgenin sahibi Rust; her yazma kabul hattından geçen bir kayıttır, geri al ters kayıttır, günlük yalnızca büyür; dalın kabulü dalın kayıtlarının ana dalın güncel başına sırayla yeniden uygulanmasıdır, kısmi kabul kayıtların bir alt kümesidir, bir `batch` bölünmez (`spec/04` §7); paketin `branch` tablosunda öneri dalları için `parent` ve `fork` sütunları hazırdır ([0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md) §3); kanıt iki durumun bütün karelerinin hash'idir; perde ve karşılaştırmanın kanıtı vardır ([0094](0094-surum-agaci-once-sonra-ve-hash-raporu.md) §5).

Açık olanlar: dalın kayıtlarının neden ibaret olduğu ve bir "değişikliğin" ne olduğu; dalın kaydı ile ana dalın kaydı arasındaki ilişki; kısmi kabulün kayıt biçimi; kabul edilen dalın geri alınması; reddin nerede kaldığı; kare sayılarının ne zaman ve nasıl hesaplandığı.

## Değerlendirilen seçenekler

**Bir değişiklik nedir:**

- **Masaüstü önerilen durumu parçalara böler:** yazar bir hedef durum verir, masaüstü onu şimdiki durumla karşılaştırıp (`edit::difference`) düğüm, token ve kısıt başına parçalara ayırır. Yazarın tek niyetle yazdığı bir `batch` bölünebilir (`spec/04` §7 yasaklar); parçalar arasındaki bağımlılığı (yeni kısıt yeni düğüme başvuruyor) masaüstü tahmin etmek zorunda kalır.
- **Yazarın kayıtları:** dalın her kaydı yazarın yazdığı bir operasyondur; bir `batch` tek değişikliktir. Masaüstü değişiklik uydurmaz; beyin bağımsız değişiklikleri ayrı kayıtlar olarak yazar ([0099](0099-masaustu-ile-beyin-tikla-soyle-ve-his.md) §4).

**Kabulün ana daldaki kaydı:**

- **Seçilenler tek `batch`:** geçmişte tek kayıt; ama yazarın kayıt sınırları kaybolur, köken kaydı hangi değişikliğin alındığını söyleyemez.
- **Her seçilen dal kaydı bir ana kayıt, hepsi tek geçmiş girdisi:** `spec/04` §7'nin "sırayla yeniden uygulanır, her kayıt aynı kabul hattından geçer" kuralı; sınırlar kalır, geri alması bir girdidir.

**Kimin adına:** ajanın kaydı `agent` aktörüyle (kilitler uygulanır, `spec/04` §4); eleştiri dosyası (A4.1'in şeması) uygulamada bir ajan çalıştırmadan gelir, dosyayı kullanıcı verir. Dosyanın kaydını bir ajana atfetmek uydurma olurdu.

**Kısmi kabul atomik mi:** seçilenlerden biri şimdiki durumda reddedilirse ötekiler yazılsın mı? Yarım alınmış bir öneri kullanıcının seçmediği bir durumdur.

**Kare sayıları:** değişikliğin yolundan tahmin; ya da her değişikliğin tek başına ve hepsinin birlikte şimdiki duruma uygulandığı durumların bütün kareleri. Ölçüm render ister: `n` değişiklikli bir öneri `n + 1` durum.

**Dal tablosu:** öneri dalının kararı (açık, alındı, kısmen, reddedildi) ve sözü (başlık, köken, maliyet, etiketler) için yeni bir tablo; ya da `branch` tablosuna iki sütun.

**Eski duruma gelen cevap:** beyin çalışırken kullanıcı düzenlemeye devam eder. Dal şimdiki durumdan mı ayrılır, sorunun sorulduğu durumdan mı?

## Karar

1. **Öneri bir daldır** (`suggest::SuggestionBranch`): ana dalın bir `seq`'inden (`fork`) ayrılır, o `seq`'teki durum dalın tabanıdır, dalın kendi `seq` dizisi `fork + 1`'den başlar, kayıtları dalın kimliğini taşır (kimlik ana dalın kimliğinden, `fork`'tan, tabanın hash'inden, operasyonların baytlarından, başlıktan ve bir sıra numarasından türetilir). **Her kayıt bir değişikliktir;** bir `batch` tek değişikliktir ve bölünmez. Masaüstü değişiklik uydurmaz: kayıtlar yazarınındır. Kayıtlardan biri tabanda kabul hattından geçmezse öneri bütünüyle reddedilir ve sözle söylenir: yazarın işi tutmadı, bir parçası sunulmaz.
2. **Yazar:** beynin cevabı `agent` aktörüyle ve ajanın `rol@sürüm`'üyle yazılır ([0099](0099-masaustu-ile-beyin-tikla-soyle-ve-his.md)); eleştiri dosyasının düzeltmesi kullanıcının (`user`, `local`) kaydıdır. Kilitler `agent` kaydında hem dalda hem kabulde uygulanır.
3. **Kabul ve kısmi kabul** (`SuggestionBranch::take`, `Editor::take`): seçilen değişikliklerin kayıtları, dalın sırasıyla, ana dalın **güncel** başının üstüne, yazarın aktörüyle, birer ana kayıt olarak yeniden uygulanır; hepsi ya da hiçbiri (önce bir sondada denenir). Reddedilen değişiklik adıyla ve hattın sözüyle söylenir, hiçbir şey yazılmaz. Hepsi **tek geçmiş girdisidir**: etiketi "öneri: <başlık>", kısmi kabulde "öneri (k / n): <başlık>"; girdinin yazmaları iki durumun farkıdır (`edit::difference`), geri alması tek kayıttır ([0094](0094-surum-agaci-once-sonra-ve-hash-raporu.md) §1'in kuralı). Kanıtın kapsamı kayıtların kendi (en derin) yollarıdır: yazarın ne değiştirdiğini söylediği yer; dışında değişen kare kanıtı düşürür ve söylenir (ilke 7).
4. **Dalın kaydı ile ana kaydın ilişkisi** dalın kararındadır: alınan değişikliklerin dal içindeki sırası ve oldukları ana kayıtların `seq`'leri (`Decision::Taken { pieces, main }`). Ana kayıt dal kaydıyla aynı operasyonu ve aynı aktörü taşır; kimliği ana dalınkidir (aynı `op_id` iki dalda olamaz).
5. **Kabul edilen dalın geri alınması** ana dalın geri al'ıdır: tek ters kayıt, kullanıcının. Dalın kararı değişmez (karar verildi, sonra geri alındı; ikisi de geçmişte), yeniden "Yinele" aynı girdiyi yazar. Geri alınan bir öneri yeniden sunulmaz; aynı isteği yeniden sormak yeni bir daldır.
6. **Ret:** dalın kararı "reddedildi" olur, işareti cetvelden kalkar, dal pakette kalır: her ret bir öğretmendir (ilke 9), tercih verisinin kaynağıdır (`veri-mimarisi.md` §8).
7. **Denemek** ("Dal olarak dene", `Session::try_branch`): perdenin solunda şimdiki durum (şampiyon), sağında dalın bütün değişiklikleri şimdiki duruma uygulanmış hâli; kare kaydırıcısı zaman çizelgesidir. Denenen öneri için her değişikliğin tek başına ve hepsinin birlikte şimdiki duruma uygulandığı durumlar kurulur (`SuggestionBranch::work_out`, yalnızca kabul hattı) ve **bütün kareleri hash'lenir**: her değişikliğin kaç kareyi değiştireceği, kaç karenin bit bit aynı kalacağı ve kendi kapsamı dışında değişen kare ölçülür. Şimdiki durumda reddedilen değişiklik sebebiyle söylenir ve seçilemez. Ana dal değişince denenen öneri yeni duruma göre yeniden kurulur. Denenmeyen öneriler yalnızca kabul hattında çalıştırılır (kartın "Uygula"sı buna bakar); kareleri denenince hash'lenir.
8. **Sorunun sorulduğu durum:** beynin cevabı, isteğin gönderildiği durumdan ayrılan bir daldır (`new_at`); ana dal o sırada ilerlediyse değişiklikler şimdiki duruma 7. maddeyle uygulanır, kabul 3. maddeyle güncel başa yeniden uygulamadır. Kullanıcının arada yaptığı düzenleme, önerinin dokunmadığı yerde kalır (test).
9. **Paket biçimi 3** (`package::FORMAT` = 3): `branch` tablosuna iki sütun, yeni tablo yok: `status` (`open`, `accepted`, `partial`, `rejected`; ana dalda boş) ve `meta` (başlık, işaretin karesi, köken, değişikliklerin etiketleri, karar; JSON). Öneri dalının tabanı `snapshot` tablosunda (`branch` = dalın kimliği, `seq` = `fork`), kayıtları `record` tablosunda, her biri sonrasındaki durum hash'iyle. Beynin önerisi gelir gelmez yazılır; eleştiri dosyasınınki denenince ya da karar verilince (her açılışta dosyadan yeniden türer; aynı kural, sözler ve değişiklikler pakettekiyle aynıysa yeniden sunulmaz). Açılışta her öneri dalı tabanından yeniden oynatılır ve kaydettiği durumlara göre denetlenir; tutmayan dal başlığıyla geçilir, ana dalın günlüğü açılır (belge ana daldır). Biçim 1 ve 2 paketleri açılışta sütunları ekleyerek yükselir; düz `.json` belgesinin önerileri bellekte kalır, paket olarak kaydedilince yazılır.
10. **Yönetmen anı gerçek öneriyle** ([0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md) §4): kartın "Uygula"sı ya da panelin "Hepsini al"ı ve "Seçilenleri al"ı aynı beş adımdır; 3. adımda 3. maddenin kabulü yazılır; parlama kanıtı bekler. Denenmiş bir önerinin tam kabulünde kanıt, dalın denenirken hash'lenen karelerinden gelir.

Belirleyici gerekçe: değişikliğin birimi yazarın kaydıdır; masaüstü onu bölmez ve birleştirmez, böylece kısmi kabul `spec/04` §7'nin kuralı olur ve köken kaydı hangi değişikliğin alındığını söyler. Kare sayıları tahmin değil ölçümdür: "dokunulmayan piksel değişmez" iddiası kabulden önce de gösterilir. Ret silinmez, çünkü reddedilen öneri ürünün en değerli geri bildirimidir.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27.0.1, `--release`, 2026-10-25; rapor §4.1–§4.3, §4.5):
  - İki değişiklikli bir önerinin kabul hattındaki payı: ilk-karede dalın kurulması 0,11 ms, şimdiki duruma göre (üç durum) 0,31 ms, kabulü 0,10 ms; beynin 864 karelik 1080p filminde (film-1) 1,27 / 3,61 / 1,23 ms.
  - Denemenin kanıtı (yeni üç durumun bütün kareleri): ilk-karede 2,8 sn (betikli koşu), film-1'de bir durum ~32 sn, üç durum ~95 sn (kare başına 36,5 ms).
  - Kabul, yönetmen anının üçüncü adımında 0,9–2,3 ms; tam kabulün kanıtı denenirken hash'lenen karelerden (test).
  - Kanıtını bekleyen an film-1'de 47 sn sürdü; yeni kabulü tutmaz (rapor §5, 7).
- **Kazanç:**
  - Yapay zekâ belgeye doğrudan yazmaz; öneri dene, kabul, kısmi kabul ve retle pakette ve geçmiştedir.
  - Her değişikliğin kaç kareyi değiştireceği ve kapsam dışına sızıp sızmadığı kabulden önce ölçülmüştür.
  - Beyin çalışırken kullanıcı düzenlemeye devam edebilir; cevap güncel başa yeniden uygulanır.
- **Bedel:**
  - Denenen öneri `n + 1` durumun bütün karelerini render eder (720p'de kare başına ~7 ms; 240 karelik bir filmde iki değişiklikli öneri ~5 sn arka planda).
  - Biçim 3'ü bu derleme yazar; A7.3'ün derlemesi (biçim 2) A7.4'ün açtığı paketi açmaz ve söyler.
  - Değişikliklerin bağımsızlığı yazara bağlıdır: tek `batch` yazan bir yazar kısmi kabulü imkânsız kılar.
  - Öneri dalları ve kare hash'leri budanmaz (0090'ın bedeli gibi).
- **Yeniden açma koşulu:**
  - Senkron sunucusu (D1) öneri dallarını sunucuda tutarsa: dalın satırı `document_ops`'un dal alanıyla aynılaştırılır.
  - Denemenin kanıtı uzun filmlerde kullanıcıyı bekletirse (ölçümle): kapsamın dışı örneklenmez, daha hızlı render tartılır ([0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md)'ün koşulu).
  - Beyin bağımsız değişiklikleri ayrı kayıt olarak yazamıyorsa (ölçümle: kısmi kabul hiç seçilemiyorsa): masaüstünün farkı bölmesi yeniden tartılır.
