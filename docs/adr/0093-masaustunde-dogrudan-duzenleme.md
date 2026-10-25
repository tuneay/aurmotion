# 0093. Masaüstünde doğrudan düzenleme: tuvalde taşıma ve boyutlandırma katmanın kendi parametrelerine kayıt, bir sürükleme tek geçmiş girdisi, adımlar motorun hızında; metin aracı `insert_node` ile `text@1`; şekil ve kalem sonraki adımda; tıkın sınırları önceden, tek tık ve tuşun tabanı bileştiricide; paneller gizlenir; bellekteki düzenlemeler çıkmadan önce sorulur

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.3-dogrudan-duzenleme-raporu.md`](../a7.3-dogrudan-duzenleme-raporu.md) §3, §4.1–§4.4; [`tasarim-sistemi.md`](../tasarim-sistemi.md) §8, §9, §12.1; [`spec/02`](../../spec/02-belge-modeli.md) §6, [`spec/03`](../../spec/03-kisit-dili.md) §10.3–§10.4, [`spec/04`](../../spec/04-operasyonlar.md) §2–§4; [0072](0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md), [0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md), [0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md), [0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md); `apps/desktop/src-tauri/src/{direct.rs,edit.rs,session.rs,leave.rs,shell/input.rs,shell/ask.rs,shell/post.rs}`

## Bağlam

A7.1 tuvalde seçimi ve özellik panelinden düzenlemeyi verdi; tuvalde sürükleyerek taşıma, tutamakla boyutlandırma ve araç hapının metin, şekil ve kalemi A7.3'e kaldı ([0072](0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md)). Sabit olanlar: belgenin sahibi Rust, her yazma `edit::Editor`'dan geçen ve kabul hattından geçen bir kayıt, geri al ters kayıt, günlük yalnızca büyür ([0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md)); karenin tek kaynağı motor; girdi geldiği anda çizilir. Açık olanlar: bir sürüklemenin neyi yazdığı ve kaç geçmiş girdisi olduğu, konumu parametre vermeyen katmanın (anahtar kare, hizalama kısıtı) ne olacağı, boyutun hangi parametre olduğu, araç hapının hangi araçları bu adımda taşıdığı ve hangi operasyonla. A7.2'den devredenler de burada: tek tık ve tuşun 16 ms deneyi ([0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §2), K3'ün kodu (§3) ve düz `.json` oturumunda kapanış sorusu ([0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md)'ın bedeli).

## Değerlendirilen seçenekler

**Sürüklemenin kaydı:**

- **Bırakınca tek kayıt.** Günlük küçük kalır; ama sürüklerken yapraktaki kare eski durumdadır, yalnızca çerçeve kayar: karenin tek kaynağı motorsa gösterilen şey bir tahmindir.
- **Her adım bir kayıt, adımlar tek girdi.** Özellik panelinde etiketi sürüklemenin kuralıyla aynı ([0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md) §2); her adımın karesi motorun karesidir. Ama 0,5 sn'lik zaman kuralı tuvalde tutmaz: imleç bir an duran el, sürüklemeyi ikiye böler.

**Konumu ne verir:** katmanın `x` ve `y` parametresi (`text@1`, `mark@1`, `burst@1`, `word_swap@1`, `iris@1`) değerlendiricinin ötelemesidir. Anahtar karesi olan özellikte statik değer geçersizdir (`spec/02` §6); `align` kısıtının yerleştirdiği eksende de (`spec/03` §10.4). Oraya parametre yazmak katmanı oynatmaz.

- **Anahtar kareyi ya da kısıtın `delta_px`'ini yazmak.** Doğru olabilir; ama hangi anahtar karenin, hangi kısıtın yazılacağı bir karardır ve motor şema 2'nin uzamsal çözümünü henüz okumuyor (A3.3b).
- **O ekseni tutmak ve söylemek.** Serbest eksen taşınır; tutulan eksen sözle söylenir.

**Boyut:** `mark@1`'in `size`'ı piksel uzunluğudur ve işaret ötelemenin ortasındadır. `text@1`'in boyutu yazı token'ıdır (başka katmanlar da kullanır); `burst@1`'in, `iris@1`'in boyutu birden çok parametredir.

**Araç hapı:**

- **Metin:** `insert_node` ile `text@1` katmanı. Yazı, renk ve hiza bir varsayılandan değil belgeden gelmeli (CLAUDE.md "Varsayılana güvenme").
- **Şekil:** `mark@1` "markanın işareti"dir; dikdörtgeni onunla çizmek primitifin anlamını bozar. Geometrik bir şekil primitifi atelier-motion'ın işidir (A3.x), varlığı yok.
- **Kalem:** serbest bir yol, editörün ürettiği bir vektör varlığı ve onu çizen primitif ister: varlığı editörün yazması, paketin deposuna ve düz `.json`'un belleğine nasıl gireceği ayrı bir karardır.

**Tek tık ve tuş** ([0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §2'nin deneyi): (a) oynatma dışında eşitleme hep kapalı; (b) tıkın cevabı aynı sunumda. Tıkın cevabı katman sınırlarını bekliyordu: sınırlar ancak seçimle ya da tıkla isteniyordu, cevap bir sonraki sunumdaydı.

**Kapanış sorusu:** Tauri'nin hazır "Çık" öğesi `terminate:`'i doğrudan çağırır; araya girilemez. Pencerenin kapanışı (`CloseRequested`) önlenebilir.

**Ölçüm girdisi:** A7.1'in sentetik sarması tick yolundan geçer, olayın yolunu ölçmez; kurucunun eli her koşuda yoktur. `NSApplication postEvent:` ile uygulamanın kendi olay kuyruğuna konan `NSEvent`, AppKit'in `sendEvent:`'inden, pencereden ve yüzeyin işleyicisinden kişinin olayı gibi geçer; HID ve pencere sunucusunun teslimini ölçmez.

## Karar

1. **Tuvalde taşıma ve boyutlandırma katmanın kendi parametrelerine kayıttır** (`direct.rs`). Seç aracıyla katmana basmak onu seçer, sürüklemek taşır: her serbest eksenin parametresine (`nodes/<id>/props/x`, `…/y`) imlecin yürüdüğü tam film pikseli. Seçimin köşesindeki tutamak boyutlandırır: `size` parametresini köşegen boyunca, karşı köşe yerinde kalacak biçimde, tam piksel ve en az 1; serbest eksenlerin konumu da aynı adımda yazılır. Eşik yok: bir film pikseli yürümeyen imleç bir şey yazmaz.
2. **Bir sürükleme tek geçmiş girdisidir; her adımı bir kayıttır.** `Editor::drag` "tutulan koşu"dur: aynı yollara gelen adımlar, araya ne kadar zaman girerse girsin, imleç bırakılana (`end_run`) kadar aynı girdidir; geri alması koşunun başındaki duruma, bayt bayt, döner. Koşu çok yollu olabilir (konum iki yol, boyut üç); zamanlı koşu da artık çok yolludur.
3. **Konumu parametre vermeyen eksen tutulur ve söylenir:** anahtar karelerdeki özellik ("x anahtar karelerde") ve bir `align` kısıtının yerleştirdiği eksen ("x bir hizalama kısıtında"). İki ekseni de tutulan katmana basmak onu seçer; sürüklemek nedenini durum çubuğunda söyler. Boyutu parametre olmayan katmanın tutamağı çizilmez (`tasarim-sistemi.md` §12.1'e eklendi).
4. **Sürüklerken çerçeve elin yeridir, kare motorundur.** Her adımda önce seçimin çerçevesi elin koyduğu yere çizilir ve hemen sunulur (girdiden görüntüye), sonra adım kayıt olarak kabul hattından geçer ve motor yeni durumun karesini çizer. Motorun o durumdaki sınırları gelene kadar çerçeve elin yeridir (`session::Predicted`); gelince ölçülen sınırdır. Kanıt sürüklemenin başındaki duruma göredir.
5. **Araç hapında metin bu adımdadır; şekil ve kalem değil.** Metin aracıyla yaprağa basmak oraya bir imleç çizer; sözcükler özellikler panelinde yazılır (gizliyse panel o an açılır: kullanıcının eylemi), ↵ ekler, esc bırakır. Kayıt tek bir `insert_node`'dur: `text@1`, `read`, `fill` (oynatma kafasının sahnesini doldurur; sahne yoksa film), kardeşlerin üstünde (sıra anahtarı en büyük kardeşinkinin ardından), yazı ve renk token'ı ile hiza belgenin metin katmanlarının en çok kullandığı (eşitlikte ilk kimlik; metin katmanı yoksa belgenin o türden ilk token'ı, hiza `start`), konum basılan film pikseli. Belgede yazı ya da renk token'ı yoksa eklenmez ve söylenir; kabul hattı reddederse (sahne okuma süresine kısa) ret söylenir. Geri alması `remove_node`'dur. Bunun için geçmiş girdisinde `nodes/<id>` yolu düğümün tamamıdır: yoktan vara `insert_node`, vardan yoğa `remove_node`, ikisi de varsa ikisi ([0094](0094-surum-agaci-once-sonra-ve-hash-raporu.md)). Şekil (geometrik bir şekil primitifi) ve kalem (yol primitifi ve editörün yazdığı vektör varlığı) yol haritasında 7.7'dir.
6. **Tek tık ve tuşun deneyi** ([0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §2): (a) oynatma dışında eşitlemeyi hep kapalı tutmak ölçüldü ve etkisiz çıktı (A7.1 basışta zaten kapatıyordu; iki politika aynı aralıkta aynı sayı); eklenmedi. (b) kaldı: oynatma kafası yerindeyken (oynatma yok, kafa yay üstünde değil, sürükleme yok) o karenin katman sınırları önceden istenir; tıkın seçimi kendi sunumunda çizilir. Sarma sırasında istenmez: her karenin sınırları karenin önüne geçer (`session::bounds_wanted`). Tek tık ve tuşun tabanı bileştiricinin dinlenmiş hattaki ilk sunumudur; 0091'in yeniden açma koşulu tuttu, tuvali ayrı ve opak bir katmana almak ya da doğrudan sunum R2'yle tartılır.
7. **Adımlar motorun hızındadır** (`direct::Pace`): bir adımın karesi yaprağa gelmeden sonraki adım yazılmaz; elin en yeni yeri bekler, daha yenisi onun yerini alır; bırakışta beklemeden yazılır. Sürüklerken motora yalnızca elin son durumunun oynatma kafasındaki karesi istenir: ileri pencere, kanıtın kareleri ve katman sınırları istenmez (çerçeve elin yeri, kanıt bırakışta son duruma göre).
8. **K3'ün kodu** ([0091](0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md) §3): kenar çubuğu ⌃⌘S, özellikler ⌥⌘I; Görünüm menüsünde, başlık çubuğunun iki ucundaki düğmelerde ve palette. Gizli panelin sütunu tuvalindir (`layout::Regions::with`), zaman çizelgesi bütün genişlikte kalır; durum `NSUserDefaults`'ta pencerenin kayıt adının yanında (`main.panels.*`) hatırlanır; betikli koşu iki paneli de açık başlatır. `Layout` olayı görünürlüğü taşır; panel kendi ızgarasını ona göre kurar.
9. **Bellekteki düzenlemeler çıkmadan önce sorulur** (`leave.rs`, `shell/ask.rs`; pencerede bir sayfa, soru ya da kaydetme paneli açıkken çıkış ve kapanış yeni soru açmaz): düz `.json` belgesinde kullanıcının kaydı varsa (göç kaydı sayılmaz) pencereyi kapatmak, uygulamadan çıkmak (⌘Q artık uygulamanın kendi menü öğesidir) ve başka bir belge açmak (varlık eklemek dahil: belge yeniden açılır) pencereye bağlı bir uyarıyla sorar: "Paket olarak kaydet…" (varsayılan; kaydetme paneli, kayıt bitince istenen yapılır, panel kapatılırsa kalınır), "Kaydetme", "Vazgeç" (esc). Paket hiçbir zaman sormaz.
10. **Ölçüm girdisi olay kuyruğundandır ve gecikme dürüst sayılır:** `run.sh drag|click|keys` olayları `postEvent:` ile koyar, zaman damgası sunum saatinden (`CACurrentMediaTime`, `NSEvent.timestamp` ve `presentedTime` ile aynı saat). Rapor bu sayıları "olay kuyruğu girdisi" diye yazar; kurucunun elinin sayıları ayrı satırdır. Bir girdi onu gösteren ilk ekrana çıkan sunumda sayılır: bileştiricinin atladığı sunumun girdisi sonrakine taşınır (`analyze.py`); yalnızca kendi sunumu ekrana çıkanı saymak hızlıları seçiyordu.

Belirleyici gerekçe: sürükleme özellik panelindeki düzenlemeyle aynı kayıttır; yeni bir değişiklik yolu açılmaz, karenin tek kaynağı motor kalır, gecikme yalnızca çerçevenin çiziminde ödenir. Parametrenin katmanı oynatmadığı yerde yazmak, oynamayan bir düzenleme kaydetmek olurdu. Belgenin metin katmanları yazının, rengin ve hizanın kaynağıdır; uygulamanın bir varsayılanı değil.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27.0.1, `--release`, 2026-10-25; rapor §4):
  - Kurucunun eliyle canlı turda sürüklemede çerçeve elin yerine girdiden görüntüye p50 9,0 ms, p95 14,9 ms, %97,4 ≤ 16 ms (n = 460); el aracı %98,4, sarma %96,2. Olay kuyruğu girdisiyle p50 12,9–13,6 ms, %72–75 (dört koşu); bileştiricinin durumuna bağlı ikinci bir kümede p50 26–27 ms (beş koşu). Motorun karesi yaprağa p50 33–36 ms. Bir adımın kaydı p50 0,19 ms, p99 0,28 ms.
  - Adımların hızı olmadan 6 sn'lik sürüklemede 640 kayıt, yaprağa motorun 1 karesi; hızla 257–407 adım, her birinin karesi yaprakta.
  - Tek tık ve tuş, dinlenmiş hatta p50 33 ms (iki politikada aynı), 0,25 sn arayla 26 ms; her tick sunarak da 25,8 ms; kurucunun eliyle 28,0 / 28,3 ms (n = 43 / 19).
  - Metin aracının kaydı tek `insert_node`; geri alması başlangıç durumuna bayt bayt.
- **Kazanç:**
  - Doğrudan düzenleme M4'ün yapay zekâsız yarısının çekirdeği: taşı, boyutlandır, metin ekle; her biri geri alınır, kanıtlanır, pakette kalır.
  - Bir sürüklemenin geri alması tektir; günlükte her adım vardır.
  - Tıkın seçimi kendi sunumunda.
  - Düz `.json`'da düzenleme sessizce kaybolmaz.
- **Bedel:**
  - Uzun bir sürükleme çok kayıt yazar (her adım ~ bir kayıt; pakette ~0,9 KB): günlük büyür, anlık görüntü her 128 kayıtta.
  - Sürüklemede kare çerçevenin gerisindedir: motorun bir adımın karesini çizip yaprağa koyması kadar.
  - Kısıt ya da anahtar kareyle konumlanan katman tuvalde taşınmaz; özellik panelinden ya da sonraki bir adımda.
  - Dock'tan çıkış ve oturum kapatma `terminate:`'i doğrudan çağırır; onlar sormaz (uygulama paketiyle, 7.6, `applicationShouldTerminate:` tartılır).
- **Yeniden açma koşulu:**
  - Motor şema 2'nin uzamsal çözümünü okuyunca (A3.3b): hizalanmış eksende sürüklemek kısıtın `delta_px`'ini yazar.
  - Bir sürüklemenin kaydı (kabul hattı ve paket) bir adımda 8 ms'yi geçerse ya da günlüğün büyüklüğü ölçülür bir sorun olursa: adımlar seyreltilir.
  - Tuval ayrı ve opak bir katmana ya da doğrudan sunuma geçerse (R2): tek tık, tuş ve sürüklemenin ikinci kümesi yeniden ölçülür.
  - Şekil ve kalem primitifi geldiğinde (7.7): araç hapına girer.
  - Olay kuyruğu girdisi ile kurucunun eli arasında bir sürüm 4 ms'den çok ayrışırsa: ölçüm yöntemi yeniden tartılır.
