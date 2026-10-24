# Öneriler

Bu klasör **karar değil, öneri** taşır. Araştırma ve düşünme oturumlarının çıktıları burada durur; kullanıcı onaylayana kadar hiçbir belgeyi, ADR'yi ya da yol haritasını bağlamaz.

Kurallar:
- Her öneri belgesi tarih ve konu adıyla adlandırılır: `YYYY-AA-konu.md`.
- Benimsenmesi önerilen kararlar **numarasız taslak ADR** olarak yanına yazılır: `taslak-adr-<konu>.md`. Numara, kullanıcı onayından sonra koordinasyon oturumunda verilir ve dosya `docs/adr/` altına taşınır.
- İddialar kanıt düzeyiyle yazılır: ölçüm, standart, öneri, görüş (`FELSEFE.md` ilke 3).
- Onaylanan öneri ilgili belgeye işlenir, ADR'si numaralanır, en son yol haritası güncellenir (`docs/adr/README.md`, "Sıra"). Bu klasördeki dosya değişmez; başına "işlendi" notu düşülür.

| Belge | Konu | Durum |
|---|---|---|
| [`2026-10-mimari-sicrama.md`](2026-10-mimari-sicrama.md) | Claude'un yazdığı kodun motora bağlanması; 5–10 kat için yedi öneri | Öneri, 2026-10-24 |
| [`taslak-adr-film-yazim-sdk.md`](taslak-adr-film-yazim-sdk.md) | Claude filmi TypeScript SDK ile yazar; kod operasyona derlenir; belge tek gerçek | Taslak |
| [`taslak-adr-kodlu-primitif-ciktilari.md`](taslak-adr-kodlu-primitif-ciktilari.md) | Kodlu primitife geometri, veri ve benzetim çıkışı; uzamsal düzen | Taslak |
| [`taslak-adr-hakem-protokolu.md`](taslak-adr-hakem-protokolu.md) | Kör, iki sıralı, yazarı görmeyen, kalibrasyon kapılı hakem; istatistiksel güç | Taslak |
| [`taslak-adr-iraksama-kapisi.md`](taslak-adr-iraksama-kapisi.md) | Rota çeşitliliği, ürün takası kapısı, portföy benzersizlik bekçisi | Taslak |
