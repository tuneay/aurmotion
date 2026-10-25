//! Video encoding through an FFmpeg process (ADR 0040).
//!
//! The color science is ours ([`crate::ycbcr`]); FFmpeg receives finished Y'CbCr planes on
//! its standard input and only compresses and muxes them. Every encoder setting is written out,
//! none is left to FFmpeg's or the encoder's defaults, and the record names them all.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread::JoinHandle;

use serde::Serialize;

use crate::dither::{Dither, Rounding};
use crate::ycbcr::{Layout, Planes, check_size, ycbcr_with};
use crate::{MediaCode, MediaError};

/// x264's thread count. Its output depends on it (measured, ADR 0040), and its default follows
/// the machine's cores; fixed, the same frames give the same bytes on any machine.
pub const X264_THREADS: u32 = 8;

/// The color tags every file carries (ADR 0041), as FFmpeg names them.
pub const TAGS: ColorTags = ColorTags {
    primaries: "bt709",
    transfer: "iec61966-2-1",
    matrix: "bt709",
    range: "tv",
};

/// A video codec and its profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Codec {
    /// H.264 High, 8-bit 4:2:0, in MP4.
    H264,
    /// ProRes 422 HQ, 10-bit 4:2:2, in QuickTime.
    ProRes422Hq,
}

impl Codec {
    /// The samples the codec takes.
    #[must_use]
    pub fn layout(self) -> Layout {
        match self {
            Codec::H264 => Layout::Yuv420p8,
            Codec::ProRes422Hq => Layout::Yuv422p10,
        }
    }

    /// The codec, its profile and its container, for people and records.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Codec::H264 => "H.264 High, 8-bit 4:2:0, MP4",
            Codec::ProRes422Hq => "ProRes 422 HQ, 10-bit 4:2:2, QuickTime",
        }
    }

    /// The file extension of its container.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Codec::H264 => "mp4",
            Codec::ProRes422Hq => "mov",
        }
    }
}

/// A frame rate `num / den`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Rate {
    /// Numerator.
    pub num: u32,
    /// Denominator.
    pub den: u32,
}

impl Rate {
    /// `num / den`, both positive and within `u32`.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Size`]: a side is zero, negative or too large.
    pub fn new(num: i64, den: i64) -> Result<Rate, MediaError> {
        match (u32::try_from(num), u32::try_from(den)) {
            (Ok(num), Ok(den)) if num > 0 && den > 0 => Ok(Rate { num, den }),
            _ => Err(MediaError::new(
                MediaCode::Size,
                format!("frame rate {num}/{den}"),
            )),
        }
    }
}

/// What the file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct VideoFormat {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Frames per second.
    pub rate: Rate,
    /// The codec.
    pub codec: Codec,
}

/// Color tags, as FFmpeg names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ColorTags {
    /// Color primaries.
    pub primaries: &'static str,
    /// Transfer characteristics.
    pub transfer: &'static str,
    /// Y'CbCr matrix.
    pub matrix: &'static str,
    /// `tv` is limited range.
    pub range: &'static str,
}

/// An FFmpeg executable and its version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ffmpeg {
    pub(crate) program: PathBuf,
    /// Its first `-version` line: `ffmpeg version 9.0.2`.
    pub version: String,
    /// Its libavcodec: `libavcodec 63.1.102`.
    pub libavcodec: String,
}

impl Ffmpeg {
    /// `ffmpeg` on the `PATH`.
    ///
    /// # Errors
    ///
    /// [`MediaCode::NoFfmpeg`]: it does not run or does not report a version.
    pub fn system() -> Result<Ffmpeg, MediaError> {
        Ffmpeg::at("ffmpeg")
    }

