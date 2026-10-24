//! The CRF watch's measurement (ADR 0040, ADR 0055, ADR 0064): `text-frame.json`'s first
//! second through libx264 at every CRF asked for, and through ProRes 422 HQ and ProRes 4444,
//! with the arguments `atelier-media` uses (ADR 0040) except the quality setting under test.
//! The frames go in as our own Y'CbCr planes (ADR 0041), so the only conversion in the loop
//! is the codec's. For each encoding: the bit rate, and the first frame's luma on the edge
//! pixels against our frame (the codec's error) and against the CPU reference (all of it), in
//! 8-bit luma codes.
//!
//! ```text
//! cargo run --release -p atelier-engine --example crf_sweep -- [crf=6,8,10,12,14] [out=<dir>]
//! ```
//!
//! ProRes 4444 takes 4:4:4 samples; FFmpeg upsamples our 4:2:2 chroma for it and leaves luma
//! alone, so its luma error is the encoder's, its chroma not measured here.

#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "a measurement run from the shell: a panic is its failure, stdout its report"
)]

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use atelier_doc::parse_document;
use atelier_engine::reference::reference;
use atelier_media::{Ffmpeg, Layout, Planes, TAGS, X264_THREADS, ycbcr};
use atelier_render::{Assets, Renderer, compile};

const TEXT: &[u8] = include_bytes!("../tests/frames/text-frame.json");
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf"
);
const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
/// The first second: 30 frames at 30 fps.
const FRAMES: i64 = 30;

/// One encoding under test.
struct Trial {
    name: String,
    layout: Layout,
    /// The codec's own arguments, between the input and the output pixel format.
    codec: Vec<String>,
    /// The output pixel format and container.
    pix_fmt: &'static str,
    container: &'static str,
    extension: &'static str,
}

fn trials(crfs: &[u32]) -> Vec<Trial> {
    let mut out: Vec<Trial> = crfs
        .iter()
        .map(|crf| Trial {
            name: format!("H.264 CRF {crf}"),
            layout: Layout::Yuv420p8,
            codec: [
                "-c:v",
                "libx264",
                "-profile:v",
                "high",
                "-preset",
                "slow",
                "-crf",
                &crf.to_string(),
                "-threads",
                &X264_THREADS.to_string(),
                "-g",
                "60",
            ]
            .map(str::to_owned)
            .to_vec(),
            pix_fmt: "yuv420p",
            container: "mp4",
            extension: "mp4",
        })
        .collect();
    out.push(Trial {
        name: "ProRes 422 HQ".into(),
        layout: Layout::Yuv422p10,
        codec: ["-c:v", "prores_ks", "-profile:v", "hq"]
            .map(str::to_owned)
            .to_vec(),
        pix_fmt: "yuv422p10le",
        container: "mov",
        extension: "mov",
    });
    out.push(Trial {
        name: "ProRes 4444".into(),
        layout: Layout::Yuv422p10,
        codec: ["-c:v", "prores_ks", "-profile:v", "4444"]
            .map(str::to_owned)
            .to_vec(),
        pix_fmt: "yuv444p10le",
        container: "mov",
        extension: "mov",
    });
    out
}

/// `atelier-media`'s arguments (ADR 0040) with `trial`'s codec in place of the shipped one.
fn arguments(trial: &Trial, raw: &Path, out: &Path) -> Vec<String> {
    let tags = [
        "-color_primaries",
        TAGS.primaries,
        "-color_trc",
        TAGS.transfer,
        "-colorspace",
        TAGS.matrix,
        "-color_range",
        TAGS.range,
    ];
    let mut a: Vec<String> = [
        "-hide_banner",
        "-nostats",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        trial.layout.pix_fmt(),
        "-video_size",
        &format!("{WIDTH}x{HEIGHT}"),
        "-framerate",
        "30/1",
    ]
    .iter()
    .chain(&tags)
    .map(|s| (*s).to_owned())
    .collect();
    if trial.layout == Layout::Yuv420p8 {
        a.extend(["-chroma_sample_location", "left"].map(str::to_owned));
    }
    a.extend(["-i".to_owned(), raw.to_str().unwrap().to_owned()]);
    a.extend(trial.codec.iter().cloned());
    a.extend(["-pix_fmt", trial.pix_fmt].map(str::to_owned));
    a.extend(tags.map(str::to_owned));
    if trial.layout == Layout::Yuv420p8 {
        a.extend(["-chroma_sample_location", "left"].map(str::to_owned));
    }
    a.extend(
        [
            "-field_order",
            "progressive",
            "-fflags",
            "+bitexact",
            "-flags:v",
            "+bitexact",
            "-map_metadata",
            "-1",
        ]
        .map(str::to_owned),
    );
    if trial.container == "mp4" {
        a.extend(["-movflags", "+faststart+write_colr"].map(str::to_owned));
    }
    a.extend(["-f", trial.container, "-y"].map(str::to_owned));
    a.push(out.to_str().unwrap().to_owned());
    a
}

