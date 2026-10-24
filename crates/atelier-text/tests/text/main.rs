//! Setting real fonts from the verified library (`fonts/`). The files stay outside git
//! (ADR 0020): `python3 -I fonts/_tools/fetch.py` brings them back, and a missing one fails
//! the test instead of skipping it. `scripts/check.sh rust` fetches the families these tests
//! use.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

mod hairline;
mod layout;
mod overlap;
mod shaping;

use atelier_text::{Align, Block, Setting, set};

/// A font file of the library, by family and file name.
pub(crate) fn font(family: &str, file: &str) -> Vec<u8> {
    let path = format!("{}/../../fonts/{family}/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| {
        panic!("{path}: {e}; fetch it with `python3 -I fonts/_tools/fetch.py {family}`")
    })
}

pub(crate) const FRAUNCES: (&str, &str) = ("fraunces", "Fraunces[SOFT,WONK,opsz,wght].ttf");
pub(crate) const BODONI: (&str, &str) = ("bodoni-moda", "BodoniModa[opsz,wght].ttf");
pub(crate) const NEWSREADER: (&str, &str) = ("newsreader", "Newsreader[opsz,wght].ttf");
pub(crate) const JETBRAINS: (&str, &str) = ("jetbrains-mono", "JetBrainsMono[wght].ttf");

/// A setting at 100 px, weight 400, no tracking, line height 1.2, start-aligned, in Turkish.
pub(crate) fn setting(text: &str) -> Setting<'_> {
    Setting {
        text,
        language: "tr",
        size_px: 100.0,
        weight: 400,
        tracking_milli_em: 0,
        line_height_milli: 1200,
        align: Align::Start,
        optical_px: 100.0,
    }
}

pub(crate) fn sets(file: (&str, &str), s: &Setting<'_>) -> Block {
    set(&font(file.0, file.1), s).unwrap()
}
