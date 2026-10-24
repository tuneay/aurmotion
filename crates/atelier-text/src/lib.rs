//! Text shaping, layout and glyph outlines (ADR 0036), and the hairline measurement
//! (ADR 0037).
//!
//! One call sets a block of text in one font: [`set`] shapes each line with `harfrust` in the
//! film's language, places it by the `text@1` rules and returns the glyphs with their unhinted
//! outlines from skrifa. Nothing is rounded to the pixel grid: positions are subpixel and the
//! rasterizer sees the true contours (`render-mimarisi.md` §5). Every variation axis is set
//! explicitly; a font never falls back to another (`TYP-08`).
//!
//! - **x** is where `align` puts each line: its start, middle or end.
//! - **y** is the middle of the box from the first line's cap height to the last line's
//!   baseline, so a block sits still when its glyphs change and centers optically across fonts.
//! - Lines break only at U+000A; `text@1` has no measure to wrap to.
//! - Tracking goes between clusters, never after a line's last one, so centering stays exact.
//!
//! Architecture: `docs/render-mimarisi.md` §5, `docs/tipografi-stratejisi.md` §5.

mod hairline;
mod outline;
mod shape;

use std::collections::BTreeMap;
use std::fmt;

pub use hairline::{Hairline, Stroke, thinnest};
pub use outline::Seg;
pub use shape::set;

/// The shaper and outline versions; they decide glyph positions and contours, so the render
/// record names them. `Cargo.toml` and this must agree (a test checks).
pub const SHAPER: &str = "harfrust 0.12.0, skrifa 0.44.0";

/// Where `align` puts each line relative to `x`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Align {
    /// The line starts at `x`.
    Start,
    /// The line's middle is at `x`.
    Center,
    /// The line ends at `x`.
    End,
}

/// What to set: the text, its language and style, and the size it lands at.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting<'a> {
    /// The text; U+000A breaks a line.
    pub text: &'a str,
    /// BCP 47, as the document's `Language` writes it.
    pub language: &'a str,
    /// The em size in design pixels.
    pub size_px: f64,
    /// The `wght` axis value; it must lie inside the font's range.
    pub weight: i64,
    /// Thousandths of an em added between clusters.
    pub tracking_milli_em: i64,
    /// Baseline to baseline, in thousandths of the size.
    pub line_height_milli: i64,
    /// Horizontal placement of each line.
    pub align: Align,
    /// The size in output pixels, after every scale: `opsz` follows it.
    pub optical_px: f64,
}

/// A set block, its origin the anchor (`x`, `y`); y grows downward.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// The axis values used, in the font's axis order: `(tag, value)`.
    pub axes: Vec<(String, f32)>,
    /// Design pixels per font unit.
    pub scale: f64,
    /// Font units per em.
    pub units_per_em: u16,
    /// Each line, top first.
    pub lines: Vec<Line>,
    /// Every glyph, in reading order.
    pub glyphs: Vec<Glyph>,
    /// Each distinct glyph's outline in font units, y up.
    pub outlines: BTreeMap<u32, Vec<Seg>>,
}

/// One line's box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// The baseline's y, in design pixels from the anchor.
    pub baseline: f64,
    /// Where the line starts, in design pixels from the anchor.
    pub start: f64,
    /// Its advance width, tracking included.
    pub width: f64,
}

/// A placed glyph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    /// The glyph id.
    pub id: u32,
    /// Its origin on the baseline, in design pixels from the anchor.
    pub origin: [f64; 2],
    /// The byte offset of its cluster in the text.
    pub cluster: u32,
}

impl Block {
    /// Every glyph's outline in design pixels from the anchor, y down; one path per glyph,
    /// glyphs without contours (a space) left out.
    #[must_use]
    pub fn paths(&self) -> Vec<Vec<Seg>> {
        let s = self.scale;
        self.glyphs
            .iter()
            .filter_map(|g| {
                let outline = self.outlines.get(&g.id).filter(|o| !o.is_empty())?;
                let [ox, oy] = g.origin;
                let m = |p: [f64; 2]| [ox + s * p[0], oy - s * p[1]];
                Some(outline.iter().map(|seg| seg.map(m)).collect())
            })
            .collect()
    }

    /// The thinnest stroke among the block's glyphs (ADR 0037), or `None` if no glyph has a
    /// stroke with two parallel edges.
    #[must_use]
    pub fn hairline(&self) -> Option<Hairline> {
        let step = f64::from(self.units_per_em) / hairline::STEPS_PER_EM;
        self.outlines
            .iter()
            .filter_map(|(&id, outline)| {
                thinnest(outline, step).map(|stroke| Hairline {
                    glyph: id,
                    stroke,
                    em: stroke.thickness / f64::from(self.units_per_em),
                    px: stroke.thickness * self.scale,
                })
            })
            .min_by(|a, b| a.em.total_cmp(&b.em).then(a.glyph.cmp(&b.glyph)))
    }
}

/// Why a text could not be set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TextCode {
    /// The font file does not parse.
    Font,
    /// The weight lies outside the font's `wght` range; faking it is forbidden.
    Weight,
    /// The font has no glyph for a character, and no font falls in for it (`TYP-08`).
    MissingGlyph,
    /// Right-to-left or vertical text; bidi comes with the scripts that need it.
    Direction,
    /// The font has no cap height, so the block cannot be placed.
    CapHeight,
}

impl TextCode {
    /// The code as reports write it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            TextCode::Font => "font",
            TextCode::Weight => "weight",
            TextCode::MissingGlyph => "missing_glyph",
            TextCode::Direction => "direction",
            TextCode::CapHeight => "cap_height",
        }
    }
}

/// A coded text error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextError {
    /// What went wrong.
    pub code: TextCode,
    /// For people.
    pub message: String,
}

impl TextError {
    pub(crate) fn new(code: TextCode, message: impl Into<String>) -> TextError {
        TextError {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for TextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for TextError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_versions_match_the_workspace() {
        let manifest = include_str!("../../../Cargo.toml");
        for (name, version) in SHAPER.split(", ").filter_map(|s| s.split_once(' ')) {
            assert!(
                manifest.contains(&format!("{name} = \"={version}\"")),
                "{name} {version}"
            );
        }
    }
}
