# P1 · Pencere kompozisyonu deneyi: oturum promptu

> Hazırlandı: 2026-10-23. Bağımlılık: A0 (tamam). A1.1, P2 ve P3 ile paralel yürür; onların dosyalarına dokunmaz.

```
aurmotion (kod adı atelier) için paralel kol P1'i yap: pencere kompozisyonu deneyi.

Bu bir karar kapısı. Soru şu: Mac kabuğu Tauri 2 olarak mı kalacak, yoksa SwiftUI + AppKit'e mi geçecek? (ADR 0006)

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- docs/teknoloji-yigini.md §3
- docs/adr/0006-masaustu-tauri-react-yerli-yuzeyler.md
- docs/yol-haritasi.md'de yalnızca P1 satırları (§3 ve §6)

GÖREV:
Tek bir soruyu cevaplayan en küçük deneyi kur. Bir Tauri 2 penceresi yan yana şu iki görünümü gözle görülür hiçbir dikiş olmadan taşıyabiliyor mu?
- wgpu ile çizen yerli bir Metal görünümü (canlandırılmış düz bir renk yeter)
- React panelli bir web görünümü

Ölç ve kaydet:
- canlı yeniden boyutlandırmada titreme ya da yırtılma
- panel ile Metal görünümü arasında odak ve klavye yönlendirmesi
- fare ve trackpad girdisi (sıkıştırma, momentumlu kaydırma)
- katman sırası
- HiDPI davranışı
- yerli görünümde girdiden görüntüye gecikme (bütçe 16 ms)

Yer: Dosyaları oluşturmadan önce yeri benimle netleştir. Önerim: experiments/p1-window-composition/.
- apps/desktop açılmaz; o klasör bu kararı bekliyor.
- Deney kök Cargo ve pnpm workspace'lerine eklenmez. Kendi [workspace] tanımı ve kendi package.json'ı olur. Böylece kök Cargo.lock dosyasında başka oturumlarla çakışma çıkmaz.

KURALLAR:
- Her indirmeden önce sor: Tauri CLI, crate'ler, npm paketleri.
- Kendi dalında çalış; commit mesajları İngilizce.
- GitHub'a gönderme.
- Bitince docs/yol-haritasi.md §6'da yalnızca P1 satırını güncelle.

BİTTİ:
- docs/ altında Türkçe, ölçümlü bir rapor yazıldı.
- Mac kabuğu kararını veren bir ADR yazıldı; 0006'yı onaylar ya da yerini alır. Karar benimle birlikte verilir (⏸).
- scripts/check.sh all yeşil.

Sonunda kısa rapor ver: ölçümler, karar önerin, yapmadıkların.
```
