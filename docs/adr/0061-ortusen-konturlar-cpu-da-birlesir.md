# 0061. Örtüşen konturlar: Vello işaretli alanı toplayıp örtüşmeyi çift sayar; birleşim CPU'da, ayrı glif başına ve önbellekli alınır; bağımlılık kurucu kararı

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · uygulandı: [0063](0063-her-yol-birlesmis-gider.md) (A2.5b; kurucu `i_overlay` 9.1.0'ı seçti, seçenek A)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §4, §12; [0036](0036-metin-sekillendirme-ve-text-1.md), [0055](0055-cpu-referansi-ve-kenar-dogrulugu.md), [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md); `crates/atelier-engine/tests/frames/golden.rs` (`overlapping_subpaths_are_where_the_edge_gate_still_fails`)

## Bağlam

[0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md) eğrileri ve dikey kenarı kapattıktan sonra metin kareleri kenar kapısını hâlâ geçmiyor: `text-frame 0`'da 181, `text-sheet 0`'da 661 piksel eşiğin üstünde, hepsi referanstan koyu, en büyük hata 0,32–0,41 (eşik 0,0039). Nedeni ölçüldü:

- Vello'nun alan kenar yumuşatması, bir yolun **bütün alt yollarının işaretli alanını piksel başına toplar** ve sonunda kırpar (`fine.wgsl`, `min(abs(area), 1)`). Aynı yönde sarılmış iki kontur bir pikseli birlikte kısmen örtüyorsa, örtüşme bölgesi iki kez sayılır. Kusursuz birleşim (CPU referansı, aralıklarla) bir kez sayar. Sonda: örtüşen iki kare örtüşmenin iki köşe pikselinde pikselin çeyreği × kontrast kadar koyu (0,2202); ayrık karelerde sıfır.
- Bu, toplamaya dayalı analitik kapsamanın yapısal sınırıdır; yalnızca aynı yolun kendisiyle örtüştüğü yerde ortaya çıkar. FreeType aynı sorunu `OVERLAP_SIMPLE` / `OVERLAP_COMPOUND` bayraklı glifleri örnekleyerek çizerek aşar; skrifa bayrağı verir (`OutlineGlyph::has_overlaps`, `glyf` için `Some`, CFF için `None`).
- Fraunces'in konturları örtüşür; değişken fontlarda olağandır (eksenler boyunca enterpolasyon için parçalar ayrı çizilir). Eksenleri render anında örneklediğimiz için ([0036](0036-metin-sekillendirme-ve-text-1.md)) örtüşmesiz statik örnekler bir çıkış değildir.
- Görünen sonuç: birleşim yerlerinde (gövde ile çanak ya da serif birleşimi) tek piksellik bir koyuluk; kenar piksellerinin %1,2–1,4'ü. Hareketli metinde bu pikseller kayar, ama titreme kapısı 0,077 ile geçiyor; sorun kenar kapısındadır.

## Değerlendirilen seçenekler

- **(A) Birleşim CPU'da, bir çokgen boolean kütüphanesiyle.** Glifin konturları [0060](0060-vello-kalir-egriler-cpu-da-duzlesir.md)'ın kirişlerine düzleştikten sonra `union` alınır, Vello'ya örtüşmesiz çokgen gider. Aday: `i_overlay` 9.1.0 (MIT OR Apache-2.0; iShape-Rust/iOverlay; 2D çokgenlerde kesişim, birleşim, fark, XOR ve kendi kesişimleri; son sürüm 2026-10-14). Sürümü, lisansı ve geçişli bağımlılıkları kurucu onayından önce yerinde doğrulanır; tam sayı ızgarasına oturtma hassasiyeti ölçülür (0,001 px'in altında kalmalı). Yalnızca `has_overlaps` `Some(true)` ya da `None` olan gliflere, konturların sınır kutuları kesişiyorsa uygulanır; sonuç ayrı glif başına (font, eksenler, boy) önbelleklenir ve öteleme ile taşınır: düzleştirme ötelemeye bağlı değildir. Bedeli: yeni bağımlılık; föyde ayrı glif sayısı kadar birleşim.
- **(B) Kendi birleşimimiz.** Çizgilerin düzlemsel düzenlemesi ve sarım sayısıyla sınır çıkarımı; ortak kenar, teğet ve çakışık köşe gibi dejenere durumlarda sağlamlık asıl iştir. Günlerce iş, kendi hata yüzeyi. Büyük ("B") ve bu adımda erken.
- **(C) Melez: Vello çizer, örtüşme bölgelerini CPU yeniden hesaplar.** Konturların kesişen sınır kutularındaki pikseller referansın aralık yöntemiyle (256 alt satır, hata ~10⁻⁴) hesaplanıp kapsama dokusuna yazılır. Bağımlılık yok. Bedeli: bir karede iki rasterleştirici ve bir dikiş; bölge dışı piksellerde iki yöntem bir düzey ayrışabilir.
- **(D) FreeType gibi örnekleme** (örtüşen glifleri 4 × 4 örneklemeyle çizmek). Kapsama 1/16 düzeylere iner; kenar kapısını tanım gereği geçemez.
- **(E) Kabul etmek.** Metin ürünün kalbidir; kenar kapısı metinde geçmelidir. Hayır.

