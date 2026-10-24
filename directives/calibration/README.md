# Hakem kalibrasyon düzeneği

> [ADR 0053](../../docs/adr/0053-hakem-protokolu.md)'ün ilk deneyinin düzeneği: 50 çift, iki sıra, yazarı görmeyen yargıç, çapraz aile, Bradley–Terry, önceden yazılmış güç, kalibrasyon kapısı. Burada **kurulu ve testli**; koşturma A4.4'tedir. Karar: [ADR 0066](../../docs/adr/0066-ajan-semalari-direktif-ci-ve-kalibrasyon.md).

## Çiftlerin kaynağı

| Kaynak | Sayı | Nereden | Durum |
|---|---|---|---|
| Kütüphane | 20 | A çıtalı bir referansa karşı daha düşük çıtalı bir referans, aynı tür an: açılış, logo kilidi, UI demosu ([`pairs.ts`](pairs.ts) `libraryCandidates`) | Adaylar katalogdan deterministik üretilir (bugün 3 A × 5 B × 3 an = 45 aday); bir insan her seçilen çiftin pencerelerini ve brief'ini kırılımdan yazar, çift o zaman `ready` olur. Katalogda bugün C çıtalı referans yok; `tier` alanı C'yi de taşır |
| Kendi çıktılarımız | 30 | M2 denemeleri ve A4.2 çıktıları; her klip belge hash'i ve render hash raporuyla anılır | A4.2 ve A4.4 doldurur |

`plan` hazır çiftleri hedeflere kadar alır ve her kaynağın eksiğini (`shortfall`) raporlar; eksik varken set koşturulmaz, "ön bulgu" olarak etiketlenir (ADR 0053 §7).

## Yazar gizleme

Yargıcın gördüğü tip `JudgeView`dır (`packages/types/src/agent.ts`, Rust'tan üretilir): çiftin brief'i ve iki `ClipView` (kontak föyü hash'i, klip hash'i, **ölçüm** türünde hareket şartnamesi). Tipte yazar, betik, istem ya da gerekçe için alan yoktur; [`judge.ts`](judge.ts) `view` bir plan ya da eleştiri şartnamesini (yazarın sözlerini taşır) reddeder. Gizleme dikkatle değil yapıyla sağlanır; test, görünümün JSON'unda yazar sözcüklerinin bulunmadığını doğrular.

## İki sıra ve sonuç

Her çift `ab` ve `ba` sırasıyla sorulur; iki karar aynıysa sonuç odur, değilse **berabere** (`outcome`). `flipRate` konum çevirme oranıdır; ADR 0053'ün yeniden açma koşulu (%5'in altındaysa rastgele sıra yeter) bu sayıyla okunur. `crossFamily` kararların en az iki model ailesinden geldiğini doğrular.

## İstatistik

- **Bradley–Terry** ([`stats.ts`](stats.ts)): Hunter'ın MM algoritması; sonuç ortalaması 0 olan log-odds. Belirsizlik aralığı tohumlu bir bootstrap'tan (varsayılan 200 yeniden örnekleme) gelir; aynı tohum aynı aralığı verir. `decide`: rakibin aralığı şampiyonunkinin tamamen üstündeyse rakip; örtüşüyorsa **yetersiz kanıt**, cırcır dönmez (ADR 0053 §6).
- **Güç** (`samplesForPreference`): iki yönlü binom testi, normal yaklaşım, α = 0,05, güç 0,80. Test ADR 0053 §7'nin tablosunu formülden yeniden üretir: %60'a %40 için 194, %65'e %35 için 85, %70'e %30 için 47.
- **Kendall τ-b** (`kendallTau`): insan panelinin sıralamasıyla yargıcın sıralaması arasında, beraberlikler sayılarak.
- **Öz tercih** (`selfPreference`): yazarla aynı bağlamdaki yargıcın kendi klibini tercih oranı eksi taze bağlamdakinin oranı.

## Kalibrasyon kapısı

`calibrationGate` panelin ve yargıcın birlikte cevapladığı çiftler üstünde τ ve birebir uyum oranını verir. **Eşik ilk deneyde kararlaşır** (ADR 0053 §5); o güne kadar `threshold` `null`'dur ve kapı yalnızca ölçer, karar vermez. Eşik konunca eşiği geçmeyen eleştirmen ya da yargıç sürümü yayına girmez.

## Ölçülecekler (A4.4)

İnsanla uyum (τ), konum çevirme oranı, öz tercih farkı; maliyet ADR 0053'te (~200 çağrı, beş tasarımcılık panel).