    /// The FFmpeg at `program`.
    ///
    /// # Errors
    ///
    /// [`MediaCode::NoFfmpeg`]: it does not run or does not report a version.
    pub fn at(program: impl Into<PathBuf>) -> Result<Ffmpeg, MediaError> {
        let program = program.into();
        let missing = |why: String| {
            MediaError::new(MediaCode::NoFfmpeg, format!("{}: {why}", program.display()))
        };
        let out = Command::new(&program)
            .args(["-hide_banner", "-version"])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| missing(e.to_string()))?;
        let text = String::from_utf8_lossy(&out.stdout);
        let version = text
            .lines()
            .next()
            .and_then(|l| l.split(" Copyright").next())
            .filter(|l| l.starts_with("ffmpeg version "))
            .ok_or_else(|| missing("no version line".into()))?
            .to_owned();
        // `libavcodec     63.  1.102 / 63.  1.102`: the version it was built against.
        let libavcodec = text
            .lines()
            .find_map(|l| l.strip_prefix("libavcodec"))
            .and_then(|l| l.split('/').next())
            .map(|v| format!("libavcodec {}", v.split_whitespace().collect::<String>()))
            .ok_or_else(|| missing("no libavcodec line".into()))?;
        Ok(Ffmpeg {
            program,
            version,
            libavcodec,
        })
    }
}

/// How a video file was made: the encoder, its version and every setting (ADR 0040).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VideoRecord {
    /// The format.
    pub format: VideoFormat,
    /// Frames written.
    pub frames: u64,
    /// The FFmpeg that encoded and muxed.
    pub ffmpeg: String,
    /// Its libavcodec.
    pub libavcodec: String,
    /// The encoder, with its own version where it has one: `libx264 core 165 r3222 b35605a`.
    pub encoder: String,
    /// FFmpeg's arguments, up to the output path.
    pub arguments: Vec<String>,
    /// The RGB → Y'CbCr conversion before FFmpeg (ADR 0041).
    pub conversion: String,
    /// The tags the file carries.
    pub tags: ColorTags,
    /// Quantization to the codec's bits (ADR 0069).
    pub dither: String,
}

/// How 8-bit planes are dithered, as the record says it (ADR 0069).
pub(crate) const DITHER_8_BIT: &str = "still blue noise at the rounding, three codes wide, where the source changes within 5×5 px: a 64×64 void-and-cluster rank matrix (binomial kernel, variance 2.5), threshold ½ + 3((rank + ½)/4096 − ½) codes, each plane at a constant offset";

/// FFmpeg encoding one file.
#[derive(Debug)]
pub struct Encoder {
    child: Child,
    stdin: Option<ChildStdin>,
    stderr: Option<JoinHandle<String>>,
    format: VideoFormat,
    out: PathBuf,
    arguments: Vec<String>,
    ffmpeg: Ffmpeg,
    frames: u64,
}

impl Encoder {
    /// Starts FFmpeg writing `format` to `out`, which it overwrites.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Size`]: the codec's layout cannot carry the size. [`MediaCode::Encoder`]:
    /// FFmpeg would not start.
    pub fn start(ffmpeg: &Ffmpeg, format: VideoFormat, out: &Path) -> Result<Encoder, MediaError> {
        Encoder::start_with(ffmpeg, format, out, arguments(format))
    }

    /// As [`Encoder::start`], with x264 options set on top of the product's (`-x264-params`):
    /// a measurement's knob (ADR 0069's sweep). The record names them with the rest.
    ///
    /// # Errors
    ///
    /// As [`Encoder::start`]; [`MediaCode::Encoder`] for a codec other than H.264.
    pub fn start_tuned(
        ffmpeg: &Ffmpeg,
        format: VideoFormat,
        out: &Path,
        x264: &str,
    ) -> Result<Encoder, MediaError> {
        Encoder::start_with(ffmpeg, format, out, tuned(format, x264)?)
    }

