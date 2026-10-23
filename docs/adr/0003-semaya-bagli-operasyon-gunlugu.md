# 0003. Şemaya bağlı, olay kaynaklı operasyon günlüğü (CRDT değil)

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §3 ve §12.2, [`veri-mimarisi.md`](../veri-mimarisi.md) §3

## Bağlam

Belge aynı anda kullanıcı, yapay zekâ ajanları ve ileride bir ekip tarafından düzenlenecek. Bunun için şunlar gerekli:
- yapay zekâ öneri dalları
- çevrimdışı çalışma
- deterministik yeniden oynatma
- durum hash'i

## Değerlendirilen seçenekler

- **Genel CRDT kütüphanesi:** Hazır birleşme mantığı sunar. Ama şemadan habersizdir: birleşmeden sonra anlamsal olarak geçersiz durumlar (kırık kısıt, döngü) üretebilir.
- **Kendi tipli, olay kaynaklı günlüğümüz** (Figma tarzı): Her operasyon şemaya ve çözücüye karşı doğrulanır.

## Karar

Kendi tipli, olay kaynaklı operasyon günlüğümüz:

- **Birleşme:** Özellik düzeyinde son yazan kazanır. Çocuk sıralaması kesirli indekslerle tutulur.
- **Sıralama:** Çevrimiçiyken sırayı sunucu verir (`seq`). Çevrimdışıyken yerel öncelikli çalışılır (hibrit mantıksal saat); bağlantı gelince bekleyen operasyonlar sunucu durumunun üstüne yeniden uygulanır.
- **Doğrulama:** Her operasyon, uygulanmadan önce şemaya ve çözücüye karşı doğrulanır. Geçersiz olan, gerekçesiyle reddedilir.
- **Hash:** Durum hash'i, kanonik kodlamanın BLAKE3 hash'idir.
- **Tek kod:** Senkron sunucusu (`services/sync`), masaüstüyle aynı `atelier-doc` crate'ini çalıştırır.
- **Kapsam:** İş birliği altyapısı ilk günden vardır; çok kullanıcılı arayüz S2'de gelir.

## Sonuçlar

- **Kazanç:**
  - Birleşmeden sonra geçersiz durum oluşmaz.
  - Yeniden oynatma ve hash deterministiktir.
  - Öneri dalları doğal olarak taşınır.
- **Bedel:**
  - Birleşme, yeniden uygulama, tekrar engelleme (idempotency) ve anlık görüntü kodunu biz yazar ve test ederiz. A1.2'nin bitti tanımında özellik tabanlı test ve fuzzing bu yüzden var.
  - Çevrimdışıyken reddedilen operasyonlar kullanıcıya gösterilmelidir.
