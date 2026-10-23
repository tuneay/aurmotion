# 0008. Yapay zekâ beyni bulutta, motor masaüstünde

- **Durum:** Kabul edildi
- **Tarih:** 2026-10-23
- **Kaynak:** [`cekirdek-mimari.md`](../cekirdek-mimari.md) §6, §12.6 ve §12.7, [`direktif-mimarisi.md`](../direktif-mimarisi.md)

## Bağlam

Direktifler en değerli varlığımız; masaüstü uygulamasına gömülürlerse kopyalanabilirler. Bunun yanında:
- Prompt önbellekleme, kullanım ölçümü ve faturalama tek merkezde yapılmalı.
- Model ve direktif iyileştirmeleri, uygulama güncellemesi beklemeden herkese ulaşmalı.

## Karar

- **Masaüstünde:** Motor ve arayüz.
- **Bulutta:** Yapay zekâ orkestrasyonu: ajanlar, direktifler, eleştirmenler, şampiyon/rakip döngüsü. Bunlar TypeScript ile `services/api-brain` altında yazılır.
- **İletişim:** Motor Claude'u doğrudan çağırmaz; beyinle konuşur.
  - Motor gönderir: telemetri, hareket şartnamesi, seçili kareler.
  - Beyin döner: komut dizileri, öneri dalları.
- **Çevrimdışı yapay zekâ yok.** Elle düzenleme, önizleme ve yerel render çevrimdışı tamamen çalışır.
- **MCP / ajan erişimi S3'te gelir.** Komut API'si zaten tek ve tipli olduğu için dışarı açmak kolaydır.
- **Açık nokta:** Claude erişim yolu (doğrudan Claude API ya da Claude Platform on AWS) faturalama ve kurumsal tercihlere göre seçilecek. Kodda fark yok.

## Sonuçlar

- **Kazanç:**
  - Direktifler korunur.
  - Önbellek bütün kullanıcılar için ortaktır.
  - İyileştirmeler anında herkese ulaşır.
- **Bedel:**
  - Yapay zekâ özellikleri bağlantı ister.
  - Bulut maliyeti ve gecikmesi bizim sorumluluğumuzdadır.
