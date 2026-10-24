//! Headless render worker for the cloud render farm, built on atelier-engine.
//!
//! For now one command renders one frame:
//!
//! ```text
//! atelier-render-worker <document.json> <frame> <out.png> [asset file…]
//! ```
//!
//! It writes the PNG and, beside it, `<out.png>.render.json`: the render record.
//!
//! Architecture: `docs/render-mimarisi.md` §11, `docs/teknoloji-yigini.md` §2.

use std::io::Write as _;
use std::process::ExitCode;

use atelier_render::{Assets, Renderer};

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
    let [doc, frame, out, asset_files @ ..] = args else {
        return Err(
            "usage: atelier-render-worker <document.json> <frame> <out.png> [asset file…]".into(),
        );
    };
    let read = |path: &str| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let doc = atelier_doc::parse_document(&read(doc)?).map_err(|e| format!("{doc}: {e:?}"))?;
    let frame: i64 = frame.parse().map_err(|e| format!("frame {frame}: {e}"))?;
    let mut assets = Assets::new();
    for path in asset_files {
        assets.insert(read(path)?);
    }
    let mut renderer = Renderer::new().map_err(|e| e.to_string())?;
    let out_frame = atelier_engine::render_frame(&doc, frame, &assets, &mut renderer)
        .map_err(|e| e.to_string())?;
    let png = out_frame.frame.png().map_err(|e| e.to_string())?;
    std::fs::write(out, png).map_err(|e| format!("{out}: {e}"))?;
    let record = out_frame.record.to_json().map_err(|e| e.to_string())?;
    let record_path = format!("{out}.render.json");
    std::fs::write(&record_path, record).map_err(|e| format!("{record_path}: {e}"))
}
