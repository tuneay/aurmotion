# 0094. Sürüm ağacı, önce/sonra ve hash raporu: bir sürüme dönmek tek kayıt (iki durumun farkı, tek batch); önce/sonra yaprakta perde, değişen kareler iki durumun bütün karelerinin hash'inden; hash raporu ikinci bir render, kanıtın hash'leriyle denetlenir; paket biçimi 2 ve eski paket açılışta güncellenir

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.3-dogrudan-duzenleme-raporu.md`](../a7.3-dogrudan-duzenleme-raporu.md) §3, §4.5–§4.7; [`urun-akisi.md`](../urun-akisi.md) §5 ("Her düzenlemeden sonra", "Sürüm ağacı"); [`spec/04`](../../spec/04-operasyonlar.md) §2–§4, [`spec/05`](../../spec/05-hash-ve-surumleme.md) §2, §3.4–§3.5; [0050](0050-kare-hashi-ve-hash-raporu.md), [0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md), [0087](0087-sema-2-icerik-ve-goc.md), [0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md); `apps/desktop/src-tauri/src/{edit.rs,package.rs,session.rs,engine.rs,shell/versions.rs}`

## Bağlam

A7.2'nin paketi adlandırılmış sürümleri (`version` tablosu, `Package::name_version`, `versions`) ve herhangi bir `seq`'teki durumu (`state_at`) tutuyor; arayüzü yoktu. Ürün akışı her düzenlemeden sonra önce/sonra ve hash raporu, sürüm ağacında da "iki sürümü yan yana karşılaştır, istediğin sürüme dön" istiyor. Sabit olanlar: günlük yalnızca büyür, her yazma kabul hattından geçen bir kayıttır ([0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md)); kanıt iki durumun bütün karelerinin hash'idir; önbellekteki hash yalnızca kendi anahtarıyla okunur ([0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md)); paket biçimini değiştiren yeni bir ADR ve `FORMAT`'ın artmasıyla olur. A1.5 belge şemasını 2 yaptı ([0087](0087-sema-2-icerik-ve-goc.md)); paket manifesti yalnızca güncel şemayı kabul ediyordu, şema 1 paketi açılmıyordu.

## Değerlendirilen seçenekler

**Bir sürüme dönmenin kaydı:**

- **Ters kayıtlar:** sürümden bu yana her girdiyi tek tek geri almak. Ara girdileri geri alınmış bir geçmiş bırakır; geri al yığınında olmayan bir değişikliği (yığından düşmüş, başka oturumun) geri alamaz; bir dönüş onlarca kayıt olur.
- **Tek kayıt:** iki durumun farkı, tek `batch`. Geçmişte tek girdidir; geri alması dönüşten önceki duruma tek kayıtla döner. Farkın yolları yazılabilir olmalıdır: `nodes` bütün olarak yazılamaz (atelier-doc'un kullanıcı onaylı yorumu), düğüm `insert_node`/`remove_node`/`move_node` ile değişir; `kind`, `parent`, `order` `set` ile yazılamaz.

**Farkın taneciği:** kök haritalar (kısıtlar, token'lar, varlıklar, kilitler) bütün olarak yazılabilir; düğümün alanları (`kind`, `parent`, `order` dışında) da. En derin yol (`spec/04` §3) senkronda son yazan kazanır için önemlidir; bir dönüş, durumun bütünüyle başka bir durum olmasıdır.

**Geçmiş girdisinin biçimi:** bir dönüş, sürümde olmayan bir düğümü ya da alanı kaldırır; biçim 1'in girdisinde her yazmanın `new`'i zorunluydu. `Value`'da `null` yok. Biçim 1'i okuyan bir derleme `new`'i olmayan bir girdiyi okuyamaz ve geçmişi boş açar: bu, geçmişin sessizce kaybıdır.

**Önce/sonra:** yan yana iki yaprak tuvali ikiye böler, küçük pencerede ikisi de küçülür; perde tek yaprakta iki durumu üst üste koyar, aynı ölçekte, aynı pikselde.

**Hash raporu:** kanıtın topladığı hash'lerden kurmak (kare başına fontlar bilinmiyor; önbellekten gelen hash'in fontu yok) ya da motorun `hash_report`'u (bütün kareleri tek seferde çizer; motor iş parçacığını uzun süre tutar, sarma bekler) ya da aynı kuralla kare kare, diğer işlerin arasında.

**Eski paket:** reddetmek, salt okunur açmak ya da açılışta güncellemek. Göç günlükte bir `migrate_schema` kaydıdır (`spec/05` §3.4); yazma yalnızca güncel şemayla.

## Karar

1. **Bir sürüme dönmek tek kayıt ve tek geçmiş girdisidir** (`Editor::replace`, `edit::difference`): şimdiki durumu sürümün durumuna çeviren yazmalar tek `batch`. Kök haritalardan farklı olan bütün olarak; yalnızca birinde olan düğüm eklenir ya da kaldırılır; ikisinde de olan, türü, ebeveyni ve sırası aynıysa alan alan, değilse bütün olarak (kaldır, ekle). `schema` yazılmaz: dönülen durum, sürümün durumunun güncel şemadakidir; şemalar aynıysa bayt bayt sürümün durumudur (test). Etiketi "sürüme dön: <ad>"; kanıtının kapsamı bütün filmdir.
2. **Geçmiş girdisinde `nodes/<id>` düğümün tamamıdır ve bir yazmanın `new`'i olmayabilir** (o yazma kaldırır). Bu paketin **biçim 2**'sidir (`FORMAT` = 2): tablolar ve klasör aynı, geçmiş girdisinin JSON'unda `new` isteğe bağlı. Biçim 1'in girdileri biçim 2'nin alt kümesidir.
3. **Eski paket açılışta güncellenir** (`Package::open`): manifest biçim 1 ya da 2'yi, şema 1 ya da 2'yi kabul eder. Günlük kaydettiği duruma yeniden oynatılır ve denetlenir (açılışın kuralı, [0090](0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md) §6); durum eski şemadaysa göç günlüğün sonraki kaydıdır (aktörü `system`, geçmiş girdisi değil). Sonra sırasıyla kayıtlar, veritabanının biçimi (`user_version`) ve manifest yazılır: arada kesilen bir açılış daha yeni bir günlüğün üstünde daha eski bir manifest bulur ve onu okur. Göç ve yükseltme açılışın istatistiğindedir (`OpenStats::migrated`, `upgraded`). Düz `.json` belgesi de dalı açılırken göçürülür (`Editor::open`); göç kaydı kaydedilmemiş düzenleme sayılmaz.
4. **Sürüm ağacının arayüzü kenar çubuğundadır** (Sürümler sekmesi): şimdiki duruma ad verilir (boş ad reddedilir; verilmiş bir ad şimdiki duruma taşınır), adlı sürümler yeniden eskiye günlükteki kaydı ve durum hash'iyle listelenir, şimdiki durumun sürümü işaretlidir. Birini seçmek ona "bakmak"tır: durumu paketin günlüğünden yeniden kurulur (`state_at`) ve yaprakta şimdiki durumun yanına konur. "Bu sürüme dön" kararın 1. maddesidir. Paket olmayan belgede sekme paket olarak kaydetmeyi önerir. Öneri dalları A7.4'ündür; dal tablosu hazır.
5. **Önce/sonra yaprakta perdedir:** solda önceki durumun karesi, sağda şimdikinin; perde sürüklenir (yaprak tek bir hedef olur, seçim çizilmez), esc kapatır. Önceki durum ya bir sürüm ya da son düzenlemenin öncesidir (Görünüm menüsü, palet, kenar çubuğu); sonuncusu sonraki düzenlemeyle kalkar, sürüm kalır. Önceki durumun gösterilen karesi kanıtın karelerinden önce istenir; sonra iki durumun bütün kareleri kanıtın yoluyla hash'lenir (`Session::compare_proof`): değişen ve aynı kalan kare sayısı kenar çubuğunda, gösterilen karenin hash eşitliği perdenin altında ("kare 36 · hash eşit"). İki kare de motorun karesidir; bit eşitliği sözleşmesi ([0068](0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md)) değişmez.
6. **Hash raporu ikinci bir render'dır ve kanıtla denetlenir:** Dosya menüsünden ve kenar çubuğundan, kaydetme paneliyle (`<ad>.hash-report.json`). Motor iş parçacığı şimdiki durumun bütün karelerini, diğer işlerin (sınırlar, hedef, ileri pencere, kanıt, küçük resimler) ardından kare kare yeniden çizer ve `atelier_engine::hash_report`'un kuralıyla birleştirir: her karenin hash'i sırayla, render kaydının fontları bütün karelerin birleşimi ([0050](0050-kare-hashi-ve-hash-raporu.md) §2). Rapor yazılmadan önce durumun hash'i istenen durumunki olmalı ve bir kanıtın o durumda ölçtüğü her kare raporda aynı hash'i vermeli; vermezse render belirlenimci değildir, rapor yazılmaz ve kare numarasıyla söylenir. Durum çubuğu ilerlemeyi ve kaç karenin kanıtla aynı olduğunu yazar.

Belirleyici gerekçe: bir dönüş tek bir niyettir; tek kayıt olarak yazılması geçmişi okunur ve geri alınır tutar. Biçimin artması, eski bir derlemenin yeni bir paketin geçmişini sessizce silmesini önler; eski paketin güncellenmesi göçün kendi kuralıdır. Perde önce ve sonrayı aynı pikselde gösterir; hash eşitliği gözün göremediğini söyler. Rapor, kanıtın ölçtüğünü ikinci kez ölçer; iki ölçüm ayrışırsa söz yanlıştır.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27.0.1, `--release`, 2026-10-25; rapor §4.5–§4.7):
  - Sürümün durumu günlükten 0,82 ms, karesi yaprakta istenmesinden 9,3 ms sonra; sürüme dönüşün kaydı 0,75 ms, kanıtı 8,3 ms (iki durum zaten hash'li); bir düzenlemenin kanıtı 120 kare için 1,1–1,4 sn.
  - Hash raporu 60 kareyi 541,7 ms'de yeniden render etti; kanıtın ölçtüğü 60 karenin 60'ı aynı hash.
  - Şema 1 ve biçim 1 paketi açılıyor, günlüğü kaydettiği duruma varıyor, göç sonraki kayıt, kanonik baytlarda değişen yalnızca sürüm; biçim 1, şema 2 paketi biçim 2'ye yükseliyor; kaldıran yazma geçmişte kalıyor (testler).
- **Kazanç:**
  - M4'ün yapay zekâsız yarısının sürüm ağacı, önce/sonra ve hash raporu: adlandır, listele, bak, dön; her biri günlükte ve kanıtlı.
  - Şema 1 paketleri açılıyor, günlükleri kaydettikleri duruma varıyor, göç günlükte.
  - Rapor her yazılışında render'ın belirlenimciliğini de sınar.
- **Bedel:**
  - Biçim 2'yi bu derleme yazar; A7.2'nin derlemesi (biçim 1) A7.3'ün açtığı paketi açmaz ("Paket 2 biçiminde…").
  - Bir dönüş iki durum arasında büyük bir girdidir (kök haritalar bütün olarak): geçmiş satırı büyür.
  - Hash raporu her karenin yeniden render'ıdır (720p'de kare başına ~7 ms); kanıtın ölçtüğü hash'ler yalnızca denetimdir.
  - Sürüm ağacı şimdilik ana daldır; dallar A7.4'te.
- **Yeniden açma koşulu:**
  - Senkron sunucusu (D1) son yazan kazanır kuralıyla bir dönüşü başka bir yazmayla birleştirmek zorunda kalırsa: fark en derin yollara iner.
  - Raporun yeniden render'ı uzun filmlerde kullanıcıyı bekletirse (ölçümle): kanıtın hash'leri ve kare başına fontlar saklanır, rapor onlardan kurulur, yeniden render örneklemeye iner.
  - Belgenin şeması 3 olursa: göç zinciri aynı yerde, her sürüm bir kayıt.
