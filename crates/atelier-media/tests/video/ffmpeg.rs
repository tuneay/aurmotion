//! FFmpeg's decoders (libavcodec's `h264` and `prores`) and ffprobe read our files.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use atelier_media::{Codec, Encoder, Ffmpeg, MediaCode, ycbcr};

use crate::color::{delta_e2000, hex, rgb};
use crate::{
    BANDS, CODECS, FRAMES, HEIGHT, WIDTH, band_center, delta_e_bound, encode, format, frame,
};

fn run(program: &str, args: &[&str]) -> (Vec<u8>, String) {
    let out = Command::new(program).args(args).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{program} {args:?}: {stderr}");
    (out.stdout, stderr)
}

/// ffprobe's `key=value` lines for the first video stream (with every frame counted) and its
/// first frame.
fn probe(file: &Path) -> String {
    let file = file.to_str().unwrap();
    let (stream, _) = run(
        "ffprobe",
        &[
            "-v",
            "error",
            "-count_frames",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_name,profile,pix_fmt,width,height,r_frame_rate,nb_read_frames,\
             color_range,color_space,color_transfer,color_primaries,chroma_location,field_order",
            "-of",
            "default=noprint_wrappers=1",
            file,
        ],
    );
    let (first, _) = run(
        "ffprobe",
        &[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-read_intervals",
            "%+#1",
            "-show_entries",
            "frame=color_range,color_space,color_transfer,color_primaries",
            "-of",
            "default=noprint_wrappers=1",
            file,
        ],
    );
    let mut all = String::from_utf8(stream).unwrap();
    for line in String::from_utf8(first).unwrap().lines() {
        let _ = writeln!(all, "frame.{line}");
    }
    all
}

/// Every frame decoded to the stream's own sample layout: no conversion between the decoder and
/// us.
fn decode_planes(file: &Path, codec: Codec) -> Vec<u8> {
    let pix_fmt = codec.layout().pix_fmt();
    let (raw, _) = run(
        "ffmpeg",
        &[
            "-v",
            "error",
            "-i",
            file.to_str().unwrap(),
            "-f",
            "rawvideo",
            "-pix_fmt",
            pix_fmt,
            "-",
        ],
    );
    raw
}

/// The Y'CbCr samples at `(col, row)` of frame `n` in a raw decode.
fn sample(raw: &[u8], codec: Codec, n: usize, (col, row): (u32, u32)) -> (u16, u16, u16) {
    let luma = WIDTH as usize * HEIGHT as usize;
    let (cw, ch) = codec.layout().chroma_size(WIDTH, HEIGHT);
    let chroma = cw as usize * ch as usize;
    let bytes = if codec.layout().bits() > 8 { 2 } else { 1 };
    let at = |plane: usize, i: usize| {
        let o = (n * (luma + 2 * chroma) + plane + i) * bytes;
        if bytes == 2 {
            u16::from_le_bytes([raw[o], raw[o + 1]])
        } else {
            u16::from(raw[o])
        }
    };
    let (col, row) = (col as usize, row as usize);
    let crow = if ch == HEIGHT { row } else { row / 2 };
    let c = crow * cw as usize + col / 2;
    (
        at(0, row * WIDTH as usize + col),
        at(luma, c),
        at(luma + chroma, c),
    )
}

/// The definition of done's first half: both files decode from first frame to last without an
/// error, every frame there.
#[test]
fn both_codecs_decode_without_errors() {
    for codec in CODECS {
        let (file, record) = encode(codec, &format!("decode-{codec:?}"));
        let (_, stderr) = run(
            "ffmpeg",
            &[
                "-v",
                "error",
                "-xerror",
                "-err_detect",
                "explode",
                "-i",
                file.to_str().unwrap(),
                "-f",
                "null",
                "-",
            ],
        );
        assert_eq!(stderr, "", "{codec:?}");
        let probe = probe(&file);
        let want_frames = format!("nb_read_frames={FRAMES}");
        assert!(probe.contains(&want_frames), "{codec:?}: {probe}");
        assert!(
            probe.contains(&format!("width={WIDTH}\nheight={HEIGHT}")),
            "{probe}"
        );
        assert!(probe.contains("r_frame_rate=30/1"), "{probe}");
        assert!(probe.contains("field_order=progressive"), "{probe}");
        let expected = match codec {
            Codec::H264 => ["codec_name=h264", "profile=High", "pix_fmt=yuv420p"],
            Codec::ProRes422Hq => ["codec_name=prores", "profile=HQ", "pix_fmt=yuv422p10le"],
        };
        for e in expected {
            assert!(probe.contains(e), "{codec:?}: {e} not in {probe}");
        }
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
        for scope in ["", "frame."] {
            for tag in [
                "color_primaries=bt709",
                "color_transfer=iec61966-2-1",
                "color_space=bt709",
                "color_range=tv",
            ] {
                assert!(
                    probe.contains(&format!("{scope}{tag}")),
                    "{codec:?}: {scope}{tag} not in {probe}"
                );
            }
        }
        if codec == Codec::H264 {
            assert!(probe.contains("chroma_location=left"), "{probe}");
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
        let raw = decode_planes(&file, codec);
        let layout = codec.layout();
        let bits = layout.bits();
        let mut worst = (0.0f64, 0u32, [0.0; 3]);
        for n in 0..usize::try_from(FRAMES).unwrap() {
            for (i, &token) in BANDS.iter().enumerate() {
                let (y, cb, cr) = sample(&raw, codec, n, band_center(i));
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
        }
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
    assert_eq!(record.dither, "none (A3.1)");
    let (_, record) = encode(Codec::ProRes422Hq, "record-prores");
    assert!(
        record.encoder.starts_with("prores_ks (libavcodec "),
        "{}",
        record.encoder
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
