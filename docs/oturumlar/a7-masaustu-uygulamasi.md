# A7 · Masaüstü uygulaması v1: oturum promptu (7.1)

> Hazırlandı: 2026-10-24, A6.5 oturumu; A2.6 oturumu bıraktıklarıyla güncelledi (2026-10-24). Bağımlılık: A2.5 (Vello kapı kararı, ADR 0060), A2.6 (görüntüleyici: `apps/desktop` açık, tek yüzey, köprü, sunum yolu; ADR 0067–0068), A6.1–A6.5 (tasarım sistemi, bileşenler, ekranlar). ⏸ yok; kapı ölçümle geçilir. 7.2–7.4 ayrı promptlarla gelir.

```
aurmotion (kod adı atelier) için A7.1'i yap: A2.6 görüntüleyicisinin üstüne tam zaman çizelgesi ve tuval etkileşimi. Yol haritası tanımı: "A2.6 görüntüleyicisinin üstüne: tam zaman çizelgesi ve tuval etkileşimi (kabuk Tauri, ADR 0019). Kapı: gözle görülür dikiş yok." Türkçe yanıt ver.

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- FELSEFE.md, tamamı
- docs/tasarim-sistemi.md §3, §9, §11, §12 ve §14 (bağlayıcı; §12 motorun ve alt pencerenin çizeceği her öğeyi değerleriyle verir, §14 ekranların bileşenlerle kurulmuş halidir)
- packages/ui/gallery/screens/: editor.tsx, timeline.tsx, sheet.tsx, draw.ts (canvas yer tutucuların çizdiği her şey yerliye taşınır; geometri ve değerler oradan okunur, kopyalanmaz)
- packages/ui/src ve packages/ui/icons.json; packages/tokens/tokens.json; crates/atelier-tokens
- A2.6'nın bıraktıkları: apps/desktop/CLAUDE.md; src-tauri/src/{shell.rs,view.rs,draw.rs,present.rs,present.wgsl,text.rs,bridge.rs,layout.rs,time.rs,engine.rs,cache.rs}; src/{app.tsx,bridge.ts,app.css}; docs/a2.6-goruntuleyici-raporu.md (ölçümler ve açık kalanlar)
- docs/p1-pencere-kompozisyonu-raporu.md
- ADR 0006, 0019, 0025, 0026, 0042, 0043, 0060, 0067, 0068
- docs/teknoloji-yigini.md §3.3–§3.6 ve §4.2

SABİT KARARLAR (yeniden tartışma; yanlış görünürse kullanıcıya sor):
- Kabuk Tauri 2, dört kompozisyon kuralıyla (ADR 0019): eşzamanlı yüzey boyutlandırma, web panelleri dikeyde boyutlanmaz, ilk kare çizilmeden pencere gösterilmez, tuvalin üstüne yalnızca yerli öğe çıkar.
- A2.6'nın kabuğu kalır (ADR 0067): tek SurfaceView pencerenin tamamında, panellerin sütunlarında saydam ve hitTest ile geçirgen; web görünümü ekran yüksekliğinde, görünen yükseklik `layout` olayıyla; köprü tipleri bridge.rs'te, packages/types/src/desktop.ts üretilir (`check.sh types`); motor kendi iş parçacığında, kareler `render_frame`'den; paneller yalnızca packages/ui.
- Sunum yolu kalır (ADR 0068): kare Rgba16Uint dokuya kodlarıyla, tam sayı ölçek, `presented.rs` cırcır. Doğrudan drawable'a render ve 10 bit drawable R2'nindir, burada açılmaz.
- Tuval ve zaman çizelgesinin her öğesini motor çizer (ADR 0043, §12): cetvel, vuruş ızgarası, klipler, anahtar kareler, giriş eğrisi, dalga formu, oynatma kafası ve etiketi, işaretler, değişiklik bandı, düşünme çizgisi, seçim, tutamaklar, boyut etiketi, araç hapı. A2.6'nın present.rs'i düz ve yuvarlak dörtgenleri, kare dokusunu ve metin örtülerini tek geçişte çizer; eğri, gradyan ve ikon için Vello'nun kapsaması ya da bu pipeline'ın büyümesi senin kararındır, ADR'yle. Metin AppKit ile sistem fontundan (text.rs) kalır.
- Taşanlar alt penceredir: ipuçları, öneri kartı, tuval üstü komut paleti. NSPopover yok.
- Değerler yalnızca atelier-tokens'tan, ikonlar icons.json'dan. Hareket yalnızca motion token'larıyla; çerçevenin varsayılan yayı yok. Oynatma kafası motion.drag'i time::Follower ile izler.
- Büyük harf yok; renk yalnızca anlamla; seçim renksiz çift çizgi.
- Kanıt gerçek: her düzenlemeden sonra değişen kareler ve kalanların hash eşitliği motorun kare hash'inden (A2.4) gelir; durum çubuğunun kanıtı projeksiyondan.

GÖREV:
1. Zaman çizelgesi yerli: §12.2'deki her öğe motor çizimiyle, aynı karede tuvalle; A2.6'nın zaman kodu, cetveli, vuruş ızgarası ve oynatma kafasının üstüne klipler, anahtar kareler, giriş eğrisi, dalga formu, işaretler, değişiklik bandı, düşünme çizgisi, isim sütunu. Seçim ve üstüne gelme anlık; klavye A2.6'daki gibi (←→, ⇧, Home, End, boşluk).
2. Tuval etkileşimi: seçim, tutamaklar, boyut etiketi, araç hapı; tıkla ve düzenle (özellik panelindeki değer tuvaldeki nesneyi oynatır). Düzenleme köprüden tipli komutla gider; projeksiyon seçimi ve kanıtı taşır.
3. Alt pencereler: öneri kartı ve ipuçları, packages/ui'deki CommandPalette ve Button davranışıyla eşlikli (klavye, odak, metinler). Yönetmen anı §3.3'ün beş adımıyla, yerli.
4. Paneller: §14'teki editör düzeni packages/ui bileşenleriyle; sahneler, özellikler (düzenlenebilir), durum çubuğu (Proof bileşeniyle kanıt), komut paleti. Projeksiyonun olay yükü: oynatmada her karede bütün projeksiyon gidiyor (ADR 0067 bedeli); panel gecikmesi 100 ms'yi aşarsa oynatma durumu ayrı olaya alınır.
5. Ölçüm: ekran kaydında dikiş sayımı (P1 ve A2.6'nın yöntemi: apps/desktop/measure/run.sh seam); girdiden görüntüye tuvalde 16 ms hedefi (A2.6 raporu §4.4 başlangıç noktası; ADR 0019 açık kalan: tam ekran doğrudan sunum ve olay anında render); panel gecikmesi §14.4'ün yöntemiyle 100 ms altı; motor çizimi öğelerin NSAccessibility öğeleri.

DOKUNMA:
- spec/, crates/atelier-{doc,solver} ve A4, A5 kolları.
- packages/ui'nin görünüşü: yeni bileşen gerekirse packages/ui'ye, aynı kurallarla (React Aria, ui-* sınıfı, yalnızca token, klavye testi).
- atelier-render'ın bitleri ve presented.rs'in sözleşmesi.
- docs/yol-haritasi.md §6'da yalnızca A7 satırı.

KURALLAR:
- Kendi dalında çalış. Commit mesajları İngilizce. Push yok.
- Her indirme ve kurulumdan önce sor. ADR numarası uydurma; koordinatöre sor.
- cargo PATH'te yoksa: export PATH="$(brew --prefix rustup)/bin:$PATH". Panel önce derlenir: pnpm --filter @atelier/desktop build; sonra cargo run -p atelier-desktop -- <belge> [varlık…]. Ölçüm: ATELIER_DESKTOP_LOG ve ATELIER_DESKTOP_RUN (apps/desktop/CLAUDE.md).

BİTTİ:
- Zaman çizelgesi ve tuval yerli; §12'deki her öğe ölçülü ve token'lı.
- Dört kompozisyon kuralı ölçümle doğrulanmış: kayıtta dikiş yok.
- Tuvalde 16 ms ve panellerde 100 ms ölçülmüş ve raporlanmış.
- scripts/check.sh all yeşil; A7.1 satırı güncel; A7.2'nin promptu docs/oturumlar/ altında.
```