## Karar (öneri)

- **(A)** birincil öneri: Vello'ya giden geometri örtüşmesiz olur, Vello'nun kapsaması olduğu gibi kalır. Bağımlılık [`CLAUDE.md`](../../CLAUDE.md) §5 gereği kurucu kararıdır: `i_overlay` 9.1.0, MIT OR Apache-2.0, gerekçesi bu kayıt. Onaylanmazsa **(C)**.
- Birleşim `atelier-render`'ın grafiğinde, metin katmanının glif dolguları üretilirken, glif başına ve önbellekli; `atelier-text`'in sözleşmesine dokunmaz. Her iki yolda da ölçüt aynı: yedi altın kare kenar kapısını geçer, `overlapping_subpaths_are_where_the_edge_gate_still_fails` tersine döner (örtüşen kareler de geçer) ve adı değişir, föy ve kılcal titreme testleri yeşil kalır, üç render bit bit aynı.
- Aynı adımda **CRF yeniden ölçülür** ([0055](0055-cpu-referansi-ve-kenar-dogrulugu.md)'in nöbeti): rasterleştiricinin kenar hatası örtüşmeler kapanınca 0,61 luma kodunun altına iner ve H.264 CRF 10'un hatası (0,58) onu geçer. ProRes 422 HQ'nun hatası (1,73) zaten geçti; teslim formatı kararı (422 HQ mı, 4444 mü) kurucuya sorulur.

## Sonuçlar

- **Ölçüldü** (Apple M5 Pro, Metal, 2026-10-24): örtüşen kareler 2 piksel kapıda, hata 0,2202 = 0,25 × 0,881; ayrık kareler 0 piksel. `text-frame 0` 181, `text-frame 30` 178, `text-sheet 0` 661 piksel; en büyük 0,318 / 0,398 / 0,368; ortalama 0,0018–0,0019 (kusursuz 8 bit kapsama 0,0009).
- **Kazanç (karar uygulanınca):** metin kareleri kenar kapısını geçer; [0004](0004-vello-ve-renderer-soyutlamasi.md)'ün kapısı metin için de kapanır; cırcır testi sıkılaşır.
- **Bedel:** (A) ile yeni bir bağımlılık ve glif başına birleşim; (C) ile iki rasterleştirici. İkisinde de glifin örtüşme bayrağı okunur; CFF fontlarda bayrak yok, her glif aday sayılır.
- **Yeniden açma koşulu:** Vello yukarıda örtüşmeleri doğru sayan bir kapsama (ör. örnekleme olmadan sarım tabanlı alan) sunarsa birleşim kalkar. Kodlu primitiflerin ([0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md)) `content` yolları da kendi kendileriyle örtüşebilir: aynı birleşim onlara da uygulanır ya da sözleşmeleri örtüşmesiz yol ister; o adımda karar.
