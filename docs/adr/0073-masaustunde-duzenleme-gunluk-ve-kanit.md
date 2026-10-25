# 0073. Masaüstünde düzenleme operasyon günlüğünden: açık belge bir daldır, her düzenleme tipli bir `set` kaydıdır, geri al ters kayıttır; kanıt iki durumun bütün karelerinin hash'inden, kapsam çözücünün çapalarından; yönetmenin önerisi A4.1'in eleştiri şemasıyla gelir

- **Durum:** Kabul edildi (2026-10-25, kullanıcı onayı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.1-zaman-cizelgesi-ve-tuval-raporu.md`](../a7.1-zaman-cizelgesi-ve-tuval-raporu.md) §3, §4.1; [`spec/04`](../../spec/04-operasyonlar.md), [`spec/05`](../../spec/05-hash-ve-surumleme.md); [`teknoloji-yigini.md`](../teknoloji-yigini.md) §3.6; [`tasarim-sistemi.md`](../tasarim-sistemi.md) §3.3, §14.3; [0003](0003-semaya-bagli-operasyon-gunlugu.md), [0050](0050-kare-hashi-ve-hash-raporu.md), [0059](0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md), [0066](0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md), [0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md); `apps/desktop/src-tauri/src/{edit.rs,proof.rs,session.rs,tracks.rs,bridge.rs}`

## Bağlam

A2.6'nın görüntüleyicisi belgeyi salt okuyordu ([0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)). A7.1 tıkla ve düzenle istiyordu: özellik panelindeki değer tuvaldeki nesneyi oynatır; düzenleme köprüden tipli komutla gider, belgenin sahibi Rust'tır, geri al ve yinele operasyon günlüğündendir; durum çubuğu her düzenlemeden sonra kaç karenin değiştiğini ve kalanların hash'inin eşit olduğunu motorun kare hash'inden yazar (FELSEFE, ilke 7). Yönetmen anı (§3.3) da bu adımda yerli olacaktı; ama yönetmen (A4.2'nin beyni, A7.4'ün paneli) henüz uygulamada değil. Açık olanlar: bir düzenlemenin belgeye nasıl gideceği, geri almanın günlükte ne olduğu, kanıtın neyi karşılaştırdığı ve "kapsam dışı"nın neye göre ölçüldüğü, önerinin nereden geldiği.

## Değerlendirilen seçenekler

**Düzenlemenin yolu:**

- **Kabuk belgeyi kendi değiştirir, sonra doğrular.** Kabul hattını (`spec/04` §4) atlar: sözleşme, çözücü ve kilitler başka bir yoldan geçer.
- **Açık belge `atelier-doc`'un bir dalıdır:** belgenin kanonik baytları `seq` 0'da anlık görüntü (`replay`), her düzenleme bir `set` kaydı (birden çoksa `batch`), kabul hattı motorun bağladığı kancalarla (`atelier_engine::apply::hooks`: sözleşmeler ve çözücü; [0059](0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md) aynı bağlamayı kullanır). Ret durumu değiştirmez ve sözle söylenir.

**Geri al:**

- **Günlükten kayıt silmek ya da durumu eski anlık görüntüye çekmek.** Günlük yalnızca büyür (`spec/04` §6); geçmiş kaybolur.
- **Ters kayıt:** geri al, girdinin önceki değerini (`set`, yoksa `unset`) yeni bir kayıt olarak yazar; yinele girdiyi yeniden yazar. Önceki değere dönen durum bayt bayt aynıdır, hash'i de: kareleri ve hash'leri yeniden kullanılır.

**Sürükleme:** Değerin etiketini sürüklemek her karede bir değer yollar. Her biri bir kayıttır; ama aynı yola 0,5 sn'den yakın gelen yazmalar tek geçmiş girdisidir, kanıtı koşunun başındaki duruma göredir (A6.5'in his prototipinin kuralı, §14.3).

**Kanıt ve kapsam:**

- **Kapsam düzenlemenin yazdığı yoldan tahmin edilir, kanıt yalnızca kapsamın içini render eder.** Ucuz; ama "kalan kareler aynı" iddiası ölçülmeden yazılır.
- **İki durumun bütün kareleri render edilir ve hash'lenir** (`Frame::hash`, [0050](0050-kare-hashi-ve-hash-raporu.md)); değişen kareler hash'i farklı olanlar, aynı kalanlar hash'i eşit olanlardır. Kapsam ayrıca hesaplanır ve yalnızca sızıntıyı yakalar: yolun adlandırdığı düğüm; yazılan token'ı, varlığı (bir font, type token'ı üzerinden) kullanan düğümler; çözülmüş zamanı (kendi aralığı, bir hareketin ya da anahtar karenin çapası) kayan her katmanın bütün kareleri; zamanı yalnızca içindekiler yüzünden kayan sahne, grup ya da filmin eski ile yeni kenarı arası. Kısıtın kendi içeriği yoktur; etkisi kayan çapalardır. Kapsam dışında hash'i değişen kare kanıtı düşürür ve sözle söylenir.

**Yönetmenin önerisi (A7.4'e kadar):**

- **Kart boş kalır, an yalnızca örnekle oynar.** Yönetmen anı gerçek bir değişiklikle sınanmaz.
- **A4.1'in eleştiri şeması (`atelier_perception::agent::Critique`) belgeyle gelir:** `<belge>.critiques.json` ya da komut satırında verilen dosya. Eleştirinin `fix`'i tek bir `set` ise öneri uygulanabilir; kabul hattı o anki durumda reddediyorsa "Uygula" gösterilmez. Linter bulguları (`atelier_perception::lint`) uyarı işaretidir; kütüphaneyi iddia edip ondan ayrılan token'ın tek düzeltmesi (kütüphanenin değeri) uygulanabilir, ötekiler kullanıcının seçimidir.

**Projeksiyonun olay yükü:** [0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)'in yeniden açma koşulu, oynatmada panel gecikmesi 100 ms'yi aşarsa oynatma durumunun ayrı olaya alınmasıydı.

## Karar

1. **Açık belge bir daldır** (`edit::Editor`): kanonik baytları `seq` 0'da anlık görüntü; her düzenleme kabul hattından geçen tipli bir `set` kaydı; kayıtların kimlikleri BLAKE3'ten türetilir, saat yalnızca HLC'dedir (durum ve kare okumaz). Köprünün komutları tiplidir: `select`, `set_prop` (`nodes/<katman>/props/<ad>`, değer belgenin `PropValue`'su), `set_duration` (`nodes/<düğüm>/timing`, sabit ms), `set_curve` (`nodes/<katman>/motions/<yuva>/curve`), `undo`, `redo`.
2. **Geri al ters kayıttır, yinele yeniden yazmadır;** günlük yalnızca büyür. Aynı yola 0,5 sn içinde gelen yazmalar bir girdidir; değeri zaten olan bir yazma hiçbir şey yazmaz.
3. **Kanıt iki durumun bütün karelerinden** (`proof.rs`): motor iş parçacığı karşılaştırılan iki durumun belgesini tutar ve eksik karelerini sarılan ve önden çizilen karelerden sonra çizer; her karenin hash'i durumun tablosuna girer (önbellekteki kare de durumla anahtarlıdır). Kanıt: değişen, aynı kalan ve kapsam dışında değişen kare sayıları ve aralıkları. Hesaplanırken durum çubuğu ilerlemeyi yazar; bitince `packages/ui`'nin `Proof` bileşeni. Değişiklik bandı kanıtın aralıklarıdır.
4. **Yönetmen anı** (`session.rs`) §3.3'ün beş adımıdır: kart `motion.exit` ile kapanır; düşünme çizgisi `motion.think`; belge, klipler `motion.move` ile yeni yerlerine kayarken değişir (öneri tek bir kayıttır, geri alması tek girdidir); bant kanıt gelince Kutup gradyanında `motion.glow` boyunca parlar, `motion.fade` ile nötr banda döner. Azaltılmış harekette çizgi ve kayma yoktur. Adımlar planlanan zamanda biter; parlama kanıtı bekler.
5. **Öneri kaynağı A7.4'e kadar eleştiri dosyasıdır;** dosyanın kaynağı kart kimliğini değiştirmez: başlık "Yönetmen"dir, çünkü şema eleştirmenin çıktısıdır. Uygulamanın kendisi öneri üretmez. Örnek: `apps/desktop/examples/first-frame.critiques.json`, ilk-kare belgesinin ölçülebilir bir durumu (son renk 0 ms tutuluyor) ve tek değişiklikli düzeltmesi.
6. **Projeksiyon tek olay kalır:** oynatmada panel gecikmesi ölçüldü (p50 18 ms, en çok 31 ms), [0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)'in koşulu tutmadı.

Belirleyici gerekçe: kabul hattı tek kapıdır; düzenleme, öneri ve geri al aynı hattan geçer. Kanıt ölçülmeden yazılmaz: kalan karelerin eşitliği tahmin değil, hash'tir; kapsam yalnızca sızıntıyı adlandırır.

## Sonuçlar

- **Ölçüldü:** İlk-kare belgesinde örnek eleştirinin düzeltmesi gerçek kare hash'leriyle: 12 kare değişti (film 12 kare uzadı, renk tutuluyor), kalan 60 kare bit bit aynı, kapsam dışında 0 (`tests/snapshot.rs`). Kurucunun demosunda renk, boyut ve öneri kayıtları günlükte (`seq` 1–5). Kanıt kare başına bir render: 720p'de kare başına 7 ms, 60 + 72 kare ~1 sn.
- **Kazanç:**
  - "Dokunulmayan piksel değişmez" uygulamada her düzenlemede ölçülür ve gösterilir.
  - Geri al ve yinele günlükte görünür; A7.2'nin proje paketi (SQLite) aynı kayıtları saklar.
  - Yönetmenin çıktısı A7.4'te aynı kart ve aynı anla gelir; şema değişmez.
- **Bedel:**
  - Her düzenleme iki durumun bütün karelerini render eder; uzun ve büyük filmlerde kanıt saniyeler sürer (720p 900 kare ~6 sn). Kapsamın dışını render etmeden eşitlik iddiası yoktur; R2'nin hızlı yolu ya da önbellek anahtarı ([0031](0031-render-grafigi-ve-dogrusal-kompozitor.md)) bu bedeli düşürebilir.
  - Kayıtlar şimdilik bellekte; uygulama kapanınca günlük gider (A7.2).
  - Eleştirinin `fix`'i tek değişikliktir; birden çok değişiklikli öneri A7.4'ün öneri dalıdır.
- **Yeniden açma koşulu:**
  - Kanıt süresi düzenleme akışını yavaşlatırsa (kurucunun ölçümüyle): kapsam dışını örnekleyen bir kanıt değil, daha hızlı render tartılır.
  - A7.4 yönetmenin önerisini başka bir biçimle getirirse.
  - Oynatmada panel gecikmesi 100 ms'yi aşarsa: oynatma durumu ayrı olaya alınır.

**Değişti (2026-10-25, A7.4, [0098](0098-oneri-dallari.md) ve [0099](0099-masaustu-ile-beyin-tikla-soyle-ve-his.md)):** yeniden açma koşulu ("A7.4 yönetmenin önerisini başka bir biçimle getirirse") tuttu. Yönetmenin önerisi artık bir öneri dalıdır: beynin cevabı ajanın kayıtlarıdır, eleştiri dosyasının tek `set`'li düzeltmesi tek değişiklikli bir daldır (kullanıcının kaydı). Kartın "Uygula"sı dalın bütün değişikliklerini yönetmen anıyla alır, "Dal olarak dene" perdeyi açar; 5. madde (öneri kaynağı eleştiri dosyası) yerini 0099'a bıraktı, eleştiri dosyası yine okunur.
