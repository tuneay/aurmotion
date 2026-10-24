//! The first film as video (A2.3): every frame rendered on the GPU, encoded by FFmpeg, decoded
//! by FFmpeg's own decoders. The decoders' finer checks (tags on every codec, brand color,
//! Apple's decoder) are in `atelier-media`'s tests; this one proves the engine's path end to
//! end. FFmpeg must be installed; without it the test fails.

use std::path::{Path, PathBuf};
use std::process::Command;

use atelier_engine::{VideoRendered, film_frames, render_frame, render_video};
use atelier_media::{Codec, Ffmpeg, ycbcr};
use atelier_render::Renderer;

use crate::{assets, document};

fn video(codec: Codec, name: &str) -> (PathBuf, VideoRendered) {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.{}", codec.extension()));
    let doc = document();
    let mut renderer = Renderer::new().unwrap();
    let ffmpeg = Ffmpeg::system().unwrap();
    let frames = film_frames(&doc).unwrap();
    let made = render_video(&doc, frames, &assets(), &mut renderer, &ffmpeg, codec, &out).unwrap();
    (out, made)
}

fn run(program: &str, args: &[&str]) -> (Vec<u8>, String) {
    let out = Command::new(program).args(args).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{program} {args:?}: {stderr}");
    (out.stdout, stderr)
}

#[test]
fn the_first_film_decodes_whole_in_both_codecs() {
    let doc = document();
    assert_eq!(film_frames(&doc).unwrap(), 0..60);
    for codec in [Codec::H264, Codec::ProRes422Hq] {
        let (file, made) = video(codec, &format!("first-film-{codec:?}"));
        let path = file.to_str().unwrap();
        let (_, stderr) = run(
            "ffmpeg",
            &[
                "-v",
                "error",
                "-xerror",
                "-err_detect",
                "explode",
                "-i",
                path,
                "-f",
                "null",
                "-",
            ],
        );
        assert_eq!(stderr, "", "{codec:?}");
        let (probe, _) = run(
            "ffprobe",
            &[
                "-v",
                "error",
                "-count_frames",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=nb_read_frames,width,height,color_transfer,color_primaries,color_space,\
                 color_range",
                "-of",
                "default=noprint_wrappers=1",
                path,
            ],
        );
        let probe = String::from_utf8(probe).unwrap();
        for want in [
            "width=1280",
            "height=720",
            "nb_read_frames=60",
            "color_transfer=iec61966-2-1",
            "color_primaries=bt709",
            "color_space=bt709",
            "color_range=tv",
        ] {
            assert!(probe.contains(want), "{codec:?}: {want} not in {probe}");
        }

        // The record: the frames, the codec as the output, the encoder and its settings.
        assert_eq!(made.report.frames, [0, 60]);
        assert_eq!(made.report.hashes.len(), 60);
        assert_eq!(made.report.render.output, codec.name());
        assert_eq!(made.video.frames, 60);
        let json = made.to_json().unwrap();
        assert!(json.contains("\"encoder\""), "{json}");
        std::fs::write(format!("{path}.render.json"), json).unwrap();

        // The paper in the corner of frame 0 comes back as the samples the engine's frame made.
        let mut renderer = Renderer::new().unwrap();
        let still = render_frame(&doc, 0, &assets(), &mut renderer)
            .unwrap()
            .frame;
        let ours = ycbcr(&still.rgb16(), 1280, 720, codec.layout()).unwrap();
        let (raw, _) = run(
            "ffmpeg",
            &[
                "-v",
                "error",
                "-i",
                path,
                "-frames:v",
                "1",
                "-f",
                "rawvideo",
                "-pix_fmt",
                codec.layout().pix_fmt(),
                "-",
            ],
        );
        let luma = match codec {
            Codec::H264 => u16::from(raw[5 * 1280 + 5]),
            Codec::ProRes422Hq => {
                let i = 2 * (5 * 1280 + 5);
                u16::from_le_bytes([raw[i], raw[i + 1]])
            }
        };
        assert_eq!(luma, ours.y[5 * 1280 + 5], "{codec:?}");
    }
}

/// Same document, same backend, same FFmpeg: the same file, byte for byte (ADR 0040).
#[test]
fn the_first_film_encodes_to_the_same_bytes_twice() {
    let (a, ra) = video(Codec::H264, "first-film-a");
    let (b, rb) = video(Codec::H264, "first-film-b");
    let (a, b) = (std::fs::read(a).unwrap(), std::fs::read(b).unwrap());
    assert_eq!(blake3::hash(&a), blake3::hash(&b));
    assert_eq!(ra, rb);
}
