# 0091. A7.1'den devreden masaüstü kararları: sürüklerken eşitlemesiz sunum varsayılan kalır; tek tık ve tuşun açığı kabul edilir, deney A7.3'ün ilk işidir; paneller kullanıcının elindedir; yüksek kontrast ve arayüz ölçeği token hattındadır; boşta görüntü bağı durur

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.2-proje-paketi-raporu.md`](../a7.2-proje-paketi-raporu.md) §4.5–§4.7, §5; [`a7.1-zaman-cizelgesi-ve-tuval-raporu.md`](../a7.1-zaman-cizelgesi-ve-tuval-raporu.md) §4.3, §4.4, §6; [`a7-masaustu-kullanim-bulgulari.md`](../a7-masaustu-kullanim-bulgulari.md) §4 (P5, E5, E6, G5), §5 (K3, K4); [`tasarim-sistemi.md`](../tasarim-sistemi.md) §8, §9, §10; [0019](0019-mac-kabugu-tauri-kalir.md), [0026](0026-tasarim-tokenlari-tek-kaynak.md), [0072](0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md); `apps/desktop/src-tauri/src/{shell.rs,view.rs,engine.rs,chrome.rs}`

## Bağlam

A7.1 dört kararı kurucuya bıraktı ve bir bulguyu (G5) bir ön koşula bağladı. Kurucu 2026-10-25'te adım içi kararları oturumlara devretti; bu kayıt onları ölçüme ve A7.1'in raporuna dayanarak verir.

1. **Sürüklerken eşitlemesiz sunum** ([0072](0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md) §6) varsayılan mı kalsın? Kurucunun gerçek sarmasında p50 29,0 ms'den 9,0–10,0 ms'ye indi, adımların %86–94'ü 16 ms içinde; eşitleme hep kapalıyken oynatmanın p95'i 51 ms'ye çıktı.
2. **Tek tık ve ok tuşu 16 ms'yi geçmiyor:** p50 27,9 / 33,9 ms. Kabul mü, deney mi?
3. **K3, küçük pencerede paneller** (P5): 720 × 480'de tuval 220 × 182 pt. Belge kararı.
4. **K4, yüksek kontrast ve arayüz ölçeği** (E5, E6): §8 kontrast tabanını tanımlıyor, artırılmış kontrastı ve metin büyütmeyi tanımlamıyor. Token hattı kararı.
5. **G5:** boştaki uygulama `CADisplayLink`'i 120 Hz'de çalıştırıyor (bulgularda %1,3–1,6 CPU). Durdurmak için motorun cevaplarının ana iş parçacığını uyandırması gerekiyordu; cevaplar tick'te okunuyordu.

## Değerlendirilen seçenekler

**1. Eşitleme:** varsayılanı geri almak (girdi tazelemeyi bekler, 16 ms sürüklemede de kaçar); olduğu gibi tutmak; her zaman kapatmak (oynatma ritmi bozulur, ölçüldü).

**2. Tek tık ve tuş:**

- **Bu adımda deney:** oynatma dışında eşitlemeyi hep kapatmak ve tıkın cevabını (seçim, katman sınırları) aynı sunuma almak. Ölçüt gerçek girdidir: tıkın ve tuşun `NSEvent.timestamp`'i ile `presentedTime` arası. Sentetik girdi tick yolundan geçer ve bunu ölçmez; deney kurucunun elini ister.
- **Kabul ve deney adımı:** açık sayıyla kayıtta kalır; deney doğrudan düzenlemenin (A7.3) başında, sürükleme yolunun yeni kullanıcılarıyla birlikte ölçülür.

**3. K3:** paneller kısayolla gizlenir; belirli bir genişliğin altında biri kendiliğinden kapanır; en küçük pencere büyütülür.

- **Kendiliğinden kapanma** yerleşimi kullanıcının elinin altında değiştirir: boyutlandırırken bir panel kaybolur, tuval sıçrar. S1'in sıçrayan yaprağı bu yüzden düzeltildi.
- **En küçük pencereyi büyütmek** panelleri gizleyen kullanıcıyı da cezalandırır; 720 × 480 bir referans videonun yanında filmi izlemeye yeter.

**4. K4:** yüksek kontrastı CSS'te ve yüzeyde ayrı ayrı yamamak; ya da token setine bir varyant olarak koymak. Ölçeği yalnızca web görünümünün yakınlaştırmasıyla yapmak (yüzey metni küçük kalır); ya da panel ve yüzeyi aynı katsayıyla ölçeklemek.

**5. G5:** bağlantıyı boşta durdurmak, uyandırmayı her girişe ve her cevaba bağlamak; ya da bağlantı hızını boşta düşürmek (60 Hz'e iner, durmaz).

## Karar

1. **Sürüklerken eşitlemesiz sunum varsayılan kalır.** Girdi geldiği anda çizilir; drawable yalnızca etkileşim sürerken ekran tazelemesini beklemez, oynatmada bekler. `ATELIER_DESKTOP_SYNC=0` yalnızca ölçüm düğmesidir. Bu adımın ölçümünde oynatma ritmi G5'ten önceki ikiliyle aynı çıktı (p50 33,33 ms, p95 41,67 ms, saatin gerisinde kare 0; makine yük altındayken iki ikili de aynı).
2. **Tek tık ve tuşun açığı kabul edilir; deney A7.3'ün ilk işidir.** Açık: p50 27,9 / 33,9 ms (A7.1 §4.4); ikisi de panellerin 100 ms bütçesinin içinde, sürekli girdi 16 ms'nin içinde. Deney: (a) oynatma dışında eşitleme hep kapalı, (b) tıkın cevabı aynı sunumda. Bitti: kurucunun gerçek girdisinde tık ve tuş p50 ≤ 16 ms, oynatmanın sunum aralığı değişmeden. Geçmezse sayı ve neden kayda girer; doğrudan drawable'a render R2'nindir.
3. **Paneller kullanıcının elindedir** (`tasarim-sistemi.md` §9): kenar çubuğu ve özellikler Görünüm menüsünden, başlık çubuğundaki düğmeden ve kısayolla gizlenir; macOS'un alışkanlıkları: kenar çubuğu ⌃⌘S, özellikler ⌥⌘I. Gizlenen panelin yeri tuvale geçer; durum pencereyle hatırlanır. Pencere bir paneli kendiliğinden kapatmaz. En küçük pencere 720 × 480 kalır. Uygulama A7.3'tedir.
4. **Yüksek kontrast ve arayüz ölçeği token hattındadır** ([0026](0026-tasarim-tokenlari-tek-kaynak.md)):
   - **Yüksek kontrast:** iki temanın her biri için `tokens.json`'da açıkça seçilmiş bir "daha fazla kontrast" hâli (nötr çerçevenin çizgisi, ayıracı, ikincil ve üçüncül metni, odak halkası); otomatik bir dönüşüm değil. Taban: metin 7:1 (WCAG 2.2 SC 1.4.6, standart), işaret ve halka 4,5:1 (ev kuralı). Üretici panele `@media (prefers-contrast: more)`, yüzeye ayrı bir `Palette` yazar; yüzey `NSWorkspace.accessibilityDisplayShouldIncreaseContrast`'ı okur ve bugünkü ekran seçenekleri bildirimiyle izler. `atelier-tokens`'ın kural testleri yeni varyantı da ölçer.
   - **Arayüz ölçeği:** tek bir uygulama tercihi (Görünüm menüsü); basamakları token'dır, üst sınırı %200 (WCAG 2.2 SC 1.4.4). Web görünümünün yakınlaştırması ile yüzeyin metni ve yerleşim token'ları aynı katsayıyla büyür; en küçük pencere de. Sistemin metin boyutu tercihi okunabiliyorsa varsayılan odur; bunu uygulayan adım ölçer.
   - Uygulama yol haritasında 7.5'tir; tasarım sisteminin sahibiyle birlikte.
5. **Boşta görüntü bağı durur** (G5). Tick'in sonunda oynatma, yerine oturan oynatma kafası, sürükleme, alt pencerede hareket, yönetmen anı, çizilecek iş, gizli pencere ve betikli koşu yoksa `CADisplayLink` duraklar. Kabuğa her giriş (girdi, komut, menü, erişilebilirlik) bağlantıyı en az bir tick için çalıştırır; alt pencerenin girdisi de; motor iş parçacığı her cevaptan sonra ana iş parçacığını uyandırır (bir anda tek bir bekleyen `run_on_main_thread`). Girdi geldiği anda çizildiği için tık, tuş ve sürüklemenin yolu değişmez. `ATELIER_DESKTOP_IDLE=0` karşılaştırma içindir.

Belirleyici gerekçe: 16 ms sürekli girdide karşılanıyor ve oynatmayı bozmuyor; tek girdinin açığı ancak gerçek girdiyle ölçülür, onu ölçecek adım doğrudan düzenlemedir. Yerleşim kullanıcının elinin altında kendiliğinden değişmez. Kontrast ve ölçek bir token kararıdır, bir CSS yaması değil; panel ile yüzey aynı kaynaktan çizildiği sürece aynı kalır. Boştaki uygulama uyanmaz; uyandıran olaylar adlıdır.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27.0.1, `--release`, 2026-10-25; rapor §4.5–§4.7): boşta 12 sn ve 10 sn'lik iki pencerede bağlantı çalışırken CPU %1,47 ve %1,52, dururken %0,02 ve %0,02. Bir düzenlemenin kanıtı (iki durumun 120 karesi) bağlantıyı motorun cevaplarıyla 135 kez uyandırdı ve bitince durdu. Duran bağlantının uyandıktan sonraki ilk tick'i p50 4,9 ms, p95 8,1 ms, en çok 13,8 ms (120 Hz'de bir aralık). Oynatma (p50 33,33 / p95 41,67 ms, saatin gerisinde 0 / 240) ve sentetik sarma (p50 40,2 ms; G5'ten önce 40,2) değişmedi. Çıkış nöbeti iki çıkışta yeşil.
- **Kazanç:**
  - Boştaki uygulama ekranın hızında uyanmıyor; pil ve ısı için fark.
  - Dört karar kayıtta; uygulanacak olanların adımı ve ölçütü belli.
- **Bedel:**
  - Uyandırma kaynakları elle sayıldı: yeni bir giriş yolu kabuğa `with` ya da `wake` dışından girerse ekrana bir sonraki girişe kadar çıkmaz.
  - Tek tık ve tuş bir adım daha 16 ms'nin üstünde kalır.
  - K3 ve K4 bu adımda yazılmadı; kod A7.3'te ve 7.5'te.
- **Yeniden açma koşulu:**
  - Bir ekranın güncellenmediği görülürse (kaçan uyandırma): o giriş uyandırma listesine eklenir ve bir testle tutulur.
  - Eşitlemesiz sunum bir donanımda yırtılma gösterirse ya da oynatma dışında ritmi bozarsa ([0072](0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md)'nin koşulu).
  - A7.3'ün deneyi tık ve tuşu 16 ms'ye indiremezse: tuvali ayrı ve opak bir katmana almak ([0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)'in tek yüzey kararı) tartılır.

**Not (2026-10-25, A7.3, [0093](0093-masaustunde-dogrudan-duzenleme.md) §6):** §2'nin deneyi ölçüldü. (a) etkisiz (A7.1 basışta zaten kapatıyordu; iki politika aynı sayı), eklenmedi; (b) kaldı (tıkın seçimi kendi sunumunda). Dinlenmiş hatta tek tık ve tuş p50 33 ms, sık arayla 26 ms; her tick sunarak da 25,8 ms. Son yeniden açma koşulu tuttu: tuvali ayrı ve opak bir katmana almak ya da doğrudan sunum R2'yle tartılır. K3'ün kodu 0093 §8'de.
