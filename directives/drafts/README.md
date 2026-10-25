# directives/drafts/: önerilen direktif sürümleri (taslak)

> Beyin incelemesi oturumu, 2026-10-25 ([`docs/beyin-motion-designer-incelemesi.md`](../../docs/beyin-motion-designer-incelemesi.md) §4–§5, [ADR 0100](../../docs/adr/0100-beyin-v2-pano-fizibilite-ve-kareler.md)). **Karar değil, taslak.** Kabul A4.2b'nin (önerilen adım) ya da A4.3'ün direktif sürümüyle, direktif CI'ından geçerek verilir (ADR 0065).

`loadSet` yalnızca `constitution.md`, `craft/*.md` ve `roles/*.md`'yi okur. Bu klasör sete girmez: set hash'i, rol sürümleri ve ajan kimlikleri değişmedi, direktif testleri yeşil.

## Dosyalar

| Taslak | Yerine geçtiği | Ne değişiyor |
|---|---|---|
| `craft/staging.md` (`craft-staging@1`) | yeni | Sahneleme zanaatı, karar sırasıyla: anahtar görüntü önce; yalnızca motorun çizdiğini çiz, ikame yok; elindeki veriyi göster; ızgara, ölçek ve odak; zaman ızgarası ve okuma pencereleri betikten önce; bağ bir nesnedir; bitti demeden bak |
| `roles/motion-designer.md` (`@2`) | `roles/motion-designer.md` (`@1`) | Pano girdisi; ikame yerine fizibilite notu; veri envanteri; beşinci dönüş olarak kareler. Ortalanmış başlık arketipini öğreten örnek yerine nesneden başlayan, ekseni nesneden alan, sebep ve sonucu bir vuruş arayla veren bir örnek. A4.2'nin üç açığı kapanır: `f.lock` yok, `f.palette`'in imzası örnekli, `noUnusedLocals` söylenir. "Bugün çizilemeyenler" listesi; film-1'den kötü örnek |
| `roles/director.md` (`@2`) | `roles/director.md` (`@1`) | Veri envanteri (Output 0); rotalar ekrandaki nesneleri ve çizilebilirliklerini söyler; çekim listesine çerçeve ve nesne olarak bağ; "resim, cümle değil", "kelimenin içinde sahnele", "motorun yapamadığını planlama"; fizibilite notunu okuma |
| `roles/art-director.md` (`@2`) | `roles/art-director.md` (`@1`) | Stil karesi tipli bir pano olur (ADR 0100): her öğenin türü, gösterdiği, çizim yolu, yeri, boyu, renk rolü; filmin ızgarası ve yazı ölçeği; çizim yolu olmayan öğe işaretlenir |
| `fixtures/motion-designer-example.ts` | `fixtures/motion-designer-example.ts` | Taslağın kod bloğu, bayt bayt (bugünkü testin kuralı). `tsc` temiz, kabul hattı kabul ediyor (belge `b380b133…`, bu oturumda ölçüldü) |

## Benimseme adımları (ölçüldü: geçici bir sette)

1. Dosyaları yerlerine taşı: `craft/staging.md`, `roles/*.md`, `fixtures/motion-designer-example.ts`.
2. Geçici sette bilinmeyen kural kodu 0, kaynaksız sayı 0; rol bölümleri sırasında.
3. **Kalan iki iş:**
   - `checkSet` eleştirmen, editör ve yargıç için `craft-staging` pinini ister. Üçü de `craft-staging@1`'i pinler ve sürümleri artar (`critic@2`, `editor@2`, `judge@2`), ya da sahneleme zanaatının yalnız üç role ait olduğu bir katman kuralı yazılır. İlki önerilir.
   - `test/set.test.ts`:
     - Setin beklenen listesi 13 dosya ve yeni sürümlerle güncellenir.
     - Rol başına pin sayısı 7 olur.
     - Hareket tasarımcısının yüzey listesinden `f.lock(` çıkar: motor ajanın kilidini reddediyor (A4.2 raporu §5.1), test bugün o çelişkiyi zorunlu kılıyor.
4. Direktif CI'ı model yazarla koşar (ücretli, koordinatör üzerinden kurucu onayı). Cırcır `improved` ya da `tied` okunur; `tied` kanıt değildir, karar inceleme §7'nin kör karşılaştırmasıdır.
5. Beyin tarafı:
   - `ENGINE_FACTS`'in kilit cümlesi direktife geçtiği için kalkabilir.
   - Kart 11 primitifi ve "bugün çizilemeyenler" listesini taşır (`services/api-brain/src/agents/context.ts`).
   - Pano ve kareler dönüşü ADR 0100'ün işi.
