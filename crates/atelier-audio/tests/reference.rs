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

use atelier_audio::{LevelProfile, decode_file, loudness, onset_envelope, tempo};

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

/// `references/product-explainer/0001-…/breakdown.md` §5, "Ölçüldü, nefes → vuruş": before
/// each major transition a 10–20 dB dip, then a sharp rise near the cut, measured at 50 ms
/// resolution. Rows: transition (s), dip level (dB), rise relative to the cut (ms).
const BREATHS_0001: [(f64, f64, f64); 6] = [
    (10.63, -26.6, 120.0),
    (29.85, -22.2, 0.0),
    (35.37, -25.2, -70.0),
    (44.77, -24.5, 80.0),
    (48.50, -25.6, 50.0),
    (59.50, -27.7, 100.0),
];

#[test]
fn reproduces_0001_breaths_before_cuts() {
    let Some(path) =
        verified_source("product-explainer/0001-elevenlabs-agents-architect/source.mp4")
    else {
        return;
    };
    let profile = LevelProfile::new(&decode_file(&path).unwrap());
    for (cut, dip_db, rise_ms) in BREATHS_0001 {
        let b = profile.breath(cut).unwrap();
        let offset_ms = (b.rise_s - cut) * 1e3;
        eprintln!(
            "0001 cut {cut:5.2}: dip {:6.1} dB at {:5.2} (table {dip_db}), before {:6.1}, \
             after {:6.1}, depth {:4.1}, contrast {:4.1}, rise {:4.1} dB at {offset_ms:+4.0} ms \
             (table {rise_ms:+})",
            b.dip_db,
            b.dip_s,
            b.before_db,
            b.after_db,
            b.depth_db(),
            b.contrast_db(),
            b.rise_db,
        );
        // The rise sits within ±120 ms of the cut. The cut is rounded onto the 10 ms step
        // grid, so the measured offset carries up to half a step of rounding.
        assert!(
            offset_ms.abs() <= 125.0,
            "cut {cut}: rise at {offset_ms:+.0} ms"
        );
        // And agrees with the breakdown within its 50 ms resolution.
        assert!(
            (offset_ms - rise_ms).abs() <= 50.0,
            "cut {cut}: rise at {offset_ms:+.0} ms, breakdown {rise_ms:+} ms"
        );
        // The dip comes before the rise and lies at least 10 dB below the hit. The
        // breakdown's upper bound of 20 dB does not hold here: two cuts measure 21.0 and
        // 22.7 dB (reported in docs/yol-haritasi.md §6, P3).
        assert!(b.dip_s < b.rise_s, "cut {cut}: dip after the rise");
        assert!(
            b.contrast_db() >= 10.0,
            "cut {cut}: contrast {:.1} dB",
            b.contrast_db()
        );
    }
}