/// The mean and largest difference of two luma planes over `edge` pixels, in 8-bit codes.
fn luma_error(a: &Planes, b: &Planes, edge: &[bool]) -> (f64, f64) {
    let scale = f64::from(1u32 << (a.layout.bits() - 8));
    let (mut sum, mut max, mut n) = (0.0, 0.0f64, 0u32);
    for (i, _) in edge.iter().enumerate().filter(|(_, e)| **e) {
        let e = f64::from(a.y[i].abs_diff(b.y[i])) / scale;
        sum += e;
        max = max.max(e);
        n += 1;
    }
    (sum / f64::from(n.max(1)), max)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |key: &str| {
        args.iter()
            .find_map(|a| a.strip_prefix(key).and_then(|v| v.strip_prefix('=')))
    };
    let crfs: Vec<u32> = value("crf")
        .unwrap_or("6,8,10,12,14")
        .split(',')
        .map(|v| v.parse().unwrap())
        .collect();
    let out_dir = PathBuf::from(value("out").unwrap_or("target/tmp/crf-sweep"));
    std::fs::create_dir_all(&out_dir).unwrap();

    let doc = parse_document(TEXT).unwrap();
    let mut assets = Assets::new();
    assets.insert(std::fs::read(FONT).unwrap_or_else(|e| panic!("{FONT}: {e}")));
    let solution = atelier_solver::solve(&doc).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let ffmpeg = Ffmpeg::system().unwrap();
    println!(
        "{} ({}); {FRAMES} frames of text-frame.json; edge px of frame 0; luma in 8-bit codes",
        ffmpeg.version, ffmpeg.libavcodec
    );

    // The frames once, as 16-bit codes.
    let frames: Vec<Vec<u16>> = (0..FRAMES)
        .map(|n| {
            let scene = atelier_eval::evaluate(&doc, &solution, n).unwrap();
            let graph = compile(&scene, &assets).unwrap();
            renderer.render(&graph).unwrap().rgb16()
        })
        .collect();
    let scene = atelier_eval::evaluate(&doc, &solution, 0).unwrap();
    let graph = compile(&scene, &assets).unwrap();
    let exact = reference(&graph);
    let edge_px = exact.edge.iter().filter(|e| **e).count();

    for trial in trials(&crfs) {
        // Our planes in the trial's layout, to a raw file.
        let raw = out_dir.join(format!("{}.yuv", trial.layout.pix_fmt()));
        let mut file = std::fs::File::create(&raw).unwrap();
        for frame in &frames {
            file.write_all(&ycbcr(frame, WIDTH, HEIGHT, trial.layout).unwrap().bytes())
                .unwrap();
        }
        drop(file);
        let out = out_dir.join(format!(
            "{}.{}",
            trial.name.replace(' ', "-").replace('.', ""),
            trial.extension
        ));
        let status = Command::new("ffmpeg")
            .args(arguments(&trial, &raw, &out))
            .stdin(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "{}: ffmpeg failed", trial.name);
        // Bits over the clip's one second.
        let bytes = u32::try_from(std::fs::metadata(&out).unwrap().len()).unwrap();
        let kbit = f64::from(bytes) * 8.0 / 1e3;
        let decoded = ffmpeg
            .decoder(&out, trial.layout)
            .unwrap()
            .sized(WIDTH, HEIGHT)
            .next_frame()
            .unwrap()
            .unwrap();
        let ours = ycbcr(&frames[0], WIDTH, HEIGHT, trial.layout).unwrap();
        let reference_planes = ycbcr(&exact.rgb16(), WIDTH, HEIGHT, trial.layout).unwrap();
        let encoder = luma_error(&decoded, &ours, &exact.edge);
        let total = luma_error(&decoded, &reference_planes, &exact.edge);
        let raster = luma_error(&ours, &reference_planes, &exact.edge);
        println!(
            "{}: {kbit:.0} kbit/s; decoded against our frame mean {:.2} max {:.2}; against the \
             reference mean {:.2} max {:.2}; our frame against the reference mean {:.2} max \
             {:.2} ({edge_px} edge px)",
            trial.name, encoder.0, encoder.1, total.0, total.1, raster.0, raster.1
        );
    }
}
