# Taslak ADR. Hakem protokolü: kör, iki sıralı, yazarı görmeyen, çapraz aileli, kalibrasyon kapılı; istatistiksel güç önceden yazılır

- **Durum:** Taslak öneri, numarasız. Kullanıcı onayıyla numara alır ve `docs/adr/` altına taşınır.
- **Tarih:** 2026-10-24
- **Kaynak:** [`2026-10-mimari-sicrama.md`](2026-10-mimari-sicrama.md) §4 Ö4; `FELSEFE.md` ilke 1, 3, 10; `docs/mimari.md` §3.5–§3.6; `docs/cozumler.md` Y7; `docs/direktif-mimarisi.md` §4

## Bağlam

Cırcır kuralı (ilke 1) hakemin yönünde döner: hakem yanlıysa sistem yanlış yöne "ilerler". Yanlılıklar ölçülmüş durumda: konum yanlılığı 15 yargıç ve 150 binden fazla değerlendirmede rastlantı değil, yargıca ve göreve göre değişken (Shi vd., IJCNLP-AACL 2025); öz tercih yanlılığı ArenaHard'da −%38 ile +%90 arasında (UDA, 2025); modeller kendi çıktılarını tanıyıp kayırıyor (Panickssery vd., 2024). Bizim durumumuz en kötüsü: yazar ve yargıç aynı model. Mitigasyonsuz hakem kendi yazdığına benzeyeni seçer; bu ev slop'unun ödüllendirilmesidir (Y13).

## Değerlendirilen seçenekler

- **Mutlak puan:** Güvenilmez; `mimari.md` §3.5 zaten ikili karşılaştırmayı seçmiş.
- **Tek sıralı ikili karşılaştırma, aynı bağlam:** Konum ve öz tercih yanlılığına açık.
- **Protokol:** Aşağıdaki yedi kural. Önerilen.

## Karar (öneri)

1. **Kör ve iki sıralı.** Her çift A–B ve B–A sorulur; kararlar uyuşmazsa berabere (Y7.1). Yargıç hangisinin yeni olduğunu bilmez.
2. **Yazarı görmeyen yargıç.** Yargıç betiği, istemi ve yazarın gerekçesini görmez; yalnızca render'ı (kontak föyü, klip), telemetriyi ve brief'i görür; taze bağlamda çalışır.
3. **Çapraz aile.** En az bir yargıç farklı model ailesinden ya da sürümünden. Aile seçimi ADR 0008'in "Claude erişim yolu" açık noktasıyla birlikte kararlaşır.
4. **Çapalı rubrik.** Her boyut bir emsal karesine bağlı; boyutlar `mimari.md` §3.5'teki gibi, "marka varlığı" ve "görünür iz sayısı" dahil. Her eleştiri `zaman + eleman + ölçüm + öneri` taşır (ilke 10); taşımayan eleştiri sayılmaz.
5. **Kalibrasyon kapısı.** Altın set (emsal A/C çiftleri, kendi çıktılarımız, slop müzesi) üzerinde insan sıralamasıyla uyum eşiği (Kendall τ, eşik ilk deneyde kararlaşır). Eşiği geçmeyen eleştirmen sürümü yayına girmez (direktif CI).
6. **Bradley–Terry.** Şampiyon/rakip kararı tek maça değil, çiftler havuzundan tahmin edilen güce ve belirsizlik aralığına dayanır. Aralıklar örtüşüyorsa karar "yetersiz kanıt"tır; cırcır dönmez.
7. **Güç önceden yazılır.** Bir fark iddiası için gereken bağımsız karşılaştırma sayısı (α = 0,05 çift yönlü, güç 0,80; binom testi, normal yaklaşım): %60'a %40 için ≈ 194; %65'e %35 için ≈ 85; %70'e %30 için ≈ 47. Kuzey yıldızı testi (A4.4) ve kapalı beta testleri (A10) bu sayılarla tasarlanır; altında kalan test "ön bulgu" olarak etiketlenir.

## Sonuçlar

- **Kazanç:**
  - Cırcırın yönü ölçülür hale gelir; "daha iyi" iddiası kanıt düzeyi taşır.
  - Ev slop'una karşı yapısal savunma.
  - İnsan paneli maliyeti doğru yere harcanır: kalibrasyon ve kuzey yıldızı.
- **Bedel:**
  - Yargıç çağrısı iki katına çıkar; çapraz aile ikinci sağlayıcı ister.
  - İnsan paneli kurulumu ve tekrarlanabilirliği.
  - Kalibrasyon setinin kendisi bakım ister; her yeni emsal ve her kazanan çıktı sete girer.
- **Yeniden açma koşulu:** Taze bağlamlı yargıç ile yazarla aynı bağlamdaki yargıç arasında ilk deneyde anlamlı fark çıkmazsa 2. kural gevşetilebilir; konum çevirme oranı %5'in altındaysa iki sıra yerine rastgele sıra yeterli sayılabilir.

## İlk deney

50 çift: 20'si emsal kütüphanesinden (A ve C çıtalı aynı tür anlar), 30'u kendi erken çıktılarımız. Her çift iki sırayla, iki yargıç kurgusu. Ölçüm: insanla uyum, konum çevirme oranı, öz tercih farkı. Maliyet: ~200 çağrı, 5 tasarımcılık bir panel.
