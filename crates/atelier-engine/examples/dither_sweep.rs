//! The dither measurement (ADR 0069): ways to round the 8-bit planes, through the product's H.264
//! encoder (ADR 0040) and decoded by libavcodec.
//!
//! - `none`: round half up, the conversion before A3.1.
//! - `tpdf`: triangular white noise of ±1 code before rounding, new every frame.
//! - `white`: a uniform white threshold one code wide, new every frame.
//! - `blue`: blue-noise thresholds one code wide (`atelier_media::dither`), at a new offset
//!   every frame; `blue_still`: at one offset for every frame.
//! - `blue_still_gentle`: one code wide, only where the source changes by at most a code per
//!   pixel within 5 × 5 px (slow gradients; edges and flat areas round).
//! - `blue_still_2`: two codes wide, where the source changes within 5 × 5 px.
//! - `shipped`: `atelier_media::dither::Dither`, three codes wide, where the source changes.
//!
//! For each: visible bands after encoding (the banding gate, ADR 0057) on slow ramps at several
//! sizes and lengths, and on a ramp crossed by two bars; the bit rate; the brand-color gate's
//! center pixel on a lattice of colors, before and after the codec (ADR 0041's bound is 1.56
//! for 8 bits); the first film's and the text film's bit rate and the CRF watch's edge error on
//! the text film's first frame (ADR 0064). Then 10-bit ProRes 422 HQ on the dark ramp, rounded
//! and with the shipped dither.
//!
//! ```text
//! cargo run --release -p atelier-engine --example dither_sweep -- [out=<dir>] [ramps]
//! ```

#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::many_single_char_names,
    reason = "a measurement run from the shell: a panic is its failure, stdout its report; \
              w, h, x, y, p name what they name"
)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use atelier_doc::parse_document;
use atelier_engine::gate::{Bands, bands, gradient_runs};
use atelier_engine::reference::reference;
use atelier_media::color::{delta_e2000, hex, rgb};
use atelier_media::dither::{BlueNoise, Dither, HALF, Plane, Thresholds, changing, mix};
use atelier_media::{Codec, Encoder, Ffmpeg, Layout, Planes, Rate, VideoFormat, ycbcr_with};
use atelier_render::{Assets, Renderer, compile};

const FIRST: &[u8] = include_bytes!("../tests/frames/first-frame.json");
const SPARKLE: &[u8] = include_bytes!("../tests/frames/sparkle.svg");
const TEXT: &[u8] = include_bytes!("../tests/frames/text-frame.json");
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf"
);
const RATE: Rate = Rate { num: 30, den: 1 };

#[derive(Clone, Copy, Debug, PartialEq)]
enum Method {
    None,
    Tpdf,
    White,
    Blue,
    BlueStill,
    BlueStillGentle,
    BlueStill2,
    Shipped,
}

const METHODS: [Method; 8] = [
    Method::None,
    Method::Tpdf,
    Method::White,
    Method::Blue,
    Method::BlueStill,
    Method::BlueStillGentle,
    Method::BlueStill2,
    Method::Shipped,
];

/// Per pixel: across the 5 × 5 pixels around it the source changes, by at most four 8-bit
/// codes in every channel (a code per pixel): `blue_still_gentle`'s mask.
fn gentle(rgb16: &[u16], w: u32, h: u32) -> Vec<bool> {
    let (w, h) = (w as usize, h as usize);
    let mut mask = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let (mut lo, mut hi) = ([u16::MAX; 3], [0u16; 3]);
            for yy in y.saturating_sub(2)..=(y + 2).min(h - 1) {
                for xx in x.saturating_sub(2)..=(x + 2).min(w - 1) {
                    for c in 0..3 {
                        let v = rgb16[3 * (yy * w + xx) + c];
                        lo[c] = lo[c].min(v);
                        hi[c] = hi[c].max(v);
                    }
                }
            }
            let range: Vec<u16> = (0..3).map(|c| hi[c] - lo[c]).collect();
            mask[y * w + x] = range.iter().any(|&r| r > 0) && range.iter().all(|&r| r <= 4 * 257);
        }
    }
    mask
}

/// One frame's thresholds under a method.
struct Noise {
    method: Method,
    frame: i64,
    blue: BlueNoise,
    mask: Vec<bool>,
    width: usize,
    shipped: Option<Dither>,
}

impl Noise {
    fn new(method: Method, frame: i64, rgb16: &[u16], w: u32, h: u32) -> Noise {
        let mask = match method {
            Method::BlueStillGentle => gentle(rgb16, w, h),
            Method::BlueStill2 => changing(rgb16, w, h),
            _ => Vec::new(),
        };
        Noise {
            method,
            frame,
            blue: BlueNoise::seeded(if method == Method::Blue { frame } else { 0 }),
            mask,
            width: w as usize,
            shipped: (method == Method::Shipped).then(|| Dither::of(rgb16, w, h)),
        }
    }

