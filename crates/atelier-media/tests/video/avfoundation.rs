//! Apple's decoder reads our files (macOS only): `avfoundation.swift`, compiled with `swiftc`
//! into `target/tmp/`. It decodes every frame, reports the tags AVFoundation reads, and shows
//! the bands as a color-managed player on an sRGB display would.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::color::{delta_e2000, hex};
use crate::{BANDS, CODECS, FRAMES, band_center, delta_e_bound, encode};

/// The helper, built once per test run.
fn helper() -> &'static Path {
    static HELPER: OnceLock<PathBuf> = OnceLock::new();
    HELPER.get_or_init(|| {
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("avfoundation");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/video/avfoundation.swift");
        let built = Command::new("swiftc")
            .args(["-O", "-suppress-warnings"])
            .arg(&source)
            .arg("-o")
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "swiftc: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        out
    })
}

#[test]
fn apples_decoder_reads_every_frame_our_tags_and_our_colors() {
    for codec in CODECS {
        let (file, _) = encode(codec, &format!("avf-{codec:?}"));
        let mut args = vec![file.to_str().unwrap().to_owned(), (FRAMES - 1).to_string()];
        for i in 0..BANDS.len() {
            let (x, y) = band_center(i);
            args.extend([x.to_string(), y.to_string()]);
        }
        let out = Command::new(helper()).args(&args).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success(), "{codec:?}: {text}");
        let line = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(&format!("{key} ")))
                .unwrap_or_else(|| panic!("{codec:?}: no {key} in {text}"))
                .to_owned()
        };
        let fourcc = match codec {
            atelier_media::Codec::H264 => "avc1",
            atelier_media::Codec::ProRes422Hq => "apch",
        };
        assert_eq!(line("codec"), fourcc);
        assert_eq!(line("primaries"), "ITU_R_709_2");
        assert_eq!(line("transfer"), "IEC_sRGB");
        assert_eq!(line("matrix"), "ITU_R_709_2");
        if codec == atelier_media::Codec::H264 {
            assert_eq!(line("full_range"), "0");
        }
        assert_eq!(line("status"), "completed");
        assert_eq!(line("frames"), FRAMES.to_string());
        let pixels: Vec<&str> = text.lines().filter(|l| l.starts_with("pixel ")).collect();
        assert_eq!(pixels.len(), BANDS.len(), "{text}");
        for (p, token) in pixels.iter().zip(BANDS) {
            let shown = u32::from_str_radix(p.rsplit(' ').next().unwrap(), 16).unwrap();
            let de = delta_e2000(hex(token), hex(shown));
            assert!(
                de < delta_e_bound(codec),
                "{codec:?}: #{token:06x} shows as #{shown:06x}, ΔE {de}"
            );
        }
    }
}
