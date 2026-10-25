# Belgeler: okuma sırası

aurmotion'ın kâğıt üstündeki mimarisi. Her belge tek bir konunun sahibidir; aynı bilgi iki yerde tutulmaz.

Ajan oturumları belgeleri baştan sona okumaz; hangi işte neyin okunacağı [`../CLAUDE.md`](../CLAUDE.md) §1'deki okuma haritasındadır.

| # | Belge | Ne anlatır |
|---|---|---|
| 0 | [`../FELSEFE.md`](../FELSEFE.md) | Anayasa: 13 ilke, slop tanımı, kalite merdiveni. Ajanların sistem talimatının çekirdeği |
| ★ | [`yol-haritasi.md`](yol-haritasi.md) | **Nereden başlıyoruz:** aşamalar, kilometre taşları, paralel kollar, oturum düzeni, ilerleme tablosu; oturum promptları [`oturumlar/`](oturumlar/) altında |
| 1 | [`urun-akisi.md`](urun-akisi.md) | Kullanıcının girişinden yapabileceği her şeye: akışlar, modlar, kredi, sürüm planı (S1/S2/S3) |
| 2 | [`mimari.md`](mimari.md) | Sistemin katmanları: yönetmen, sanat yönetmeni, hareket ve ses motoru, gözler ve kulaklar, iterasyon, cerrahi düzenleme, bilgi ve zevk |
| 3 | [`cekirdek-mimari.md`](cekirdek-mimari.md) | Masaüstü motor: niyet belgesi ("zaman için Auto Layout"), modüller, diller, yerleşik varsayılanlar, kararlar |
| 4 | [`render-mimarisi.md`](render-mimarisi.md) | Render boru hattı, renk yönetimi, hareket bulanıklığı, kalite profilleri, çıktılar, kalite kapıları |
| 5 | [`veri-mimarisi.md`](veri-mimarisi.md) | Proje paketi, belge günlüğü, bulut veritabanı, kredi defteri, provenance, gizlilik |
| 6 | [`teknoloji-yigini.md`](teknoloji-yigini.md) | Teknoloji ve platform kararları: Tauri + React arayüz, yerli GPU yüzeyleri, AWS bulutu, kimlik, ödeme, kod tabanı yapısı |
| 6a | [`p1-pencere-kompozisyonu-raporu.md`](p1-pencere-kompozisyonu-raporu.md) | P1 ölçümleri: Metal tuval + web paneli aynı pencerede; dikiş, odak, girdi, gecikme ([ADR 0019](adr/0019-mac-kabugu-tauri-kalir.md)) |
| 6c | [`a4.0-sdk-deney-raporu.md`](a4.0-sdk-deney-raporu.md) | A4.0 ölçümleri: beş örnek belge ham operasyon ve SDK betiği olarak; bayt, token tahmini, deneme, süre; ADR 0051'in eşiği ([ADR 0058](adr/0058-film-yazim-sdk-bicimi.md), [0059](adr/0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md)) |
| 6d | [`a2.6-goruntuleyici-raporu.md`](a2.6-goruntuleyici-raporu.md) | A2.6 ölçümleri: görüntüleyicinin bit eşitliği, dört kural, oynatma akıcılığı ve sarma gecikmesi ([ADR 0067](adr/0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md), [0068](adr/0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md)) |
| 6e | [`a7.1-zaman-cizelgesi-ve-tuval-raporu.md`](a7.1-zaman-cizelgesi-ve-tuval-raporu.md) | A7.1 ölçümleri: yerli zaman çizelgesi ve tuval, düzenleme ve kanıt, canlı boyutlandırmada dikiş, girdiden görüntüye ve panel gecikmesi ([ADR 0072](adr/0072-yerli-zaman-cizelgesi-tuval-ve-alt-pencereler.md), [0073](adr/0073-masaustunde-duzenleme-gunluk-ve-kanit.md)) |
| 6f | [`a7.2-proje-paketi-raporu.md`](a7.2-proje-paketi-raporu.md) | A7.2 ölçümleri: proje paketi, kayıt yazma ve açılış süreleri, anlık görüntü sıklığı, çökme sonrası kurtarma, boşta görüntü bağı ([ADR 0090](adr/0090-proje-paketi-sqlite-gunluk-ve-icerik-adresli-varliklar.md), [0091](adr/0091-masaustu-devreden-kararlar-esitleme-k3-k4-bosta-baglanti.md)) |
| 6g | [`a3.3-primitifler-raporu.md`](a3.3-primitifler-raporu.md) | A3.3 ölçümleri: on iki teknik emsal klibiyle yan yana, zamanlama ve ofset karşılaştırması, kapılar, süreler, beynin `film-1`'i; tasarımcı imzasına hazır ([ADR 0084](adr/0084-kanallar-ve-render-dugumleri.md)–[0086](adr/0086-yeni-ve-kesinlesen-primitifler-ve-surumleme.md)) |
| 6h | [`a3.3b-motor-sema-2-raporu.md`](a3.3b-motor-sema-2-raporu.md) | 3.3b ölçümleri: konum uzamsal çözümden (literal ve `align`'lı ikizler aynı sahne ve hash), belgenin obtüratörü (180° bit bit 0070'inki, 172,8°'nin rampası), film greni P6'nın biriminde ve katman greninden bağımsız; birleştirmede dikkat ([ADR 0095](adr/0095-sema-2nin-motor-okuyuculari.md)) |
| 6i | [`a7.3-dogrudan-duzenleme-raporu.md`](a7.3-dogrudan-duzenleme-raporu.md) | A7.3 ölçümleri: tuvalde sürüklemenin girdiden görüntüye gecikmesi ve adımların hızı, tek tık ve tuşun deneyi, ölçüm yönteminin düzeltilmesi, sürümün açılışı, hash raporu, eski paketin göçü ([ADR 0093](adr/0093-masaustunde-dogrudan-duzenleme.md), [0094](adr/0094-surum-agaci-once-sonra-ve-hash-raporu.md)) |
| 6j | [`beyin-motion-designer-incelemesi.md`](beyin-motion-designer-incelemesi.md) | Beyin, bir motion designer'ın gözünden: film-1 neden alakasız kaldı (kareler ve belge ölçüleri), aynı motorla tasarımcı sırasıyla yazılmış bir film ve takıldığı yerler, sıralı boşluk listesi, beyin v2 boru hattı, "iyileşti"nin kör ölçüsü; direktif taslakları [`../directives/drafts/`](../directives/drafts/README.md) ([ADR 0100](adr/0100-beyin-v2-pano-fizibilite-ve-kareler.md), önerildi) |
| 6k | [`altin-ornekler-raporu.md`](altin-ornekler-raporu.md) | Altın örnekler: 0007 ve 0008'in birer bölümü bugünkü SDK ve kütüphaneyle elle yazıldı; emsalle kare kare ölçüm, şeritler, telemetri ve L1, sıralı boşluk listesi, beyne veriliş önerisi |
| 6l | [`a4.4-elestirmenler-raporu.md`](a4.4-elestirmenler-raporu.md) | A4.4: `evals/` ve altın set v1 (üç çift, bit bit yeniden üretim, ucuz kontrol), cırcır farkı, hakem düzeneğinin koşusu ve kuru koşusu, kalibrasyon kapısı v1, portföy bekçisi ve varsayılan sayacı, ikincil ölçüler, 3.2b'ye istek listesi, `HRK-22` ve `TYP-01` kural soruları, v1 ↔ v2 kör A/B planı ve maliyeti ([ADR 0103](adr/0103-evals-altin-set-circir-farki-ve-hakem-duzenegi.md), [0104](adr/0104-sampiyon-rakip-kurali-bekci-sayac-ve-ab-plani.md)) |
| 6b | [`tasarim-sistemi.md`](tasarim-sistemi.md) | Masaüstü arayüzünün tasarım sistemi: logo, ilkeler, arayüz hareket dili, tipografi, renk katmanları, token'lar, bileşenler (§11), tuval ve zaman çizelgesinin yerli öğeleri (§12); prototipler [`prototipler/`](prototipler/) |
| 7 | [`tipografi-stratejisi.md`](tipografi-stratejisi.md) | Serif odaklı yazı kütüphanesi, lisans katmanları, hareket tipografisi kuralları |
| 8 | [`cozumler.md`](cozumler.md) | Claude'un motion design'daki 13 yetersizliği ve her biri için programın çözümü |
| 9 | [`direktif-mimarisi.md`](direktif-mimarisi.md) | Programı "eğitmek": 7 katmanlı direktif yapısı, direktif CI, öğrenme döngüsü |
| 10 | [`arastirma/01-motion-design-ve-ai-slop.md`](arastirma/01-motion-design-ve-ai-slop.md) | Kanıt tabanı: Apple'ın sayıları, slop araştırması, rakipler, standartlar, kural kodları (HRK, TYP, GRS, SES, MRK, SRK) |
| 10a | [`arastirma/02-motion-designer-gozunden-ozellik-haritasi.md`](arastirma/02-motion-designer-gozunden-ozellik-haritasi.md) | Motion designer gözünden özellik haritası: Higgsfield'ın mekaniği ve motion karşılığı, 2026 rakipleri (Claude Motion, Figma Motion, Lottie Creator), tezgâh eksikleri, katmanlı sıralama önerisi, kurucuya yedi soru; karar değil |
| 11 | [`oneriler/`](oneriler/README.md) | Araştırma ve düşünme oturumlarının önerileri ve numarasız taslak ADR'leri; karar değil. İşlenen öneri başına not düşülür |
| — | [`../spec/README.md`](../spec/README.md) | Niyet belgesi şartnamesi (bağlayıcı): tipler, kısıt dili, operasyonlar, kanonik kodlama, hash, şema sürümleme; örnek belgeler |
| — | [`../references/README.md`](../references/README.md) | Referans kütüphanesi: sınıflandırma, kırılım formatı, teknik kataloğu |
