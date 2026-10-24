# apps/desktop

Masaüstü uygulaması (A2.6 görüntüleyicisi): Tauri 2 kabuğu, motorun tek Metal yüzeyde çizdiği tuval ve zaman çizelgesi, `packages/ui` bileşenleriyle React paneller. Kararlar: [ADR 0067](../../docs/adr/0067-apps-desktop-iskeleti-ve-kabuk-motor-koprusu.md) (iskelet, köprü, CI), [ADR 0068](../../docs/adr/0068-sunum-yolu-ve-bit-esitligi-sozlesmesi.md) (sunum yolu, bit eşitliği); kurallar [ADR 0019](../../docs/adr/0019-mac-kabugu-tauri-kalir.md). Ölçümler [`docs/a2.6-goruntuleyici-raporu.md`](../../docs/a2.6-goruntuleyici-raporu.md).

## Yapı

| Yer | İş |
|---|---|
| `src-tauri/src/bridge.rs` | Köprünün tipleri: `Projection`, `Command`, `Layout`; JSON Schema. `packages/types/src/desktop.ts` bundan üretilir |
| `src-tauri/src/engine.rs` | Motor iş parçacığı: belge açma (varlıklar BLAKE3 ile eşlenir; verilmeyenler belgenin yanında ve üst klasörlerdeki `fonts/` altında hash'le aranır), istenen kareler `render_frame` ile, küçük resimler |
| `src-tauri/src/cache.rs` | Kare önbelleği: kodlar, hash, kayıt; 1 GiB bütçe |
| `src-tauri/src/time.rs` | Zaman kodları, oynatma saati, `motion.drag` izleyicisi, vuruş kareleri |
| `src-tauri/src/layout.rs` | Pencere bölgeleri (§9), yaprağın tam sayı ölçeği, zaman çizelgesi geometrisi (§12.2), vuruş testi |
| `src-tauri/src/draw.rs` | Pencere durumundan dörtgenler ve metin koşuları |
| `src-tauri/src/present.rs`, `present.wgsl` | Tek pipeline: düz dörtgenler, kare (`Rgba16Uint`, `textureLoad`), metin örtüleri |
| `src-tauri/src/view.rs` | `SurfaceView`: `CAMetalLayer`, `CADisplayLink`, `presentsWithTransaction`, girdi, `hitTest:` (macOS) |
| `src-tauri/src/text.rs` | Sistem fontuyla metin: AppKit bitmap'i → örtü dokusu, önbellekli (macOS) |
| `src-tauri/src/shell.rs` | Tauri penceresi, kurulum, komutlar, projeksiyon, tick, sunum, ölçüm betiği (macOS) |
| `src-tauri/src/dialog.rs` | `NSOpenPanel` (macOS) |
| `src-tauri/src/telemetry.rs` | JSONL ölçüm günlüğü (`ATELIER_DESKTOP_LOG`) |
| `src/` | Panel: `app.tsx` (başlık çubuğu, sahneler, katmanlar ve özellikler, durum çubuğu), `bridge.ts` (olaylar ve komutlar), `app.css` (yerleşim, yalnızca token) |
| `measure/analyze.py` | Bir koşu günlüğünü özetler |
| `src-tauri/tests/presented.rs` | Bit eşitliği: üç belgenin her karesi |

## Komutlar

```bash
pnpm --filter @atelier/desktop build                     # paneli dist/ altına derler; cargo bunu gömer
cargo run -p atelier-desktop -- <belge.json> [varlık…]   # uygulamayı açar (macOS)
cargo test -p atelier-desktop                            # saf parçalar ve bit eşitliği (GPU gerekir)
apps/desktop/measure/run.sh play|scrub|seam <çıktı dizini> <belge.json> [varlık…]   # ölçüm koşuları, --release ikilisiyle
python3 -I apps/desktop/measure/analyze.py run.jsonl     # bir günlüğü özetler
```

Ölçüm düğmeleri (ortam değişkenleri): `ATELIER_DESKTOP_LOG=<dosya>` JSONL günlüğü; `ATELIER_DESKTOP_RUN=wait:2,play:8,scrub:4,stress:8,quit` betikli koşu; `ATELIER_DESKTOP_SEAM=1` pencere zemini ve web görünümünün sayfa altı eflatun, arkada siyah zemin penceresi (ekran kaydında dikiş sayımı, P1'in `seam.py`'si; `=window` yalnızca pencere zemini); `ATELIER_DESKTOP_DRAWABLES=2` drawable sayısı. Kabuktan başlatılan uygulama kendini öne alır: örtülü bir pencerenin katmanı bileştirilmez ve `presentedTime` vermez; `env` olayı pencerenin görünürlüğünü yazar, `analyze.py` sayar.

`cargo run` paneli bulamazsa (`dist/` yok) önce paneli derle. Geliştirme sunucusu (`pnpm --filter @atelier/desktop dev`, 3300) yalnızca paneli tarayıcıda görmek içindir; köprü olmadan boş projeksiyonu gösterir.

## Kurallar

- **Varlıklar hash'le bulunur, adla değil.** Verilen dosya belgedeki bir hash'e eşleşmezse adıyla reddedilir; verilmeyen varlık belgenin klasöründe ve üst klasörlerdeki `fonts/` altında (üç kat derin, gizli girdiler ve 64 MB üstü atlanır) hash'le aranır; bulunamayan sözle söylenir ve seçiciden açılan belge için seçici yeniden açılır. Tahmin yok.
- **Karenin tek kaynağı motordur.** Tuvaldeki kare `atelier_engine::render_frame`'in verdiği karedir; önbellek de odur. Önizleme için ayrı çizim yolu yazma. Bit eşitliği testi (`presented.rs`) cırcırdır.
- **Dört kural** (ADR 0019, ADR 0067): boyutlandırmada yüzey aynı Core Animation işleminde çizer; web görünümü ekran boyutunda ve sol üste sabit, iki eksende de boyutlanmaz, görünen boyut `layout` olayıyla panele gider ve panel `--visible-width`/`--visible-height`'a göre yerleşir; pencere ilk kare sunulup panel `ready` diyene kadar gizli; tuvalin üstüne HTML çıkmaz (yüzey panellerin üstündedir ve onların sütunlarında saydamdır).
- **Yeniden giren AppKit çağrıları:** kabuğun durumu borçken `with` atlar. Pencereyi kabuğun içinden boyutlandırma (betikli stres) `pending_frame` ile tick'in dışında yapılır; yoksa boyutlandırmanın eşzamanlı sunumu kabuğa ulaşmaz ve kare bayat kalır (ilk dikiş kaydı bunu gösterdi).
- **Her sayı bir token'dan.** Yerleşim, yarıçap, boşluk, tip ölçeği `atelier-tokens`'tan; panelde `tokens.css`. `test/rules.test.ts` panelin CSS'inde ham değer bırakmaz. Çerçevenin varsayılan yayı yok: oynatma kafası `motion.drag`'tir.
- **Köprü tipleri Rust'ta.** Yeni alan `bridge.rs`'e girer; `scripts/check.sh types` TypeScript'i yeniler ve bayatsa kırmızı olur. Panelde elle tip yok, `any` yok.
- **Paneller `packages/ui` bileşenleriyle.** Yeni bir bileşen gerekirse `packages/ui`'ye, aynı kurallarla. Arayüz yazısı sistem fontu; büyük harf yok; renk yalnızca durumda.
- **Yüzeyde metin sistem fontundan**, AppKit ve CoreText üzerinden; font dosyası pakete girmez (ADR 0024). Filmin fontları belgenin varlıklarıdır.
- **Ana iş parçacığı.** Kabuğun durumu `shell::with` ile alınır; meşgulken (AppKit'in yeniden giren çağrısı) atlanır. Tauri komutları `run_on_main_thread` ile gelir.
- **`unsafe` yalnızca AppKit, Core Animation ve Metal sınırında**, `// SAFETY:` yorumuyla; `lib.rs` izni yalnızca macOS'ta verir.
- **Ölçüm değişmez sayılar koymaz:** süreler ve sayımlar `telemetry`'ye yazılır, `analyze.py` özetler, rapor sayıları oradan alır.

## Bilinçli sınırlar (A7.1'e bırakılanlar)

Klipler, anahtar kareler, dalga formu, işaretler, seçim, tutamaklar, araç hapı, alt pencereler; düzenleme, geri al, komut paleti; tuval zemini seçimi; doğrudan drawable'a render ve 10 bit drawable (R2).
