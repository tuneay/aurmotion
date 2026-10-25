//! A3.3's evidence (ADR 0084–0086): for each technique, frames of its reference clip above the
//! engine's frames of `primitives-film.json` at the matching moments, one strip a technique;
//! and the time each technique's frame takes to render at 1080p and 4K.
//!
//! ```text
//! cargo run --release -p atelier-engine --example primitive_strips -- [strips] [times]
//! ```
//!
//! Strips go to `target/tmp/a3.3/<code>.png`: the reference's four moments on top, the
//! engine's below, each 480 px wide. The reference videos stay outside git (ADR 0014): they are
//! read from the checkout's `references/`, where the main checkout keeps them (a worktree names
//! the main checkout's with `ATELIER_REFERENCES`), and cut with `ffmpeg` on the `PATH`. Times go to `target/tmp/a3.3/times.txt`: each technique's frame at
//! 1280 × 720, 1920 × 1080 and 3840 × 2160 (every px value scaled), the median of five renders,
//! graph and render apart.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use atelier_doc::{Document, parse_document};
use atelier_engine::exposure::{Shutter, frame_graph};
use atelier_render::{Assets, Renderer};

const DOC: &str = include_str!("../tests/frames/primitives-film.json");
const SPARKLE: &[u8] = include_bytes!("../tests/frames/sparkle.svg");
const FONT: &str = "fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf";

/// A technique: its code, its reference clip (relative to `references/`) and four moments of
/// it in seconds, and the four frames of `primitives-film.json` that answer them.
struct Strip {
    code: &'static str,
    clip: &'static str,
    at: [f64; 4],
    ours: [i64; 4],
}

const P0001: &str = "product-explainer/0001-elevenlabs-agents-architect/source.mp4";
const P0007: &str = "launch-film/0007-openai-introducing-gpt5/source.mp4";
const P0002: &str = "product-explainer/0002-numtera-meet/source.mp4";

/// The moments, from each technique's measurement (`docs/a3.3-primitifler-raporu.md` §3): the
/// reference's frames over the engine's frames of the same phase.
const STRIPS: [Strip; 13] = [
    // 0001 frames 33, 51, 61, 84: the bars part, the text shows, the dots fly.
    Strip {
        code: "T01",
        clip: P0001,
        at: [0.55, 0.85, 1.017, 1.4],
        ours: [150, 153, 156, 165],
    },
    // 0001's word-swap grounds, grained.
    Strip {
        code: "T04",
        clip: P0001,
        at: [54.4, 55.1, 55.8, 56.5],
        ours: [215, 235, 255, 275],
    },
    // 0001 after the cut at frame 539: glyphs arrive pale and settle.
    Strip {
        code: "T05",
        clip: P0001,
        at: [9.1, 9.3, 9.5, 9.75],
        ours: [6, 12, 18, 30],
    },
    // 0001 frames 552, 576, 615, 618: the approach, the jab's start and reach.
    Strip {
        code: "T06",
        clip: P0001,
        at: [9.2, 9.6, 10.25, 10.3],
        ours: [448, 455, 471, 473],
    },
    // 0002 frames 66, 78, 90, 102: the named cursors fly in and orbit their tags.
    Strip {
        code: "T06b",
        clip: P0002,
        at: [2.2, 2.6, 3.0, 3.4],
        ours: [452, 456, 460, 468],
    },
    // 0001 frames 984–1050: the steps list builds.
    Strip {
        code: "T09",
        clip: P0001,
        at: [16.4, 16.8, 17.1, 17.5],
        ours: [580, 590, 600, 620],
    },
    // 0001 frames 120–138: the square grows into the card.
    Strip {
        code: "T12",
        clip: P0001,
        at: [2.0, 2.15, 2.2, 2.3],
        ours: [417, 420, 423, 429],
    },
    // 0001 frames 3249, 3251, 3252, 3258: the word and the ground cut on one frame.
    Strip {
        code: "T13",
        clip: P0001,
        at: [54.15, 54.183, 54.2, 54.3],
        ours: [238, 240, 241, 245],
    },
    // 0001 frames 3438–3461: the iris closes, then the cut.
    Strip {
        code: "T14",
        clip: P0001,
        at: [57.3, 57.45, 57.6, 57.68],
        ours: [319, 323, 327, 334],
    },
    // 0001 frames 103–120: the edges hop in a glyph at a time.
    Strip {
        code: "T17",
        clip: P0001,
        at: [1.72, 1.85, 1.93, 2.0],
        ours: [137, 141, 145, 149],
    },
    // 0001 frames 936, 1056, 1080, 1104: the handles, then the push to Approve.
    Strip {
        code: "T18",
        clip: P0001,
        at: [15.6, 17.6, 18.0, 18.4],
        ours: [506, 516, 526, 540],
    },
    // 0007 M02: the card leaves left and speeds up, the word settles from the right.
    Strip {
        code: "T69",
        clip: P0007,
        at: [5.55, 5.75, 5.8, 6.0],
        ours: [140, 147, 240, 246],
    },
    // 0007 M03: "Introducing", then "GPT-5" typed as the line glides.
    Strip {
        code: "T70",
        clip: P0007,
        at: [6.36, 6.5, 6.7, 7.0],
        ours: [0, 10, 18, 26],
    },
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = args.is_empty();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = root.join("target/tmp/a3.3");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let font = std::fs::read(root.join(FONT)).map_err(|e| format!("{FONT}: {e}"))?;
    let mut renderer = Renderer::new().map_err(|e| e.to_string())?;
    if all || args.iter().any(|a| a == "strips") {
        let refs = std::env::var_os("ATELIER_REFERENCES")
            .map_or_else(|| root.join("references"), PathBuf::from);
        strips(&refs, &out, &font, &mut renderer)?;
    }
    if all || args.iter().any(|a| a == "times") {
        times(&out, &font, &mut renderer)?;
    }
    Ok(())
}

