# 0047. WGSL modülleri naga ile doğrulanır; yürütme A3.1'in shader düğümünde

- **Durum:** Kabul edildi (2026-10-24, kullanıcı onayı) · yürütme ve ABI [0071](0071-shader-dugumu-abi.md)
- **Tarih:** 2026-10-24
- **Kaynak:** [0028](0028-primitif-sozlesmesi-ve-hareket-kutuphanesi.md) §4, [0029](0029-kodlu-primitifler-birinci-sinif.md), [0046](0046-mantik-modulu-api-ve-yazim-aninda-derleme.md); [`render-mimarisi.md`](../render-mimarisi.md) §2 ("Shader" satırı); `crates/atelier-code/src/wgsl.rs`

## Bağlam

Kodlu bir primitifin `shader` modülü WGSL'dir (0028 §4). P5'in görevi, sözleşmenin denetimi ve doğrulamadır. Shader'ın render grafiğinde çalışması A3.1'in shader düğümünün işidir. P5'te çizim, mantığın `content` kanalındaki vektör yollarıyla yapılır (0046).

## Değerlendirilen seçenekler

- **Doğrulamayı wgpu'ya bırakmak:** `create_shader_module` GPU'da hata verir. Ama doğrulama render anına kayar; sözleşme denetimi GPU'suz koşmalı.
- **naga ile doğrulamak:** wgpu'nun kendi ön yüzü; kilit dosyasında zaten 30.0.1 sürümüyle var. Yeni indirme gerekmez. wgpu ile aynı sürümde kalır, yani GPU'nun kabul edeceğiyle aynı dil.

## Karar

- **`validate_wgsl(kaynak, giriş)`:**
  - UTF-8 olmalı.
  - `naga::front::wgsl` ile ayrışır; `Validator`, `ValidationFlags::all()` ve **boş yeteneklerle** doğrular. Uzantı yeteneği yoktur.
  - Giriş adı ya bir giriş noktası ya da bir fonksiyon olmalı.
  - Her hata `shader` koduyla ve naga'nın raporuyla döner.
- **naga =30.0.1**, yalnızca `wgsl-in`. wgpu ile birlikte yükseltilir.
- **`verify(sözleşme)`:** Her modül için dosya var mı ve hash tutuyor mu bakar. WGSL'i doğrular. Mantık modülünün derlenmiş JS'i giriş noktasını dışa aktarıyor mu denetler. Yayımlanmış her kodlu primitif için bir test bunu koşturur.
- **Yürütme A3.1'de.** Shader düğümünün ABI'si (girdiler, mantığın değerlerinin geçişi, belirlenimcilik) o adımın kararıdır. Yalnızca shader'dan oluşan bir primitif P5'te değerlendirilmez: `entry` koduyla reddedilir ve mesajı A3.1'i adlandırır.

## Sonuçlar

- **Kazanç:**
  - Sözleşme denetimi GPU'suz koşar; bozuk WGSL kabul hattında yakalanır.
  - Dil, wgpu'nun kabul ettiğiyle aynı sürümdedir.
- **Bedel:** P5'te shader çalışmaz. Gradyan, gürültü ve ışık gibi piksel içerik A3.1'i bekler.
- **Yeniden açma koşulu:** A3.1'in shader düğümü; yetenek ya da uzantı isteyen bir shader.
