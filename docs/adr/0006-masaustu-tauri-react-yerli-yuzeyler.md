# 0006. Masaüstü: Tauri 2 + React paneller + yerli GPU yüzeyleri

- **Durum:** Kabul edildi · P1 kapısı geçti, kurallar: [0019](0019-mac-kabugu-tauri-kalir.md)
- **Tarih:** 2026-10-23
- **Kaynak:** [`teknoloji-yigini.md`](../teknoloji-yigini.md) §3, [`cekirdek-mimari.md`](../cekirdek-mimari.md) §5

## Bağlam

Profesyonel bir yaratıcı araçta iki tür yüzey var:
- **Tuval ve zaman çizelgesi:** 4K, 60 fps, renk doğruluğu ve sıfır gecikme ister.
- **Paneller:** Hızlı tasarım iterasyonu ve erişilebilirlik ister.

Mac'te premium bir his bekleniyor. Windows ve web ileride gelecek.

## Değerlendirilen seçenekler

- **Tauri 2 + React paneller + yerli GPU yüzeyleri:** Motor aynı süreçte, Rust'ta. Paket küçük. Tek arayüz kod tabanı.
- **SwiftUI + AppKit:** Mac'te en yerli his. Ama Windows ve web gelince ikinci bir arayüz kod tabanı gerekir.
- **Electron:** Olgun. Ama Chromium uygulamayla gelir ve motora bir Node köprüsü gerekir.
- **Rust yerli arayüz çatıları** (GPUI, Slint, egui, iced): Hızlı, ama bileşen ekosistemi ve cila açısından henüz yetersiz.
- **Flutter, Qt:** Motorla, ekibin diliyle ve web'deki tekrar kullanımla uyumları daha zayıf.

## Karar

- **Kabuk:** Tauri 2.
- **Paneller:** React + TypeScript; React Aria Components üzerine kendi tasarım sistemimiz (A6).
- **Tuval ve zaman çizelgesi:** HTML değil. Rust motorunun doğrudan GPU'da (wgpu → Metal) çizdiği yerli yüzeyler.
- **Durum:** Belgenin sahibi Rust'tır. React, motorun yayımladığı tipli bir projeksiyona abone olur; her eylem tipli bir komuttur.
- **Karar kapısı (P1):** Pencere kompozisyonu deneyi gözle görülür hiçbir dikiş bırakmamalı: yeniden boyutlandırmada titreme, odak kayması ya da katman hatası olmamalı.
  - Kusursuz değilse Mac kabuğu SwiftUI + AppKit'e geçer.
  - Diğer yedekler: zaman çizelgesi web görünümünde Canvas/WebGPU ile çizilir; ya da Electron'a geçilir ve motor yerli bir Node eklentisi olarak bağlanır.

## Sonuçlar

- **Kazanç:**
  - Windows ve web için tek arayüz kod tabanı.
  - Rust → TypeScript tipli komut köprüsü.
- **Bedel:**
  - Pencere kompozisyonu riski.
  - Panellerin hissi, tasarım sistemi ve cila emeğiyle kapanmalı.
  - `apps/desktop`, P1 sonucu gelene kadar açılmaz.
- **Yeniden açma koşulu:** P1'in ölçümlü raporu. Sonuç yeni bir ADR'dir.
