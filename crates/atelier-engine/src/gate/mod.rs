//! Quality gates (`render-mimarisi.md` §12, ADR 0053): each a measurement, a threshold and one
//! line of the report.
//!
//! Two kinds, by what they measure:
//! - **The final render's** ([`final_video`]): determinism, black or empty frames, cadence,
//!   decodability, color tags, banding after encoding, flashes, brand color. They run on every
//!   final video; a film that fails one is not delivered.
//! - **The engine's** ([`edge_line`], [`flicker_line`]): edge accuracy against the CPU
//!   reference and hairline flicker. They are measured on the golden frames (ADR 0052), because
//!   they judge the renderer, not the film.

mod banding;
mod brand;
mod edge;
mod flash;
mod flicker;
mod frames;

use std::ops::Range;
use std::path::Path;

use atelier_doc::Document;
use atelier_media::{Codec, Ffmpeg, Probe, Rate};
use atelier_render::{Assets, Renderer};
use serde::Serialize;

use crate::{EngineError, HashReport, VideoRendered, VideoTarget, film, hash_report, video};

pub use banding::{Bands, MIN_PLATEAU, MIN_RUN, Run, STEP_CODES, bands, gradient_runs};
pub use brand::{BrandColor, CARD, brand_colors, card, code, passes, png_codes, video_colors};
pub use edge::{EdgeError, edge_error};
pub use flash::{AREA, FlashCount, Flashes, MAX_FLASHES_PER_SECOND};
pub use flicker::{Flicker, RowLight};
pub use frames::{Decoded, DecodedFrames, Shown, cadence_break, decoded_flat};

/// Edge accuracy, largest error in linear light: one level of 8-bit coverage. An exact
/// rasterizer behind an 8-bit coverage target is within half of it (öneri, ADR 0051).
pub const EDGE_MAX: f64 = 1.0 / 255.0;

/// Edge accuracy, mean error over the edge pixels in linear light: half a level of 8-bit
/// coverage. Exact coverage rounded to 8 bits averages a quarter (öneri, ADR 0051).
pub const EDGE_MEAN: f64 = 0.5 / 255.0;

/// Hairline flicker: the largest change of a row's light between consecutive frames,
/// luminance × px. Exact coverage rounded to 8 bits measures 0.084 on `text-frame.json`
/// (öneri, ADR 0053).
pub const FLICKER_MAX: f64 = 0.1;

/// Independent renders the determinism gate compares (`render-mimarisi.md` §12).
pub const RENDERS: usize = 3;

/// One gate's line of the report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Line {
    /// The gate: `determinism`, `edge_accuracy`…
    pub gate: String,
    /// What was measured, for people.
    pub measured: String,
    /// What it had to meet.
    pub threshold: String,
    /// Whether it did.
    pub passed: bool,
}

impl Line {
    fn new(gate: &str, measured: String, threshold: &str, passed: bool) -> Line {
        Line {
            gate: gate.into(),
            measured,
            threshold: threshold.into(),
            passed,
        }
    }
}

/// The gates' report.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Gates {
    /// One line per gate, in the order they ran.
    pub lines: Vec<Line>,
}

impl Gates {
    /// Whether every gate passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.lines.iter().all(|l| l.passed)
    }

    /// The line of `gate`.
    #[must_use]
    pub fn line(&self, gate: &str) -> Option<&Line> {
        self.lines.iter().find(|l| l.gate == gate)
    }

    /// As pretty JSON, keys in byte order.
    ///
    /// # Errors
    ///
    /// A string the document's text rules refuse.
    pub fn to_json(&self) -> Result<String, EngineError> {
        atelier_doc::to_value(self)
            .map(|v| atelier_doc::encode_pretty(&v))
            .map_err(|e| EngineError::Frames(format!("gate report: {e:?}")))
    }
}

/// The edge accuracy gate's line for one golden frame.
#[must_use]
pub fn edge_line(name: &str, e: &EdgeError) -> Line {
    Line::new(
        "edge_accuracy",
        format!(
            "{name}: {} edge px, linear mean {:.5} max {:.5} at {:?} (off the edges {:.5}); \
             sRGB codes mean {:.2} max {:.2}",
            e.edge_pixels, e.linear_mean, e.linear_max, e.at, e.flat_linear_max, e.mean, e.max
        ),
        "linear mean ≤ 0.5/255, max ≤ 1/255 (öneri)",
        e.linear_mean <= EDGE_MEAN && e.linear_max <= EDGE_MAX,
    )
}

