# 0017. Kanonik kodlama: tam sayılı kanonik JSON; zaman milisaniye ve vuruş

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-23
- **Kaynak:** [`spec/01-kanonik-kodlama.md`](../../spec/01-kanonik-kodlama.md), [`spec/05-hash-ve-surumleme.md`](../../spec/05-hash-ve-surumleme.md), [0003](0003-semaya-bagli-operasyon-gunlugu.md)

## Bağlam

Durum hash'i, belgenin kanonik kodlamasının BLAKE3'üdür (0003). Hash raporu, adlandırılmış sürümler ve önbellek anahtarları buna dayanır. Aynı belge her yerde aynı baytlara kodlanmalıdır: dört ev sahibinde (masaüstü, senkron sunucusu, render işçisi, ileride WASM) ve iki dilde (Rust, TypeScript). Kodlamada bırakılan her belirsizlik, ileride bir determinizm hatası olur.

Karar verilmesi gereken üç şey var:
- kodlama biçimi
- sayıların gösterimi
- zamanın birimi

## Değerlendirilen seçenekler

**Kodlama:**
- **Tam sayılı, sıralı anahtarlı kanonik JSON**, RFC 8785 (JCS) ile uyumlu:
  - Okunur.
  - Operasyonlar zaten JSON: Postgres'te `jsonb`, ajan çıktısında JSON.
  - TypeScript tarafı bağımsız doğrulayabilir.
  - Bedeli: ikili biçimden büyük ve yavaş. Hash için önemsiz; BLAKE3 saniyede gigabaytlar işler.
- **Belirlenimci CBOR** (RFC 8949 §4.2): Kompakt. Ama okunmaz, TypeScript'te ayrı bir kütüphane ister ve ajan çıktısı yine JSON olduğu için iki biçim doğar.
- **bincode ya da postcard:** Rust yapısının alan sırasına bağlıdır; bir alanı yeniden sıralamak hash'i sessizce değiştirir. Şemasız okuyucu yoktur.
- **Kayan noktalı JSON (JCS sayıları):** 0,1 kesin değildir. `-0` ve NaN sorun çıkarır. Sonuç, ECMAScript'in en kısa gösterim algoritmasına bağımlı kalır.

**Zaman:**
- **Kare:** Kare hızına bağlıdır. Önizleme, final ve varyantlar farklı hızlarda çıkar.
- **Kesirli saniye:** Kayan noktadır.
- **Flick** (1/705 600 000 sn): Kesindir ama okunmaz; 120 ms = 84 672 000 flick. 123 BPM gibi tempolarda yine rasyonel gerekir.
- **Tam sayı milisaniye + rasyonel vuruş:** Okunur ve kesindir.

## Karar

- **Biçim:** Kanonik JSON alt kümesi.
  - Anahtarlar bayt sırasıyla sıralanır; boşluk yoktur; yalnızca üç kaçış kullanılır.
  - Şema 1'in değer alanında RFC 8785 çıktısıyla bayt bayt aynıdır.
- **Sayılar:** Yalnızca tam sayı, I-JSON aralığında (±(2⁵³ − 1)). Kesir gereken her nicelik, birimi türüyle sabit bir tam sayıdır:
  - tasarım pikseli
  - binde bir (‰)
  - derecenin binde biri
  - BPM'in binde biri
  
  Tek birimli alan, birimini adında taşır (`duration_ms`).
- **Metin:** NFC zorunludur. NFC olmayan metin reddedilir, sessizce normalleştirilmez. Unicode sürümü şema sürümüne bağlıdır (şema 1: Unicode 16.0.0). O sürümde atanmamış kod noktaları yasaktır; böylece NFC kararı tablo sürümüne göre değişmez.
- **Yokluk:**
  - `null` yoktur, varsayılan değer yoktur.
  - İsteğe bağlı alan yoklukla gösterilir.
  - Harita ve dizi alanları her zaman yazılır.
- **Zaman:**
  - Belgede ms (tam sayı) ve vuruş (en sade rasyonel) olarak tutulur; **kare hiç tutulmaz**.
  - Çözücü sabit bir tam sayı birimiyle çalışır: bir tik `1/(192 · bpm_milli)` ms'dir.
  - Bu birimin işlemesi için iki sınır var: vuruş paydası 192'nin 64'ü aşmayan bölenlerinden biri olmalı; kare hızı paydası 1 ya da 1001 olmalı.
  - Bu sınırlarla bütün zamanlar tam sayı tiktir ve i128 her ara hesap için kanıtlanmış olarak yeterlidir. Genel rasyonel aritmetik, ev sahibine göre taşma kararı verebilirdi.
  - Anlar en sonda kareye nicelenir: `⌊t·p/(1000·q) + 1/2⌋`. Süreler nicelenmez.
- **Kendi kendine yeterlilik:**
  - Renk yalnızca token'dan gelir.
  - Token değerleri belgeye kopyalanır.
  - Dışarıya yalnızca değişmez sürümle ve içerik hash'iyle bağlanılır.
- **Hash:**
  - BLAKE3 `derive_key` kipiyle, bağlam dizgesi `atelier 2026-10-23 intent document state hash v1`. Varlıkların düz BLAKE3 adreslemesinden ayrılır.
  - Şema sürümü hash'lenen baytların içindedir.

## Sonuçlar

- **Kazanç:**
  - Hash, her ev sahibinde ve her dilde aynıdır; herhangi bir JCS uygulaması ile `b3sum` onu bağımsız doğrular.
  - Aynı belge her kare hızında aynı filmdir.
  - Müzik değişince vuruşlu süreler kendiliğinden hizalanır.
  - Marka kitindeki bir değişiklik filmi sessizce değiştiremez.
- **Bedel:**
  - Birimli tam sayılar daha az doğal okunur (0,85 yerine `{"milli": 850}`). Ajan şeması birimleri açıklar; ayrıştırıcı kesirli sayıyı açık bir hatayla reddeder.
  - Milisaniyenin altı ifade edilemez. Niyet düzeyinde gerekmez; ses örneği hizalaması motorun işidir.
  - Marka kiti güncellemesi her belgede bir operasyondur. Görünür ve geri alınabilir olması bilinçli bir seçimdir.
- **Yeniden açma koşulu:** A1.2'de büyük belgelerde baştan kodlayıp hash'lemek gecikme bütçesini (`cekirdek-mimari.md` §8) aşarsa, aynı kodlamayla düğüm başına Merkle hash'ine geçilir. Biçim değişmez, yalnızca hash yapısı değişir: bağlam dizgesi `v2` ve yeni bir ADR.
