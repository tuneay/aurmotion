//! Shaping with `harfrust` and layout by the `text@1` rules (ADR 0036).

use std::collections::BTreeMap;

use harfrust::{
    BufferFlags, Direction, FontRef, Language, ShapeOptions, Shaper, ShaperData, ShaperInstance,
    UnicodeBuffer,
};
use skrifa::instance::{Location, Size};
use skrifa::outline::DrawSettings;
use skrifa::raw::TableProvider;
use skrifa::setting::VariationSetting;
use skrifa::{GlyphId, MetadataProvider, Tag};

use crate::outline::{Pen, Seg};
use crate::{Align, Block, Glyph, Line, Setting, TextCode, TextError};

/// Sets `setting.text` in the font `font` (a TrueType or OpenType file).
///
/// # Errors
///
/// The font does not parse, the weight is outside its `wght` range, a character has no
/// glyph, a line runs right to left, or the font has no cap height.
pub fn set(font: &[u8], setting: &Setting<'_>) -> Result<Block, TextError> {
    let font = FontRef::new(font).map_err(|e| TextError::new(TextCode::Font, e.to_string()))?;
    let axes = axes(&font, setting)?;
    let location = font.axes().location(
        axes.iter()
            .map(|&(tag, value)| VariationSetting::new(tag, value)),
    );
    let metrics = font.metrics(Size::unscaled(), &location);
    let upem = f64::from(metrics.units_per_em);
    let scale = setting.size_px / upem;
    let cap = metrics
        .cap_height
        .ok_or_else(|| TextError::new(TextCode::CapHeight, "the font has no OS/2 cap height"))?;

    let data = ShaperData::new(&font);
    let instance = ShaperInstance::from_coords(&font, location.coords().iter().copied());
    let shaper = data.shaper(&font).instance(Some(&instance)).build();
    let language: Language = setting
        .language
        .parse()
        .map_err(|e: &str| TextError::new(TextCode::Font, format!("language: {e}")))?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "tracking is −200–200 milli-em and the em at most 65 535 units"
    )]
    let tracking = setting.tracking_milli_em as f64 * upem / 1000.0;

    // Each line in font units: glyphs at their pen position, then its width.
    let mut runs = Vec::new();
    let mut base = 0u32;
    for text in setting.text.split('\n') {
        runs.push(shape_line(&shaper, &language, text, base, tracking)?);
        base += u32::try_from(text.len() + 1).unwrap_or(u32::MAX);
    }

    // Lines: baselines `pitch` apart, the cap-to-baseline box centered on the anchor.
    #[expect(
        clippy::cast_precision_loss,
        reason = "line height is 500–3000 milli and lines are far fewer than 2^53"
    )]
    let (pitch, count) = (
        setting.size_px * setting.line_height_milli as f64 / 1000.0,
        (runs.len() - 1) as f64,
    );
    let first = (f64::from(cap) * scale - count * pitch) / 2.0;
    let mut lines = Vec::with_capacity(runs.len());
    let mut glyphs = Vec::new();
    let mut baseline = first;
    for (placed, width) in runs {
        let width = width * scale;
        let start = match setting.align {
            Align::Start => 0.0,
            Align::Center => -width / 2.0,
            Align::End => -width,
        };
        glyphs.extend(placed.into_iter().map(|(id, x, y, cluster)| Glyph {
            id,
            origin: [start + x * scale, baseline - y * scale],
            cluster,
        }));
        lines.push(Line {
            baseline,
            start,
            width,
        });
        baseline += pitch;
    }

    let outlines = outlines(&font, &location, &glyphs)?;
    Ok(Block {
        axes: axes.iter().map(|(t, v)| (t.to_string(), *v)).collect(),
        scale,
        units_per_em: metrics.units_per_em,
        lines,
        glyphs,
        outlines,
    })
}

/// A glyph in a line, in font units: id, pen x with its offset, y offset, cluster.
type Placed = (u32, f64, f64, u32);

