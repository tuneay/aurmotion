# 0071. Shader düğümü: kodlu primitifin WGSL modülü render grafiğinde çalışır; ABI piksel, tuval, zaman, kare tohumu ve 32 değer yuvası; motor kendi girişini ekler, birlikte doğrular; ilk primitif `grain_gradient@2`, gren doğrusal ışıkta ve ışığa bağlı

- **Durum:** Kabul edildi (2026-10-25, kullanıcı onayı). Film geneli gren şema 2'de: `film.grain` ([0087](0087-sema-2-icerik-ve-goc.md)); çıktı dönüşümünden önceki aşama A3.3/A3.5'te
- **Tarih:** 2026-10-25
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §1, §2 ("Shader"), §8 ("Film greni"); [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §4, [0029](0029-kodlu-primitifler-birinci-sinif.md), [0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md), [0047](0047-wgsl-modulleri-naga-ile-dogrulanir.md), [0049](0049-gorunum-tokenlari.md); `crates/atelier-code/src/shader.rs`, `crates/atelier-eval/src/code.rs`, `crates/atelier-render/src/{graph,compositor}.rs`, `crates/atelier-motion/primitives/grain_gradient@2{.json,/draw.wgsl}`, `crates/atelier-engine/tests/frames/shader.rs`

## Bağlam

ADR 0047 WGSL'i naga ile doğruladı ve yürütmeyi A3.1'in shader düğümüne bıraktı. Yalnızca shader'dan oluşan bir primitif P5'te `entry` koduyla reddediliyordu. render-mimarisi §8 film grenini şöyle tanımlıyor: doğrusal ışıkta, parlaklığa bağlı yoğunlukta, kareden kareye değişen ama tohumlu. Varsayılanı kapalı, belgeden açılır. ADR 0049 greni ölçtü:
- Teslimde σ 0,77 kod.
- Kodlu uzayda sabit, yani doğrusalda `σ_L ∝ L^0,58`.
- Renk greni luma'nın ≥ 0,46'sı.
- Her kare yeni.
- O kayda göre `grain_gradient`'in `grain` birimi yeni sözleşme sürümüyle gelecekti.

Şemada film geneli bir gren alanı yok ve `atelier-doc` bu adımda değişmez. Gren belgeye bir katmanla girer: `grain_gradient`'in kendisi.

## Değerlendirilen seçenekler

**Modülün biçimi:**
- **Modül kendi giriş noktasını ve bağlamalarını yazar:** Girdiyi ve kompoziti modül belirler. Belirlenimcilik ve ABI sözleşmeye değil, her modülün özenine kalır.
- **Motorun önsözü modülden önce eklenir:** Modül tek başına doğrulanamaz (ADR 0047'nin `validate_wgsl`'ı bozulur); önsözdeki adları kullanır.
- **Modül yalnızca fonksiyondur, motor girişini sona ekler** (seçildi): Modül tek başına geçerli WGSL'dir. Motorun girişi onun `entry` fonksiyonunu çağırır; ikisi birlikte doğrulanınca imza uyuşmazlığı adıyla düşer.

**Değerlerin geçişi:**
- **Mantık modülü değer üretir:** Shader'ın yanında mantık yoksa girdisi olmaz.
- **Sözleşmede yuva listesi:** Sözleşme biçimi değişir.
- **Ad sırasıyla sabit kurallı paketleme** (seçildi): Sözleşme değişmez, kural tek yerde ve testli.

**Gren:**
- **Film geneli, çıktı dönüşümünden önce bir gren aşaması:** Belgeden açılacak alan yok (şema).
- **`grain_gradient`'in shader'ında** (seçildi): ADR 0049'un gren yamaları gradyanlı zeminlerdeydi; beyaz düz alanda σ 0. Gren belgeye `grain_gradient@2` katmanıyla ve `grain` değeriyle girer.

## Karar

**1. ABI** (`atelier_code::shader`; kayıtta `atelier shader abi 1: …`):
- Modül yalnızca fonksiyonlardır. Giriş fonksiyonunun imzası:

  ```wgsl
  fn entry(p: vec2<f32>, size: vec2<f32>, t: f32, seed: u32, v: array<vec4<f32>, 32>) -> vec4<f32>
  ```

  | Girdi | Anlamı |
  |---|---|
  | `p` | Pikselin merkezi, tuval px'i |
  | `size` | Tuval |
  | `t` | Katmanın başından saniye |
  | `seed` | Sözleşmenin tohumu ile kare numarasının karışımı (`frame_seed`, SplitMix64'ün sonlandırıcısı). Başka rastgelelik ve saat yok |
  | `v` | Katmanın parametreleri, adlarının sırasıyla paketlenmiş |
  | Dönüş | Katmanın ışığı, doğrusal ve premultiplied RGBA |

- **Paketleme** (`v`'nin 32 yuvası):
  - Sayı bir yuva (`x`): px px olarak, milli binde bir, mdeg derece, int ve bool kendisi.
  - Renk bir yuva: doğrusal RGB, alfa 1.
  - Palet 17 yuva: önce renk sayısı, sonra 16 renk; boş yuvaları son renk doldurur.
  - Metin, varlık, düğüm ve liste paketlenmez; kodlu hatadır. 32'yi aşan sözleşme adıyla reddedilir.
- **Motorun girişi** (`program`) modülün sonuna eklenir:
  - Adları `atelier_` ile başlar.
  - Piksel başına bir çağrı yapar.
  - Dönüşü katmanın opaklığıyla çarpar ve karenin üstüne source-over bindirir.
- **Modülün yasakları:** giriş noktası, genel değişken (bağlama dahil) ve `atelier_` ile başlayan ad. Modül ile giriş birlikte naga'dan geçer (boş yetenek, ADR 0047). Geçmeyen ya da imzası uymayan modül `shader` koduyla ve adıyla reddedilir. Bunu yayımlanmış her primitifin `verify`'ı ve birim testleri sınar.

**2. Yürütme:**
- Değerlendirici yalnızca shader'dan oluşan primitifi `Content::Shader` olarak çözer: program, değerler, tohum, saniye. Anahtar kareli değerler o anın değeridir.
- Render grafiği bunu `<katman>/shader` düğümüne çevirir. Değerleri paketler (renkler doğrusal); anahtarı programı, değerleri, tohumu, saniyeyi ve alttaki kompoziti okur.
- Kompozitör her programı bir kez derler (programın BLAKE3'üyle önbellek) ve düğümün sırasında çalıştırır.
- Süper örnekleme ve obtüratör shader düğümüne uygulanmaz. Gren çıktı pikseli boyundadır (ADR 0049); örneklenirse ortalaması silinirdi.
- **Belirlenimcilik:** tohum ve kare belirler. Aynı arka uçta aynı bit; GPU'nun `pow` gibi fonksiyonları arka uç başına sabittir.
- **CPU referansı:** WGSL'in CPU'da ikizi yok; referans shader düğümünü dışarıda bırakır. Shader içeren kareler kenar kapısıyla ölçülmez.

**3. `grain_gradient@2`** (taslak; @1 veri sözleşmesi olarak kalır):
- **Parametreler:** `palette` (token), `grain` (milli: σ, 8 bit kodun binde biri, 0–3 800; ADR 0049'un kaynak aralığı 0,70–3,8), `flow` (milli: köşegen/sn), `seed`.
- **Alan:**
  - Palet tuvalin köşegeni boyunca doğrusal ışıkta dizilir; duraklar arası smoothstep, böylece durak kırışık olarak görünmez.
  - `flow` ile kayar ve uçlarda aynalanır; kayma hiç sıçramaz.
- **Gren** (ADR 0049'un token'ları):
  - σ = `grain` × 0,925 / 255 × (L / 0,214)^0,58 doğrusal ışıkta. Orta gride (sRGB 0,5) `grain` kod; başka ışıkta da kodlu uzayda sabit.
  - Renk greni luma greninin 0,46'sı.
  - Piksel ve kare başına yeni çekim: dört tekdüze toplamı, ~normal.
  - `grain` 0 iken gren yok, kare kareden aynı.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal; `target/tmp/shader-grain.txt`, `crates/atelier-engine/tests/frames/shader.rs`):
  - **Palet:** sol üst köşe ilk renk, sağ alt son renk, yarım kod içinde. Tek renkli palet o rengin kodu, birebir.
  - **Gren σ'sı**, yeşil kanal, `grain` 0,77 kod: `#202020`'de 0,855, `#808080`'de 0,847, `#d0d0d0`'da 0,844. Beklenen 0,77 · √(1 + 0,46²) = 0,848. Ortalama korunuyor (31,988 / 127,996 / 207,997).
  - **Belirlenimcilik:** iki bağımsız render bit bit aynı. Gren her kare değişiyor. Gren kapalı ve akış durağanken kare kareden aynı (cırcır).
  - **Bantlaşma:** 8 bit H.264'te, gren kapalıyken (720 koşu) de açıkken de görünür bant 0.
  - **Reddetme:** bozuk WGSL, başka imza, kendi bağlaması, kendi giriş noktası ve `atelier_` adı adıyla reddediliyor (birim testleri).
- **Kazanç:**
  - Kodlu primitif artık piksel içerik çizebiliyor: gradyan, gürültü, ışık.
  - Gren ölçülmüş token'lara bağlı, belgeden açılıyor.
  - ABI tek dosyada ve testli.
- **Bedel:**
  - 32 yuva ve ad sırası kuralı modül yazarının bilmesi gereken bir sözleşmedir; dosyanın başına yazılır.
  - Shader düğümü CPU referansıyla ölçülmüyor.
  - Gren film geneli değil, `grain_gradient`'in alanında. Metnin üstünde gren isteyen bir film bugün yazılamaz.
- **Yeniden açma koşulu:**
  - Şema 2 film geneli bir görünüm (`look`) taşırsa: gren çıktı dönüşümünden önceki aşamaya taşınır (render-mimarisi §1).
  - Bir primitif 32 yuvadan fazlasını ya da bir doku isterse: ABI 2.
  - Uzantı yeteneği isteyen bir shader (ADR 0047).
  - T04 testi (ADR 0049) `grain`'in kör testle seçilmiş değerini verince: `grain_gradient@2`'nin önerisi ve birimi o değere bağlanır.
