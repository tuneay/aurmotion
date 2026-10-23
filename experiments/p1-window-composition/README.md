# P1 · Pencere kompozisyonu deneyi

Tek bir soruyu cevaplayan atılabilir deney: Bir Tauri 2 penceresi, wgpu ile çizen yerli bir Metal görünümünü ve bir React panelini yan yana, gözle görülür dikiş olmadan taşıyabilir mi? Rapor: [`docs/p1-pencere-kompozisyonu-raporu.md`](../../docs/p1-pencere-kompozisyonu-raporu.md).

Deney kök Cargo ve pnpm workspace'lerinin dışındadır. Kendi `[workspace]`'i, `Cargo.lock`'u, `pnpm-workspace.yaml`'ı ve `pnpm-lock.yaml`'ı vardır. Ürün koduna taşınmaz.

## Yapı

- `src/canvas.rs`: `CAMetalLayer` destekli `NSView` (`P1MetalView`). wgpu, katmanın drawable dokusuna çizer; drawable'ı deney kendisi alır ve sunar. Böylece `presentsWithTransaction` ve `MTLDrawable.presentedTime` kullanılabilir.
- `src/canvas.wgsl`: Test deseni. Bir aygıt pikseli yeşil kenar, ızgara, imleç artısı ve canlandırılmış koyu ton. Hiçbir şey eflatun (magenta) değildir: Pencere arka planı eflatundur. Ekranda eflatun bir piksel, iki yüzeyin de çizmediği bir boşluk demektir.
- `src/main.rs`: Tauri kurulumu. `log_event` ve `focus_canvas` komutları.
- `ui/`: React paneli. Odak, klavye, tekerlek ve jest olaylarını yerli günlüğe yollar.
- `analyze.py`: Bir koşu günlüğünü (`runs/<zaman>.jsonl`) özetler.

## Derleme

```bash
cd experiments/p1-window-composition/ui && pnpm install --frozen-lockfile && pnpm build
cd .. && cargo build --release
```

## Ortam değişkenleri

| Değişken | Etki |
|---|---|
| `P1_AUTORUN=1` | Sentetik gecikme (4 sn), sync açık boyutlandırma (8 sn), sync kapalı boyutlandırma (8 sn), çıkış |
| `P1_SYNC=0` | Boyutlandırmada eşzamanlı çizim kapalı başlar (`s` ile aynı) |
| `P1_TALL_WEBVIEW=1` | Önlem: web görünümü ekran yüksekliğinde, üste sabit; pencere onu kırpar |
| `P1_OPEN_POPOVER=1` | 2 sn sonra HTML popover'ı JavaScript ile açar (katman sırası görüntüsü için) |
| `P1_NO_WEBVIEW=1` | Kontrol koşulu: web görünümü gizli, tuval tüm pencerede |
| `P1_NO_VSYNC=1` | `CAMetalLayer.displaySyncEnabled = NO` |
| `P1_DRAWABLES=2` | `maximumDrawableCount` |
| `P1_STRESS_EVERY=n` | Programatik boyutlandırmada pencereyi her n karede bir değiştir |

## Tuvaldeki tuşlar

Tuval odaktayken:
- `s`: Boyutlandırmada eşzamanlı çizimi aç ya da kapat. Varsayılan: açık.
- `r`: 8 saniyelik programatik boyutlandırma.
- `Tab`: Odağı web paneline ver.

Sağ tık yerli bağlam menüsünü açar.

## El protokolü (yaklaşık 4 dakika)

1. ⌘⇧5 → "Tüm Ekranı Kaydet" → Kaydet.
2. Uygulamayı başlat: `./target/release/p1-window-composition`.
3. **Boyutlandırma:**
   - Sağ alt köşeden 10 sn hızlı, 10 sn yavaş sürükle.
   - Tuvale tıkla, `s`'ye bas (sync kapanır), 10 sn daha sürükle, `s`'ye tekrar bas.
4. **Trackpad:**
   - Tuvalin üstünde 5 kez sıkıştır-aç, 5 kez iki parmakla fırlatarak kaydır (momentum).
   - Aynısını paneldeki listenin üstünde yap.
5. **Odak ve klavye:**
   - Tuvale tıkla, `abc` yaz.
   - Paneldeki metin kutusuna tıkla, `xyz` yaz, ⌘A ⌘C ⌘V dene.
   - Tuvale tıkla ve `Tab`'e bas, sonra yaz.
   - "Focus canvas" düğmesine bas ve `q` yaz.
6. **Katman sırası:**
   - Tuvale sağ tıkla (yerli menü).
   - Paneldeki açılır listeyi aç (yerli seçim penceresi).
   - "HTML popover"a bas.
7. **Gecikme:** Fareyi ya da trackpad'i tuvalin üstünde 10 sn hızlıca daireler çizerek gezdir. Artının imleçten ne kadar geride kaldığına bak.
8. ⌘Q, kaydı durdur.
