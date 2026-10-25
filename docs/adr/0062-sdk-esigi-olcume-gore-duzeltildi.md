# 0062. Film yazım SDK'sının eşiği ölçüme göre düzeltildi: hacim cırcırla korunur, asıl ölçüt düzeltme döngüsü

- **Durum:** Kabul edildi (2026-10-24, kullanıcı kararı: deney raporunun A yolu). Yeniden açma koşulu A4.2'nin ölçümüyle kapandı: [0076](0076-duzeltme-dongusu-deneyi-ve-0051in-akibeti.md) (2026-10-25; §3'ün ölçütü ikinci ölçümde tuttu, §4 tetiklenmedi)
- **Tarih:** 2026-10-24
- **Kaynak:** [0051](0051-film-yazim-sdk.md) (yeniden açma koşulu), [`a4.0-sdk-deney-raporu.md`](../a4.0-sdk-deney-raporu.md) §3–§6, [0058](0058-film-yazim-sdk-bicimi.md), [0059](0059-kabul-hatti-kablolamasi-ve-sdk-yuvarlak-yolculugu.md); [`oneriler/2026-10-mimari-sicrama.md`](../oneriler/2026-10-mimari-sicrama.md) §4 Ö1

## Bağlam

0051, SDK'yı şu koşulla kabul etmişti: ilk deneyde SDK ham operasyona göre çıktı token'ını 3 kat altına indirmez ya da deneme sayısını düşürmezse karar yeniden açılır. Koşulun sayıları Ö1'in ölçülmemiş iki tahmininden geliyordu (14,7 KB belge dosyası, 2–3 KB SDK). A4.0 ölçtü: beş örnek belge için SDK, okunur ham batch'e karşı baytta 2,26×, token tahmininde 1,91×; sıkışık batch'e karşı 1,27× ve 1,53×. Deneme sayısı iki biçimde de 1; yazar belgeleri bildiği için ölçülemedi. Değişmez düzyazı payı %12, yani 3× yapısal olarak mümkündü; fark SDK'nın alan adlarını belgenin sözcükleriyle, varsayılansız yazmasından (0058 §3, §5). Koşul tetiklendi; karar kurucuya soruldu.

## Değerlendirilen seçenekler

- **A. Eşiği ölçüme göre düzelt:** SDK birincil arayüz kalır; hacim bir cırcırla korunan ikincil ölçüt olur; asıl ölçüt düzeltme döngüsüdür ve A4.2'de ölçülür.
- **B. 0051'i yeniden aç:** ham operasyon birincil kalır, SDK köken kaydı ve test aracı olur. Claude'un biçimi olmayan arayüzde ısrar; Ö1'in düzeltme döngüsü iddiası sınanmadan düşer.
- **C. Önce ölçümü genişlet:** gerçek tokenizer ve brief'ten yazım deneyi, karar sonra. SDK kullanıma girer ama kararı belirsiz kalır; A4.1 direktifleri hangi biçime yazacağını bilmez.

Kullanıcı A'yı seçti (2026-10-24).

## Karar

1. **SDK birincil arayüzdür.** 0051'in 1–9. maddeleri olduğu gibi kalır; yalnızca yeniden açma koşulu bu kayıtla değişir. Direktifler (A4.1) ve beyin servisi (A4.2) niyet belgesini SDK betiğiyle yazar.
2. **Hacim cırcırla korunur, hedef değil.** Ölçülen oranlar tabandır: beş örnek belgenin toplamında, aynı düzenekle (`packages/sdk/experiment/`, token tahmini kuralı raporun §2'sinde), SDK okunur ham batch'e karşı baytta en az 2,2×, token tahmininde en az 1,9×; sıkışık batch'e karşı en az 1,2× ve 1,5×. Bir SDK değişikliği bu oranları düşüremez; `packages/sdk/test/density.test.ts` bunu denetler. Oranlar yükselirse taban yükseltilir (FELSEFE ilke 1). Kanıt düzeyi: bayt [ölçüm], token [tahmin].
3. **Asıl ölçüt düzeltme döngüsüdür** ve A4.2'nin bitti tanımına girer: aynı brief ve aynı 10 düzenleme isteği, ajan belgeyi görmeden, (a) ham operasyon ve (b) SDK betiği olarak; ölçülenler kabul hattına kadar deneme sayısı, yama boyutu, hareket şartnamesi farkı, duvar saati. SDK deneme sayısını düşürmez ya da yama doğruluğunu bozarsa 0051 **o zaman** yeniden açılır.
4. **Gerçek tokenizer A4.2'de.** Beyin servisi Claude API'sini zaten çağırır; `count_tokens` o hatta ölçülür, yeni bağımlılık gerekmez. Tahmin kuralı o güne kadar iki biçime aynı uygulanan bir vekildir.
5. **Yoğunluk kazanımları belgenin sözcüklerini bozmadan aranır** (0058 §3 kalır): sözleşmenin tek `text_role`'üne izin verdiği primitiflerde alanın sözleşmeden okunması, ortak konum yardımcısı, zincirleme. Her biri cırcır testine karşı ölçülür; varsayılan ya da kısaltılmış alan adı yoluyla yoğunluk aranmaz (0051 §4, FELSEFE "varsayılana güvenme").

## Sonuçlar

- **Kazanç:** Karar ölçülmemiş bir tahmine değil ölçüme bağlı; A4.1 ve A4.2 SDK'ya göre yazılabilir. Hacim gerilemesi testle yakalanır.
- **Bedel:** 0051'in asıl iddiası (düzeltme döngüsü) hâlâ ölçülmedi; A4.2'ye ertelendi. Eşik, ilk konulduğundan daha gevşek bir hacim sayısına indi; bu bilinçli ve yazılı.
- **Yeniden açma koşulu:** A4.2'nin düzeltme döngüsü deneyinde (3. madde) SDK deneme sayısını düşürmezse ya da yama doğruluğunu bozarsa. Ya da gerçek tokenizer, tahmin kuralının oranı 1,5×'ten fazla şişirdiğini gösterirse.
