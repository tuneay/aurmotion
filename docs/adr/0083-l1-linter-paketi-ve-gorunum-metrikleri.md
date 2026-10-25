# 0083. L1 linter paketi ve görünüm metrikleri: her kural kodu, sayısı ve kanıtıyla; ölçemediğini adıyla; görünüm P6'nın biriminde

- **Durum:** Kabul edildi (2026-10-25; kurucu devri: oturum kararı)
- **Tarih:** 2026-10-25
- **Kaynak:** [`docs/mimari.md`](../mimari.md) §3.5; [`docs/arastirma/01-motion-design-ve-ai-slop.md`](../arastirma/01-motion-design-ve-ai-slop.md) §8 (kural kodları); [FELSEFE](../../FELSEFE.md) (sıfır tolerans listesi, kalite merdiveni); [ADR 0041](0041-video-renk-hatti.md) §5; [ADR 0048](0048-gorunum-olcumu-yontemi.md), [ADR 0049](0049-gorunum-tokenlari.md); [ADR 0081](0081-hareket-telemetrisi-ve-analizor.md); `references/_tools/measure_look.py`

## Bağlam

L1 "doğru" demektir: marka, metin ve yerleşim kusursuz, veri doğru, lisanslar doğru, erişilebilir (FELSEFE, kalite merdiveni). `mimari.md` §3.5 L1 kurallarını sayar: okuma süresi (`TYP-01`), kontrast (`TYP-07`), güvenli alan (`GRS-12`), flaş (`GRS-14`), font yüklemesi (`TYP-08`), font lisansı (`TYP-10`), kare hızı (`HRK-22`), veri doğruluğu (`GRS-16`); yanında metin taşması ve en küçük punto, aynı karede başlayan bağımsız giriş, varsayılan yay (`HRK-10`), boş gerekçe (`HRK-20`) ve analitik hareket eğrileri. A3.2'nin promptu buna görünüm metriklerini (kırpılmış vurgu, düz ve plastik ışık, derinlik ayrımı, P6'ya karşı) ve 8 bit H.264'te kayan marka rengini ekler.

Kısıtlar: her eşik bir kural koduna ve kanıt düzeyine ya da ölçülmüş bir emsale bağlanır; kural reddetmez; kapı eşiklerine (ADR 0055, 0057) dokunulmaz; render'ın bitleri değişmez.

## Değerlendirilen seçenekler

**Kuralların yeri:**
- **Hepsi telemetride:** Belge kuralları da süreç ister; beynin WASM'daki `lint` dönüşü fakirleşir.
- **Üç yerde, girdisine göre:** belgenin kendisi yetiyorsa belge linter'ı (WASM'da da koşar); hareket ya da sınır gerekiyorsa telemetri kuralı; piksel gerekiyorsa görünüm metriği. Belgenin söylemediğini isteyen iki kural kendi çağrısıdır: teslim biçimi (H.264) ve varlık tablosunun lisans kayıtları. **Seçildi.**

**Görünüm metriklerinin girdisi:**
- **Analitik (palet, token):** Shader'ın ve ışığın pikseli koddur; analitik okuma P6'nın ölçtüğüyle aynı şeyi ölçmez.
- **P6'nın yöntemi, bir resim üstünde:** genel bakış, rampalar, yamalar, kenarlar; aynı birimler (BT.1886, sınırlı aralık luma kodu). **Seçildi.**

## Karar