/// The hairline flicker gate's line for one moving text.
#[must_use]
pub fn flicker_line(name: &str, f: &Flicker) -> Line {
    Line::new(
        "hairline_flicker",
        format!(
            "{name}: row light changes by {:.4} at frame {} row {}",
            f.worst, f.frame, f.row
        ),
        "≤ 0.1 luminance × px between frames (öneri)",
        f.worst <= FLICKER_MAX,
    )
}

/// A final video and its gates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Final {
    /// How it was made: the hash report and the encoder's record.
    pub rendered: VideoRendered,
    /// Its gates.
    pub gates: Gates,
}

/// Where a final video goes and what makes it.
#[derive(Clone, Copy, Debug)]
pub struct Delivery<'a> {
    /// The FFmpeg that encodes and decodes.
    pub ffmpeg: &'a Ffmpeg,
    /// The codec.
    pub codec: Codec,
    /// The video file.
    pub out: &'a Path,
    /// Where the gates write their own files: the brand card's video, the AVFoundation helper.
    pub scratch: &'a Path,
}

/// Frames `frames` of `doc` as a final video, through every final-render gate.
///
/// # Errors
///
/// A stage that could not run at all: the render, the encoder, FFmpeg's tools. A gate that
/// runs and fails is a line of the report, not an error.
pub fn final_video(
    doc: &Document,
    frames: Range<i64>,
    assets: &Assets,
    renderer: &mut Renderer,
    delivery: Delivery<'_>,
) -> Result<Final, EngineError> {
    let Delivery {
        ffmpeg,
        codec,
        out,
        scratch,
    } = delivery;
    let fps = film(doc)?.fps;
    let rate = Rate::new(fps.num, fps.den).map_err(EngineError::Media)?;
    let mut shown = Vec::new();
    let mut runs = Vec::new();
    let mut flashes = Flashes::new(rate.num, rate.den);
    let mut size = (0, 0);
    let target = VideoTarget { ffmpeg, codec, out };
    let made = video(
        doc,
        frames.clone(),
        assets,
        renderer,
        target,
        |_, frame, graph| {
            size = (frame.width, frame.height);
            shown.push(Shown::of(frame, graph));
            runs.push(gradient_runs(&frame.rgb16(), frame.width, frame.height));
            flashes.push(frame);
            Ok(())
        },
    )?;
    let report = &made.report;
    let mut lines = vec![determinism(doc, frames, assets, report)?];

    // One decode for the decoded frames' gates.
    let mut following = DecodedFrames::new();
    let mut found = Bands::default();
    let mut reader = ffmpeg
        .decoder(out, codec.layout())
        .map_err(EngineError::Media)?
        .sized(size.0, size.1);
    let mut k = 0;
    while let Some(planes) = reader.next_frame().map_err(EngineError::Media)? {
        if let Some(r) = runs.get(k) {
            found.add(bands(&planes, r));
        }
        let flat = shown.get(k).is_some_and(|s| s.flat);
        let repeat = k > 0 && report.hashes.get(k) == report.hashes.get(k - 1);
        following.push(planes, flat, repeat);
        k += 1;
    }
    let decoded = following.finish();
    let unexpected: Vec<i64> = shown
        .iter()
        .zip(report.frames[0]..)
        .filter(|(s, _)| s.unexpected)
        .map(|(_, n)| n)
        .collect();
    lines.push(Line::new(
        "empty_frames",
        format!(
            "unexpected flat or black frames rendered: {unexpected:?}; gone flat in decoding: {:?}",
            decoded.went_flat
        ),
        "none (a flat frame with nothing drawn is meant)",
        unexpected.is_empty() && decoded.went_flat.is_empty(),
    ));
    let probe = ffmpeg.probe(out).map_err(EngineError::Media)?;
    lines.push(cadence(&probe, report, rate, &decoded));
    lines.push(decodable(ffmpeg, out, report.hashes.len(), scratch));
    lines.push(color_tags(&probe, out, codec, scratch));
    let gradients: usize = runs.iter().map(Vec::len).sum();
    lines.push(Line::new(
        "banding",
        format!(
            "{gradients} gradient runs; {} visible bands, widest plateau {} px, largest step \
             {:.2} codes (ΔE2000 {:.3})",
            found.visible, found.widest, found.step_codes, found.step_delta_e
        ),
        "no visible band: a step ≥ one 8-bit code between plateaus ≥ 8 px (ev kuralı)",
        found.visible == 0,
    ));
    let worst = flashes.worst();
    lines.push(Line::new(
        "flash",
        format!(
            "worst second from frame {}: {} general, {} red flashes",
            report.frames[0] + i64::try_from(worst.at).unwrap_or(0),
            worst.general,
            worst.red
        ),
        "≤ 3 a second (WCAG 2.3.1)",
        worst.general <= MAX_FLASHES_PER_SECOND && worst.red <= MAX_FLASHES_PER_SECOND,
    ));
    lines.extend(brand(doc, renderer, ffmpeg, codec, rate, scratch)?);
    Ok(Final {
        rendered: made,
        gates: Gates { lines },
    })
}

