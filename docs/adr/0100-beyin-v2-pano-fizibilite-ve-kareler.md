# 0100. Beyin v2: pano, fizibilite kapısı ve kareler dönüşü

- **Durum:** Önerildi (beyin incelemesi oturumu; kabul A4.2b'nin ya da A4.3'ün, kurucunun devriyle)
- **Tarih:** 2026-10-25
- **Kaynak:** [`beyin-motion-designer-incelemesi.md`](../beyin-motion-designer-incelemesi.md) §1, §5, §6, §8.3

## Bağlam

Beynin ilk filmi (film-1) için kurucu "istediğimiz şeyle hiç alakası yok" dedi. A3.3'ün render'ı nedenini gösteriyor:
- Yönetmenin "film şeridi, mürekkep halka, fırça darbesi"si ekrana bej bir zemin, 44 px kodlar, bir "/" ve "=" karakterleri olarak çıktı.
- Linter filmi temiz buldu.

Bugünkü boru hattının dört eksiği var (ADR 0075):
- Plan yalnızca zaman ilişkisi taşıyor; mekân, ölçek, kamera ve taşınan nesne yok.
- Hiçbir adım bir nesnenin çizilip çizilemeyeceğini sormuyor; hareket tasarımcısı sessizce ikame ediyor.
- Hareket tasarımcısı kareyi hiç görmüyor; film derlendiği an bitmiş sayılıyor (`pendingFilm`).
- Ekrandaki veri bir kaynağa bağlı değil; film-1 hash kodlarını uydurdu.

Aynı motor ve aynı altı kurucuyla, bir tasarımcının sırasıyla yazılan film ilk derlemede kabul edildi ve okunuyor.

## Değerlendirilen seçenekler

- **A · Yalnızca direktifleri iyileştirmek.** Ucuz. Ama model çizilemeyen nesneyi yine ikame eder; kareyi görmediği için bunu bilemez. Direktif ölçülemeyen bir talimat olarak kalır.
- **B · Pano, fizibilite kapısı ve kareler.** Planın resim olarak yazılması, her öğenin bir çizim yoluna eşlenmesi, yazarın kendi karelerine bakması. Bedeli: çağrı başına bir iki tur, şema ve araç yüzeyi değişikliği.
- **C · Modelin serbest kod yazması** (Remotion benzeri, belgeyi atlayarak). Opus'un ham gücünü açar, ama belgeyi, ölçümü ve cerrahi düzenlemeyi kaybeder. ADR 0005 ve 0051 bunu dışarıda bıraktı.

## Karar

**B.** Dört parça:

1. **Pano (`Board`).** Sanat yönetmeninin stil karesi (direktifinin Output 3'ü) tipli bir çıktı olur. Her çekim için bir anahtar kare. Her öğe şunları taşır:
   - kimlik;
   - tür: yazı, nesne, veri ya da arayüz;
   - ne gösterdiği, filmin dilinde;
   - çizim yolu: yayımlanmış bir primitif, bir kodlu primitif adayı ya da sağlanmış bir varlık;
   - yeri: kanvas çizgileri, ADR 0088;
   - boyu: kanvas yüksekliğinin binde biri;
   - renk rolü (token) ve z sırası.

   Ayrıca çekimin çerçevesi (geniş, yakın, ölçek) ve kesmede taşınan öğe. Tip `atelier_perception::agent`'ta tanımlanır ve üretilir (ADR 0066).
2. **Fizibilite kapısı.** Çekirdek, panonun her öğesinin çizim yolunu kütüphaneye ve marka kitine karşı denetler. Eşlenmeyen öğe iki yoldan birine gider:
   - Yeniden sahnelenmek üzere yönetmene ya da sanat yönetmenine gerekçesiyle döner.
   - Bir kodlu primitif işi açar (A4.3).

   Kamera beyanı, belge kamerayı taşıyana kadar (3.3c) bağ sayılmaz.
3. **Kareler dönüşü (`frames`).** Hareket tasarımcısının beşinci aracı. Kareler yerel render'dan gelir; render WASM'da değil, ADR 0074'ün açık konusuyla aynı yolda. Dönüşün içeriği:
   - olay tabanlı föy: her hareketin başı, ortası, sonu ve her kesmenin iki yanı;
   - her föyle en az bir 1:2 kesit, çünkü küçültme ince deseni siliyor (inceleme §8.3).

   "Bitti" şunların hepsidir:
   - kabul;
   - linter'da hata yok;
   - panoyla fark tolerans içinde (telemetrinin sınır kutusu);
   - bir öz eleştiri turu: bilgi taşıyan bir bulgu ya da açık bir "değişiklik yok".

   Yazar şampiyonu seçmez (ADR 0053).
4. **Veri envanteri.** Yönetmen, filmin gösterebileceği veriyi kaynağıyla listeler. Kaynaklar şunlardır: brief, tablo varlığı (ADR 0089), ürün. Veri gibi görünen metin (sayı, hash, tarih, ad) bu envanterden gelir; gelmiyorsa çizilmez.

Dördü birlikte ölçülür: inceleme §7'nin kör A/B'si (v1 ↔ v2).

## Sonuçlar

- **Kazanç:**
  - Planlanan nesne ya çizilir ya da açıkça çizilemez denir: ikame sıfır.
  - Yazar kendi karesini görür.
  - Mekân, zaman gibi ölçülür.
  - Uydurma veri kapıda durur.
- **Bedel:**
  - Rol ve şema başına yeni bir önbellek ön eki (ADR 0075).
  - Film başına bir iki çağrı ve görsel girdi [tahmin: v1'in 2,07 USD'sinin 2–3 katı].
  - `atelier-perception::agent`'ta yeni tipler ve kapılar.
  - Üç rol direktifinin sürümü artar (taslakları `directives/drafts/`).
  - Strict şemanın dilbilgisi sınırı (A4.2 bulgu 2): pano, çekim başına ayrı çağrıyla ya da `prune` ile sığdırılır.
- **Yeniden açma koşulu:** §7'nin önceden yazılmış kör A/B'sinde v2, v1'i yenemezse (Bradley–Terry aralığı eşitliği içeriyorsa) v2'nin parçaları tek tek ölçülür. Ölçülemeyen parça çıkarılır.
