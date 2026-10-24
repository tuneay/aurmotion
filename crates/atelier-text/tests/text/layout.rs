//! Layout by the `text@1` rules (ADR 0036).

use atelier_text::{Align, Setting};

use crate::{FRAUNCES, JETBRAINS, sets, setting};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// y is the middle of the box from the first line's cap height to the last line's baseline.
#[test]
fn the_cap_to_baseline_box_is_centered_on_y() {
    let one = sets(FRAUNCES, &setting("Ağaç"));
    let cap = 2.0 * one.lines[0].baseline;
    assert!(cap > 60.0 && cap < 80.0, "cap height {cap} px at 100 px");
    let three = sets(FRAUNCES, &setting("Ağaç\nİz\nŞu"));
    let b: Vec<f64> = three.lines.iter().map(|l| l.baseline).collect();
    assert!(
        close(b[1] - b[0], 120.0) && close(b[2] - b[1], 120.0),
        "{b:?}"
    );
    assert!(close((b[0] - cap) + b[2], 0.0), "{b:?} around cap {cap}");
}

/// The box depends on the font's metrics, not on the glyphs: changing the words leaves it.
#[test]
fn the_block_does_not_move_when_its_glyphs_change() {
    let a = sets(FRAUNCES, &setting("ağaç"));
    let b = sets(FRAUNCES, &setting("İĞNE"));
    assert_eq!(a.lines[0].baseline, b.lines[0].baseline);
}

#[test]
fn align_puts_the_start_middle_or_end_of_each_line_on_x() {
    let text = "Kısa\nDaha uzun satır";
    let at = |align| {
        let block = sets(
            FRAUNCES,
            &Setting {
                align,
                ..setting(text)
            },
        );
        block
            .lines
            .iter()
            .map(|l| (l.start, l.width))
            .collect::<Vec<_>>()
    };
    for (start, width) in at(Align::Start) {
        assert!(start == 0.0 && width > 0.0);
    }
    for (start, width) in at(Align::Center) {
        assert!(close(start, -width / 2.0));
    }
    for (start, width) in at(Align::End) {
        assert!(close(start, -width));
    }
}

/// Tracking goes between clusters, never after the last: three clusters, two gaps.
#[test]
fn tracking_goes_between_clusters_only() {
    let plain = sets(JETBRAINS, &setting("abc"));
    let tracked = sets(
        JETBRAINS,
        &Setting {
            tracking_milli_em: 100,
            ..setting("abc")
        },
    );
    let gap = 0.1 * 100.0;
    assert!(close(
        tracked.lines[0].width - plain.lines[0].width,
        2.0 * gap
    ));
    assert!(close(
        tracked.glyphs[2].origin[0] - plain.glyphs[2].origin[0],
        2.0 * gap
    ));
}

/// Positions are not snapped to the pixel grid.
#[test]
fn glyphs_sit_at_subpixel_positions() {
    let block = sets(FRAUNCES, &setting("Pijamalı hasta"));
    assert!(
        block.glyphs.iter().any(|g| g.origin[0].fract() != 0.0),
        "no fractional x among {:?}",
        block.glyphs
    );
}

#[test]
fn spaces_draw_nothing_and_glyphs_draw_in_place() {
    let block = sets(FRAUNCES, &setting("a b"));
    assert_eq!(block.glyphs.len(), 3);
    let paths = block.paths();
    assert_eq!(paths.len(), 2, "the space has no contour");
    // Font units map to design pixels from the glyph's origin, y flipped.
    let origin = block.glyphs[0].origin;
    let first = block.outlines[&block.glyphs[0].id][0];
    let atelier_text::Seg::Move(p) = first else {
        panic!("a contour starts with a move")
    };
    assert_eq!(
        paths[0][0],
        atelier_text::Seg::Move([
            origin[0] + block.scale * p[0],
            origin[1] - block.scale * p[1]
        ])
    );
}
