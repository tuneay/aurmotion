# atelier-solver

Zaman çözücü (A1.3): en erken çözüm, vuruşa yapıştırma, çelişki raporu, kareye niceleme ve eğri değerlendirmesi. Şema 2'de aynı dil uzayda: uzamsal fark kısıtları (A1.5, ADR 0088). Bağlayıcı tanım [`spec/03`](../../spec/03-kisit-dili.md) ve [`spec/01`](../../spec/01-kanonik-kodlama.md) §6; kod ile şartname ayrışırsa hata koddadır. Kararlar: [ADR 0018](../../docs/adr/0018-kisit-dili-fark-kisitlari.md), [ADR 0027](../../docs/adr/0027-zaman-cozucusu.md), [ADR 0028](../../docs/adr/0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md).

## Yapı

| Modül | İş | Şartname |
|---|---|---|
| `graph` | Çapalar, R2–R10 ve açık kısıtlar → kenarlar; birleştirme, kaynak etiketleri ve sıra | 03 §2, §3, §7.2 |
| `primitive` | Primitif sözleşmesinden (`atelier-motion`) okuma penceresi (R10) ve R11 kenarları | 02 §10, 03 §2 |
| `longest` | En erken çözüm; yapıştırmadan sonra önceki çözümden sürer | 03 §6 |
| `snap` | Vuruş ızgarası | 03 §5 |
| `cycle` | Raporlanan döngü | 03 §7.3 |
| `report` | Rapor ve öneriler; R11'in gevşetmesi | 03 §7.4–§7.5 |
| `solve` | Sıra: çöz, aralık, yapıştır, anahtar kare denetimleri (filmin kamerasınınkiler dahil: `camera_keyframe`); `Solution` | 03 §6, §7.6 |
| `frame` | Tik → ms ve kare | 01 §6.3–§6.4 |
| `curve` | Yay, bezier, `exp_in`, doğrusal; kare-saf | 01 §6.4–§6.5, 02 §7 |
| `space` | Uzamsal fark kısıtları: eksen başına grafik (kanvas çizgileri, yazılı konumlar, `align`, `gap`), en erken çözüm, `space_range`, uzamsal rapor ve öneriler | 03 §10 |

Rapor tipleri (`Conflict`, `Remedy`, `Change`…) `atelier-doc`'un `conflict` modülündedir. `Rejection` onları taşır ve `packages/types` oradan üretilir (ADR 0027).

## Kurallar

- **Kayan nokta yalnızca `curve`'de.** Çapalar, kareler ve raporlar tam sayı tiktir (i128). Uzamsal değerler de: pikselin 1/20'si (`SPACE_TICKS_PER_PX`), böylece kanvas çizgileri (W/2, W/20) tam sayıdır.
- **Uzay zamanın makinesini kullanır:** `Graph::rooted`, `Search`, `smallest_positive` ikisinde ortaktır; her eksen ayrı bir grafiktir (kök `film.left` ya da `film.top`). Uzayın kaynak etiketleri `constraint:`, `position:`, `canvas:`; öncelikleri kendi tablolarındadır (03 §10.6). Uzay zamandan sonra çözülür ve ona dokunmaz; x eksenininki y'ninkinden önce raporlanır.
- **Sonuç graf tanımına bağlıdır, algoritmaya değil.** Kuyruk sırası, kenar sırası ya da `BTreeMap` dışı bir koleksiyon sonucu değiştirmemeli. Sıraya bağlı tek yer §5'in 2. adımı ve §7.3'ün "kenar sırasında ilk"idir.
- **Artımlı arama** şu değişmeze dayanır: önceki çözüm bütün eski kenarları karşılar. Kenar yalnızca eklenir. Kenar silen ya da gevşeten bir değişiklik baştan çözülür.
- **Primitif bilgisi yalnızca sözleşmeden gelir** (`atelier_motion::contract`). Çözücüde primitif adı ya da parametre adı yazılmaz; okuma penceresinin metni de, R11'in sınırı da sözleşmenin adlandırdığı parametredir.
- **R11'in önerisi döngünün tamamında ölçülür.** Bir zaman parametresi aynı döngüde birden çok kenarı sınırlayabilir (`word_swap@1`'in `every`'si). Öneri, parametrenin döngüdeki katsayılarının toplamı (κ) üzerinden hesaplanır ve parametrenin sınırladığı ilk kenarda bir kez yazılır. Parametrenin oynatmadığı başka bir kaynağın da tuttuğu kenar bu yolla gevşemez: öneri yok.
- **Kameranın anahtar kareleri** (şema 3, ADR 0096) bir katmanınkiler gibi denetlenir, aralık filmin aralığıdır. Tek fark: aynı ana bir varış (`from`'lu) ve bir kesme (`from`'suz) düşebilir; o anda varış önce sıralanır, sonraki anahtarın `from`'u kesmedir. `Solution` anlarını `film/camera/<anahtar>` altında tutar: düğüm kimliği `/` taşımaz, katmanınkilerle çakışmaz.
- **Prop yolundaki zaman değişikliği** (`nodes/<id>/props/<param>`, `at_most`/`at_least`) prop'un `time` değerine uygulanır.
- **`solve`, `validate` ve sözleşme denetimini çalıştırır; `solve_valid` ve `Solver` (kabul hattının kancası) çalıştırmaz.** Doğrulanmamış bir belge bile çökertmez; `dangling_reference` gibi kodlu bir ret döner.
- **Bir öneri seçeneği yazılabilir bir yol ve tipli bir değişikliktir.** Atomik değerlerin içine inilmez (`spec/04` §3). Örnek: sabit süre için yol `nodes/<id>/timing`'dir. Yeni bir öneri türü `every_remedy_is_writable_and_breaks_its_cycle` testinden geçer.

## Testler

- **Birim:** her modülün kendi testleri. `frame`'de spec/01 §6.4'ün doğrulanmış tablosu. `cycle`'da özellik testleri:
  - kısıtların her sırası aynı sonucu verir
  - en erken çözüm düz Bellman–Ford'la, döngü kaba kuvvetle aynıdır
  - önceki çözümden sürmek baştan çözmekle aynıdır
- **Entegrasyon:** tek bir test ikilisi, `tests/solver/`:
  - `examples`: `spec/ornekler/README.md`'deki her beklenen çapa, kare, yapıştırma ve okuma penceresi; 02'nin yeniden çözümleri
  - `conflicts`: 04'ün raporunun tamamı, 05'in sabitleme sınırı, `snap_blocked`, `time_range`, `keyframe_*` (kameranınkiler dahil: varış ve kesme); her önerinin uygulanabilirliği
  - `pipeline`: çözücü kabul hattında, gerçek sözleşme denetimiyle
  - `props`, `fuzz`: rastgele filmler (`films`; her katman sözleşmesine uyar, uymazsa üretici hatasıdır) ve düzenlenmiş örnekler. Her sonuç ya bağımsız bir kural denetçisinden (`oracle`) geçer ya da kodlu ve tutarlı bir rapordur.
  - `space`: `ornekler/07`'nin katmanları üstünde rastgele yerleşimler. Çözülen her yerleşim `oracle::space`'in bağımsız Bellman–Ford değerlerine eşittir; çelişen her yerleşimin raporu tutarlıdır ve her önerisi döngüyü kırar.
- **Altın değerler** `spec/ornekler/README.md`'dedir. Değişmeleri şartname değişikliğidir. Testi gevşetme.