**1. Belge kuralları** (`atelier_perception::lint::lint`, beynin WASM'ında da):

| Kod | Ölçülen | Eşik | Seviye | Kanıt |
|---|---|---|---|---|
| `HRK-10` | Yay token'ı T ve b | 628 ms, 500‰ (m 1, k 100, c 10) | hata | standart (resmi değerlerden türetilmiş, test) |
| `library_token` | Kütüphaneyi iddia eden token | kütüphanedekiyle aynı | hata | ev kuralı (`spec/02` §7) |
| `HRK-22` | Kare hızı | < 30 | hata | standart (HIG) |
| `HRK-20` | Hareketin ve geçişin `cause`'u | harf ya da rakam yok (boşu şema reddeder) | hata | ev kuralı |
| `TYP-06` | Okunan metnin em'i / kadraj yüksekliği | < %4 uyarı, < %2,5 hata | uyarı / hata | öneri |
| `GRS-16` | Metindeki saat ve tarih | var olamayan saat (12 saatlikte 1–12, 24'lükte 0–23, dakika 0–59) ve gün (ay ve artık yıl) | hata | öneri (0004'ün "23:10 AM"i) |
| `SRK-01` | Bir dizide ilk olmayan her sahnenin geçişi | bağsız (`none` ya da yazılmamış) uyarı; filmde bağsızların payı > %30 hata | uyarı / hata | öneri (şema `none`'a izin verir, linter yakalar: `spec/02` §3; A4.2'nin bulgu 9'u) |

**2. Belgenin söylemediğini isteyenler:**
- `lint::h264` (teslim biçimi H.264 olan film için): her renk token'ının ve paletin renginin 8 bit H.264 rengi analitik (render'ın 16 bitlik kodu, 4:2:0 sınırlı aralık, etiketlerin anlamı; ADR 0041 §5: kodlayıcı düz alana bir şey eklemez, dither düz alana dokunmaz). ΔE2000 > 0,5 uyarı (`h264_brand_color`, öneri). **Ölçüldü:** ADR 0041'in dört token'ı birebir (0,85 · 0,76 · 0,07 · 0,03; test). Belge lint'ine konmadı: örneklerin kâğıdı ve mürekkebi 0,85 ve 0,76 kayar, ama ProRes'te kaymaz; teslim biçimi belgede değil.
- `lint::licenses` (`TYP-10`, standart): sağlanmış her font varlığı varlık tablosunda bir lisans kaydı ister; Apple'ın aileleri (SF Pro, SF Compact, New York) kayıtla da hatadır. İstenmiş ama sağlanmamış font lisanslanacak bir dosya değildir: render kapısı zaten kapalıdır (`spec/02` §8). Ailenin adı fontun `name` tablosundan (`sample::family`).

**3. Telemetri kuralları** (`atelier_perception::rules::check`, ADR 0081'in telemetrisi üstünde; eleştiri olarak):

| Kod | Ölçülen | Eşik | Seviye | Kanıt |
|---|---|---|---|---|
| `TYP-01` | Okunan metnin tutuşu: okuma penceresinde tam girmiş ve ≥ %90 opak kareler | < max(5/6 sn, karakter ÷ 17) uyarı; < karakter ÷ 20 hata | uyarı / hata | öneri (Netflix) |
| `TYP-07` | Tutuşta en kötü kontrast, altındaki düz dolgulara karşı, doğrusal ışıkta kompozit | WCAG < 4,5 : 1 (büyük metin, ≥ 24 px @1080p, < 3 : 1) hata; APCA \|Lc\| < 60 gövde, < 45 başlık uyarı | hata / uyarı | standart; APCA taslak (öneri) |
| `GRS-12` | Sınır kutusunun güvenli alanı aşması | okunan metin tutuşta başlık güvenli alanı dışında (kenar başına %5) hata; başka çizilen eleman dururken eylem güvenli alanı dışında (%3,5) uyarı | hata / uyarı | standart (SMPTE ST 2046-1, EBU R95) |
| `GRS-14` | Karenin düz kısmının (zemin ve tam tuval dolgular) ışığı, WCAG'ın geçişleri (ΔY ≥ 0,1, koyu < 0,8; kırmızı) | herhangi 1 sn'de > 3 flaş | hata | standart (WCAG 2.3.1, motorun piksel kapısının tanımı) |
| `TYP-08` | Metin kendi fontunda dizilebiliyor mu | eksik glif, aralık dışı ağırlık | hata | standart |
| `HRK-01` | ±1 karede uzamsal hareketi başlayan bağımsız eleman (yer değiştirme > köşegenin %2'si ya da ölçek > %5; bir grup bir sayılır) | > 3 | hata (aşağıda, §6) | öneri |
| `HRK-04` | Bir ebeveynin ≥ 4 çocuğunun başlangıç ofsetlerinin değişkenlik katsayısı | < %5 | uyarı | ev kuralı |
| `HRK-06` | Uzamsal hareketin eğrisi (yeniden oynatmayla) | `linear` | uyarı (aşağıda, §6) | standart |
| `HRK-14` | Devirde (anahtar kare, araya giren hareket) ya da duruşta bir karelik hız değişimi; kesme hariç | > tepe hızın %50'si | uyarı | öneri |
| `HRK-16` | Ekran hızı, obtüratör kapalı | > 10 px/kare @1080p | uyarı; öneri obtüratör (ADR 0070) ya da yavaşlatma | öneri |
| `collision` | İki okunan metnin sınırları, ikisi de görünürken | kesişim > 0 | uyarı | ev kuralı (`mimari.md` §3.5) |
| `unmeasured` | Telemetrinin ölçemediği | adı, kodu, yolu | bilgi | — |

- **Durağanken başlayan hareket sıçrama değildir** (`HRK-14`): ease-out girişin momentumla gelmesidir; kural devirde ve durmada bakar.
- **Kontrast yalnızca altı biliniyorsa ölçülür:** altındaki katman düz dolgu değilse (şekil, metin, shader) eleştiri `unmeasured`'dır ve o katmanı adlandırır; pikseli render bilir.
- **Flaş yalnızca karenin düz kısmı flaş alanından büyükse sayılır** (`341 · 256 / (1024 · 768)`); shader'lı ya da geometrisi okunamamış katmanlı kareler sayıyla adlandırılır ve motorun piksel kapısına (`gate::flash`) kalır.

**4. Görünüm metrikleri** (`atelier_perception::look`, bir resim üstünde; P6'nın `measure_look.py`'sinin taşıması; P6 kare başına en çok 12 yama seçer, bu resmin bütün yamalarını okur):

| Metrik | Ölçülen | Emsal | Eleştiri |
|---|---|---|---|
| Kırpılmış vurgu | Genel bakışta (yükseklik 270, alan ölçekleme, 5 × 5 kutu) 0,35'ten 0,85'e yumuşak ışık rampaları; kırpmaya (`R'G'B'` ≥ 0,998) ulaşan ve omuz oranı ≥ 0,9 olanlar | 0001 ve 0006: 0; 0007'nin canlı penceresi 22 (karşı örnek) | `clipped_highlight` uyarı |
| Plastik ışık | İkinci derece yüzeyle açıklanan 64 × 64 yamalar; yüzeyi ≥ 2 kod aralıklı (gradyan) ve artık σ < 0,15 kod (temiz) olanların kadraj payı | — | `GRS-03` uyarı (> %30) |
| Gren | Gradyan gren yamalarının artık σ'sı, sınırlı aralık 8 bit luma kodu | kaynak 0,70–3,8, teslim 0,49–1,17 (ADR 0049) | `grain_sigma` bilgi |
| Derinlik ayrımı | Her 8. satır ve sütunda temiz basamak kenarlarının %10–90 genişliği; ≥ 4 px bulanık | 0001 %13,4, 0007 %9,8, 0006 %13,6 | `depth_separation` bilgi |

Testler sentetik resimlerle: doğrusal ışık rampası kırpmaya gider (sayılır), filmik yuvarlanan rampa gitmez; bilinen σ = 1,0'lık gren 1,0 ± 0,02 okunur, aynı gradyan grensiz plastiktir; keskin kenar bulanık değildir, σ = 4,7 px'lik Gauss kenarı 12,05 px (2,563 σ) ve şekil oranı 1,90 okunur.

**5. `grain_gradient@2`'nin birimi ölçüldü.** Shader `grain`'i tam aralıklı sRGB kodunda luma çekilişinin σ'sı olarak uygular (`grain / 255`); renk greni (0,46) lumaya da sızar. P6'nın biriminde ölçülen σ = `grain · 219/255 · √(1 + 0,46² · ΣK²)` = 0,909 `grain`: **0,77 → 0,698, 1,5 → 1,361** (beklenen 0,700 ve 1,363) **[ölçüm, GPU testi, `target/tmp/look-grain.txt`]**.
- **Karar:** `grain_gradient@2`'nin `grain`'i kendi biriminde kalır (yayımlanmış sözleşme değişmez, ADR 0028); görünüm metrikleri P6'nın biriminde konuşur; iki birim arasındaki 0,909 çarpanı motorun GPU testiyle sabittir.
- ADR 0049'un sayıları (kaynak 0,70–3,8, teslim 0,77) P6'nın birimindedir. Motor testlerinin "ADR 0049'un 0,77 hedefi" diye kullandığı `grain` 770, P6'nın biriminde kaynak aralığının tam alt sınırıdır ve kodlayıcıdan sonra daha da düşer; kaynak aralığının içine `grain` ≥ 0,77 / 0,909 ≈ 0,85 ile girilir.
- Birim ancak P7'nin T04 kör testi aralık dışında bir değer seçerse yeniden açılır (ADR 0049'un yeniden açma koşulu); o zaman yeni sözleşme sürümüdür (`grain_gradient@3`).

**6. Belgeler arası iki çelişki, kararla** (kurucu devri, 2026-10-25):
- **`HRK-01`: > 3 hata.** Araştırma tablosu > 3 uyarı, > 5 hata der; FELSEFE'nin sıfır tolerans listesi ("aynı karede üçten fazla bağımsız giriş"), `mimari.md` §3.5 ve A3.2'nin promptu > 3 hata. Anayasa sayıyı ve seviyeyi birlikte söylüyor; tablonun önüne geçer. Tek sabit (`MAX_STARTS`) ve seviye.
- **`HRK-06`: `linear` uyarı.** Araştırma tablosu `linear`'ı hata sayar (istisnalarla: opaklık döngüsü, sürekli dönüş, ilerleme çubuğu, kesme boyunca kamera kayması); `cozumler.md` Y1.2 ve promptu "lineer istisna değilse uyarı" der. İstisnalar telemetriden okunamaz; hata, haklı bir işi kullanıcıdan saklardı. İstisnayı hareketin `cause`'u söyler, eleştirmen okur.
- Araştırma tablosunun iki satırına bu ADR'ye bağlanan bir not düşüldü; tablonun kaynakları ve kanıtı değişmedi.

## Sonuçlar

- **Kazanç:**
  - `mimari.md` §3.5'in L1 kuralları çalışıyor, her biri geçen ve düşen birer belgeyle testli (belge kuralları `tests/lint`, telemetri kuralları `tests/telemetry/rules`, görünüm `tests/look` ve GPU'lu motor testi).
  - Beynin WASM'daki `lint`'i beş kuralla büyüdü (A4.2'nin bulgu 9'u, bağsız geçiş, dahil); örnek belgeler temiz kalıyor (beynin "temiz lint" testi değişmedi).
  - Görünüm P6'nın biriminde konuşuyor; `grain_gradient@2`'nin `grain`'i ile P6'nın σ'sı arasındaki çarpan ölçüldü.
- **Bedel:**
  - Kontrastın ve flaşın bir kısmı pikselle ölçülür: düz olmayan zemin üstündeki metin, küçük alanlı flaş. Bunlar adlandırılır, motorun piksel kapıları ölçer.
  - `GRS-16` bugün yalnızca metnin kendi içinde var olamayan saat ve tarihi yakalar; "kaynağıyla tutarlılık" bir veri varlığı ister (ADR 0052'nin veri girdili kodlu primitifi).
  - Görünüm metriklerini bir kapıya bağlamak yapılmadı (kapı eşikleri ADR 0055, 0057'nin).
- **Bilinçli yapılmayanlar:** `HRK-15` (kamera yok), `HRK-02`, `HRK-03`, `HRK-05`, `HRK-11`, `HRK-21` (L1 değil; slop dedektörünün ve eleştirmenin), palet dışı renk ve titreme (render kapıları var), ses (A5).
- **Yeniden açma koşulu:**
  - İnsan paneli `HRK-01` ya da `HRK-06`'nın seviyesini başka bulursa sabit, test ve tablo notu aynı commit'te değişir.
  - İnsan paneli bir öneri eşiğini (TYP-01, TYP-06, HRK-14, HRK-16, APCA) kalibre ederse.
  - `grain_gradient@3` P6'nın birimiyle gelirse 5. madde yeniden yazılır.
  - Kamera ya da veri primitifi gelirse `HRK-15` ve `GRS-16`'nın geometri kısmı açılır.