/// Three independent renders: `first` and [`RENDERS`]` − 1` more, each on a fresh device.
fn determinism(
    doc: &Document,
    frames: Range<i64>,
    assets: &Assets,
    first: &HashReport,
) -> Result<Line, EngineError> {
    let mut differ = Vec::new();
    for _ in 1..RENDERS {
        let mut fresh = Renderer::new().map_err(EngineError::Render)?;
        let again = hash_report(doc, frames.clone(), assets, &mut fresh)?;
        differ.extend(first.changed(&again).unwrap_or_default());
    }
    differ.sort_unstable();
    differ.dedup();
    Ok(Line::new(
        "determinism",
        format!(
            "{RENDERS} independent renders of {} frames; frames that differ: {differ:?}",
            first.hashes.len()
        ),
        "bit-identical frame hashes",
        differ.is_empty(),
    ))
}

fn cadence(probe: &Probe, report: &HashReport, rate: Rate, decoded: &Decoded) -> Line {
    let want = report.hashes.len();
    let counted = probe.get("nb_read_frames").parse::<usize>().unwrap_or(0);
    let time_base = probe
        .get("time_base")
        .split_once('/')
        .and_then(|(n, d)| Some((n.parse().ok()?, d.parse().ok()?)))
        .unwrap_or((0, 1));
    let broken = cadence_break(
        &probe.timestamps,
        time_base,
        (i64::from(rate.num), i64::from(rate.den)),
    );
    let passed = counted == want
        && probe.timestamps.len() == want
        && u64::try_from(want).is_ok_and(|w| w == decoded.frames)
        && broken.is_none()
        && decoded.repeated.is_empty();
    Line::new(
        "cadence",
        format!(
            "{counted} frames counted, {} timestamps, {} decoded of {want}; first off-cadence \
             frame {broken:?}; repeated in decoding {:?}",
            probe.timestamps.len(),
            decoded.frames,
            decoded.repeated
        ),
        "every frame once, at the film's rate, from 0",
        passed,
    )
}

/// The decodability gate's line: libavcodec strictly, and on macOS AVFoundation, decode all
/// `frames` of `out`.
#[must_use]
pub fn decodable(ffmpeg: &Ffmpeg, out: &Path, frames: usize, scratch: &Path) -> Line {
    let mut said = Vec::new();
    let mut passed = true;
    match ffmpeg.decode_strictly(out) {
        Ok(()) => said.push("libavcodec: clean".to_owned()),
        Err(e) => {
            passed = false;
            said.push(format!("libavcodec: {e}"));
        }
    }
    #[cfg(target_os = "macos")]
    match atelier_media::avfoundation::apple_read(out, 0, &[], scratch) {
        Ok(read) => {
            let whole = read.status == "completed"
                && usize::try_from(read.frames).is_ok_and(|f| f == frames);
            passed &= whole;
            said.push(format!(
                "AVFoundation: {} frames, {}",
                read.frames, read.status
            ));
        }
        Err(e) => {
            passed = false;
            said.push(format!("AVFoundation: {e}"));
        }
    }
    // Apple's decoder is macOS's alone; elsewhere libavcodec is the gate.
    #[cfg(not(target_os = "macos"))]
    let _ = (frames, scratch);
    Line::new(
        "decodable",
        said.join("; "),
        "every frame, no error: libavcodec -xerror -err_detect explode; AVFoundation on macOS",
        passed,
    )
}