fn assets(font: &[u8]) -> Assets {
    let mut assets = Assets::new();
    assets.insert(font.to_vec());
    assets.insert(SPARKLE.to_vec());
    assets
}

/// `json` with every `…px": N` value multiplied by `k` and rounded: canvas, sizes, positions.
fn scale_px(json: &str, k: f64) -> String {
    let mut rest = json;
    let mut out = String::with_capacity(rest.len());
    while let Some(i) = rest.find("px\": ") {
        let (head, tail) = rest.split_at(i + 5);
        let digits = tail.len() - tail.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (num, tail) = tail.split_at(digits);
        let n: f64 = num.parse().unwrap_or(0.0);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "pixel values far within i64"
        )]
        let v = (n * k).round() as i64;
        let _ = write!(out, "{head}{v}");
        rest = tail;
    }
    out.push_str(rest);
    out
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

fn strips(refs: &Path, out: &Path, font: &[u8], renderer: &mut Renderer) -> Result<(), String> {
    let doc = parse_document(DOC.as_bytes()).map_err(|e| format!("{e:?}"))?;
    let assets = assets(font);
    let solution = atelier_solver::solve(&doc).map_err(|e| format!("{:?}", e.issues))?;
    let work = out.join("cells");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    for s in &STRIPS {
        let clip = refs.join(s.clip);
        let mut cells = Vec::new();
        for (i, t) in s.at.iter().enumerate() {
            let cell = work.join(format!("{}-ref-{i}.png", s.code));
            ffmpeg(&[
                "-ss",
                &format!("{t:.3}"),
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
        for (i, &n) in s.ours.iter().enumerate() {
            let graph = frame_graph(&doc, &solution, n, &assets, Shutter::CLOSED)
                .map_err(|e| e.to_string())?;
            let frame = renderer.render(&graph).map_err(|e| e.to_string())?;
            let full = work.join(format!("{}-ours-{i}-full.png", s.code));
            std::fs::write(&full, frame.png().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            let cell = work.join(format!("{}-ours-{i}.png", s.code));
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
        let strip = out.join(format!("{}.png", s.code));
        args.push(strip.to_string_lossy().into_owned());
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        ffmpeg(&args)?;
        let _ = writeln!(std::io::stdout(), "{}", strip.display());
    }
    Ok(())
}

fn times(out: &Path, font: &[u8], renderer: &mut Renderer) -> Result<(), String> {
    let assets = assets(font);
    let mut report = String::from(
        "technique frame: graph ms / render ms at 1280×720, 1920×1080, 3840×2160 (median of 5)\n",
    );
    let docs: Vec<(&str, Document)> = [("720p", 1.0), ("1080p", 1.5), ("4K", 3.0)]
        .into_iter()
        .map(|(name, k)| {
            (
                name,
                parse_document(scale_px(DOC, k).as_bytes()).unwrap_or_else(|e| panic!("{e:?}")),
            )
        })
        .collect();
    for s in &STRIPS {
        let n = s.ours[2];
        let _ = write!(report, "{} {n}:", s.code);
        for (name, doc) in &docs {
            let solution = atelier_solver::solve(doc).map_err(|e| format!("{:?}", e.issues))?;
            let mut graph_ms = Vec::new();
            let mut render_ms = Vec::new();
            for _ in 0..5 {
                let t = Instant::now();
                let graph = frame_graph(doc, &solution, n, &assets, Shutter::CLOSED)
                    .map_err(|e| e.to_string())?;
                graph_ms.push(t.elapsed().as_secs_f64() * 1000.0);
                let t = Instant::now();
                renderer.render(&graph).map_err(|e| e.to_string())?;
                render_ms.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            graph_ms.sort_by(f64::total_cmp);
            render_ms.sort_by(f64::total_cmp);
            let _ = write!(report, " {name} {:.1} / {:.1}", graph_ms[2], render_ms[2]);
        }
        report.push('\n');
    }
    std::fs::write(out.join("times.txt"), &report).map_err(|e| e.to_string())?;
    let _ = write!(std::io::stdout(), "{report}");
    Ok(())
}
