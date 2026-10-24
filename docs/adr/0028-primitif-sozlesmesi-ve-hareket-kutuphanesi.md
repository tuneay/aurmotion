# 0028. Primitif sözleşmesi ve hareket kütüphanesi: veri dosyaları `atelier-motion`'da, linter `atelier-perception`'da

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`spec/02-belge-modeli.md`](../../spec/02-belge-modeli.md) §5, §7, §10, §11; [`spec/03-kisit-dili.md`](../../spec/03-kisit-dili.md) §2 (R10, R11), §4, §7.5; `docs/mimari.md` §3.2–§3.3; `docs/cekirdek-mimari.md` §4, §8.1; `crates/atelier-motion/CLAUDE.md`

## Bağlam

Şartname bir primitiften altı şey bekler ama biçimini A1.4'e bırakır (`spec/02` §10): parametre şeması, hareket yuvaları, canlandırılabilir özellikler, okuma pencereleri, örtük zaman kısıtları (R11) ve belirlenimcilik. A1.3'te çözücü bu bilgiyi kendi içindeki taslak bir tablodan okuyordu (`atelier-solver/src/contract.rs`). Motorun hareket kütüphanesi `atelier.motion@1` de yayımlanmamıştı (`spec/02` §7).

Kısıtlar:
- Belge kendi kendine yeterlidir: token değerleri belgeye kopyalanır, primitife değişmez sürümle bağlanılır (`spec/02` §0).
- `atelier-doc`, primitif denetimini bir kanca olarak alır (`PrimitiveContracts`); uygulamayı kendisi taşımaz.
- Çözücü ve linter aynı sözleşmeyi okumalı; iki kopya olmamalı.
- Primitifler çoğunlukla **veridir** (`cekirdek-mimari.md` §4, "Primitive çalışma zamanı").

## Değerlendirilen seçenekler

**Yer:**
- **Kökte `primitives/`, tipler ve denetim `atelier-doc`'ta:** Görünür. Ama `atelier-doc`'a hesap girer ve kabul hattının dışarıdan bağlanan kancası anlamını yitirir.
- **Yeni crate `atelier-motion`, veri dosyaları onun içinde:** "Primitive çalışma zamanı" modülünün başı. Çözücü ve linter ona bağlanır, `atelier-doc` değişmez. Kullanıcı bunu seçti (2026-10-24).

**Biçim:**
- **Rust tabloları:** Derleyici denetler. Ama primitif veri değil kod olur; tasarımcı ve yapay zekâ ajanı okuyamaz.
- **JSON veri dosyaları, `atelier-doc`'un katı JSON okuyucusuyla:** Yeni bağımlılık yok. Belgeyle aynı kurallar: yinelenen anahtar yok, NFC, tam sayı. Değer biçimi belgenin kendini tanımlayan değerleriyle (`spec/02` §4) aynı ailedendir.

**Linter'ın yeri:**
- **Kütüphanenin yanında:** Linter iki yere bölünür; A3.2'de taşınması gerekir.
- **`atelier-perception`:** Linter'ın evi (`cekirdek-mimari.md` §4). Kullanıcı bunu seçti.

## Karar

**1. `crates/atelier-motion`.**
- `library/atelier.motion@1.json`: hareket kütüphanesi. Her token belgedeki yazımının aynısıdır, `source` dahil; belgeye olduğu gibi kopyalanır.
- `primitives/<ad>@<sürüm>.json`: her primitifin sözleşmesi. Dosyalar derlemeye gömülür (`include_str!`); yayımlanmış bir sürüm değişmez.
- `Contracts`, `PrimitiveContracts`'ın uygulamasıdır. `atelier-solver` okuma pencerelerini ve R11'i, `atelier-perception` kütüphaneyi buradan okur.

**2. Hareket kütüphanesi `atelier.motion@1`.** `docs/mimari.md` §3.2'nin ve `spec/02` §7'nin tablolarıyla birebir; bir test iki belgeyi okuyup karşılaştırır.
- **`ease.layout` süre aralığı: 586–700 ms.** 0007'de bu eğri iki yerleşim değişiminde ölçüldü (`motion-measurements.json`, `jq`):
  - M05, iki satırlı başlığın dikey ortalanması: uyum süresi 629 ms, görünür hareket 633 ms. Token'ın eğrisi bu uyumdur.
  - M09, giriş kutusunun büyümesi: uyum süresi 586 ms, görünür hareket 700 ms.
  
  Alt sınır en kısa ölçülen süre, üst sınır en uzun görünür süredir. Kanıt düzeyi: ölçüm, n = 2. Yeni ölçüm aralığı değiştirirse yeni kütüphane sürümüdür.
- **Apple'ın sistem eğrileri:** `ease.system_enter` (0, 0, 0.58, 1), `ease.system_exit` (0.42, 0, 1, 1), `ease.system_standard` (0.42, 0, 0.58, 1). Adlar belgenin rolleriyle (`enter`, `exit`, `standard`) aynıdır; Apple'ın adları (easeOut, easeIn, easeInEaseOut) girişi "out" dediği için karıştırır. Apple süre vermiyor; aralık 100–500 ms, araştırmanın arayüz hareketi bandı (NN/g, Atlassian; araştırma raporu §5, "Süre ve easing"). Kontrol noktaları araştırma raporu §7.5.