    /// Whether a sample is in the mask: chroma where any of its four pixels is.
    fn masked(&self, plane: Plane, x: usize, y: usize) -> bool {
        if self.mask.is_empty() {
            return true;
        }
        let w = self.width;
        let h = self.mask.len() / w;
        let at = |x: usize, y: usize| self.mask[y.min(h - 1) * w + x.min(w - 1)];
        match plane {
            Plane::Y => at(x, y),
            Plane::Cb | Plane::Cr => (0..4).any(|k| at(2 * x + k % 2, 2 * y + k / 2)),
        }
    }
}

impl Thresholds for Noise {
    fn threshold(&self, plane: Plane, x: usize, y: usize) -> i32 {
        if let Some(d) = &self.shipped {
            return d.threshold(plane, x, y);
        }
        if !self.masked(plane, x, y) {
            return HALF;
        }
        let h = || {
            mix(mix(self.frame.cast_unsigned() ^ 0x0077_6869_7465)
                ^ ((plane as u64) << 48)
                ^ ((y as u64) << 24)
                ^ x as u64)
        };
        let field = |v: u64, k: u32| ((v >> (16 * k)) & 0xffff) as i32;
        match self.method {
            Method::None => HALF,
            Method::Blue | Method::BlueStill | Method::BlueStillGentle => {
                self.blue.threshold(plane, x, y)
            }
            Method::BlueStill2 => self.blue.wide(plane, x, y, 2),
            Method::White => field(h(), 0),
            // Two uniforms summed: a triangle on (−1, 1) code, plus the half of rounding.
            Method::Tpdf => {
                let v = h();
                field(v, 0) + field(v, 1) - 65_536 + HALF
            }
            Method::Shipped => unreachable!("handled above"),
        }
    }
}

fn planes(rgb16: &[u16], w: u32, h: u32, layout: Layout, method: Method, frame: i64) -> Planes {
    ycbcr_with(rgb16, w, h, layout, &Noise::new(method, frame, rgb16, w, h)).unwrap()
}

/// Encodes `count` frames (each a function of the frame number) under `method`; the file's
/// size.
fn encode(
    ffmpeg: &Ffmpeg,
    out: &Path,
    (w, h, codec): (u32, u32, Codec),
    count: i64,
    method: Method,
    frame: impl Fn(i64) -> Vec<u16>,
) -> u64 {
    let format = VideoFormat {
        width: w,
        height: h,
        rate: RATE,
        codec,
    };
    let mut encoder = Encoder::start(ffmpeg, format, out).unwrap();
    // A still source is converted once: the still methods give the same planes every frame.
    let still = matches!(
        method,
        Method::None
            | Method::BlueStill
            | Method::BlueStillGentle
            | Method::BlueStill2
            | Method::Shipped
    );
    let mut cached: Option<(Vec<u16>, Planes)> = None;
    for n in 0..count {
        let rgb16 = frame(n);
        let p = match &cached {
            Some((source, p)) if still && *source == rgb16 => p.clone(),
            _ => {
                let p = planes(&rgb16, w, h, codec.layout(), method, n);
                cached = Some((rgb16, p.clone()));
                p
            }
        };
        encoder.push_planes(&p).unwrap();
    }
    encoder.finish().unwrap();
    std::fs::metadata(out).unwrap().len()
}

/// kbit/s of a file of `bytes` holding `frames` at 30 fps.
#[expect(clippy::cast_precision_loss, reason = "sizes far below 2^53")]
fn kbps(bytes: u64, frames: i64) -> f64 {
    bytes as f64 * 8.0 / (frames as f64 / 30.0) / 1000.0
}

/// A horizontal ramp from `from` to `to` (8-bit codes) in 16-bit codes; with `bars`, crossed
/// by a horizontal bar 40 px tall and a vertical one 30 px wide, both light.
fn ramp(from: [u32; 3], to: [u32; 3], w: u32, h: u32, bars: bool) -> Vec<u16> {
    let mut rgb = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let bar =
                bars && ((h / 2..h / 2 + 40).contains(&y) || (w / 3..w / 3 + 30).contains(&x));
            for c in 0..3 {
                let (a, b) = (from[c] * 257, to[c] * 257);
                let v = if bar {
                    0xe000
                } else if b >= a {
                    a + (b - a) * x / (w - 1)
                } else {
                    a - (a - b) * x / (w - 1)
                };
                rgb.push(u16::try_from(v).unwrap());
            }
        }
    }
    rgb
}

fn decoded_center(p: &Planes) -> [f64; 3] {
    let (w, h) = (p.width as usize, p.height as usize);
    let (cw, _) = p.layout.chroma_size(p.width, p.height);
    let (x, y) = (w / 2, h / 2);
    let c = (y / 2) * cw as usize + x / 2;
    rgb(p.y[y * w + x], p.cb[c], p.cr[c], p.layout.bits())
}

