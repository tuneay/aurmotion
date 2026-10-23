# 0018. Kısıt dili: fark kısıtları ve en erken çözüm

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı). [`cekirdek-mimari.md`](../cekirdek-mimari.md) §4'teki "Cassowary sınıfı çözücü" önerisinin yerini aldı. §2 örneğindeki `en_yakın`, ileri yapıştırma (`sonraki`) oldu; belge v0.4'te güncellendi.
- **Tarih:** 2026-10-23
- **Kaynak:** [`spec/03-kisit-dili.md`](../../spec/03-kisit-dili.md), [0002](0002-niyet-belgesi.md)

## Bağlam

Niyet belgesi anahtar kare değil kısıt saklar; anahtar kareleri zaman çözücü üretir (0002). `cekirdek-mimari.md` §4 bunun için şunu öneriyordu: sürekli kısıtlar için Cassowary sınıfı bir çözücü, ardından ayrık bir vuruş yapıştırma geçişi.

Şartnamenin ihtiyacı şunlar:
- **Küçük bir dil:** sıralama, örtüşme, en kısa süre (okuma süresi), vuruşa yapıştırma, elle sabitleme.
- **Belirlenimcilik:** Aynı belge masaüstünde, senkron sunucusunda ve render işçisinde aynı zamanlara çözülmeli.
- **Açıklanabilirlik:** Çelişkili ya da döngüsel kısıtlar kullanıcıya açıklanabilmeli. Bu, 0002'nin yazılı bedelidir.

## Değerlendirilen seçenekler

- **Cassowary** (artımlı simpleks, güçlü ve zayıf kısıtlar):
  - Genel doğrusal ilişkiler ve yumuşak tercihler yazılabilir.
  - Ama kayan noktalıdır ve ε toleransı ister.
  - Eşit güçlü çözümler arasındaki seçim uygulamaya bırakılır.
  - Yumuşak kısıtlar çelişkiyi raporlamak yerine sessizce çözer.
  - Çelişkinin açıklaması ek iş ister.
- **Fark kısıtları** (`b − a ≥ c` ve `b − a = c`) **ve en erken çözüm:**
  - Gerekli dilin tamamı bu biçime sığar.
  - Kesin rasyonel aritmetikle çözülür.
  - Çözüm matematikle tanımlı ve tektir: olurlu çözümler minimum altında kapalıdır.
  - Çelişki, pozitif ağırlıklı bir döngüdür. Basit bir döngü indirgenemez bir açıklamadır: gösterilen her kısıt suçun parçasıdır.
- **Genel doğrusal ya da tam sayılı programlama:** Bu dil için gereksiz derecede güçlüdür, dış bir çözücüye bağımlılık getirir ve belirlenimciliği o çözücüye bırakır.

## Karar

**Kısıt dili fark kısıtlarıdır.** Çözüm şöyle tanımlanır:
- Her çapa, `film.start`'tan en uzun yolun ağırlığını alır; yani her şey olabildiği kadar erken olur.
- Vuruşa yapıştırma, zaman sırasıyla ve yalnızca ileri doğru uygulanır.
- Çelişki, en az kenarlı pozitif döngü olarak raporlanır; her kenarda kaynakları ve öneriler bulunur.

Kabul edilmiş her belge durumu çözülebilirdir; çelişki üreten kayıt reddedilir. Ayrıntı: `spec/03-kisit-dili.md`.

## Sonuçlar

- **Kazanç:**
  - Sonuç bir algoritmanın değil, bir tanımın ürünüdür. Her ev sahibi aynı zamanları ve aynı kare indekslerini bit bit hesaplar.
  - Çelişkinin açıklaması bedavadır: bir döngü. Yapay zekâ, reddedilen yamasının nedenini zaman, eleman ve ölçümle alır.
  - Çözücü küçük ve test edilebilirdir; artımlı en uzun yol algoritmaları 100 ms hedefine uygundur.
- **Bedel:**
  - **Oranlı ilişki yok:** "iki anın ortası", "%80'e sıkıştır". Ortayı editör ya da yapay zekâ hesaplar ve `offset` yazar. Süre varyantı ayrı bir dal ve yeniden çözümdür.
  - **Yumuşak tercih yok:** Tutuş açıkça yazılır; çelişirse rapor gelir.
  - **"En yakın vuruş" yok:** En erken çözümde bir çapa geriye çekilemez. Daha erkene oturtmak içeriği kısaltmaktır, yani bir tasarım kararıdır.
  - **Açgözlü yapıştırma:** Yapıştırılmış çapalar negatif bir aralıkla birbirine bağlıysa, daha geç bir çözüm varken `snap_blocked` raporlanabilir. Rapor düzeltilebilir bir açıklama verir.
- **Yeniden açma koşulu:** A1.3–A4 boyunca gerçek filmlerde bu sınırlardan biri tekrar tekrar engel olursa: oranlı ilişki, yumuşak tercih ya da yapıştırma. O zaman fark kısıtı çekirdeği korunarak üstüne bir katman değerlendirilir.
