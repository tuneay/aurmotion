# Öneriler

Bu klasör **karar değil, öneri** taşır. Araştırma ve düşünme oturumlarının çıktıları burada durur; kullanıcı onaylayana kadar hiçbir belgeyi, ADR'yi ya da yol haritasını bağlamaz.

Kurallar:
- Her öneri belgesi tarih ve konu adıyla adlandırılır: `YYYY-AA-konu.md`.
- Benimsenmesi önerilen kararlar **numarasız taslak ADR** olarak yanına yazılır: `taslak-adr-<konu>.md`. Numara, kullanıcı onayından sonra koordinasyon oturumunda verilir ve dosya `docs/adr/` altına taşınır.
- İddialar kanıt düzeyiyle yazılır: ölçüm, standart, öneri, görüş (`FELSEFE.md` ilke 3).
- Onaylanan öneri ilgili belgeye işlenir, ADR'si numaralanır, en son yol haritası güncellenir (`docs/adr/README.md`, "Sıra"). Bu klasördeki dosya değişmez; başına "işlendi" notu düşülür.

| Belge | Konu | Durum |
|---|---|---|
| [`2026-10-mimari-sicrama.md`](2026-10-mimari-sicrama.md) | Claude'un yazdığı kodun motora bağlanması; 5–10 kat için yedi öneri | İşlendi, 2026-10-24: ADR [0051](../adr/0051-film-yazim-sdk.md)–[0054](../adr/0054-iraksama-kapisi.md); `mimari.md` v0.4, `cekirdek-mimari.md` §6 ve §12.8, `cozumler.md`, `direktif-mimarisi.md`, `veri-mimarisi.md` §5.1, `spec/README.md`; yol haritasına A1.5 ve A4.0 |
| [`2026-10-is-akislari.md`](2026-10-is-akislari.md) | Kullanıcı iş akışları: niyet belgesi üzerinde deterministik akışlar, sunulabilecek hizmetler, kuran ve çalıştıran ayrımı, korkuluklar | Öneri; onaylanmadı, kurucu inceliyor (2026-10-25) |
