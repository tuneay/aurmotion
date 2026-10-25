# 0090. Proje paketi (D0): klasör, WAL'lı SQLite'ta günlük, anlık görüntüler, sürümler ve geri al geçmişi; içerik adresli varlıklar; silinebilir kare hash önbelleği; rusqlite 0.40.2 ve gömülü SQLite 3.53.2

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı; bağımlılık koordinatör onaylı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`a7.2-proje-paketi-raporu.md`](../a7.2-proje-paketi-raporu.md) §3, §4.1–§4.4; [`veri-mimarisi.md`](../veri-mimarisi.md) §2, §3, §9; [`spec/04`](../../spec/04-operasyonlar.md) §1, §4–§6; [`spec/05`](../../spec/05-hash-ve-surumleme.md) §1–§2; [0003](0003-semaya-bagli-operasyon-gunlugu.md), [0050](0050-kare-hashi-ve-hash-raporu.md), [0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md), [0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md); `apps/desktop/src-tauri/src/{package.rs,edit.rs,session.rs,engine.rs}`, `tests/package.rs`

## Bağlam

A7.1'de açık belge `atelier-doc`'un bir dalıydı; kayıtlar, anlık görüntü ve kare hash tabloları bellekteydi, uygulama kapanınca günlük gidiyordu ([0073](0073-masaustunde-duzenleme-gunluk-ve-kanit.md)'in bedeli). D0 (`veri-mimarisi.md` §9) proje paketini istiyor: `<ad>.aurmotion/` içinde `project.sqlite` (WAL), `assets/ab/cd/<BLAKE3>`, `cache/` ve `manifest.json`. Bitti tanımı çökme sonrası kurtarma testleri. Sabit olanlar: belgenin sahibi Rust, düzenleme yalnızca kabul hattından geçen kayıt, geri al ters kayıt, günlük yalnızca büyür; varlık hash'le bulunur; kare hash'i ölçülür, tahminle doldurulmaz. Açık olanlar: SQLite'a hangi bağlayıcıyla ve hangi ayarlarla yazılacağı, anlık görüntünün sıklığı, geri al yığınının ve kare hash'lerinin nerede durduğu, açılışın neyi denetlediği.

## Değerlendirilen seçenekler

**Saklama:**

- **JSONL günlük dosyası ve yanında anlık görüntü dosyaları.** Bağımlılık yok; ama işlem yok: yarım yazılmış satır, iki dosya arasında tutarsızlık ve eşzamanlı ikinci pencere elle çözülür.
- **SQLite, paket klasörünün içinde** (`veri-mimarisi.md` §2'nin kararı): işlemsel, tek dosya, WAL ile çökmeye dayanıklı; uygulama dosya biçimi olarak kanıtlı.

**Bağlayıcı:** Rust'ta SQLite için olgun seçenek `rusqlite`'tır; gömülü derleme (`bundled`) SQLite'ın sürümünü sabitler ve sistemde kütüphane istemez. Sistem `libsqlite3`'üne bağlanmak macOS'ta mümkün ama sürüm işletim sistemiyle değişir ve CI'da (Linux) paket kurmak gerekir.

**Eşitleme:** `synchronous = NORMAL` WAL'da her işlemi uygulama çökmesine karşı korur, güç kesilmesinde son işlemler gidebilir; `FULL` her işlemi döndürmeden diske eşitler. Ölçüldü: `FULL` ile kayıt başına yazma p50 0,06 ms, p99 0,28 ms (rapor §4.1); fark düzenleme akışında görünmez.

**Anlık görüntü sıklığı N:** açılış, en yakın anlık görüntüden sonraki kayıtları kabul hattından yeniden geçirir; kayıt başına maliyet belgenin boyutuyla büyür (1,7 KB'lık belgede 0,05 ms, 10 KB'lık M2 belgesinde 0,33 ms). 32 ile 1024 arası ölçüldü (rapor §4.2).

**Geri al geçmişi:**

- **Kayıtlara eylem türü yazıp açılışta yığını yeniden kurmak.** Tek ekleme; ama yığın anlık görüntüden önceki kayıtlara da uzanır, açılış ya baştan oynatır ya da yığını anlık görüntüye gömer.
- **Yığınlar kendi satırlarında, kaydın işleminde güncellenir:** düzenleyici her yığının değişen ilk konumunu tutar, paket oradan yeniden yazar (çoğu düzenlemede bir silme ve bir ekleme).

**Kayıt kimliği:** `op_id` oturum içi bir sayaçtan türetiliyordu. Dal, tuttuğu bir kimliğe ilk sonucunu döner ve kaydı uygulamaz (`spec/04` §6). Yeniden açılan dalda sayaç sıfırdan başlasaydı yeni bir düzenleme eski bir kimliğe denk gelir ve sessizce düşerdi.

**Kare hash'leri:**

- **`project.sqlite`'ta.** Belgenin gerçeğiyle aynı dosyada türetilmiş veri; ölçüm geçersizleştiğinde temizlik gerekir.
- **`cache/frames.sqlite`'ta,** anahtar: motorun yapısı ve render kaydı. Silinebilir; anahtar tutmayan satır okunmaz.
- **Anahtar olarak motorun sürüm dizgesi** (`atelier-render 0.0.0`): geliştirmede sürüm değişmeden bitler değişti (A3.1). **Çalışan yürütülebilir dosyanın BLAKE3'ü** her derlemede değişir; katıdır.

**Yazma yeri:** ana iş parçacığında, kabulden hemen sonra eşzamanlı; ya da arka planda bir yazıcı. Arka plan, kabul edilmiş ama yazılmamış kayıtları çökmede kaybeder; ölçülen yazma süresi (p99 0,28 ms) ana iş parçacığını yormuyor.

## Karar

1. **Paket bir klasördür:** `manifest.json`, `project.sqlite`, `assets/ab/cd/<BLAKE3>`, `cache/`. Uzantı `.aurmotion` ([0015](0015-urun-adi-aurmotion.md)). Yeni paket yanında gizli bir klasörde kurulur ve yerine adla taşınır: çökme yarım paket bırakmaz. Var olan bir pakete yazılmaz; kaydetme paneli değiştirmeyi onaylarsa eski paket Çöp'e gider, silinmez.
2. **`manifest.json` önce okunur:** `format` (bu biçim 1), `schema` (belgenin şeması), `engine` (son yazan motor, not). Başka biçim ya da şema, SQLite'a dokunmadan sözle reddedilir. Marka kiti henüz yok; alanı marka kitiyle gelir.
3. **`project.sqlite`, biçim 1** (`STRICT` tablolar; `application_id` `ATLR`, `user_version` 1): `branch` (ana dal; öneri dalları için `parent` ve `fork`), `record` (dal, `seq`, `op_id`, kaydın kanonik JSON'u, kayıttan sonraki durum hash'i), `snapshot` (dal, `seq`, kanonik baytlar, hash), `version` (ad, `seq`, durum hash'i), `history` (geri al ve yinele yığınları, konumlarıyla). Ayarlar kodda sabit ve testli: `locking_mode = exclusive` (ikinci pencere reddedilir, WAL dizini bellekte), `journal_mode = wal`, `synchronous = FULL`, `foreign_keys = 1`.
4. **Her kabul edilen kayıt tek işlemde yazılır:** önceki yazılandan sonraki bütün kayıtlar, ulaştıkları durum hash'leriyle; geçmişin değişen ilk konumundan sonrası; zamanı gelmişse anlık görüntü. Yazma kabulden hemen sonra, ana iş parçacığında. İşlem başarısız olursa paket olduğu gibi kalır, hata durum çubuğunda söylenir, sonraki yazma eksikleri de yazar.
5. **Anlık görüntü her 128 kayıtta bir** (`SNAPSHOT_EVERY`); `seq` 0'daki ilki belgenin ilk hâlidir. Bütün anlık görüntüler kalır.
6. **Açılış denetler:** manifest; `application_id` ve `user_version`; her kaydın satırı ile gövdesi (`seq`, `op_id`, belge ve dal kimliği); anlık görüntünün hash'i günlüğün o `seq`'teki hash'iyle; yeniden oynatmanın (`atelier_doc::replay`) vardığı durum hash'i son kaydınkiyle. Okunamayan anlık görüntü adıyla (`seq`) söylenir, bir öncekinden oynatılır ve başa yenisi yazılır; hiçbiri okunmazsa paket açılmaz. Eksik kayıt, artık kabul hattından geçmeyen kayıt ya da tutmayan hash paketi açmaz, sözle söyler. Okunamayan geçmiş boş açılır ve yeniden yazılır: gerçek günlüktür, geçmiş kolaylıktır.
7. **Kayıt kimliği** dalın kimliğinden, kaydın izleyeceği `seq`'ten ve son kabulden beri yapılan deneme sayısından türetilir. Günlükteki her kayıt daha küçük bir `seq`'i izledi; yeni bir kimlik hiçbir oturumda dalın tuttuğu biriyle karşılaşmaz.
8. **Düz `.json` korunur:** açılır, düzenlenir, kayıtları bellekte kalır, dosyası değişmez; durum çubuğu kaydedilmemiş düzenlemeleri sayar, ⌘S ve "Paket olarak kaydet…" pakete çevirir (ilk hâl `seq` 0, sonra bellekteki kayıtlar ve geçmiş, varlıklar içerikle). Paketin kopyası `VACUUM INTO` ile tek tutarlı dosyadır.
9. **Varlıklar hash'le:** paketteki dosya adının hash'ini tutmazsa alınmaz ve söylenir; eksik olan, belgenin yanında ve üst klasörlerdeki `fonts/` altında hash'le aranır ([0067](0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md)); verilen ya da bulunan dosya pakete kopyalanır.
10. **Kare hash'leri `cache/frames.sqlite`'ta,** anahtar: yürütülebilir dosyanın BLAKE3'ü ve render kaydının fontsuz hâli (arka uç, adaptör, sürücü, işletim sistemi derlemesi, yöntemler; [0050](0050-kare-hashi-ve-hash-raporu.md)). Başka bir derlemenin ya da ekran kartının hash'i okunmaz. Oturum yeni bir durumun hash tablosunu buradan doldurur; kalan kareler render edilir. Önbellek açılmazsa yeniden kurulur.
11. **Bağımlılık** (koordinatör onayı, 2026-10-25; yalnızca `atelier-desktop`; workspace'te tam sabit, `Cargo.lock` commit'li; başka özellik açılmaz):

| Crate | Sürüm | Lisans | Ne için |
|---|---|---|---|
| `rusqlite` | 0.40.2 (`default-features = false`, `features = ["bundled"]`) | MIT | SQLite bağlayıcısı |
| `libsqlite3-sys` | 0.38.2 | MIT | SQLite'ın C kaynağı ve derlemesi |
| `fallible-iterator` | 0.3.0 | MIT veya Apache-2.0 | `rusqlite`'ın satır yineleyicileri |
| `fallible-streaming-iterator` | 0.1.9 | MIT veya Apache-2.0 | `rusqlite`'ın satır yineleyicileri |
| `vcpkg` | 0.2.15 | MIT veya Apache-2.0 | Yalnızca derleme betiği; Windows'ta iş görür |

- **Gömülü SQLite:** 3.53.2, kaynak kimliği `2026-06-03 19:12:13 d6e03d8c777cfa2d35e3b60d8ec3e0187f3e9f99d8e2ee9cac695fd6fcdf1a24`; kamu malı. `cc`, `pkg-config`, `bitflags` ve `smallvec` zaten ağaçtaydı.
- **Sistem kütüphanesi yok, CI değişmez.** C kaynağı geliştirme derlemesinde de `opt-level = 3` derlenir: testler gönderilen derlemeyi ölçer.
- **0.41.0 ve libsqlite3-sys 0.39.x alınmadı:** biri bir, öteki sıfır günlüktü.
- **Yükseltme kuralı:** SQLite'ın sürümü değişirse dosya biçimi testleri (`package::tests`) ve çökme testi (`tests/package.rs`) yeniden koşar, yeni sürüm ve kaynak kimliği bu tabloya yazılır.

Belirleyici gerekçe: kabul edilen kaydı tek işlemde ve kabulden hemen sonra yazmak, çökmenin kaybettirebileceğini yazılmakta olan tek kayda indirir. Açılışın denetimi kanıtı korur: hash'i tutmayan bir durum açılmaz, okunmayan anlık görüntü adıyla söylenir. Kare hash'inin anahtarı ölçümün kendisidir; başka bir derlemenin ölçümü tahmin sayılır.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, macOS 27.0.1, `--release`, 2026-10-25; rapor §4):
  - Kayıt başına yazma (`synchronous = FULL`): p50 0,06–0,07 ms, p95 0,14–0,15, p99 0,28, en çok 1,0 ms (WAL denetim noktası). Uygulamada düzenleme başına kayıt 0,37–0,67 ms.
  - Açılış, anlık görüntü 127 kayıt gerideyken: ilk-kare belgesinde 9,9 ms, M2'de (10 KB) 42,0 ms; 1023 kayıt geride 51,3 / 289,6 ms.
  - Boyut: 2048 kayıt 1,8–1,9 MB (kayıt başına ~0,9 KB; anlık görüntü ve geçmiş dahil).
  - Çökme: yazan alt süreç altı kez SIGKILL ile öldürüldü (128'lik sınırın iki yanında); her açılış öldürmeden önce bildirilen son `seq`'te, durum hash'i aynı düzenlemelerin bellekteki hash'iyle eşit; WAL dört yerden kesildi, her biri günlüğün bir önekinde açıldı; kurtarılan durumun üç karesi bellekteki durumunkilerle bit bit aynı.
- **Kazanç:**
  - Düzenleme kapanıştan, çökmeden ve yeniden açılıştan sonra yerinde; geri al ve yinele de.
  - Paket kopyalanabilir, arşivlenebilir; varlıklar içinde ve hash'le doğrulanır.
  - Yeniden açılıştan sonraki kanıt, ölçülmüş hash'leri yeniden kullanır (aynı derleme, aynı ekran kartı).
- **Bedel:**
  - Yeni bir C bağımlılığı (SQLite); temiz derlemeye 11,4 sn ekler (ölçüldü, makine yük altındayken; artımlı derlemede yok).
  - Her derleme önbellekteki kare hash'lerini geçersiz kılar (geliştirmede sık).
  - Bütün anlık görüntüler kalır; uzun oturumlarda dosya büyür (her 128 kayıtta belgenin bir kopyası).
  - Düz `.json` oturumunda kapanış kaydedilmemiş düzenlemeleri sormaz (A7.3'e devredildi); paket türü (Finder'da tek dosya, `LSTypeIsPackage`) uygulama paketlenince bildirilir, o zamana kadar açma paneli klasör seçer.
- **Yeniden açma koşulu:**
  - Bir belgenin 127 kayıtlık yeniden oynatması 100 ms'yi geçerse (M2'nin ~2,4 katı büyüklükte belgeler): N belgenin boyutuna göre seçilir.
  - Kayıt başına yazma p99'u 1 ms'yi geçerse ya da WAL denetim noktası sürüklemede görünür bir takılma yaparsa: yazma arka plana alınır ya da denetim noktası boşta yapılır.
  - Senkron sunucusu (D1) kayıt satırının şeklini değiştirirse: `record` tablosu `document_ops` ile aynılaştırılır.
