//! What a font says about its own overlaps, against what its outlines do. The renderer unites
//! every glyph's contours before rasterizing (ADR 0063) because the flag cannot be trusted:
//! this test pins the measurement that decided it.

use skrifa::instance::{Location, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider};

use crate::{FRAUNCES, font};

/// The bounding box of each contour, from its on- and off-curve points.
#[derive(Default)]
struct Boxes {
    done: Vec<[f32; 4]>,
    open: Option<[f32; 4]>,
}

impl Boxes {
    fn point(&mut self, x: f32, y: f32) {
        let b = self.open.get_or_insert([x, y, x, y]);
        *b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    }
}

impl OutlinePen for Boxes {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        self.point(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.point(x, y);
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.point(cx, cy);
        self.point(x, y);
    }
    fn curve_to(&mut self, c0x: f32, c0y: f32, c1x: f32, c1y: f32, x: f32, y: f32) {
        self.point(c0x, c0y);
        self.point(c1x, c1y);
        self.point(x, y);
    }
    fn close(&mut self) {
        self.done.extend(self.open.take());
    }
}

/// Fraunces flags no glyph as overlapping, yet 413 of its 698 glyphs are drawn in pieces whose
/// bounds intersect (and the renderer's edge gate found single contours that cross themselves,
/// which no bound can show). The flag is the font's claim, not a measurement; the renderer
/// reads none of it.
#[test]
fn fraunces_says_nothing_overlaps_while_its_pieces_do() {
    let bytes = font(FRAUNCES.0, FRAUNCES.1);
    let font = FontRef::new(&bytes).unwrap();
    let count = font.maxp().unwrap().num_glyphs();
    let glyphs = font.outline_glyphs();
    let location = Location::default();
    let (mut flagged, mut in_pieces) = (0, 0);
    for id in 0..count {
        let glyph = glyphs.get(GlyphId::new(u32::from(id))).unwrap();
        if glyph.has_overlaps() != Some(false) {
            flagged += 1;
        }
        let mut pen = Boxes::default();
        glyph
            .draw(
                DrawSettings::unhinted(Size::unscaled(), &location),
                &mut pen,
            )
            .unwrap();
        pen.close();
        let boxes = pen.done;
        let intersecting = boxes.iter().enumerate().any(|(i, a)| {
            boxes[i + 1..]
                .iter()
                .any(|b| a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3])
        });
        if intersecting {
            in_pieces += 1;
        }
    }
    assert_eq!(count, 698);
    assert_eq!(
        flagged, 0,
        "glyphs flagged as overlapping or without a flag"
    );
    assert_eq!(in_pieces, 413, "glyphs whose contours' bounds intersect");
}
