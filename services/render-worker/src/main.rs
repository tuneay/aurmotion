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
//! Beside the output it writes `<out>.render.json`: the hash report (every frame's hash and the
//! render record, ADR 0050), and for a video the encoder's record with it. A video is a final
//! render: it goes through the quality gates (ADR 0057), their report is `<out>.gates.json`, and
//! a failing gate fails the run.
//!
//! Architecture: `docs/render-mimarisi.md` §11, `docs/teknoloji-yigini.md` §2.

use std::io::Write as _;
use std::ops::Range;
use std::path::Path;
use std::process::ExitCode;

use atelier_engine::gate::{Delivery, final_video};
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
    let failed = |e: atelier_engine::EngineError| e.to_string();
    if let Ok(frame) = frames.parse::<i64>() {
        let (still, report) =
            atelier_engine::render_still(&doc, frame, &assets, &mut renderer).map_err(failed)?;
        let png = still.png().map_err(|e| e.to_string())?;
        std::fs::write(out, png).map_err(|e| format!("{out}: {e}"))?;
        let record = report.to_json().map_err(failed)?;
        return std::fs::write(&record_path, record).map_err(|e| format!("{record_path}: {e}"));
    }
    let range = if frames == "film" {
        atelier_engine::film_frames(&doc).map_err(|e| e.to_string())?
    } else {
        range(frames)?
    };
    let codec = codec(out)?;
    let ffmpeg = Ffmpeg::system().map_err(|e| e.to_string())?;
    let scratch = std::env::temp_dir().join("atelier-gates");
    let delivery = Delivery {
        ffmpeg: &ffmpeg,
        codec,
        out: Path::new(out),
        scratch: &scratch,
    };
    let made = final_video(&doc, range, &assets, &mut renderer, delivery).map_err(failed)?;
    let record = made.rendered.to_json().map_err(failed)?;
    std::fs::write(&record_path, record).map_err(|e| format!("{record_path}: {e}"))?;
    let gates_path = format!("{out}.gates.json");
    let gates = made.gates.to_json().map_err(failed)?;
    std::fs::write(&gates_path, gates).map_err(|e| format!("{gates_path}: {e}"))?;
    let failing: Vec<&str> = made
        .gates
        .lines
        .iter()
        .filter(|l| !l.passed)
        .map(|l| l.gate.as_str())
        .collect();
    if failing.is_empty() {
        Ok(())
    } else {
        Err(format!("{out}: failed gates {failing:?}; see {gates_path}"))
    }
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
