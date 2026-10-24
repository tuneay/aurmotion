# Font kütüphanesi

Çekirdek OFL kütüphanesinin (katman A) doğrulama kayıtları ve yazı ailesi kartları. Strateji: [`docs/tipografi-stratejisi.md`](../docs/tipografi-stratejisi.md). Depolama kararı: [ADR 0020](../docs/adr/0020-font-dosyalari-depo-disinda.md).

Durum özeti: [`INDEX.md`](INDEX.md).

## Ne nerede

| Yol | Ne | Git'te mi |
|---|---|---|
| `manifest.json` | Her aile: resmi depo, sabit commit, dosya yolu, boyut, SHA-256 | Evet, elle yazılır |
| `<aile>/OFL.txt` ya da `LICENSE.*` | Ailenin lisans dosyası, upstream'deki haliyle | Evet |
| `<aile>/*.ttf` | Font dosyaları | **Hayır**, `fetch.py` indirir |
| `<aile>/verification.json` | Doğrulama kaydı: kaynak, lisans, kapsam, eksenler, metrikler | Evet, üretilir |
| `<aile>/card.md` | Yazı ailesi kartı. İşaretler arasındaki blok üretilir; geri kalanı elle yazılır | Evet |
| `INDEX.md` | Tüm ailelerin özet tablosu | Evet, üretilir |
| `_tools/` | `fetch.py` (yalnızca standart kitaplık), `verify.py` (fontTools) | Evet |

Üretilen dosyalar elle düzenlenmez; `verify.py` yeniden çalıştırılır.

## Komutlar

```bash
python3 -I fonts/_tools/fetch.py                # manifestteki fontları indirir, boyut ve SHA-256 doğrular
python3 -I fonts/_tools/fetch.py fraunces       # yalnızca bir aile
```

`verify.py` fontTools ister. Sürüm ve hash `_tools/requirements.txt`'te sabit; depo dışında bir sanal ortama kurulur:

```bash
python3 -m venv "$TMPDIR/atelier-fonts" && "$TMPDIR/atelier-fonts/bin/pip" install --require-hashes -r fonts/_tools/requirements.txt
"$TMPDIR/atelier-fonts/bin/python" -I fonts/_tools/verify.py
```

Çıktı deterministiktir: aynı dosyalarla yeniden çalıştırınca `git status` temiz kalır. Fark çıkıyorsa ya font değişmiştir ya da biri üretilen bir dosyayı elle düzenlemiştir.

## Motorda kullanım (A2.2)

- **Testler** fontu `fonts/<aile>/` altından okur; dosya yoksa başarısız olur, atlanmaz. `scripts/check.sh rust` testlerin kullandığı aileleri (`TEST_FONTS`) önce `fetch.py` ile getirir ([ADR 0036](../docs/adr/0036-metin-sekillendirme-ve-text-1.md)).
- **Belgedeki varlık hash'i** dosyanın düz BLAKE3'üdür. Manifestteki SHA-256 indirmeyi doğrular; render kaydı BLAKE3'ü ve eksen değerlerini yazar.
- **Statik test föyü** (§7'nin 5. adımı) motorun kendisiyle çizilir:

```bash
cargo run --release -p atelier-engine --example type_sheet -- <çıktı klasörü> [aile…]
```

Föyün altında satır başına kılcal çizgi kalınlığı (px, 1,2 px eşiğinin altı işaretli) ve notlar (₺ yok, `locl` TRK yok) yazar.

## Yeni aile ya da sürüm eklemek

1. Resmi kaynağı belirle (dökümhane ya da tasarımcının deposu); indirme için kullanıcı onayı al.
2. Lisansı oku. `verify.py` lisans gövdesini OFL 1.1 metniyle karşılaştırır ve saklı font adlarını (RFN) çıkarır; OFL dışı bir lisans kütüphaneye giremez.
3. Dosyaları `manifest.json`'a commit, yol, boyut ve `shasum -a 256` çıktısıyla ekle; `fetch.py` ve `verify.py` çalıştır.
4. `card.md`'yi yaz: rol, karakter, hareket notu, eşleşme, notlar ve bekleyen alanlar. Sayıları elle yazma; üretilen bloğa bırak.

## Okurken dikkat

- **Türkçe kapsam:** Ç Ğ İ ı Ö Ş Ü ve şapkalı Â Î Û, 18 harf.
- **₺ (U+20BA):** Türkçe fiyat metni için ayrıca sayılır.
- **`locl` TRK ve f+i:** `liga` ile f+i ligatürü kuran ama Türkçe için `locl` taşımayan fontta ligatür i'nin noktasını gizleyebilir. Dizindeki "f+i riski" sütunu bunu gösterir; görsel kontrol A2.2 test föyündedir.
- **Varsayılan örnek:** Değişken fontların varsayılan örnekleri ailelere göre çok farklıdır. Örneğin Fraunces'te wght 900, Cormorant'ta 300. Motor her ekseni açıkça ayarlar.
- **RFN:** Saklı font adı (Plex, Source), değiştirilmiş bir sürümde kullanılamaz. Font alt kümelenip bir dışa aktarıma gömülecekse bu kural ayrıca kontrol edilir.
