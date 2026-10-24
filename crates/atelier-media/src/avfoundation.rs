//! Apple's decoder as an independent check of our files (macOS, ADR 0040): `avfoundation.swift`,
//! compiled with `swiftc` on first use. It decodes every frame, reports the tags AVFoundation
//! reads, and shows chosen pixels as a color-managed player shows them on an sRGB display.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{MediaCode, MediaError};

const SOURCE: &str = include_str!("avfoundation.swift");

/// What AVFoundation read of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppleRead {
    /// The track's four-character codec: `avc1`, `apch`.
    pub codec: String,
    /// The color tags as Core Media names them: `ITU_R_709_2`, `IEC_sRGB`…
    pub primaries: String,
    /// Transfer function.
    pub transfer: String,
    /// Y'CbCr matrix.
    pub matrix: String,
    /// `0` for video range, `-` where the format does not say.
    pub full_range: String,
    /// `completed`, or `failed` and the reader's error.
    pub status: String,
    /// Frames decoded.
    pub frames: u64,
    /// Each asked-for point of the asked-for frame as `0xRRGGBB` on an sRGB display.
    pub pixels: Vec<u32>,
}

/// Decodes `file` with AVFoundation; reads `points` of frame `frame`. The helper is built into
/// `helpers` once per source version.
///
/// # Errors
///
/// [`MediaCode::Decoder`]: `swiftc` or the helper failed, or the helper's report is incomplete.
pub fn apple_read(
    file: &Path,
    frame: u64,
    points: &[(u32, u32)],
    helpers: &Path,
) -> Result<AppleRead, MediaError> {
    let helper = helper(helpers)?;
    let mut args = vec![file.as_os_str().to_owned(), frame.to_string().into()];
    for (x, y) in points {
        args.extend([x.to_string().into(), y.to_string().into()]);
    }
    let out = Command::new(&helper)
        .args(&args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| MediaError::new(MediaCode::Decoder, format!("{}: {e}", helper.display())))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        return Err(MediaError::new(
            MediaCode::Decoder,
            format!("AVFoundation: {}", text.trim()),
        ));
    }
    let line = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key} ")))
            .map(str::to_owned)
            .ok_or_else(|| MediaError::new(MediaCode::Decoder, format!("AVFoundation: no {key}")))
    };
    let frames = line("frames")?;
    let pixels = text
        .lines()
        .filter(|l| l.starts_with("pixel "))
        .map(|l| {
            l.rsplit(' ')
                .next()
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .ok_or_else(|| MediaError::new(MediaCode::Decoder, format!("AVFoundation: {l}")))
        })
        .collect::<Result<_, _>>()?;
    Ok(AppleRead {
        codec: line("codec")?,
        primaries: line("primaries")?,
        transfer: line("transfer")?,
        matrix: line("matrix")?,
        full_range: line("full_range")?,
        status: line("status")?,
        frames: frames.parse().map_err(|_| {
            MediaError::new(MediaCode::Decoder, format!("AVFoundation: frames {frames}"))
        })?,
        pixels,
    })
}

/// The helper for this source in `dir`, built if missing. It is built under a name of its own
/// and moved into place, so two builds at once never see a half-written file.
fn helper(dir: &Path) -> Result<PathBuf, MediaError> {
    static BUILDS: AtomicU64 = AtomicU64::new(0);
    let failed = |m: String| MediaError::new(MediaCode::Decoder, m);
    // FNV-1a: the name changes with the source, so an old helper is never run.
    let version = SOURCE.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    let path = dir.join(format!("avfoundation-{version:016x}"));
    if path.exists() {
        return Ok(path);
    }
    std::fs::create_dir_all(dir).map_err(|e| failed(format!("{}: {e}", dir.display())))?;
    let n = BUILDS.fetch_add(1, Ordering::Relaxed);
    let source = dir.join(format!(
        "avfoundation-{version:016x}.{}.{n}.swift",
        std::process::id()
    ));
    let built = source.with_extension("bin");
    std::fs::write(&source, SOURCE).map_err(|e| failed(format!("{}: {e}", source.display())))?;
    let out = Command::new("swiftc")
        .args(["-O", "-suppress-warnings"])
        .arg(&source)
        .arg("-o")
        .arg(&built)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| failed(format!("swiftc: {e}")))?;
    let _ = std::fs::remove_file(&source);
    if !out.status.success() {
        return Err(failed(format!(
            "swiftc: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    std::fs::rename(&built, &path).map_err(|e| failed(format!("{}: {e}", path.display())))?;
    Ok(path)
}