/// One line shaped: its glyphs and its advance width with tracking, in font units.
fn shape_line(
    shaper: &Shaper<'_>,
    language: &Language,
    text: &str,
    base: u32,
    tracking: f64,
) -> Result<(Vec<Placed>, f64), TextError> {
    let mut buffer = UnicodeBuffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    if !text.is_empty() && buffer.direction() != Direction::LeftToRight {
        return Err(TextError::new(
            TextCode::Direction,
            format!("`{text}` does not run left to right"),
        ));
    }
    buffer.set_direction(Direction::LeftToRight);
    buffer.set_language(language.clone());
    buffer.set_flags(BufferFlags::BEGINNING_OF_TEXT | BufferFlags::END_OF_TEXT);
    let out = shaper.shape(buffer, ShapeOptions::new());
    let (infos, positions) = (out.glyph_infos(), out.glyph_positions());
    let mut pen = 0.0;
    let mut glyphs = Vec::with_capacity(infos.len());
    for (i, (info, pos)) in infos.iter().zip(positions).enumerate() {
        if info.glyph_id == 0 {
            let c = usize::try_from(info.cluster)
                .ok()
                .and_then(|at| text.get(at..))
                .and_then(|rest| rest.chars().next())
                .unwrap_or('\u{fffd}');
            return Err(TextError::new(
                TextCode::MissingGlyph,
                format!("the font has no glyph for {c:?} (U+{:04X})", u32::from(c)),
            ));
        }
        glyphs.push((
            info.glyph_id,
            pen + f64::from(pos.x_offset),
            f64::from(pos.y_offset),
            base + info.cluster,
        ));
        pen += f64::from(pos.x_advance);
        if infos
            .get(i + 1)
            .is_some_and(|next| next.cluster != info.cluster)
        {
            pen += tracking;
        }
    }
    Ok((glyphs, pen))
}

/// Each distinct glyph's contours in font units at `location`, unhinted.
fn outlines(
    font: &FontRef<'_>,
    location: &Location,
    glyphs: &[Glyph],
) -> Result<BTreeMap<u32, Vec<Seg>>, TextError> {
    let collection = font.outline_glyphs();
    let mut out = BTreeMap::new();
    for g in glyphs {
        if out.contains_key(&g.id) {
            continue;
        }
        let mut pen = Pen::default();
        if let Some(glyph) = collection.get(GlyphId::new(g.id)) {
            glyph
                .draw(DrawSettings::unhinted(Size::unscaled(), location), &mut pen)
                .map_err(|e| TextError::new(TextCode::Font, format!("glyph {}: {e}", g.id)))?;
        }
        out.insert(g.id, pen.0);
    }
    Ok(out)
}

/// Every axis of the font, set explicitly: `wght` from the style, `opsz` from the output size
/// clamped to its range, the rest at the font's own default.
fn axes(font: &FontRef<'_>, setting: &Setting<'_>) -> Result<Vec<(Tag, f32)>, TextError> {
    #[expect(
        clippy::cast_precision_loss,
        reason = "the weight is 1–1000, exact in f32"
    )]
    let weight = setting.weight as f32;
    let out_of_range = |range: String| {
        TextError::new(
            TextCode::Weight,
            format!("weight {} is outside the font's {range}", setting.weight),
        )
    };
    let collection = font.axes();
    if !collection.iter().any(|a| a.tag() == Tag::new(b"wght")) {
        let class = font
            .os2()
            .map_err(|e| TextError::new(TextCode::Font, format!("OS/2: {e}")))?
            .us_weight_class();
        if i64::from(class) != setting.weight {
            return Err(out_of_range(format!("static weight {class}")));
        }
    }
    collection
        .iter()
        .map(|axis| {
            let (min, max) = (axis.min_value(), axis.max_value());
            let value = match &axis.tag().to_be_bytes() {
                b"wght" if weight < min || weight > max => {
                    return Err(out_of_range(format!("wght range {min}–{max}")));
                }
                b"wght" => weight,
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "an axis value is f32 in the font"
                )]
                b"opsz" => (setting.optical_px as f32).clamp(min, max),
                _ => axis.default_value(),
            };
            Ok((axis.tag(), value))
        })
        .collect()
}
