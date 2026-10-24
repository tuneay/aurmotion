# 0033. CI'da GPU testleri yazılımsal Vulkan'da (Mesa lavapipe) koşar; asla atlanmaz

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı)
- **Tarih:** 2026-10-24
- **Kaynak:** [`render-mimarisi.md`](../render-mimarisi.md) §11, §12 ("Determinizm"); [`cekirdek-mimari.md`](../cekirdek-mimari.md) §7 ("Dürüst not"); `.github/workflows/ci.yml`

## Bağlam

GitHub'ın Linux makinelerinde GPU yok. A2.1'den itibaren testlerin bir kısmı GPU ister: determinizm, piksel anlamı, PNG. CI ile yerel çalıştırma aynı kontrolleri yapmalı (`scripts/check.sh`).

## Değerlendirilen seçenekler

- **Açık bir mesajla atlama:** Basit ve hızlı. Ama determinizm yalnızca yerelde ölçülür. Atlanan test kırılmayı gizler; bir gün atlama yolu her yerde açık kalabilir.
- **Yazılımsal Vulkan (Mesa lavapipe):** Gerçek bir Vulkan sürücüsü; wgpu ve Vello onun üstünde koşar. Determinizm CI'da da ölçülür. Bedeli bir `apt` paketi ve biraz süre.

## Karar

- CI'ın `rust` işi `mesa-vulkan-drivers`'ı kurar ve `WGPU_ADAPTER_NAME=llvmpipe` ile lavapipe'ı seçer.
- GPU testleri **atlanmaz.** Adaptör yoksa test başarısız olur ve nedenini söyler (`no_adapter`). Atlama yolu yazılmadı.
- Motor yalnızca birincil arka uçları kullanır: Metal, Vulkan, DX12. GL hiç seçilmez.
- Yerelde Metal kullanılır.
- Determinizm sözü **arka uç başınadır** (`cekirdek-mimari.md` §7). Metal'in ve lavapipe'ın kareleri birbirinden farklı olabilir; her biri kendi içinde bit bit tekrar eder. Altın kareler A2.4'te arka uç başına tutulur.

## Sonuçlar

- **Kazanç:**
  - Her commit'te determinizm iki arka uçta ölçülür: geliştiricinin Metal'i ve CI'ın Vulkan'ı.
  - Bulut çiftliğinin arka ucu Linux + Vulkan'dır (§11); CI ona yakın bir yolu sınar.
- **Bedel:**
  - CI'da paket kurulumu ve yazılımsal render süresi.
  - lavapipe gerçek bir GPU sürücüsü değildir; bir sürücü hatası CI'da görünmeyebilir. Gerçek GPU'lu sınama render çiftliği adımında (R2) gelir.
  - A2.1 push edilmedi; lavapipe'taki ilk koşu, ilk push'ta görülecek. Geçmezse bu kayıt yeniden açılır.
- **Yeniden açma koşulu:** GPU testlerinin süresi CI'ı belirgin biçimde yavaşlatırsa ya da Mesa'nın bir sürümü Vello'nun gölgelendiricilerini çalıştıramazsa.