/// The color tags gate's line: ffprobe's `probe` of `out` (stream and first frame) and on
/// macOS AVFoundation read 1-13-1 and limited range.
#[must_use]
pub fn color_tags(probe: &Probe, out: &Path, codec: Codec, scratch: &Path) -> Line {
    let tags = atelier_media::TAGS;
    let want = [
        ("color_primaries", tags.primaries),
        ("color_transfer", tags.transfer),
        ("color_space", tags.matrix),
        ("color_range", tags.range),
    ];
    let mut wrong: Vec<String> = Vec::new();
    for (scope, entries) in [
        ("stream", &probe.stream),
        ("first frame", &probe.first_frame),
    ] {
        for (key, value) in want {
            let got = entries.get(key).map_or("-", String::as_str);
            if got != value {
                wrong.push(format!("{scope} {key}={got}"));
            }
        }
    }
    if codec == Codec::H264 && probe.get("chroma_location") != "left" {
        wrong.push(format!("chroma_location={}", probe.get("chroma_location")));
    }
    #[cfg(target_os = "macos")]
    match atelier_media::avfoundation::apple_read(out, 0, &[], scratch) {
        Ok(read) => {
            for (key, got, value) in [
                ("primaries", &read.primaries, "ITU_R_709_2"),
                ("transfer", &read.transfer, "IEC_sRGB"),
                ("matrix", &read.matrix, "ITU_R_709_2"),
            ] {
                if got != value {
                    wrong.push(format!("AVFoundation {key}={got}"));
                }
            }
        }
        Err(e) => wrong.push(format!("AVFoundation: {e}")),
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (out, scratch);
    Line::new(
        "color_tags",
        if wrong.is_empty() {
            "primaries bt709, transfer iec61966-2-1, matrix bt709, range tv, in the stream and \
             the first frame"
                .into()
        } else {
            format!("wrong: {}", wrong.join(", "))
        },
        "1-13-1, limited range (ADR 0041), as ffprobe and AVFoundation read them",
        wrong.is_empty(),
    )
}

fn brand(
    doc: &Document,
    renderer: &mut Renderer,
    ffmpeg: &Ffmpeg,
    codec: Codec,
    rate: Rate,
    scratch: &Path,
) -> Result<Vec<Line>, EngineError> {
    let colors = brand_colors(doc);
    if colors.is_empty() {
        return Ok(vec![Line::new(
            "brand_color",
            "the document has no color tokens".into(),
            "-",
            true,
        )]);
    }
    let cards = colors
        .into_iter()
        .map(|c| card(&c, renderer).map(|f| (c, f)))
        .collect::<Result<Vec<_>, _>>()?;
    let summary = |shown: &[BrandColor], output: Option<Codec>| {
        let failed: Vec<String> = shown
            .iter()
            .filter(|c| !passes(output, c))
            .map(|c| format!("{} → {} (ΔE2000 {:.3})", c.token, c.shown, c.delta_e))
            .collect();
        let worst = shown
            .iter()
            .max_by(|a, b| a.delta_e.total_cmp(&b.delta_e))
            .map_or(String::new(), |c| {
                format!("worst {} → {} (ΔE2000 {:.3})", c.token, c.shown, c.delta_e)
            });
        let measured = format!("{} colors; {worst}; failing: {failed:?}", shown.len());
        (measured, failed.is_empty())
    };
    let png = png_codes(&cards);
    let (measured, passed) = summary(&png, None);
    let mut lines = vec![Line::new(
        "brand_color.png",
        measured,
        "the 8-bit code exactly",
        passed,
    )];
    let path = scratch.join(format!("brand-card.{}", codec.extension()));
    let shown = video_colors(&cards, ffmpeg, codec, rate, &path)?;
    let (measured, passed) = summary(&shown, Some(codec));
    lines.push(Line::new(
        "brand_color.video",
        measured,
        match codec {
            Codec::H264 => "ΔE2000 ≤ 1.56, 8 bits' measured bound (ADR 0041)",
            Codec::ProRes422Hq => "ΔE2000 < 0.5 and the 8-bit code exactly (ADR 0041)",
        },
        passed,
    ));
    Ok(lines)
}
