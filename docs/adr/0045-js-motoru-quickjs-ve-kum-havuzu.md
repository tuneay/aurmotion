# 0045. JS motoru QuickJS-ng (rquickjs) ve kum havuzu: her çağrı taze çalışma zamanı, belirlenimci yakıt, kodlu retler

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [0029](0029-kodlu-primitifler-birinci-sinif.md) (kum havuzu şartları), [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §4; [`cekirdek-mimari.md`](../cekirdek-mimari.md) §4 ("Primitive çalışma zamanı"); `crates/atelier-code`

## Bağlam

Kodlu primitiflerin mantığı TypeScript'tir ve gömülü bir JS motorunda çalışır (0029). Motorun sağlaması gerekenler:
- Belirlenimcilik: aynı girdi, aynı arka uçta aynı bit.
- Kum havuzu: dosya, ağ ve saat yok.
- Bellek ve süre sınırı. Bir ihlal motoru düşürmez, kodlu bir ret verir.
- İleride web (WASM) uyumu.
- Boyut ve lisans.

## Değerlendirilen seçenekler

- **Boa 0.22** (saf Rust, MIT/Unlicense): WASM'e kolay gider. Ama bellek sınırı yok, bellek bombası süreci OOM ile düşürür. Süre için yalnızca döngü başına yineleme sınırı var, gerçek bir bütçe değil. 40'tan fazla doğrudan bağımlılık getirir.
- **V8:** Hızlı. Ama onlarca MB'lık hazır ikili indirmesi gerekir, WASM yok. Süre sınırı başka bir iş parçacığından duvar saatiyle kesmek demek; ret sınırı belirlenimci olmaz.
- **QuickJS-ng, rquickjs 0.14.0 ile** (MIT): Bellek sınırı var; aşılınca motor değil kod hata alır. Kesinti kancası, yorumlayıcının sayılabilir noktalarında çağrılır. Context'e eklenecek yerleşikler tek tek seçilir. wasm32 bağlamaları crate'te hazır. Yalnızca 3 yeni crate getirir (rquickjs, rquickjs-core, rquickjs-sys), hepsi MIT; C kaynağı `cc` ile derlenir.

## Karar

**QuickJS-ng 0.16.2, rquickjs =0.14.0 ile**, `default-features = false` ve `disable-assertions`. Kum havuzu `atelier-code`'dadır.

**1. Her çağrı taze bir çalışma zamanı ve context.**
- Modül durumu kareden kareye taşınmaz; karelerin hangi sırayla değerlendirildiği sonucu değiştiremez (test: modül düzeyindeki sayaç).
- Maliyeti ölçüldü (Apple M5 Pro, release): boş modülle bir çağrı 71 µs.

**2. Context'te olanlar ve olmayanlar.**
- Var: temel nesneler, `eval`, JSON, `RegExp`, Map/Set, typed array'ler, Promise. Promise'in nedeni: modül değerlendirmesi bir Promise döner.
- Yok: `Date`, `performance`, `WeakRef`, `FinalizationRegistry`. Bunlar saati ya da çöp toplayıcıyı gözlenebilir kılar. Modül yükleyici ve host bağlamaları (quickjs-libc) da yok.
- Dış dünyaya uzanan adlar zehirlidir: saat (`Date`, `performance`, zamanlayıcılar, `Atomics`, `SharedArrayBuffer`), dosya ve host (`require`, `process`, `Deno`, `std`, `os`…), ağ (`fetch`, `XMLHttpRequest`, `WebSocket`…). Birine dokunmak ihlali **host tarafında** kaydeder. Modül istisnayı `try` ile yutsa da ret gelir.
- `Atomics.wait` duvar saatiyle bekleyebildiği için `Atomics` da saat sayılır.

**3. Rastgelelik yalnızca tohumdan.**
- `Math.random` dondurulmuş bir host fonksiyonudur: SplitMix64, tohumun BLAKE3 `derive_key`'inden başlar. Bağlam dizgesi: `atelier 2026-10-24 code primitive random v1`.
- Dizi her çağrıda baştan başlar, yani yalnızca tohuma bağlıdır. Kareye bağlı gürültü isteyen modül kareyi kendisi karıştırır. Böylece tohumlu şekiller karelerde titremez.
- Sözleşmede tohum yoksa `Math.random` bir ihlaldir (`random`).

**4. Sınırlar** (`LIMITS`):

| Sınır | Değer | Ölçüm |
|---|---|---|
| Yakıt | 1 000 kesinti yoklaması | QuickJS her 10 000 geri sıçrama ya da çağrıda bir yoklar; bütçe yaklaşık 10⁷ adım. Sıkı döngüde 36–43 ms. burst@1 bütçenin 1 yoklamasını kullanır |
| Bellek | 16 MiB | burst@1, 12 ışında yaklaşık 125 KB, 64 ışında 209 KB kullanır |
| Yığın | 256 KiB | Derin özyineleme `stack_limit` verir |
| Duvar saati emniyeti | 2 000 ms | Yalnızca canlılık için; aşağıda |

- **Yakıt belirlenimcidir:** duvar saati değil, yoklama sayısıdır. Aynı modül ve girdi, aynı noktada sınıra takılır.
- **Emniyet neden var:** İki yoklama arasındaki yerel iş yakıta görünmez. Örnek: büyük bir dizide yerleşik bir fonksiyon, ya da bellek sınırına yakın çöp toplama. Ölçüldü: hatayı yakalayıp yeniden deneyen bir bellek döngüsünde tek bir yoklama 767 ms sürdü; 1 000 yoklama 12 dakikadan uzun sürerdi.
- Emniyet her yoklamada denetlenir ve yakıtın maliyetinin yaklaşık 50 katıdır. Yorumlanan kod her zaman önce yakıta takılır.
- Emniyet bir modülü reddedebilir ama hiçbir sonucu değiştirmez. Belirlenimci olmayan tek şey, yakıta görünmeyen işin hangi makinede reddedildiğidir.

**5. Her ihlal kodlu bir rettir** (`CodeCode`):
- Pinleme ve modül: `module_hash`, `syntax`, `import`, `entry`.
- Kum havuzu: `clock`, `file`, `network`, `random`, `async`.
- Sınırlar: `time_limit`, `memory_limit`, `stack_limit`.
- Çıktı: `exception`, `bad_output`, `undeclared_property`, `output_range`, `unsupported_channel`.
- WGSL: `shader`.

Değerlendiricide bunlar `code_rejected` olur; mesaj, `atelier-code`'un kodunu taşır.
- `import` her içe aktarmayı kapsar; modül sistemi kapalıdır.
- Dinamik `import()` ya da bırakılan bir Promise işi `async` verir.
- Halat (rope) birleştirmesi yüzünden ikiye katlanan bir dize, bellek sınırından önce motorun 2³⁰ uzunluk sınırına takılır. Bu da `memory_limit` sayılır.

**6. NDEBUG (`disable-assertions`).** QuickJS-ng 0.16.2'de bir sızıntı bulundu:
- `js_json_to_str`, dizi elemanını okuduktan sonra indeks dizesini ayıramazsa (OOM) elemanı serbest bırakmadan çıkıyor.
- Çalışma zamanı kapanırken sızıntı assert'i süreci SIGABRT ile düşürüyor. Modül kodu belleği sınıra getirip `JSON.stringify` çağırarak motoru çökertebiliyordu (848 656 baytlık sınırda ölçüldü).
- NDEBUG'la assert sessizleşir: olay başına küçük bir nesne sızar (en çok bellek sınırı kadar) ve motor kodlu ret verir.
- `running_out_of_memory_anywhere_does_not_crash_the_engine` 150–400 KB aralığını 16 bayt adımla tarar. NDEBUG olmadan bu test SIGABRT ile düşüyordu; NDEBUG ile 4,25 s'de geçer.
- Hatanın upstream'e (quickjs-ng) bildirilmesi dış bir işlemdir ve kullanıcının kararıdır.

**7. QuickJS'in C kodu geliştirme profilinde de `opt-level = 3`.** Optimizasyonsuz C'de bir yakıt bütçesi 43 ms yerine 209 ms sürüyordu; testler gönderilen motoru ölçmüyordu. Bayt kodu ve sonuçlar optimizasyon düzeyine bağlı değildir.

**8. Render kaydı motoru adlandırır:** `code: "QuickJS-ng 0.16.2 (rquickjs 0.14.0)"`. Kodlu bir katmanın değerleri ona bağlıdır.

## Sonuçlar

- **Kazanç:**
  - Kaçış testleri (dosya, ağ, saat, rastgelelik, sonsuz döngü, bellek, yığın) kodlu retle düşüyor; motor çökmüyor.
  - Sınırlar belirlenimci. Bir kare yalnızca girdisine bağlı.
  - Yeni bağımlılık yalnızca üç küçük crate; C derleyicisi zaten var.
- **Bedel:**
  - **Aşkın fonksiyonlar platform libm'inden gelir:** `Math.sin`, `Math.exp`, `**`. Bu, çözücünün yayıyla (`f64::exp`, `cos`) aynı düzeydir: aynı arka uçta aynı bit, platformlar arası değil.
  - Duvar saati emniyeti, yakıta görünmeyen yerel işi makineden makineye farklı noktada reddedebilir.
  - NDEBUG'la QuickJS'in iç assert'leri sessiz. Bulunan sızıntı her olayda küçük bir bellek kaybıdır.
  - Her çağrıda taze çalışma zamanı: katman başına kare başına yaklaşık 71 µs taban maliyet.
- **Yeniden açma koşulu:**
  - Platformlar arası sahne eşitliği gerekirse: `Math` fonksiyonları saf Rust `libm` ile değiştirilir (kilit dosyasında zaten var); `**` operatörü ayrı bir iştir.
  - Web (A9): `std::time::Instant` wasm32-unknown-unknown'da yok; emniyet tarayıcının saatine bağlanır.
  - QuickJS-ng sızıntıyı düzeltirse: NDEBUG kaldırılır, tarama testi kalır.
  - Bir film, 1 000 yoklamalık bütçeyi gerçekten aşan bir mantık isterse (P9 morfları): bütçe ölçümle büyür.
