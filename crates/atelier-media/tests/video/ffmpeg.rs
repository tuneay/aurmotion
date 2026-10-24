//! FFmpeg's decoders (libavcodec's `h264` and `prores`) and ffprobe read our files.

use std::fmt::Write as _;
use std::path::Path;

use atelier_media::color::{delta_e2000, hex, rgb};
use atelier_media::{Codec, Encoder, Ffmpeg, MediaCode, Probe, ycbcr};

use crate::{
    BANDS, CODECS, FRAMES, HEIGHT, WIDTH, band_center, delta_e_bound, encode, format, frame,
};

fn probe(file: &Path) -> Probe {
    Ffmpeg::system().unwrap().probe(file).unwrap()
}

/// The Y'CbCr samples at `(col, row)` of a decoded frame.
fn sample(planes: &atelier_media::Planes, (col, row): (u32, u32)) -> (u16, u16, u16) {
    let (cw, ch) = planes.layout.chroma_size(WIDTH, HEIGHT);
    let (col, row) = (col as usize, row as usize);
    let crow = if ch == HEIGHT { row } else { row / 2 };
    let c = crow * cw as usize + col / 2;
    (
        planes.y[row * WIDTH as usize + col],
        planes.cb[c],
        planes.cr[c],
    )
}

/// The definition of done's first half: both files decode from first frame to last without an
/// error, every frame there.
#[test]
fn both_codecs_decode_without_errors() {
    for codec in CODECS {
        let (file, record) = encode(codec, &format!("decode-{codec:?}"));
        Ffmpeg::system().unwrap().decode_strictly(&file).unwrap();
        let probe = probe(&file);
        assert_eq!(probe.get("nb_read_frames"), FRAMES.to_string(), "{codec:?}");
        assert_eq!(probe.get("width"), WIDTH.to_string());
        assert_eq!(probe.get("height"), HEIGHT.to_string());
        assert_eq!(probe.get("r_frame_rate"), "30/1");
        assert_eq!(probe.get("field_order"), "progressive");
        let expected = match codec {
            Codec::H264 => ["h264", "High", "yuv420p"],
            Codec::ProRes422Hq => ["prores", "HQ", "yuv422p10le"],
        };
        for (key, want) in ["codec_name", "profile", "pix_fmt"]
            .into_iter()
            .zip(expected)
        {
            assert_eq!(probe.get(key), want, "{codec:?}: {key}");
        }
        assert_eq!(probe.timestamps.len(), usize::try_from(FRAMES).unwrap());
        assert_eq!(record.frames, FRAMES);
    }
}

/// The definition of done's second half: the tags are exactly ours, in the stream and on the
/// first frame (`render-mimarisi.md` §3, "Dosya etiketleri").
#[test]
fn the_decoder_reads_our_color_tags() {
    for codec in CODECS {
        let (file, record) = encode(codec, &format!("tags-{codec:?}"));
        let probe = probe(&file);
        for entries in [&probe.stream, &probe.first_frame] {
            for (key, want) in [
                ("color_primaries", "bt709"),
                ("color_transfer", "iec61966-2-1"),
                ("color_space", "bt709"),
                ("color_range", "tv"),
            ] {
                assert_eq!(
                    entries.get(key).map(String::as_str),
                    Some(want),
                    "{codec:?}: {key} in {entries:?}"
                );
            }
        }
        if codec == Codec::H264 {
            assert_eq!(probe.get("chroma_location"), "left");
        }
        assert_eq!(record.tags.transfer, "iec61966-2-1");
    }
}

