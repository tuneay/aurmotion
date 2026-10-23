//! Reproduces the audio measurements of the reference library with the engine.
//!
//! The videos stay outside git (ADR 0014), so these tests run only where they are present
//! and skip with a message elsewhere, CI included. Each video is checked against
//! `references/sources.sha256` before it is measured, so a result is tied to one file.
//!
//! Videos are read from `references/` next to this workspace, or from the directory in
//! `ATELIER_REFERENCES_DIR` (a git worktree has no videos; point it at the main checkout).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use atelier_audio::{decode_file, loudness, onset_envelope, tempo};

fn references_dir() -> PathBuf {
    std::env::var_os("ATELIER_REFERENCES_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../references"),
        PathBuf::from,
    )
}

/// The video at `relative` once its SHA-256 matches the manifest; `None` if it is absent.
#[expect(
    clippy::print_stderr,
    reason = "a skipped reference test must say why (ADR 0014)"
)]
fn verified_source(relative: &str) -> Option<PathBuf> {
    let dir = references_dir();
    let path = dir.join(relative);
    if !path.exists() {
        eprintln!(
            "skipped: {} is absent; reference videos stay outside git (ADR 0014). \
             Set ATELIER_REFERENCES_DIR to a checkout that has them.",
            path.display()
        );
        return None;
    }
    let manifest =
        fs::read_to_string(dir.join("sources.sha256")).expect("references/sources.sha256");
    let expected = manifest
        .lines()
        .find_map(|line| line.split_once("  ").filter(|(_, file)| *file == relative))
        .map_or_else(
            || panic!("{relative} is not listed in sources.sha256"),
            |(hash, _)| hash.to_owned(),
        );
    let output = Command::new("shasum")
        .args(["-a", "256"])
        .arg(&path)
        .output()
        .expect("shasum is needed to verify reference videos");
    let stdout = String::from_utf8(output.stdout).expect("shasum prints ASCII");
    let actual = stdout.split_whitespace().next().unwrap_or_default();
    assert_eq!(actual, expected, "{relative} does not match sources.sha256");
    Some(path)
}

fn assert_within(name: &str, actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{name}: {actual:.3} is not within ±{tolerance} of {expected}"
    );
}

/// `references/launch-film/0007-…/breakdown.md`, "Ölçüldü, seviye" and "Ölçüldü, tempo":
/// integrated −17.6 LUFS, LRA 8.5 LU, true peak −2.3 dBTP (ffmpeg ebur128), ~94 BPM.
#[test]
fn reproduces_0007_loudness_and_tempo() {
    let Some(path) = verified_source("launch-film/0007-openai-introducing-gpt5/source.mp4") else {
        return;
    };
    let pcm = decode_file(&path).unwrap();
    let level = loudness(&pcm);
    let beat = tempo(&onset_envelope(&pcm)).unwrap();
    eprintln!(
        "0007: {} Hz, {:.4} s, I = {:.2} LUFS, LRA = {:.2} LU, TP = {:.2} dBTP, tempo = {:.2} BPM \
         (period {:.4} s, {} beats)",
        pcm.sample_rate(),
        pcm.duration_s(),
        level.integrated_lufs.unwrap(),
        level.range_lu.unwrap(),
        level.true_peak_dbtp.unwrap(),
        beat.bpm,
        beat.period_s,
        beat.beats_s.len(),
    );
    assert_within("integrated", level.integrated_lufs.unwrap(), -17.6, 0.1);
    assert_within("range", level.range_lu.unwrap(), 8.5, 0.2);
    assert_within("true peak", level.true_peak_dbtp.unwrap(), -2.3, 0.2);
    assert_within("tempo", beat.bpm, 94.0, 1.0);
}