/// The mean and largest difference of two luma planes over `edge` pixels, in 8-bit codes.
fn luma_error(a: &Planes, b: &Planes, edge: &[bool]) -> (f64, f64) {
    let (mut sum, mut max, mut n) = (0.0, 0.0f64, 0u32);
    for (i, _) in edge.iter().enumerate().filter(|(_, e)| **e) {
        let e = f64::from(a.y[i].abs_diff(b.y[i]));
        sum += e;
        max = max.max(e);
        n += 1;
    }
    (sum / f64::from(n.max(1)), max)
}

/// Visible bands of an encoded file along `runs`, every frame summed.
fn decoded_bands(
    ffmpeg: &Ffmpeg,
    out: &Path,
    layout: Layout,
    (w, h): (u32, u32),
    runs: &[atelier_engine::gate::Run],
) -> Bands {
    let mut found = Bands::default();
    let mut decoder = ffmpeg.decoder(out, layout).unwrap().sized(w, h);
    while let Some(p) = decoder.next_frame().unwrap() {
        found.add(bands(&p, runs));
    }
    found
}

#[expect(clippy::too_many_lines, reason = "one measurement, read top to bottom")]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_dir = PathBuf::from(
        args.iter()
            .find_map(|a| a.strip_prefix("out="))
            .unwrap_or("target/tmp/dither-sweep"),
    );
    std::fs::create_dir_all(&out_dir).unwrap();
    let ffmpeg = Ffmpeg::system().unwrap();
    let mut report = String::new();
    let _ = writeln!(report, "{} ({})", ffmpeg.version, ffmpeg.libavcodec);

    // Ramps, the source still; bands summed over every frame.
    let dark = ([0x10, 0x14, 0x18], [0x2a, 0x34, 0x40]);
    let cases = [
        ("dark 1280×720×60", dark, (1280, 720, 60), false),
        (
            "gray #707070→#808080 1280×720×60",
            ([0x70; 3], [0x80; 3]),
            (1280, 720, 60),
            false,
        ),
        (
            "blue #1d2b7a→#2f4bd8 1280×720×60",
            ([0x1d, 0x2b, 0x7a], [0x2f, 0x4b, 0xd8]),
            (1280, 720, 60),
            false,
        ),
        ("dark 640×64×3", dark, (640, 64, 3), false),
        ("dark 640×720×3", dark, (640, 720, 3), false),
        ("dark 1280×720×3", dark, (1280, 720, 3), false),
        ("dark with bars 1280×720×3", dark, (1280, 720, 3), true),
        ("dark with bars 1280×720×60", dark, (1280, 720, 60), true),
    ];
    for (name, (from, to), (w, h, n), bars) in cases {
        let source = ramp(from, to, w, h, bars);
        let runs = gradient_runs(&source, w, h);
        let _ = writeln!(report, "\nramp {name}: {} runs", runs.len());
        for method in METHODS {
            let out = out_dir.join(format!("ramp-{method:?}.mp4"));
            let bytes = encode(&ffmpeg, &out, (w, h, Codec::H264), n, method, |_| {
                source.clone()
            });
            let found = decoded_bands(&ffmpeg, &out, Layout::Yuv420p8, (w, h), &runs);
            let sent = bands(&planes(&source, w, h, Layout::Yuv420p8, method, 0), &runs);
            let _ = writeln!(
                report,
                "  {method:?}: {} visible bands (sent planes {}), widest plateau {} px, step {:.2} codes; {:.0} kbit/s",
                found.visible,
                sent.visible,
                found.widest,
                found.step_codes,
                kbps(bytes, n)
            );
        }
        print!("{report}");
        report.clear();
    }

    // 10 bits: ProRes 422 HQ on the dark ramp, rounded and with the shipped thresholds.
    let (w, h) = (1280, 720);
    let source = ramp(dark.0, dark.1, w, h, false);
    let runs = gradient_runs(&source, w, h);
    let _ = writeln!(report, "\nProRes 422 HQ, dark ramp 1280×720×60");
    for method in [Method::None, Method::Shipped] {
        let out = out_dir.join(format!("ramp-{method:?}.mov"));
        let bytes = encode(
            &ffmpeg,
            &out,
            (w, h, Codec::ProRes422Hq),
            60,
            method,
            |_| source.clone(),
        );
        let found = decoded_bands(&ffmpeg, &out, Layout::Yuv422p10, (w, h), &runs);
        let _ = writeln!(
            report,
            "  {method:?}: {} visible bands, widest plateau {} px, step {:.2} codes; {:.0} kbit/s",
            found.visible,
            found.widest,
            found.step_codes,
            kbps(bytes, 60)
        );
    }
    print!("{report}");
    report.clear();
    if args.iter().any(|a| a == "ramps") {
        return;
    }

    // Brand colors: every 17th code on each axis (4 096 colors) as 64 × 64 cards, the gate's
    // center pixel before the codec (our planes) and after (libavcodec).
    let lattice: Vec<u32> = (0..16u32)
        .flat_map(|r| {
            (0..16u32).flat_map(move |g| (0..16u32).map(move |b| (r << 16) | (g << 8) | b))
        })
        .map(|c| c * 17)
        .collect();
    let card = |color: u32| -> Vec<u16> {
        let px = [color >> 16, (color >> 8) & 0xff, color & 0xff]
            .map(|v| u16::try_from(v * 257).unwrap());
        (0..64 * 64).flat_map(|_| px).collect()
    };
    let _ = writeln!(
        report,
        "\nbrand colors: {} lattice colors, center pixel, ΔE2000",
        lattice.len()
    );
    for method in METHODS {
        let n = i64::try_from(lattice.len()).unwrap();
        let out = out_dir.join(format!("cards-{method:?}.mp4"));
        encode(&ffmpeg, &out, (64, 64, Codec::H264), n, method, |i| {
            card(lattice[usize::try_from(i).unwrap()])
        });
        let mut decoder = ffmpeg
            .decoder(&out, Layout::Yuv420p8)
            .unwrap()
            .sized(64, 64);
        let (mut raw_worst, mut coded_worst, mut coded_half, mut raw_half) = (0.0f64, 0.0f64, 0, 0);
        for (i, &color) in lattice.iter().enumerate() {
            let sent = planes(
                &card(color),
                64,
                64,
                Layout::Yuv420p8,
                method,
                i64::try_from(i).unwrap(),
            );
            let raw = delta_e2000(hex(color), decoded_center(&sent));
            let got = decoder.next_frame().unwrap().unwrap();
            let coded = delta_e2000(hex(color), decoded_center(&got));
            raw_worst = raw_worst.max(raw);
            coded_worst = coded_worst.max(coded);
            raw_half += usize::from(raw >= 0.5);
            coded_half += usize::from(coded >= 0.5);
        }
        let _ = writeln!(
            report,
            "  {method:?}: before the codec worst {raw_worst:.4} ({raw_half} ≥ 0.5); after worst {coded_worst:.4} ({coded_half} ≥ 0.5)"
        );
    }
    print!("{report}");
    report.clear();

    // Films: the first film (60 frames) and the text film's first second.
    let mut renderer = Renderer::new().unwrap();
    let mut first_assets = Assets::new();
    first_assets.insert(SPARKLE.to_vec());
    let mut text_assets = Assets::new();
    text_assets.insert(std::fs::read(FONT).unwrap_or_else(|e| panic!("{FONT}: {e}")));
    for (name, json, assets, count) in [
        ("first-frame", FIRST, &first_assets, 60),
        ("text-frame", TEXT, &text_assets, 30),
    ] {
        let doc = parse_document(json).unwrap();
        let solution = atelier_solver::solve(&doc).unwrap();
        let mut frames = Vec::new();
        let mut edge = Vec::new();
        for n in 0..count {
            let scene = atelier_eval::evaluate(&doc, &solution, n).unwrap();
            let graph = compile(&scene, assets).unwrap();
            if n == 0 {
                edge = reference(&graph).edge;
            }
            frames.push(renderer.render(&graph).unwrap().rgb16());
        }
        let _ = writeln!(report, "\nfilm {name}, {count} frames 1280×720");
        for method in METHODS {
            let out = out_dir.join(format!("{name}-{method:?}.mp4"));
            let bytes = encode(
                &ffmpeg,
                &out,
                (1280, 720, Codec::H264),
                count,
                method,
                |n| frames[usize::try_from(n).unwrap()].clone(),
            );
            let decoded = ffmpeg
                .decoder(&out, Layout::Yuv420p8)
                .unwrap()
                .sized(1280, 720)
                .next_frame()
                .unwrap()
                .unwrap();
            let sent = planes(&frames[0], 1280, 720, Layout::Yuv420p8, method, 0);
            let rounded = planes(&frames[0], 1280, 720, Layout::Yuv420p8, Method::None, 0);
            let codec = luma_error(&decoded, &sent, &edge);
            let total = luma_error(&decoded, &rounded, &edge);
            let _ = writeln!(
                report,
                "  {method:?}: {:.0} kbit/s; frame 0 edge luma: codec {:.2} / {:.0}, against the rounded planes {:.2} / {:.0}",
                kbps(bytes, count),
                codec.0,
                codec.1,
                total.0,
                total.1
            );
        }
        print!("{report}");
        report.clear();
    }
}