**3. Sözleşme biçimi.** Bir primitif dosyası şu alanları taşır. Hepsi zorunludur. Yalnızca aralık sınırları, `uses`, `repeat` ve `content_change` yazılmayabilir; bir sınırın yokluğu değer türünün kendi aralığı, `uses`'un yokluğu "her katman" demektir.

| Alan | `spec/02` §10 | Anlamı |
|---|---|---|
| `id`, `stage` | | `text@1`; `defined` (değerlendirme anlamı yazılı) ya da `draft` (yalnızca sözleşme; anlamı A3.3'te) |
| `about`, `when`, `not_when`, `techniques` | | Ne olduğu, ne zaman kullanılır ve kullanılmaz, `references/techniques.md` kodları (`mimari.md` §3.3) |
| `text_roles` | 4 | İzinli `text_role` değerleri. Metinsiz primitif yalnızca `none` alır; okunacak metni olan primitif `none` alamaz |
| `props` | 1 | Parametre şeması: ad → tür ve aralık |
| `animatable` | 3 | Elle anahtar kareye açık parametreler |
| `ambient` | 2 | Yuvasız, sürekli canlanan özellikler (ör. gradyan akışı) |
| `slots` | 2 | Hareket yuvaları: izinli roller, ne yaptığı, parametre şeması, canlandırdığı özellikler, tekrar ve içerik değişimi |
| `reading` | 4 | Okuma penceresi: `none`, `span` ya da `each` |
| `rules` | 5 | R11: katmanın kendi çapaları arasında fark kısıtları ve gevşetmeleri |
| `randomness` | 6 | `none` ya da tohum parametresinin adı |
| `behavior` | | Primitifi ne değerlendirir: `data` (motorun kendisi) ya da `code` (aşağıda) |

- **Parametre türü** belgedeki değerle aynı adı taşır: `{"px": {"min": 1}}`, `{"token": {"kinds": ["color"]}}`, `{"node": {"uses": ["mark@1"]}}`, `{"list": {"items": …, "min_len": 1, "same_len_as": "words"}}`.
- **Enum değerleri kendi ek parametrelerini taşıyabilir.** `text@1`'in girişinde `style` = `bridge_from` ise `source` zorunludur; `reveal` ise yasaktır. Taslak sözleşmelerdeki "bütün parametreler zorunlu" kuralı böylece korunur.
- **Canlandırılan özellik bir türle gelir:** `translate`, `depth`, `scale`, `rotate`, `opacity`, `blur`, `color`, `mask`, `content`. Azaltılmış hareket kuralı bunun üstüne kurulur (aşağıda).
- **Okuma penceresi:**
  - `span`: metin parametresi, başlangıç ve bitiş çapası listeleri. Listede, katmanda var olan ilk çapa geçerlidir (`["enter.end", "start"]`). R10 kenarıdır.
  - `each`: liste parametresi ve süre parametresi. Her öğenin penceresi sabit süredir; çözücü değil sözleşme denetler (`reading_window`).
- **R11 kuralı:** `from`, `to` (katmanın kendi çapaları), `op` (`at_least` ya da `equal`), sınır (`{"param": "every", "times_len": "words"}`) ve gevşetme (`param` ya da `none`). Kural adı kaynak etiketidir: `primitive:<düğüm>:<kural>`. Bir kural ancak iki çapası da katmanda varsa uygulanır.
- **Tekrarlanan yuva:** `repeat` yuvanın kaç kez yinelendiğini ve çapaların hangisini gösterdiğini söyler (`word_swap@1`: n − 1 takas, çapalar ilkini gösterir).
- **İçerik değişimi:** `content_change: "peak_speed"`, içeriğin yuvanın eğrisinin en hızlı karesinde değiştiğini söyler (T71). `word_swap@1`'in "kesme, takas çıkışının en hızlı karesindedir" kuralı buradadır; uygulaması değerlendiricinin işidir, çözücünün değil.

**4. Kod destekli primitifler birinci sınıftır** ([ADR 0029](0029-kodlu-primitifler-birinci-sinif.md)). Kullanıcı kararı (2026-10-24): kullanıcının tarif ettiği benzersiz işler için arkada Claude kod yazar, ama kod motorla bütünüyle uyumlu çalışmalıdır. Bu yüzden veri ve kod primitifleri **tek sözleşmeyi** paylaşır: aynı altı yükümlülük, aynı ret kodları, aynı R10 ve R11. Çözücü, linter'lar ve kalite kapıları ikisini ayırt etmez; fark yalnızca `behavior` alanındadır.
- `"behavior": "data"`: motor yuvaları kendisi değerlendirir. Bugünkü altı primitifin hepsi böyle.
- `"behavior": {"code": {"modules": […]}}`: her modül şunları taşır:
  - `kind`: `logic` (kare-saf mantık: parametreler, yuva ilerlemesi, kare ve tohum → özellik değerleri; G/Ç yok, saat yok, rastgelelik yalnızca sözleşmenin tohumundan) ya da `shader` (katmanı özellik değerlerinden çizer).
  - `language`: `logic` için `typescript`, `shader` için `wgsl`.
  - `path`: sözleşme dosyasına göre, primitifin klasörü içinde göreli yol.
  - `hash`: dosyanın baytlarının BLAKE3 hash'i (`spec/05` §2).
  - `entry`: çalışma zamanının çağırdığı giriş noktası.
- En az bir modül, en fazla bir `logic` modülü. Tutarlılık denetimi dili, yolu ve sayıyı denetler.
- **Sürüm:** modül baytları hash'le sabitlenir. Kodu değiştirmek, sözleşmeyi değiştirmek gibi yeni primitif sürümüdür (`ad@N+1`); belge eskisine bağlı kalır.
- **Kapsam dışı:** çalışma zamanı (gömülü JS motoru, kum havuzu, shader yürütme), hash'in dosyayla karşılaştırılması ve yapay zekânın kod yazıp kütüphaneye terfi ettirmesi. Bunlar ayrı bir izde ve A4'te; kod primitifleri kararının kendisi [ADR 0029](0029-kodlu-primitifler-birinci-sinif.md)'dur; bu bölüm onun biçimdeki karşılığıdır.

**5. Ret kodları** (`spec/02` §11):
- `unknown_primitive`: `nodes/<id>/use`.
- `unknown_slot`: sözleşmede olmayan yuva ya da yuvanın izin vermediği rol.
- `prop_schema`: eksik, fazla ya da türü, aralığı yanlış parametre; izinsiz `text_role`; canlandırılamaz bir özellikte ya da yanlış türde anahtar kare.
- `reading_window`: sabit süreli pencere, en uzun öğenin sert okuma süresinden kısa.

**6. Çözücü sözleşmeyi okur.** Taslak tablo kalkar. `solve` doğrulamanın ardından sözleşme denetimini de çalıştırır. R11 kenarının önerisi kuralın gevşetmesidir: sınırın parametresi, kenarı `excess` kadar gevşetecek değere çekilir (`at_most` / `at_least`, yol `nodes/<id>/props/<param>`). Parametre vuruş cinsindeyse tam vuruş seçeneği de verilir. Yeni değer parametrenin aralığında ve, `each` penceresinin süresiyse, sert okuma süresinin üstünde kalmalıdır. Bir prop yolundaki zaman değişikliği, prop'un `time` değerine uygulanır.

**7. Linter `atelier-perception`'da.** Kabul hattı bu kuralları reddetmez; bulgular kural kodu, seviye, yol ve açıklama taşır.
- **HRK-10, hata:** Çerçevelerin varsayılan yayı. Remotion `spring()` ve Core Animation aynı yayı kullanıyor: m = 1, k = 100, c = 10 (araştırma raporu §1 ve §8, `HRK-10`; `cekirdek-mimari.md` §8.1). Apple modelinde T = 2π/√k = 628 ms, b = 1 − c/(2√k) = 500‰. Bu değerlerde bir yay token'ı, adı ve kaynağı ne olursa olsun, hatadır.
- **`library_token`, hata:** `source` = `atelier.motion@N` olan bir token'ın değeri, kütüphanenin N. sürümündekiyle aynı olmalı. Yayımlanmamış sürüm ya da kütüphanede olmayan ad da hatadır.

**8. Azaltılmış hareket sonraya.** Kullanıcı kararı (2026-10-24): sözleşme her yuvanın canlandırdığı özelliği ve türünü şimdi taşır. Kuralın kendisi değerlendiricinin işidir ve yol haritasında ayrı bir adımdır.

## Sonuçlar

- **Kazanç:**
  - Çözücü, kabul hattı ve linter tek bir sözleşmeyi okur.
  - Yeni bir primitif kod değil veri dosyasıdır; ret kodları ve R11 onun için de çalışır. Kod destekli bir primitif de aynı sözleşmeyi yazar; motorun geri kalanı farkı görmez.
  - Belgenin token kopyası ile kütüphane bayt bayt karşılaştırılabilir; biri `spring.smooth` adıyla zıplayan bir yay yazamaz.
- **Bedel:**
  - Sözleşme dosyaları derlemeye gömülüdür; bir dosya bozuksa motor ilk kullanımda durur. Bir test her dosyanın ayrıştığını ve kendi içinde tutarlı olduğunu denetler.
  - `ease.layout`'un aralığı iki ölçüme dayanır.
  - `grain_gradient@1` tohumsuzdur: greni piksel ve kareden türeyen sabit bir fonksiyondur. İki gren katmanı aynı deseni taşır. Tohum parametresi şartname değişikliğidir (`grain_gradient@2`).
- **Yeniden açma koşulu:**
  - Bir primitif fark kısıtıyla anlatılamayan bir zaman ilişkisi isterse (ADR 0018).
  - Yapay zekâ beyni sözleşmeyi TypeScript'te okumak isterse: sözleşme o zaman `packages/types`'a üretilir.
