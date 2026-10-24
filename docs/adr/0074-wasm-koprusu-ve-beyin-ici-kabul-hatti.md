# 0074. WASM köprüsü ve beyin içi kabul hattı: `atelier-core` tek kablolama, ham JSON ABI; film betiği QuickJS sürecinde, konumları V8'inki

- **Durum:** Kabul edildi (2026-10-25, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [0051](0051-film-yazim-sdk.md) §2, §8; [0059](0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md) (kablolama ve yeniden açma koşulu); [0058](0058-film-yazim-sdk-bicimi.md) §7 (ev sahibi `Host`); [0045](0045-js-motoru-quickjs-ve-kum-havuzu.md) (QuickJS kum havuzu); [`mimari.md`](../mimari.md) §4; `crates/atelier-core/CLAUDE.md`, `services/api-brain/CLAUDE.md`

## Bağlam

0051 §8 beynin motor çekirdeğini WebAssembly olarak taşımasını istedi: derleme, kabul, linter ve telemetri masaüstüne gidip gelmeden. A4.2'nin promptu kabul hattını `atelier_engine::apply::birth`'ün WASM'daki karşılığı, `atelier-doc-apply` ikilisini yalnızca test köprüsü olarak tarif etti. Üç kısıt vardı:

- `atelier-engine` render, medya ve wgpu taşır; wasm32'ye girmez. Kablolama ise orada.
- wasm-bindgen onaylıydı, ama işe yaraması için sürümü crate'le birebir eşleşen ikinci bir araç (`wasm-bindgen-cli`) ve ürettiği JS yapıştırıcısı gerekir.
- Film betiği 0051 §2'ye göre 0045'in kum havuzunda koşar. QuickJS C'dir; wasm32-unknown-unknown için bir libc ister (wasi-sdk). Bu makinenin araç zincirinde yok; kurulumu onay ister.

## Değerlendirilen seçenekler

**Köprünün yeri:**
- `atelier-engine`'e özellik bayrağı: render bağımlılıklarını ayırmak motorun API crate'ini ikiye böler; büyük ve bu adımın işi değil.
- Beynin klasöründe ayrı bir paket, kancaların kopyasıyla ve eşitlik testiyle: çalışır ama ikinci bir kablolamadır; 0059 §1 "ikinci bir kablolama yoktur" diyor.
- **Yeni crate `atelier-core`:** kablolama oraya taşınır, `atelier-engine::apply` yeniden dışa aktarır; bir kablolama, iki ev sahibi. Seçilen.

**Bağlama:**
- wasm-bindgen ve CLI: iki sürümlü araç, üretilen JS, kod üretimine dayanan bir köprü.
- **Ham C ABI, üç dışa aktarım, JSON metin:** arayüz zaten JSON (öneri, belge, `Value`); bağımlılık yok, araç yok, modül hiçbir şey içe aktarmaz. Seçilen.

**Film betiğinin koştuğu yer:**
- QuickJS'i wasm32'ye derlemek: modül tek parça olurdu, ama wasi-sdk kurulumu (yeni araç, onay) gerekir.
- Node'un V8'i, `import()` ile: kum havuzu yok; modelin yazdığı kod dosya sistemine erişir; 0051 §2'ye aykırı.
- **`atelier-code`'un kum havuzu yerel bir süreç olarak:** aynı motor, aynı sınırlar, aynı kodlu retler. Seçilen.

## Karar

1. **`atelier-core`** (`crates/atelier-core`): `atelier-doc`, `atelier-motion`, `atelier-solver`, `atelier-perception`, `serde`, `blake3` (hepsi ağaçta; yeni bağımlılık yok). Modüller: `accept` (`hooks`, `birth`, `log`: dal günlüğünü baştan oynatır, sonuç sonuncunun), `timeline` (her çapanın tam milisaniyesi), `lint`, `agent` (çıktıyı Rust tipiyle okur ve kapısını koşar; `diff`, `claim`), içerik hash'i (kanonik baytların BLAKE3'ü). Hepsi tek bir JSON giriş noktasından geçer: `call(ad, json) → json`. Hiçbir girdi paniğe yol açmaz (test her fonksiyonu bozuk girdilerle tarar). `atelier_engine::apply::{birth, hooks}` artık `atelier-core`'un yeniden dışa aktarımıdır; masaüstü, senkron sunucusu ve `atelier-doc-apply` aynı kodu çalıştırır.
2. **ABI:** wasm32'de `atelier_alloc`, `atelier_free`, `atelier_call`; sonuç `(işaretçi << 32) | uzunluk`. `unsafe` yalnızca bu modülde, FFI sınırında, `// SAFETY:` yorumlarıyla ve modül düzeyinde `#![expect(unsafe_code, …)]` ile. Modül hiçbir şey içe aktarmaz; beyin bunu yüklerken denetler. Derleme `cargo rustc --release --target wasm32-unknown-unknown -p atelier-core --crate-type cdylib`; yerelde cdylib üretilmez.
3. **Eşitlik ölçüldü:** beş commit'li örnek batch WASM'da `crates/atelier-doc/tests/golden`'ın baytlarını bit bit verir; 04'ün sonucu, yerel ikilinin yazdığı commit'li redle derin eşittir **[ölçüm, test]**. Modül 1,6 MB (release) **[ölçüm]**. 03'ün doğuşu (43 katman) WASM'da 0,6–1,2 ms **[ölçüm, `scripts/latency.ts`]**.
4. **Film betiği QuickJS sürecinde:** `atelier_code::run_json` kum havuzunu mantık API'sinin şekilleri olmadan açar; `atelier-code-run` onu stdin/stdout'a bağlar. Sınırlar mantık modülününkiler (ADR 0045): en büyük örnek (03) SDK'sıyla birlikte bunların içinde, yaklaşık 5 ms'de derlenir **[ölçüm]**; ikinci, ölçülmemiş bir bütçe yazılmadı. Modül, beynin bağlayıcısının ürünüdür: SDK'nın modülleri bağımlılık sırasıyla fonksiyonlara açılır, betiğin tipleri Node'un yerleşik `stripTypeScriptTypes`'ıyla yerinde silinir (satır ve sütun korunur), `@atelier/sdk` içe aktarımı bağlı SDK'nın okunmasına dönüşür, `export default ` ile aynı uzunlukta `const __main = ` yer değiştirir. Dilbilgisi dışı betik (başka bir içe aktarım, ikinci bir dışa aktarım) adıyla reddedilir.
5. **Konumlar V8'inki:** QuickJS-ng V8'in yapılandırılmış çağrı yerlerini verir, iki farkla: sütunları UTF-8 bayt sayar, ve bir çerçevenin konumu çağrıdan önceki son kaynak konumudur (çoğu zaman bir argüman, `f.constraint("c", a.after(b, ms(0)), …)`'da `ms`). SDK'nın QuickJS ev sahibi (`@atelier/sdk/quickjs`, 0058 §7'nin öngördüğü) baytı UTF-16'ya çevirir; çağrılan adı betiğin çerçevesinin içindeki çerçeveden (betiğin çağırdığı SDK yöntemi) alır ve betiğin metninde o adın konumu kapsayan en yakın çağrısını bulur. Sonuç: beş örnekte batch da kaynak haritası da Node ev sahibininkiyle birebir **[ölçüm, test]**. 04'ün çelişki raporu kum havuzunda da aynı satırlara düşer.
6. **Modelin yazdığı kod Node'da koşmaz:** beyin betiği yalnızca kum havuzunda derler; direktif CI'ı model yazarla koşarken derleyici olarak kum havuzunu alır. Kum havuzu saati, ağı, tohumsuz rastgeleliği ve sonsuz döngüyü kodla reddeder (test).
7. **Ajanın kilidi kabul hattında reddedilir** (`spec/04` §4, `locked`). Hareket tasarımcısı direktifi `f.lock` öğretir; ajan aktörüyle doğan bir betik kilit taşıyamaz. Bu bir direktif–motor çelişkisidir; beyin motor gerçeğini görev katmanında söyler, direktifin düzeltmesi direktif CI'ından geçen bir sürüm işidir (ADR 0065 §5).
8. **`atelier-doc-apply` kalır,** test köprüsü olarak: 0059'un iki yarımlı zinciri değişmez; Rust yarısı aynı `birth`'ü çağırır.
9. **Araç zinciri ve CI:** `rust-toolchain.toml` wasm32 hedefini adlandırır (kurucu onayı, 2026-10-24); `scripts/check.sh brain` ve CI işi `brain` modülü ve süreci derler, dışa aktarımları wasm32'de clippy'den geçirir, beynin motorlu testlerini koşar.

## Açık konu: `atelier-eval` beyne nasıl girer (A3.2'ye)

Değerlendirici (`atelier-eval`) kodlu primitifleri QuickJS'te koşar. QuickJS'in C kaynağı bu araç zincirinde wasm32-unknown-unknown'a derlenmez: libc ister. Bu yüzden değerlendirici modülde değildir.

**Beyinde `atelier-eval` olmadan çalışan dönüşler** (A4.2'de, ölçülmüş):

| Dönüş | Çalışıyor mu | Neden |
|---|---|---|
| Derle (betik → batch, kaynak haritası) | Evet | Kum havuzu süreci, 4–9 ms **[ölçüm]** |
| Uygula (kabul hattı) | Evet | WASM'daki `atelier-core`; 03'ün doğuşu 0,6–1,2 ms **[ölçüm]** |
| Lint | Evet, bugünkü kural setiyle | Belgenin kendisi üzerinde çalışır. Değerlendirilmiş değer isteyen kurallar A3.2'yi bekler |
| Zaman okuması | Evet | Çözücünün çapaları: hareket yuvası başına bir olay, katman başına `visible` olayı |
| Telemetri: eğri, değer, konum, kontrast | Hayır | Karelerin değerlendirilmesini ister |
| Şartname farkı | Kısmen | Plan tarafı ve iddialar tam; ölçüm tarafı yalnızca zaman |
| Kodlu primitifin çıktısı (kanal değerleri, `content`) | Hayır | Sözleşmesi kabul hattında denetlenir, ama hareketi telemetride görünmez |

**Seçenekler ve bedelleri:**

1. **WASM'da kum havuzu yerine Node ev sahibi.** Değerlendirici WASM'a girer; mantık modülünü Node'un V8'inde, bir içe aktarım üzerinden koşar.
   - Kazanç: kurulum yok, süreç yok.
   - Bedel: kum havuzu yok, yani 0045'in yakıtı, zehirli adları ve kodlu retleri yok. Modelin yazdığı kodu Node'da koşmak 0051 §2'ye ve bu ADR'nin 6. maddesine aykırıdır.
   - V8'in `Math` fonksiyonları QuickJS'in libm'iyle aynı biti vermek zorunda değildir. Beynin ölçtüğü değer render'ın değerinden ayrılabilir; ölçüm, render edilenin ölçümü olmaktan çıkar.
   - Yalnızca kütüphanenin gözden geçirilmiş primitiflerine sınırlansa bile bit eşitliği garanti değildir.
2. **QuickJS'in wasm derlemesi** (wasi-sdk ile, hedef wasm32-wasip1).
   - Kazanç: tek modül, kum havuzu aynı motor; film betiği de modüle girer, süreç kalkar.
   - Bedel: wasi-sdk kurulumu (yeni araç, kurucu onayı) ve rquickjs'in bu hedefte derlenmesinin doğrulanması.
   - Modül WASI içe aktarımı ister. Node'un `node:wasi`'si deneysel bir API'dir; ya o ya da elle yazılmış dar bir WASI kabuğu gerekir.
   - Modül büyür (QuickJS yaklaşık 1 MB [tahmin]).
   - wasi-libc'nin libm'i yerel libm ile aynı biti vermek zorunda değildir. Bu yüzden beyin, kendi arka ucunda belirlenimci ama masaüstü render'ından ulp düzeyinde farklı olabilir. Fark ölçülmeli, varsayılmamalı.
3. **Değerlendiricinin kodsuz kısmı.** `atelier-eval` veri ve kod primitifleri arasında bir özellikle bölünür; altı veri primitifi WASM'da değerlendirilir.
   - Kodlu katmanlar için iki yol var:
     - (a) "ölçülmedi" diye raporlanır;
     - (b) zaten var olan kum havuzu sürecinde, katmanın bütün kareleri tek çağrıda değerlendirilir. P5'in ölçümüne göre mantık çağrısı 71–361 µs **[ölçüm, P5]**; süreç açılışı 4–9 ms **[ölçüm]**.
   - Kazanç: kurulum yok; kum havuzu korunur; veri primitiflerinde ölçüm render'la aynı kod.
   - Bedel: `atelier-eval`'de bir özellik bölünmesi (A3.2'nin crate'i). (b) seçilirse kodlu katmanın değerleri süreç sınırından JSON olarak geçer. Beyin ile render aynı QuickJS'i koşar, ama değerlendirmenin bir kısmı modülde, bir kısmı süreçtedir.

Karar A3.2'nindir. Bu oturum seçmedi: telemetri yoktu ve hiçbir seçenek ölçülmeden seçilemez. Ölçüt, beynin ölçtüğü değerin render edilen değerle bit bit aynı olmasıdır. 1. seçenek bu ölçütü ilkesel olarak karşılayamaz.

## Sonuçlar

- **Kazanç:**
  - Beyin kabul hattını, linter'ı, zaman çizelgesini ve ajan denetimlerini milisaniyede, süreçsiz ve ağsız çalıştırır; düzenleme → dönüşler (kum havuzu, kabul, lint, zaman okuması) örneklerde 5–10 ms, `tsc` dahil 73–79 ms **[ölçüm]**.
  - Tek kablolama: masaüstü ile beyin aynı kodu çalıştırır; eşitlik bir test.
  - Model kodu yalnızca kum havuzunda; kaynak haritası iki ev sahibinde aynı.
- **Bedel:**
  - Yeni bir crate ve bir CI işi.
  - Film betiği her derlemede bir süreç açar (kum havuzu dahil 4–9 ms **[ölçüm]**).
  - Node'un `stripTypeScriptTypes`'ı deneysel bir API'dir; Node 24'te sabit, sürüm değişirse bağlayıcının testleri yakalar.
  - Bağlayıcı SDK'nın modül dilbilgisini dar bir biçimde okur; SDK'ya yeni bir modül biçimi girerse adıyla reddeder, sessizce yanlış bağlamaz.
  - Telemetri (`atelier-eval`) henüz WASM'a girmez: kodlu primitifleri QuickJS'te değerlendirir ve QuickJS'in C kaynağı bu araç zincirinde wasm32'ye derlenmez.
- **Yeniden açma koşulu:**
  - A3.2 telemetrisi beyinde koşmak zorunda kalınca: "Açık konu" bölümünün üç seçeneğinden biri seçilir. Karar A3.2'nindir; ölçütü bit eşitliğidir.
  - wasi-sdk onaylanırsa film betiğinin kum havuzu da modüle girer ve süreç kalkar.
  - QuickJS-ng çağrı konumlarını V8 gibi vermeye başlarsa ev sahibinin metin taraması kalkar; eşitlik testi kalır.
