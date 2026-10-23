# P2 · Font doğrulama: oturum promptu

> Hazırlandı: 2026-10-23. Bağımlılık: A0 (tamam). A1.1, P1 ve P3 ile paralel yürür; onların dosyalarına dokunmaz.

```
aurmotion (kod adı atelier) için paralel kol P2'yi yap: font doğrulama. Metin render adımı (A2.2) bu adımda doğrulanan fontları kullanacak.

OKU (yalnızca bunlar):
- CLAUDE.md (zaten yüklü)
- docs/tipografi-stratejisi.md §2–§4 ve §7
- docs/adr/0011-serif-odakli-ofl-font-stratejisi.md
- docs/yol-haritasi.md'de yalnızca P2 satırları (§3 ve §6)

GÖREV:
1. Aileler: §3'teki 8 serif aile ile §4'teki sans ve mono aileler.
   - Önce aile listesini ve her ailenin resmi kaynağını (dökümhane ya da resmi depo) bana göster.
   - İndirmeler için tek seferde toplu onay iste: dosya, kaynak, boyut.
2. Her aile için §7'nin 1–4. adımlarını uygula:
   - resmi kaynak
   - lisans dosyası ve hash'i; lisansın gerçekten OFL olduğunu doğrula
   - Türkçe ve Latin Genişletilmiş-A glif kapsamı; bir betikle kontrol et (fontTools gibi bir paket gerekirse önce onay iste)
   - değişken eksenler ve aralıkları
3. Her aile için bir yazı ailesi kartı taslağı çıkar. Bugün doldurulabilen alanları doldur. §7'nin 5–7. adımları (test föyü, hareket testi, tasarımcı onayı) A2.2'ye bağlı; bunları kartta "bekliyor" diye işaretle.
4. Font dosyalarının ve kartların nerede duracağına, font dosyalarının git'e girip girmeyeceğine benimle birlikte karar ver. Kararı bir ADR'ye yaz; boyut ve lisans burada önemli.

KAPSAM DIŞI:
- crates/, spec/ ve A1.1'in dosyaları
- render; o A2.2'nin işi

KURALLAR:
- Her indirmeden önce onayımı al.
- Kendi dalında çalış; commit mesajları İngilizce.
- GitHub'a gönderme.
- Bitince docs/yol-haritasi.md §6'da yalnızca P2 satırını güncelle.

BİTTİ:
- Her aile için bir doğrulama kaydı var: kaynak URL, lisans hash'i, kapsam raporu, eksenler.
- Her aile için bir kart taslağı var.
- Depolama ADR'si yazıldı.
- scripts/check.sh all yeşil.

Sonunda kısa rapor ver: yaptıkların, yapmadıkların, sorunlu aileler.
```
