# Tasarım Sistemi (v0.1)

> aurmotion masaüstü uygulamasının kendi arayüzü: logo, ilkeler, arayüz hareket dili, tipografi, renk, boşluk, yarıçap, gölge ve hareket.
> Video font kütüphanesi ve filmlerin görsel dili bu belgenin konusu değildir; onlar [`tipografi-stratejisi.md`](tipografi-stratejisi.md) ve [`mimari.md`](mimari.md) §3.2'dedir.
> İlgili: [`FELSEFE.md`](../FELSEFE.md), [`teknoloji-yigini.md`](teknoloji-yigini.md) §3.6 ve §4, [`urun-akisi.md`](urun-akisi.md) §0–§2, ADR [0023](adr/0023-logo-anahtar.md).

---

## 1. Logo (A6.1)

Karar ve ölçüler: [ADR 0023](adr/0023-logo-anahtar.md). Dosyalar: [`docs/marka/`](marka/).

![Anahtar simgesi](marka/simge.svg)

### 1.1 Simge: Anahtar

Simge küçük bir a: bir daire, bir dikey gövde ve iç boşlukta dört kollu bir sparkle. Daire ve gövde iki ilkel şekildir. Sparkle negatif alandadır; ışığı, aurora'yı ve yapay zekâyı aynı anda söyler.

- **Izgara:** 96 birimlik x yüksekliği. Gövdenin dikey kenarları (72 ve 102) 6'nın katında. Böylece simge 16 ve 32 piksel yükseklikte çizildiğinde gövde tam piksel sınırına düşer.
- **Optik düzeltmeler:**
  - Daire düz kenarlardan 0,6 birim taşar.
  - Gövde dairenin sağ ucundan 6 birim dışarıdadır; çentik 6,1 birim derinliktedir ve dibi 2 birim yarıçapla yumuşatılır.
  - Sparkle dairenin merkezinden 4,4 birim sola, optik merkeze alınır. Uçları 0,8 birim yuvarlatılır.
- **Üç çizim:** ana çizim 48 px ve üstü; 24–32 px ve 16–20 px için kolları kalınlaşan ayrı çizimler. 16 pikselde iç boşluk en az 3 piksel kalır.

### 1.2 Renk ve gradyan

- Simge tek renktir: siyah zeminde beyaz, beyaz zeminde siyah. Marka zemini siyahtır.
- **Kutup gradyanı** yeşilden camgöbeğine gider (`#54FC93` → `#1BE5EE`). Aurora'nın gerçek rengi, oksijenin 557,7 nm yeşilidir.
- Gradyan yalnızca bir yerde yaşar: uygulama simgesinin sağ alt köşesinden doğan ışık. Simgenin içine ve arayüz çerçevesine girmez. Arayüz renkleri nötr gridir (§5).

### 1.3 Kelime işareti ve kilit düzeni

- `aurmotion`, her zaman küçük harf ([0015](adr/0015-urun-adi-aurmotion.md)). Hanken Grotesk 700, harf aralığı −0,035 em.
- Simge yüksekliği 0,76 em ve tabanı yazının taban çizgisine oturur.
- Simge ile yazı arası ve logonun çevresindeki en küçük boşluk bir gövde genişliğidir.
- Kelime işaretinin dış hatlara dökülmesi ve harf aralığının elle ayarlanması A6.4'ün çıktısıdır.

### 1.4 Uygulama simgesi

![Uygulama simgesi](marka/uygulama-simgesi.svg)

- macOS ızgarası: 1024 tuvalde 824 birimlik gövde.
- Gövde, sürekli eğrilikli bir süperelipstir (n = 5); düz köşe yarıçaplı kare değil.
- Siyah gövde, beyaz simge (gövde genişliğinin %55'i), sağ alt köşede Kutup ışığı. Işık gövdenin sınırında kesilir.

### 1.5 Logonun hareketi

1. Gövde yukarıdan iner (`@ease.glide`, 450 ms).
2. Daire soldan gelip gövdeye yaslanır (`@spring.snappy`).
3. Sparkle en son yerine oturur (`@spring.snappy`).

Azaltılmış harekette konum, ölçek ve dönüş yoktur; yalnızca 250 ms'lik bir solma kalır.