    fn start_with(
        ffmpeg: &Ffmpeg,
        format: VideoFormat,
        out: &Path,
        arguments: Vec<String>,
    ) -> Result<Encoder, MediaError> {
        check_size(format.width, format.height, format.codec.layout())?;
        Rate::new(format.rate.num.into(), format.rate.den.into())?;
        let mut command = Command::new(&ffmpeg.program);
        command
            .args(&arguments)
            .arg(out)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let mut child = command
            .spawn()
            .map_err(|e| MediaError::new(MediaCode::Encoder, format!("{}: {e}", ffmpeg.version)))?;
        let stdin = child.stdin.take();
        // Drained on its own thread so a chatty FFmpeg never blocks on a full pipe.
        let stderr = child.stderr.take().map(|mut pipe| {
            std::thread::spawn(move || {
                let mut text = String::new();
                let _ = pipe.read_to_string(&mut text);
                text
            })
        });
        Ok(Encoder {
            child,
            stdin,
            stderr,
            format,
            out: out.to_owned(),
            arguments,
            ffmpeg: ffmpeg.clone(),
            frames: 0,
        })
    }

    /// Converts one frame of 16-bit sRGB codes and hands it to FFmpeg: 8-bit planes dithered
    /// where the frame is not flat (ADR 0069), 10-bit ones rounded.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Size`]: not a frame of the format's size. [`MediaCode::Encoder`]: FFmpeg
    /// stopped taking frames; its message is in the error.
    pub fn push(&mut self, rgb16: &[u16]) -> Result<(), MediaError> {
        let f = self.format;
        let layout = f.codec.layout();
        let planes = match layout {
            Layout::Yuv420p8 => {
                let dither = Dither::of(rgb16, f.width, f.height);
                ycbcr_with(rgb16, f.width, f.height, layout, &dither)?
            }
            Layout::Yuv422p10 => ycbcr_with(rgb16, f.width, f.height, layout, &Rounding)?,
        };
        self.push_planes(&planes)
    }

    /// Hands FFmpeg one frame already converted: a measurement's own rounding (ADR 0069's
    /// sweep). [`Encoder::push`] is the product's path.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Size`]: not planes of the format's layout and size. [`MediaCode::Encoder`]:
    /// FFmpeg stopped taking frames; its message is in the error.
    pub fn push_planes(&mut self, planes: &Planes) -> Result<(), MediaError> {
        let f = self.format;
        if planes.layout != f.codec.layout() || (planes.width, planes.height) != (f.width, f.height)
        {
            return Err(MediaError::new(
                MediaCode::Size,
                format!(
                    "{:?} planes of {}×{} for a {}×{} {:?} video",
                    planes.layout, planes.width, planes.height, f.width, f.height, f.codec
                ),
            ));
        }
        let written = match self.stdin.as_mut() {
            Some(stdin) => stdin.write_all(&planes.bytes()),
            None => return Err(MediaError::new(MediaCode::Encoder, "the encoder is closed")),
        };
        if let Err(e) = written {
            self.stdin = None;
            let said = self.wait().err().map(|e| e.message).unwrap_or_default();
            return Err(MediaError::new(
                MediaCode::Encoder,
                format!("ffmpeg stopped taking frames ({e}): {said}"),
            ));
        }
        self.frames += 1;
        Ok(())
    }

    /// Closes the stream, waits for FFmpeg and returns the record.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Encoder`]: no frames were pushed, or FFmpeg failed. [`MediaCode::Io`]: the
    /// file could not be read back for the encoder's version.
    pub fn finish(mut self) -> Result<VideoRecord, MediaError> {
        self.stdin = None;
        self.wait()?;
        if self.frames == 0 {
            return Err(MediaError::new(MediaCode::Encoder, "no frames"));
        }
        let encoder = match self.format.codec {
            Codec::H264 => format!("libx264 {}", x264_version(&self.out)?),
            Codec::ProRes422Hq => format!("prores_ks ({})", self.ffmpeg.libavcodec),
        };
        let layout = self.format.codec.layout();
        let chroma = match layout {
            Layout::Yuv420p8 => "4:2:0 left-sited, [1 2 1]/4 × [1 1]/2",
            Layout::Yuv422p10 => "4:2:2 co-sited, [1 2 1]/4",
        };
        Ok(VideoRecord {
            format: self.format,
            frames: self.frames,
            ffmpeg: self.ffmpeg.version.clone(),
            libavcodec: self.ffmpeg.libavcodec.clone(),
            encoder,
            arguments: self.arguments.clone(),
            conversion: format!(
                "sRGB codes → BT.709 Y'CbCr, limited range, {} bit, {chroma}; integer, rounded once",
                layout.bits()
            ),
            tags: TAGS,
            dither: match layout {
                Layout::Yuv420p8 => DITHER_8_BIT.into(),
                Layout::Yuv422p10 => "none: 10 bits do not band (ADR 0069)".into(),
            },
        })
    }