/// Brand color fidelity in video (`render-mimarisi.md` §3): a token on a flat field decodes,
/// through the tags' meaning, to its own color, on every band of every frame.
/// - The encoder adds nothing: the decoded samples are exactly the planes we gave it.
/// - ΔE2000 stays under the codec's bound (ADR 0041); ProRes's 10 bits give the 8-bit code
///   back exactly.
///
/// The measurement is written to `target/tmp/brand-color.txt`.
#[test]
fn tokens_decode_to_their_own_codes() {
    let mut report = String::new();
    for codec in CODECS {
        let (file, _) = encode(codec, &format!("brand-{codec:?}"));
        let layout = codec.layout();
        let mut decoder = Ffmpeg::system()
            .unwrap()
            .decoder(&file, layout)
            .unwrap()
            .sized(WIDTH, HEIGHT);
        let bits = layout.bits();
        let mut worst = (0.0f64, 0u32, [0.0; 3]);
        let mut n = 0;
        while let Some(planes) = decoder.next_frame().unwrap() {
            for (i, &token) in BANDS.iter().enumerate() {
                let (y, cb, cr) = sample(&planes, band_center(i));
                let rgb16 = [16, 8, 0].map(|s| u16::try_from((token >> s) & 0xff).unwrap() * 257);
                let flat: Vec<u16> = (0..4).flat_map(|_| rgb16).collect();
                let ours = ycbcr(&flat, 2, 2, layout).unwrap();
                assert_eq!(
                    (y, cb, cr),
                    (ours.y[0], ours.cb[0], ours.cr[0]),
                    "{codec:?} frame {n}: the encoder changed #{token:06x}'s samples"
                );
                let got = rgb(y, cb, cr, bits);
                let de = delta_e2000(hex(token), got);
                if de > worst.0 {
                    worst = (de, token, got);
                }
                assert!(
                    de < delta_e_bound(codec),
                    "{codec:?} frame {n}: #{token:06x} → {got:?}, ΔE {de}"
                );
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "rounded and clamped to a byte"
                )]
                let code = got.map(|c| (c * 255.0).round().clamp(0.0, 255.0) as u32);
                let back = (code[0] << 16) | (code[1] << 8) | code[2];
                if codec == Codec::ProRes422Hq {
                    assert_eq!(back, token, "{codec:?} frame {n}");
                }
                if n == 0 {
                    let _ = writeln!(
                        report,
                        "{codec:?} #{token:06x} → #{back:06x} (Y'CbCr {y} {cb} {cr}), ΔE2000 {de:.4}"
                    );
                }
            }
            n += 1;
        }
        assert_eq!(n, FRAMES, "{codec:?}");
        let _ = writeln!(
            report,
            "{codec:?} worst over {FRAMES} frames: ΔE2000 {:.4} on #{:06x}\n",
            worst.0, worst.1
        );
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(dir.join("brand-color.txt"), report).unwrap();
}

/// The same frames, the same FFmpeg and the same settings give the same file, byte for byte
/// (render-mimarisi §12, "Determinizm", for the encoded file; A2.4 owns frame hashes).
#[test]
fn encoding_twice_gives_the_same_bytes() {
    for codec in CODECS {
        let (a, ra) = encode(codec, &format!("twice-a-{codec:?}"));
        let (b, rb) = encode(codec, &format!("twice-b-{codec:?}"));
        let (a, b) = (std::fs::read(a).unwrap(), std::fs::read(b).unwrap());
        assert_eq!(blake3::hash(&a), blake3::hash(&b), "{codec:?}");
        assert_eq!(ra, rb);
    }
}

#[test]
fn the_record_names_the_encoder_and_its_settings() {
    let (_, record) = encode(Codec::H264, "record-h264");
    assert!(
        record.encoder.starts_with("libx264 core "),
        "{}",
        record.encoder
    );
    assert!(
        record.ffmpeg.starts_with("ffmpeg version "),
        "{}",
        record.ffmpeg
    );
    assert!(
        record.libavcodec.starts_with("libavcodec "),
        "{}",
        record.libavcodec
    );
    assert!(record.arguments.contains(&"-crf".to_owned()));
    assert!(
        record
            .dither
            .starts_with("still blue noise at the rounding, three codes wide"),
        "{}",
        record.dither
    );
    let (_, record) = encode(Codec::ProRes422Hq, "record-prores");
    assert!(
        record.encoder.starts_with("prores_ks (libavcodec "),
        "{}",
        record.encoder
    );
    assert!(
        record.dither.starts_with("none: 10 bits"),
        "{}",
        record.dither
    );
}

#[test]
fn what_the_encoder_cannot_take_is_refused_by_name() {
    let ffmpeg = Ffmpeg::system().unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let mut odd = format(Codec::H264);
    odd.height = 719;
    let e = Encoder::start(&ffmpeg, odd, &dir.join("odd.mp4")).unwrap_err();
    assert_eq!(e.code, MediaCode::Size);
    let mut encoder =
        Encoder::start(&ffmpeg, format(Codec::ProRes422Hq), &dir.join("short.mov")).unwrap();
    let e = encoder.push(&frame(0)[..30]).unwrap_err();
    assert_eq!(e.code, MediaCode::Size);
    let e = encoder.finish().unwrap_err();
    assert_eq!(e.code, MediaCode::Encoder, "{e}");
    let e = Ffmpeg::at("/nonexistent/ffmpeg").unwrap_err();
    assert_eq!(e.code, MediaCode::NoFfmpeg);
}
