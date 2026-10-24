# A6 · Tasarım sistemi (birinci kısım): oturum promptu

> Hazırlandı: 2026-10-24, koordinatör oturumu. Bağımlılık: A0, A1.1, P1, P2, P3 (tamam). A1.2 başka bir oturumda paralel yürür; onun dosyalarına dokunulmaz.
>
> Yol haritası A6'yı masaüstü arayüzünden (A7) hemen önceye koymuştu. Girdileri (ad, kabuk kararı, doğrulanmış fontlar) hazır olduğu için kullanıcı tasarım sistemine şimdi, kendi oturumunda başlamayı seçti.

```
aurmotion (kod adı atelier) için A6 · Tasarım sistemi'nin birinci kısmını yap: A6.1'in geri kalanı, A6.2 ve A6.3. Konu, aurmotion masaüstü uygulamasının kendi arayüzü. Bu bir ⏸ "birlikte" aşaması: her ana seçimi kullanıcı onaylar. Türkçe yanıt ver.

İlk commit'te bu promptu docs/oturumlar/a6-tasarim-sistemi.md olarak kaydet.

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- FELSEFE.md, tamamı (ürünün kendisi onu taşımalı)
- docs/teknoloji-yigini.md §3.6 ve §4
- docs/urun-akisi.md §0–§2
- docs/mimari.md §3.2 (hareket token'ları)
- docs/tipografi-stratejisi.md §1, §4 ve §6
- fonts/INDEX.md
- ADR 0006, 0011, 0015 ve 0019
- docs/yol-haritasi.md §2 ve §6'daki A6 satırları

SABİT KISITLAR (belgelerden):
- Çerçeve nötr gridir; kullanıcı filmin renklerini doğru değerlendirir. Koyu ve açık tema var. Tuval arka planları: dama, siyah, beyaz, %18 gri.
- Arayüz hareketi kendi hareket token'larımızla yapılır (Apple hizalı yaylar). Çerçevenin varsayılan yayı asla kullanılmaz.
- Bileşenler sonra gelir ve React Aria Components üzerine kendi görsel dilimizle kurulur. Hazır görsel kütüphane yok.
- Token'lar tek kaynaktır; TypeScript'e (paneller) ve Rust'a (motorun çizdiği yerli tuval ve zaman çizelgesi) üretilir. docs/yol-haritasi.md A6.3 hâlâ "Swift ve TypeScript" diyor; ADR 0019 Tauri'yi tuttuğundan beri eskidi. "Rust ve TypeScript" olarak düzelt.
- aurmotion adı her zaman küçük harfle yazılır (ADR 0015). Kullanıcı aurmotion.com'un sahibi. Logo yönü açık.
- Jenerik yapay zekâ görünümü yok (FELSEFE slop listesi): varsayılan mor-mavi gradyan yok, varsayılan Inter yok, gerekçesiz cam yok.
- Erişilebilirlik: WCAG AA kontrast, klavye öncelikli, azaltılmış hareket.
- Ürün arayüzü tipografisi, video font kütüphanesinden ayrı bir karardır. Seçenekler arasında fonts/ altında doğrulanmış bir aile ya da sistem fontu var; seçimi ve lisansını bir ADR'ye yaz. Gereksinimler:
  - Türkçe glifler
  - küçük boyutta okunurluk
  - zaman kodu için tablo rakamları
  - değerler için bir mono yüz

SÜREÇ:
1. Önce kullanıcıya birkaç odaklı soru sor:
   - üç kelimeyle kişilik
   - beğendiği uygulamalar ve markalar
   - varsayılan tema
   - logo fikirleri
2. 2–3 gerçekten farklı yön göster; tek yönün varyasyonlarını değil.
3. Yönleri görsel olarak göster. Kullanıcıya claude.ai artifact'ı mı yerel HTML sayfası mı tercih ettiğini sor.
4. İterasyon yap, sonra seçimleri kilitle.

ÇIKTILAR:
- docs/tasarim-sistemi.md, Türkçe: ilkeler, arayüz hareket dili, tipografi, renk, boşluk, yarıçap, gölge, hareket.
- Tek kaynaklı bir token dosyası; yerini kullanıcıyla kararlaştır.
- Kilitlenen kararlar için ADR'ler; docs/adr/'ye baktıktan sonra 0022'den başlayan ilk boş numaralarla.

BİTTİ:
- A6.1 tipografi ve logo yönü notu, A6.2 ve A6.3 kullanıcı tarafından onaylandı.
- Token'lar tek kaynak olarak var.
- docs/yol-haritasi.md §6'da yalnızca A6 satırı güncellendi.
- scripts/check.sh all yeşil.
- A6.4 (bileşenler) ve A6.5 (ekranlar) promptu docs/oturumlar/ altına yazıldı.

KURALLAR:
- Kendi dalında çalış; commit mesajları İngilizce.
- Push etme.
- Her indirmeden önce sor.
- spec/ ve crates/atelier-doc'a dokunma; A1.2 oturumu orada çalışıyor.
```
