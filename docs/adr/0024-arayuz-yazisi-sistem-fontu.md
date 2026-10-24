# 0024. Arayüz yazısı: macOS sistem fontu (SF Pro, SF Mono), yalnızca işletim sistemi üzerinden

- **Durum:** Kabul edildi (kurucu kararı 2026-10-24)
- **Tarih:** 2026-10-24
- **Kaynak:** [`tasarim-sistemi.md`](../tasarim-sistemi.md) §4; [0011](0011-serif-odakli-ofl-font-stratejisi.md)'in SF Pro maddesini daraltır

## Bağlam

A6.1 ürünün kendi arayüz yazısını istiyordu. Gereksinimler:

- Türkçe glifler
- küçük boyda okunurluk
- zaman kodu için tablo rakamları
- değerler için bir mono yüz

Oturum promptu iki yolu açık bırakmıştı: `fonts/` altında doğrulanmış bir aile ya da sistem fontu. [0011](0011-serif-odakli-ofl-font-stratejisi.md) ve `CLAUDE.md` "SF Pro yok" diyordu. O madde, SF Pro'nun lisansının müşteri videolarında ve render çıktısında kullanıma izin vermemesinden doğmuştu (`TYP-10`).

## Değerlendirilen seçenekler

- **Hanken Grotesk + JetBrains Mono:** Logonun ailesi ve tutarlı. Ama Hanken'de ₺ yok; fiyat metni yedek font ister. Font dosyası pakete girer.
- **Schibsted Grotesk + Geist Mono:** ₺ ve Türkçe `locl` tam. Mac'te yabancı bir ses.
- **IBM Plex Sans + Plex Mono:** ₺ var, küçük boyda çok iyi. Plex Sans'ta Türkçe `locl` yok.
- **macOS sistem fontu, SF Pro + SF Mono:**
  - Mac'in kendi sesi; optik boylar ve izleme tablosu sistemden gelir.
  - Türkçe, ₺ ve tablo rakamı tam.
  - Font dosyası yok; işletim sistemi çizer.
  - Windows ve web'de görünüm değişir.

Tablo rakamı sekiz OFL adayında tarayıcıda ölçüldü; hepsinde vardı. Karar onlara bağlı kalmadı.

## Karar

Masaüstü arayüzü **macOS'in sistem fontunu işletim sistemi üzerinden** kullanır:

- **Paneller:** web görünümünde `system-ui` ve `ui-monospace`.
- **Yerli yüzeyler:** NSFont ve CoreText.

Sınırlar:

- **Font dosyası yok:** SF Pro ya da SF Mono dosyası depoya, uygulama paketine ya da bir sunucuya girmez. Apple'ın indirilebilir font paketi kullanılmaz.
- **Filmde yok:** SF Pro videoda, render çıktısında, dışa aktarımda, küçük resimde ya da pazarlama filminde kullanılmaz. `TYP-10` ve 0011'in video kütüphanesi kuralı aynen geçerlidir.
- **Logoda yok:** Kelime işareti Hanken Grotesk'tir ([0023](0023-logo-anahtar.md)).
- **Diğer platformlar:** Windows'ta ve web'de aynı token'lar o platformun sistem fontunu kullanır. Tip ölçeği aynı kalır.
- **Tip ölçeği:** [`packages/tokens`](../../packages/tokens/tokens.json)'tadır. Harf aralıkları Apple'ın boyuta göre izleme tablosundan alınır. Rakamlar her yerde tablo rakamıdır.

## Sonuçlar

- **Kazanç:**
  - Mac'te yerli ve üst düzey bir ses.
  - Lisans ve dağıtım yükü yok.
  - ₺, Türkçe ve tablo rakamı sorunu kalmıyor.
- **Bedel:**
  - Arayüz platformlar arasında piksel düzeyinde aynı değil.
  - Motorun çizdiği zaman çizelgesi yazıyı CoreText üzerinden çizmeli; bu A7'nin işidir.
  - `CLAUDE.md`'deki "SF Pro yok" kuralı "filmde ve logoda SF Pro yok" olarak daraldı.
- **Yeniden açma koşulu:**
  - Apple'ın sistem fontu kullanım koşulları değişirse.
  - Windows ya da web sürümü piksel düzeyinde aynı arayüz gerektirirse. O durumda doğrulanmış bir OFL aile pakete girer.