    /// Waits for FFmpeg to exit; its standard error is the message of a failure.
    fn wait(&mut self) -> Result<(), MediaError> {
        let status = self
            .child
            .wait()
            .map_err(|e| MediaError::new(MediaCode::Encoder, e.to_string()))?;
        let said = self
            .stderr
            .take()
            .and_then(|h| h.join().ok())
            .unwrap_or_default();
        if status.success() {
            Ok(())
        } else {
            Err(MediaError::new(
                MediaCode::Encoder,
                format!("ffmpeg {status}: {}", said.trim()),
            ))
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // An encoder dropped without `finish` must not leave FFmpeg running.
        if self.stdin.take().is_some() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// FFmpeg's arguments for `format`, up to the output path; the input is `pipe:0`, the raw
/// frames on standard input. The tags are given twice: on the input they describe the raw frames, on the output
/// they are what the encoder and the muxer write.
/// The product's arguments with x264 options on top, before the output's last flag.
fn tuned(format: VideoFormat, x264: &str) -> Result<Vec<String>, MediaError> {
    if format.codec != Codec::H264 {
        return Err(MediaError::new(
            MediaCode::Encoder,
            format!("x264 options for a {:?} video", format.codec),
        ));
    }
    let mut a = arguments(format);
    let at = a.len() - 1;
    a.splice(at..at, ["-x264-params".to_owned(), x264.to_owned()]);
    Ok(a)
}

fn arguments(format: VideoFormat) -> Vec<String> {
    let VideoFormat {
        width,
        height,
        rate,
        codec,
    } = format;
    let layout = codec.layout();
    let mut tags = vec![
        "-color_primaries",
        TAGS.primaries,
        "-color_trc",
        TAGS.transfer,
        "-colorspace",
        TAGS.matrix,
        "-color_range",
        TAGS.range,
    ];
    // H.273's chroma location describes 4:2:0 only; ProRes 4:2:2 is co-sited by definition.
    if layout == Layout::Yuv420p8 {
        tags.extend(["-chroma_sample_location", "left"]);
    }
    let mut a: Vec<String> = [
        "-hide_banner",
        "-nostats",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        layout.pix_fmt(),
        "-video_size",
        &format!("{width}x{height}"),
        "-framerate",
        &format!("{}/{}", rate.num, rate.den),
    ]
    .iter()
    .chain(&tags)
    .map(|s| (*s).to_owned())
    .collect();
    a.extend(["-i", "pipe:0"].map(str::to_owned));
    let mut out: Vec<String> = Vec::new();
    match codec {
        Codec::H264 => {
            // CRF 10 is where serif text's worst edge pixel stops losing tens of codes (measured,
            // ADR 0040; öneri until the edge gate calibrates it). A key frame every two seconds
            // (Apple's HLS authoring specification). No macroblock above QP 13, and psy-trellis
            // 0.25: AQ raised the QP of the blocks a hard edge crosses past where the 8-bit
            // dither survives, and a gradient beside a bar banded (ADR 0078).
            let keyint = (2 * u64::from(rate.num)).div_ceil(u64::from(rate.den));
            out.extend(
                [
                    "-c:v",
                    "libx264",
                    "-profile:v",
                    "high",
                    "-preset",
                    "slow",
                    "-crf",
                    "10",
                    "-threads",
                    &X264_THREADS.to_string(),
                    "-g",
                    &keyint.to_string(),
                    "-qmax",
                    "13",
                    "-psy-rd",
                    "1.0:0.25",
                ]
                .map(str::to_owned),
            );
        }
        Codec::ProRes422Hq => {
            out.extend(["-c:v", "prores_ks", "-profile:v", "hq"].map(str::to_owned));
        }
    }
    out.extend(["-pix_fmt", layout.pix_fmt()].map(str::to_owned));
    out.extend(tags.iter().map(|s| (*s).to_owned()));
    // No version strings, creation times or carried-over metadata: the bytes depend on the
    // frames and these settings alone.
    out.extend(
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
    match codec {
        Codec::H264 => {
            out.extend(["-movflags", "+faststart+write_colr", "-f", "mp4"].map(str::to_owned));
        }
        Codec::ProRes422Hq => out.extend(["-f", "mov"].map(str::to_owned)),
    }
    out.push("-y".into());
    a.extend(out);
    a
}

/// x264's version as it writes it into the stream's first SEI: `core 165 r3222 b35605a`.
fn x264_version(file: &Path) -> Result<String, MediaError> {
    let mut head = Vec::new();
    std::fs::File::open(file)
        .and_then(|f| f.take(1 << 22).read_to_end(&mut head))
        .map_err(|e| MediaError::new(MediaCode::Io, format!("{}: {e}", file.display())))?;
    let marker = b"x264 - core ";
    let at = head
        .windows(marker.len())
        .position(|w| w == marker)
        .ok_or_else(|| MediaError::new(MediaCode::Encoder, "no x264 version in the stream"))?;
    let rest = &head[at + 7..];
    let end = rest
        .windows(3)
        .position(|w| w == b" - ")
        .unwrap_or(rest.len().min(40));
    Ok(String::from_utf8_lossy(&rest[..end]).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(codec: Codec) -> VideoFormat {
        VideoFormat {
            width: 1280,
            height: 720,
            rate: Rate { num: 30, den: 1 },
            codec,
        }
    }

    #[test]
    fn the_raw_frames_come_in_on_standard_input() {
        for codec in [Codec::H264, Codec::ProRes422Hq] {
            let a = arguments(format(codec));
            let i = a.iter().position(|s| s == "-i").unwrap();
            assert_eq!(a[i + 1], "pipe:0");
            assert!(a[..i].contains(&"rawvideo".to_owned()));
            assert!(a[i..].contains(&"-c:v".to_owned()));
            assert_eq!(a.last().map(String::as_str), Some("-y"));
        }
    }

    #[test]
    fn every_setting_is_spelled_out() {
        let a = arguments(format(Codec::H264)).join(" ");
        for s in [
            "-c:v libx264 -profile:v high -preset slow -crf 10 -threads 8 -g 60 -qmax 13 \
             -psy-rd 1.0:0.25",
            "-color_trc iec61966-2-1",
            "-chroma_sample_location left",
            "+bitexact",
        ] {
            assert!(a.contains(s), "{s} missing from {a}");
        }
        let a = arguments(format(Codec::ProRes422Hq)).join(" ");
        assert!(a.contains("-c:v prores_ks -profile:v hq -pix_fmt yuv422p10le"));
    }

    #[test]
    fn a_measurement_tunes_x264_on_top_of_the_product() {
        // Every product setting stays, the options come last before `-y`: x264 reads them
        // after the preset, and the record names them with the rest.
        let product = arguments(format(Codec::H264));
        let a = tuned(format(Codec::H264), "qpmax=13").unwrap();
        let n = product.len();
        assert_eq!(a[..n - 1], product[..n - 1]);
        assert_eq!(a[n - 1..], ["-x264-params", "qpmax=13", "-y"]);
        assert!(tuned(format(Codec::ProRes422Hq), "qpmax=13").is_err());
    }

    #[test]
    fn a_key_frame_every_two_seconds() {
        let at = |num, den| {
            let mut f = format(Codec::H264);
            f.rate = Rate { num, den };
            let a = arguments(f);
            let i = a.iter().position(|s| s == "-g").unwrap();
            a[i + 1].clone()
        };
        assert_eq!(at(24, 1), "48");
        assert_eq!(at(30_000, 1001), "60");
        assert_eq!(at(60, 1), "120");
    }
}
