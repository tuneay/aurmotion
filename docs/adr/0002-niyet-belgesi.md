# 0002. Niyet belgesi: belge niyet ve kısıt saklar

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §2, §4, §8.1 ve §10

## Bağlam

After Effects'te her şey mutlak anahtar karedir. Bir başlık uzarsa, müzik değişirse ya da en-boy oranı değişirse, zamanlamalar elle düzeltilir. Yapay zekâ ise anahtar kare matematiğinde değil, niyet düzeyinde en iyi düşünür: "kart başlıktan sonra gelsin, 120 ms örtüşsün."

## Değerlendirilen seçenekler

- **Mutlak anahtar kare belgesi** (After Effects, Lottie): Her değişikliğin dalga etkisi elle düzeltilir.
- **Serbest kod → render** (Claude Motion, Remotion becerileri): Bugünün taban çizgisi. Uzun kod kırılgandır; düzenleme cerrahi değildir.
- **Niyet ve kısıt saklayan belge + zaman çözücü:** "Zaman için Auto Layout."

## Karar

- **Belge niyeti ve kısıtı saklar** ("neden"). Anahtar kareler, zaman çözücünün (`atelier-solver`) çıktısıdır ("nasıl").
- **Elle sabitleme:** Her özellik istenirse elle anahtar kareye sabitlenebilir. Bu, uzmanın kaçış kapısıdır.
- **Önce şartname:** Belge ürünün kalbidir, motor onun yorumlayıcısıdır. Bu yüzden şartname (`spec/`, A1.1) koddan önce yazılır.
- **Boş varsayılan yok:** Motorun varsayılanları boş bırakılmaz. "Config verilmemiş yay" diye bir şey yoktur; her hareket bir token'a bağlanır. Varsayılan yay `T = 0,5 sn, b = 0`'dır.
- **Primitifler veridir** (niyet şablonu) ve WGSL'dir. Mantık gerekirse kum havuzlu TypeScript kullanılır.
- **GSAP kullanılmaz:** Lisansı, kodsuz görsel animasyon araçlarında kullanımı yasaklıyor.

## Sonuçlar

- **Kazanç:**
  - Cerrahi düzenleme bir kısıt değişikliğidir.
  - Varyasyonlar (en-boy, süre, dil) ve müzik değişimi yeniden çözümdür, elle iş değildir.
  - Kanonik belge hash'lenebilir.
- **Bedel:**
  - Kısıt dili ve çözücü, ürünün en zor parçasıdır.
  - Çelişkili ya da döngüsel kısıtlar teşhis edilip kullanıcıya açıklanabilmelidir.
  - Kısıt ve elle sabitleme aynı belgede tutarlı yaşamalıdır.
