//! Headless render worker for the cloud render farm, built on atelier-engine.
//!
//! ```text
//! atelier-render-worker <document.json> <frames> <out> [asset file…]
//! ```
//!
//! `<frames>` is one frame (`51`), a range (`0..60`, end excluded) or `film`, the whole film.
//! One frame writes a PNG; a range or the film writes a video, its codec named by the
//! extension: `.mp4` is H.264, `.mov` is ProRes 422 HQ (ADR 0040). Video goes through `ffmpeg`
//! on the `PATH`.
//!
//! Beside the output it writes `<out>.render.json`: the render record, and for a video the
//! encoder's record with it.
//!
//! Architecture: `docs/render-mimarisi.md` §11, `docs/teknoloji-yigini.md` §2.

use std::io::Write as _;
use std::ops::Range;
use std::path::Path;
use std::process::ExitCode;

use atelier_media::{Codec, Ffmpeg};
use atelier_render::{Assets, Renderer};

const USAGE: &str =
    "usage: atelier-render-worker <document.json> <frame | first..end | film> <out> [asset file…]";

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let [doc_path, frames, out, asset_files @ ..] = args else {
        return Err(USAGE.into());
    };
    let read = |path: &str| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let doc =
        atelier_doc::parse_document(&read(doc_path)?).map_err(|e| format!("{doc_path}: {e:?}"))?;
    let mut assets = Assets::new();
    for path in asset_files {
        assets.insert(read(path)?);
    }
    let mut renderer = Renderer::new().map_err(|e| e.to_string())?;
    let record_path = format!("{out}.render.json");
    let record = if let Ok(frame) = frames.parse::<i64>() {
        let still = atelier_engine::render_frame(&doc, frame, &assets, &mut renderer)
            .map_err(|e| e.to_string())?;
        let png = still.frame.png().map_err(|e| e.to_string())?;
        std::fs::write(out, png).map_err(|e| format!("{out}: {e}"))?;
        still.record.to_json().map_err(|e| e.to_string())?
    } else {
        let range = if frames == "film" {
            atelier_engine::film_frames(&doc).map_err(|e| e.to_string())?
        } else {
            range(frames)?
        };
        let codec = codec(out)?;
        let ffmpeg = Ffmpeg::system().map_err(|e| e.to_string())?;
        let video = atelier_engine::render_video(
            &doc,
            range,
            &assets,
            &mut renderer,
            &ffmpeg,
            codec,
            Path::new(out),
        )
        .map_err(|e| e.to_string())?;
        video.to_json().map_err(|e| e.to_string())?
    };
    std::fs::write(&record_path, record).map_err(|e| format!("{record_path}: {e}"))
}

/// `first..end`, end excluded.
fn range(frames: &str) -> Result<Range<i64>, String> {
    let bad = || format!("frames {frames}: one frame, first..end or film\n{USAGE}");
    let (first, end) = frames.split_once("..").ok_or_else(bad)?;
    Ok(first.parse().map_err(|_| bad())?..end.parse().map_err(|_| bad())?)
}

/// The codec the output's extension names.
fn codec(out: &str) -> Result<Codec, String> {
    let ext = Path::new(out).extension().and_then(|e| e.to_str());
    [Codec::H264, Codec::ProRes422Hq]
        .into_iter()
        .find(|c| Some(c.extension()) == ext)
        .ok_or_else(|| format!("{out}: a video is .mp4 (H.264) or .mov (ProRes 422 HQ)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_and_codecs_are_read_from_the_arguments() {
        assert_eq!(range("0..60"), Ok(0..60));
        assert!(range("0-60").is_err());
        assert!(range("a..60").is_err());
        assert_eq!(codec("out/film.mp4"), Ok(Codec::H264));
        assert_eq!(codec("film.mov"), Ok(Codec::ProRes422Hq));
        assert!(codec("film.mkv").is_err());
        assert!(codec("film").is_err());
    }
}
