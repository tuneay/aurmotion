//! 3.3c's evidence (ADR 0096): 0001's T18 camera, its reference frames above the engine's
//! frames of `camera-film.json` at the same moments. Film frame `f` is the reference's frame
//! `1040 + f`, both at 60 fps.
//!
//! ```text
//! cargo run --release -p atelier-engine --example camera_strip
//! ```
//!
//! Two strips go to `target/tmp/a3.3c/`: `T18-pan.png` (the list, the pan's end, the cut, the
//! pan out of it) and `T18-pull.png` (the button at rest, the pull-out, its end, the cut to the
//! next shot), the reference's four frames on top, the engine's below, each 480 px wide. The
//! reference video stays outside git (ADR 0014): it is read from the checkout's `references/`
//! (a worktree names the main checkout's with `ATELIER_REFERENCES`) and cut with `ffmpeg`.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use atelier_doc::parse_document;
use atelier_engine::exposure::frame_graph;
use atelier_render::{Assets, Renderer};

const DOC: &str = include_str!("../tests/frames/camera-film.json");
const SHAPES: [&[u8]; 3] = [
    include_bytes!("../tests/frames/card.svg"),
    include_bytes!("../tests/frames/button.svg"),
    include_bytes!("../tests/frames/chip.svg"),
];
const FONT: &str = "fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf";
const CLIP: &str = "product-explainer/0001-elevenlabs-agents-architect/source.mp4";

/// The reference's frame of film frame 0.
const SOURCE: i64 = 1040;

/// The strips: a name and four reference frames.
const STRIPS: [(&str, [i64; 4]); 2] = [
    ("T18-pan", [1051, 1071, 1072, 1080]),
    ("T18-pull", [1110, 1138, 1145, 1146]),
];

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = root.join("target/tmp/a3.3c");
    let work = out.join("cells");
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let refs = std::env::var_os("ATELIER_REFERENCES")
        .map_or_else(|| root.join("references"), PathBuf::from);
    let clip = refs.join(CLIP);
    let mut assets = Assets::new();
    assets.insert(std::fs::read(root.join(FONT)).map_err(|e| format!("{FONT}: {e}"))?);
    for shape in SHAPES {
        assets.insert(shape.to_vec());
    }
    let doc = parse_document(DOC.as_bytes()).map_err(|e| format!("{e:?}"))?;
    let solution = atelier_solver::solve(&doc).map_err(|e| format!("{:?}", e.issues))?;
    let mut renderer = Renderer::new().map_err(|e| e.to_string())?;
    for (name, frames) in STRIPS {
        let mut cells = Vec::new();
        for n in frames {
            let cell = work.join(format!("{name}-ref-{n}.png"));
            #[expect(clippy::cast_precision_loss, reason = "frame numbers far below 2^53")]
            let at = n as f64 / 60.0;
            ffmpeg(&[
                "-ss",
                &format!("{at:.6}"),
                "-i",
                &clip.to_string_lossy(),
                "-frames:v",
                "1",
                "-vf",
                "scale=480:270:flags=lanczos",
                &cell.to_string_lossy(),
            ])?;
            cells.push(cell);
        }
        for n in frames {
            let graph =
                frame_graph(&doc, &solution, n - SOURCE, &assets).map_err(|e| e.to_string())?;
            let frame = renderer.render(&graph).map_err(|e| e.to_string())?;
            let full = work.join(format!("{name}-ours-{n}-full.png"));
            std::fs::write(&full, frame.png().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            let cell = work.join(format!("{name}-ours-{n}.png"));
            ffmpeg(&[
                "-i",
                &full.to_string_lossy(),
                "-vf",
                "scale=480:270:flags=lanczos,format=rgb24",
                &cell.to_string_lossy(),
            ])?;
            cells.push(cell);
        }
        let mut args: Vec<String> = Vec::new();
        for c in &cells {
            args.push("-i".into());
            args.push(c.to_string_lossy().into_owned());
        }
        let layout = "0_0|480_0|960_0|1440_0|0_274|480_274|960_274|1440_274";
        args.push("-filter_complex".into());
        args.push(format!(
            "xstack=inputs=8:layout={layout}:fill=white,pad=1920:548:0:0:white"
        ));
        let strip = out.join(format!("{name}.png"));
        args.push(strip.to_string_lossy().into_owned());
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        ffmpeg(&args)?;
        let _ = writeln!(std::io::stdout(), "{}", strip.display());
    }
    Ok(())
}

fn ffmpeg(args: &[&str]) -> Result<(), String> {
    let status = Command::new("ffmpeg")
        .args(["-v", "error", "-y"])
        .args(args)
        .status()
        .map_err(|e| format!("ffmpeg: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("ffmpeg {args:?}: {status}"))
    }
}
