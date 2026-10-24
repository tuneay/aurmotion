//! Apple's decoder reads our files (macOS only): `atelier_media::avfoundation`'s helper,
//! compiled with `swiftc` into `target/tmp/`. It decodes every frame, reports the tags AVFoundation reads, and shows
//! the bands as a color-managed player on an sRGB display would.

use atelier_media::avfoundation::apple_read;
use atelier_media::color::{delta_e2000, hex};

use crate::{BANDS, CODECS, FRAMES, band_center, delta_e_bound, encode};

#[test]
fn apples_decoder_reads_every_frame_our_tags_and_our_colors() {
    for codec in CODECS {
        let (file, _) = encode(codec, &format!("avf-{codec:?}"));
        let points: Vec<(u32, u32)> = (0..BANDS.len()).map(band_center).collect();
        let read = apple_read(
            &file,
            FRAMES - 1,
            &points,
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")),
        )
        .unwrap();
        let fourcc = match codec {
            atelier_media::Codec::H264 => "avc1",
            atelier_media::Codec::ProRes422Hq => "apch",
        };
        assert_eq!(read.codec, fourcc);
        assert_eq!(read.primaries, "ITU_R_709_2");
        assert_eq!(read.transfer, "IEC_sRGB");
        assert_eq!(read.matrix, "ITU_R_709_2");
        if codec == atelier_media::Codec::H264 {
            assert_eq!(read.full_range, "0");
        }
        assert_eq!(read.status, "completed");
        assert_eq!(read.frames, FRAMES);
        assert_eq!(read.pixels.len(), BANDS.len());
        for (&shown, token) in read.pixels.iter().zip(BANDS) {
            let de = delta_e2000(hex(token), hex(shown));
            assert!(
                de < delta_e_bound(codec),
                "{codec:?}: #{token:06x} shows as #{shown:06x}, ΔE {de}"
            );
        }
    }
}
