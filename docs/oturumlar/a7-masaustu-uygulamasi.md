# A7 · Masaüstü uygulaması v1: oturum promptu (7.1)

> Hazırlandı: 2026-10-24, A6.5 oturumu. Bağımlılık: A2.5 (Vello kapı kararı), A2.6 (uygulama görüntüleyicisi: Tauri kabuğu ve yerli tuval; `apps/desktop` orada açılır), A6.1–A6.5 (tasarım sistemi, bileşenler, ekranlar). A2.6 bitmeden başlamaz. ⏸ yok; kapı ölçümle geçilir. 7.2–7.4 ayrı promptlarla gelir.

```
aurmotion (kod adı atelier) için A7.1'i yap: A2.6 görüntüleyicisinin üstüne tam zaman çizelgesi ve tuval etkileşimi. Yol haritası tanımı: "A2.6 görüntüleyicisinin üstüne: tam zaman çizelgesi ve tuval etkileşimi (kabuk Tauri, ADR 0019). Kapı: gözle görülür dikiş yok." Türkçe yanıt ver.

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- FELSEFE.md, tamamı
- docs/tasarim-sistemi.md §3, §9, §11, §12 ve §14 (bağlayıcı; §12 motorun ve alt pencerenin çizeceği her öğeyi değerleriyle verir, §14 ekranların bileşenlerle kurulmuş halidir)
- packages/ui/gallery/screens/: editor.tsx, timeline.tsx, sheet.tsx, draw.ts (canvas yer tutucuların çizdiği her şey yerliye taşınır; geometri ve değerler oradan okunur, kopyalanmaz)
- packages/ui/src ve packages/ui/icons.json; packages/tokens/tokens.json; crates/atelier-tokens
- A2.6'nın bıraktığı apps/desktop ve raporu
- docs/p1-pencere-kompozisyonu-raporu.md
- ADR 0006, 0019, 0025, 0026, 0042, 0043 ve A2.5'in Vello kararı
- docs/teknoloji-yigini.md §3.3–§3.6 ve §4.2

SABİT KARARLAR (yeniden tartışma; yanlış görünürse kullanıcıya sor):
- Kabuk Tauri 2, dört kompozisyon kuralıyla (ADR 0019): eşzamanlı yüzey boyutlandırma, web panelleri dikeyde boyutlanmaz, ilk kare çizilmeden pencere gösterilmez, tuvalin üstüne yalnızca yerli öğe çıkar.
- Tuval ve zaman çizelgesinin her öğesini motor çizer (ADR 0043, §12): cetvel, vuruş ızgarası, klipler, anahtar kareler, giriş eğrisi, dalga formu, oynatma kafası ve etiketi, işaretler, değişiklik bandı, düşünme çizgisi, seçim, tutamaklar, boyut etiketi, araç hapı. Taşanlar alt penceredir: ipuçları, öneri kartı, tuval üstü komut paleti. NSPopover yok.
- Değerler yalnızca atelier-tokens'tan, ikonlar icons.json'dan, metin CoreText'le sistem fontundan. Hareket yalnızca motion token'larıyla; çerçevenin varsayılan yayı yok.
- Paneller React: packages/ui bileşenleri ve §14'teki editör kompozisyonu. Arayüz motorun bir görünümüdür (teknoloji-yigini §3.6): belge Rust'ta, paneller tipli projeksiyona abone olur, her eylem tipli komut.
- Büyük harf yok; renk yalnızca anlamla; seçim renksiz çift çizgi.
- Kanıt gerçek: her düzenlemeden sonra değişen kareler ve kalanların hash eşitliği motorun kare hash'inden (A2.4) gelir.

GÖREV:
1. Zaman çizelgesi yerli: §12.2'deki her öğe motor çizimiyle, aynı karede tuvalle. İleri geri sarma motion.drag ile; oynatma; klavye (←→, ⇧, Home, End, boşluk); seçim ve üstüne gelme anlık.
2. Tuval etkileşimi: seçim, tutamaklar, boyut etiketi, araç hapı; tıkla ve düzenle (özellik panelindeki değer tuvaldeki nesneyi oynatır).
3. Alt pencereler: öneri kartı ve ipuçları, packages/ui'deki CommandPalette ve Button davranışıyla eşlikli (klavye, odak, metinler). Yönetmen anı §3.3'ün beş adımıyla, yerli.
4. Paneller: §14'teki editör düzeni packages/ui bileşenleriyle; sahneler, özellikler, durum çubuğu, komut paleti.
5. Ölçüm: ekran kaydında dikiş sayımı (P1'in yöntemi); girdiden görüntüye tuvalde 16 ms hedefi (ADR 0019 açık kalan); panel gecikmesi §14.4'ün yöntemiyle 100 ms altı; motor çizimi öğelerin NSAccessibility öğeleri.

DOKUNMA:
- spec/, crates/atelier-{doc,solver} ve A4, A5 kolları.
- packages/ui'nin görünüşü: yeni bileşen gerekirse packages/ui'ye, aynı kurallarla (React Aria, ui-* sınıfı, yalnızca token, klavye testi).
- docs/yol-haritasi.md §6'da yalnızca A7 satırı.

KURALLAR:
- Kendi dalında çalış. Commit mesajları İngilizce. Push yok.
- Her indirme ve kurulumdan önce sor. ADR numarası uydurma; koordinatöre sor.

BİTTİ:
- Zaman çizelgesi ve tuval yerli; §12'deki her öğe ölçülü ve token'lı.
- Dört kompozisyon kuralı ölçümle doğrulanmış: kayıtta dikiş yok.
- Tuvalde 16 ms ve panellerde 100 ms ölçülmüş ve raporlanmış.
- scripts/check.sh all yeşil; A7.1 satırı güncel; A7.2'nin promptu docs/oturumlar/ altında.
```
