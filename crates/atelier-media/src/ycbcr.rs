//! sRGB-coded RGB → BT.709 Y'CbCr, limited range, chroma subsampled (ADR 0041).
//!
//! The codes are the frame's sRGB codes, unchanged: no transfer function is applied here, so a
//! `#RRGGBB` token decodes back to its code. Every step is integer arithmetic on exact rationals
//! (BT.709's `Kr = 0.2126`, `Kb = 0.0722`), rounded once; the result depends on nothing but the
//! input and the rounding thresholds. Without dither every threshold is half a code: round half
//! up. With dither (ADR 0069) the 8-bit planes take their thresholds from [`crate::dither`].

use crate::dither::{Plane, Rounding, Thresholds};
use crate::{MediaCode, MediaError};

/// BT.709 luma weights, in ten-thousandths: `Kr`, `Kg`, `Kb`.
const KR: i64 = 2126;
const KG: i64 = 7152;
const KB: i64 = 722;
const K: i64 = 10_000;
/// `2(1 − Kb)` and `2(1 − Kr)`, in ten-thousandths.
const CB_SCALE: i64 = 18_556;
const CR_SCALE: i64 = 15_748;
/// The largest 16-bit code.
const FULL: i64 = 65_535;

/// The sample layout a codec takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// 8 bits, 4:2:0, chroma left-sited (H.264's default): co-sited with even columns,
    /// between row pairs.
    Yuv420p8,
    /// 10 bits, 4:2:2, chroma co-sited with even columns (ProRes 422).
    Yuv422p10,
}

impl Layout {
    /// Bits per sample.
    #[must_use]
    pub fn bits(self) -> u32 {
        match self {
            Layout::Yuv420p8 => 8,
            Layout::Yuv422p10 => 10,
        }
    }

    /// The chroma plane's size for a `width × height` frame.
    #[must_use]
    pub fn chroma_size(self, width: u32, height: u32) -> (u32, u32) {
        match self {
            Layout::Yuv420p8 => (width / 2, height / 2),
            Layout::Yuv422p10 => (width / 2, height),
        }
    }

    /// FFmpeg's name for the layout, as raw frames enter the encoder.
    #[must_use]
    pub fn pix_fmt(self) -> &'static str {
        match self {
            Layout::Yuv420p8 => "yuv420p",
            Layout::Yuv422p10 => "yuv422p10le",
        }
    }

    /// `2^(bits − 8)`: limited range scales BT.709's 8-bit levels by it.
    fn scale(self) -> i64 {
        1 << (self.bits() - 8)
    }
}

/// One frame as Y'CbCr planes, rows top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planes {
    /// The layout.
    pub layout: Layout,
    /// Luma width.
    pub width: u32,
    /// Luma height.
    pub height: u32,
    /// Luma, `width × height`.
    pub y: Vec<u16>,
    /// Blue difference, [`Layout::chroma_size`].
    pub cb: Vec<u16>,
    /// Red difference, [`Layout::chroma_size`].
    pub cr: Vec<u16>,
}

impl Planes {
    /// The planes as FFmpeg's raw frame: Y, Cb, Cr; 8-bit samples as bytes (limited-range codes
    /// never pass 240), 10-bit ones as little-endian 16-bit words.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let samples = self.y.iter().chain(&self.cb).chain(&self.cr);
        match self.layout {
            Layout::Yuv420p8 => samples.map(|&s| s.to_le_bytes()[0]).collect(),
            Layout::Yuv422p10 => samples.flat_map(|s| s.to_le_bytes()).collect(),
        }
    }
}

/// Converts a frame of interleaved 16-bit sRGB codes (`atelier_render::Frame::rgb16`) to
/// limited-range BT.709 Y'CbCr in `layout`, rounding half up.
///
/// # Errors
///
/// As [`ycbcr_with`].
pub fn ycbcr(rgb16: &[u16], width: u32, height: u32, layout: Layout) -> Result<Planes, MediaError> {
    ycbcr_with(rgb16, width, height, layout, &Rounding)
}

/// [`ycbcr`], each sample rounded at its own threshold: `floor(v + t / 65536)`, then held in
/// the layout's nominal range.
///
/// Chroma is filtered before it is subsampled, centred on where each chroma sample sits:
/// `[1 2 1] / 4` across columns `2k − 1, 2k, 2k + 1`, and for 4:2:0 `[1 1] / 2` down rows
/// `2j, 2j + 1`. Edges repeat their last pixel. A flat area keeps its exact value.
///
/// # Errors
///
/// [`MediaCode::Size`]: a side is zero, the width (or for 4:2:0 the height) is odd, or the
/// sample count is not `3 · width · height`.
pub fn ycbcr_with(
    rgb16: &[u16],
    width: u32,
    height: u32,
    layout: Layout,
    thresholds: &impl Thresholds,
) -> Result<Planes, MediaError> {
    check_size(width, height, layout)?;
    let (cols, rows_n) = (width as usize, height as usize);
    if rgb16.len() != 3 * cols * rows_n {
        return Err(MediaError::new(
            MediaCode::Size,
            format!(
                "{} samples for a {width}×{height} RGB frame; expected {}",
                rgb16.len(),
                3 * cols * rows_n
            ),
        ));
    }
    let scale = layout.scale();
    let px = |col: usize, row: usize| {
        let i = 3 * (row * cols + col);
        (
            i64::from(rgb16[i]),
            i64::from(rgb16[i + 1]),
            i64::from(rgb16[i + 2]),
        )
    };
    let luma = |(r, g, b): (i64, i64, i64)| KR * r + KG * g + KB * b;

    let mut y_plane = Vec::with_capacity(cols * rows_n);
    for row in 0..rows_n {
        for col in 0..cols {
            let den = K * FULL;
            y_plane.push(quantize(
                16 * scale * den + 219 * scale * luma(px(col, row)),
                den,
                thresholds.threshold(Plane::Y, col, row),
                (16 * scale, 235 * scale),
            ));
        }
    }

    let (cw, ch) = layout.chroma_size(width, height);
    let (cw, ch) = (cw as usize, ch as usize);
    // The rows under one chroma sample, and the filter's total weight.
    let (rows, weight): (&[usize], i64) = match layout {
        Layout::Yuv420p8 => (&[0, 1], 8),
        Layout::Yuv422p10 => (&[0], 4),
    };
    let (mut cb, mut cr) = (Vec::with_capacity(cw * ch), Vec::with_capacity(cw * ch));
    for j in 0..ch {
        for k in 0..cw {
            let (mut db, mut dr) = (0, 0);
            for &dy in rows {
                let row = j * rows.len() + dy;
                let col = 2 * k;
                let taps = [
                    (col.saturating_sub(1), 1),
                    (col, 2),
                    ((col + 1).min(cols - 1), 1),
                ];
                for (tap, weight) in taps {
                    let (r, g, b) = px(tap, row);
                    let yn = luma((r, g, b));
                    db += weight * (K * b - yn);
                    dr += weight * (K * r - yn);
                }
            }
            let den_b = CB_SCALE * FULL * weight;
            let den_r = CR_SCALE * FULL * weight;
            let range = (16 * scale, 240 * scale);
            cb.push(quantize(
                128 * scale * den_b + 224 * scale * db,
                den_b,
                thresholds.threshold(Plane::Cb, k, j),
                range,
            ));
            cr.push(quantize(
                128 * scale * den_r + 224 * scale * dr,
                den_r,
                thresholds.threshold(Plane::Cr, k, j),
                range,
            ));
        }
    }
    Ok(Planes {
        layout,
        width,
        height,
        y: y_plane,
        cb,
        cr,
    })
}

/// A frame size the layout can carry.
pub(crate) fn check_size(width: u32, height: u32, layout: Layout) -> Result<(), MediaError> {
    let odd_height = layout == Layout::Yuv420p8 && height % 2 == 1;
    if width == 0 || height == 0 || width % 2 == 1 || odd_height {
        let need = match layout {
            Layout::Yuv420p8 => "an even width and height",
            Layout::Yuv422p10 => "an even width",
        };
        return Err(MediaError::new(
            MediaCode::Size,
            format!("{width}×{height}: {} needs {need}", layout.pix_fmt()),
        ));
    }
    Ok(())
}

/// `floor(num / den + t / 65536)` held in `[lo, hi]`; `den` positive. With `t` half a code
/// this is `num / den` rounded half up, and a positive value never leaves the range.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held in a limited range, at most 960 · 4, positive"
)]
fn quantize(num: i64, den: i64, t: i32, (lo, hi): (i64, i64)) -> u16 {
    let (num, den) = (i128::from(num), i128::from(den));
    let code = (num * 65_536 + i128::from(t) * den).div_euclid(den * 65_536);
    code.clamp(i128::from(lo), i128::from(hi)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(rgb: [u16; 3], w: u32, h: u32) -> Vec<u16> {
        (0..w * h).flat_map(|_| rgb).collect()
    }

    /// BT.709 in f64, straight from the recommendation's equations.
    fn reference(rgb: [u16; 3], bits: u32) -> [f64; 3] {
        let [r, g, b] = rgb.map(|c| f64::from(c) / 65535.0);
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let (cb, cr) = ((b - luma) / 1.8556, (r - luma) / 1.5748);
        let scale = f64::from(1u32 << (bits - 8));
        [
            16.0 * scale + 219.0 * scale * luma,
            128.0 * scale + 224.0 * scale * cb,
            128.0 * scale + 224.0 * scale * cr,
        ]
    }

    #[test]
    fn the_levels_are_bt709_limited_range() {
        let w = flat([65535; 3], 4, 2);
        let k = flat([0; 3], 4, 2);
        let p = ycbcr(&w, 4, 2, Layout::Yuv420p8).unwrap();
        assert_eq!((p.y[0], p.cb[0], p.cr[0]), (235, 128, 128));
        let p = ycbcr(&k, 4, 2, Layout::Yuv420p8).unwrap();
        assert_eq!((p.y[0], p.cb[0], p.cr[0]), (16, 128, 128));
        let p = ycbcr(&w, 4, 2, Layout::Yuv422p10).unwrap();
        assert_eq!((p.y[0], p.cb[0], p.cr[0]), (940, 512, 512));
        let p = ycbcr(&k, 4, 2, Layout::Yuv422p10).unwrap();
        assert_eq!((p.y[0], p.cb[0], p.cr[0]), (64, 512, 512));
        // Pure blue and red reach the chroma extremes.
        let p = ycbcr(&flat([0, 0, 65535], 2, 2), 2, 2, Layout::Yuv420p8).unwrap();
        assert_eq!(p.cb[0], 240);
        let p = ycbcr(&flat([65535, 0, 0], 2, 2), 2, 2, Layout::Yuv422p10).unwrap();
        assert_eq!(p.cr[0], 960);
    }

    #[test]
    fn integer_codes_are_the_rounded_reference() {
        // Every 8-bit code on each axis and a grey ramp, through both layouts.
        let mut colors = Vec::new();
        for c in 0..=255u16 {
            let v = c * 257;
            colors.extend([
                [v, 0, 0],
                [0, v, 0],
                [0, 0, v],
                [v, v, v],
                [v, 65535 - v, v / 3],
            ]);
        }
        for layout in [Layout::Yuv420p8, Layout::Yuv422p10] {
            for &rgb in &colors {
                let p = ycbcr(&flat(rgb, 2, 2), 2, 2, layout).unwrap();
                let want = reference(rgb, layout.bits());
                for (got, want) in [p.y[0], p.cb[0], p.cr[0]].into_iter().zip(want) {
                    assert!(
                        (f64::from(got) - want).abs() <= 0.5 + 1e-9,
                        "{rgb:?} {layout:?}: {got} for {want}"
                    );
                }
            }
        }
    }

    #[test]
    fn chroma_is_filtered_where_it_is_sited() {
        // A blue column at x = 1 among black: the chroma sample at x = 0 takes it at weight
        // 1/4, the one at x = 2 at 1/4 too, the one at x = 4 not at all.
        let (w, h) = (6, 2);
        let mut rgb = flat([0; 3], w, h);
        for y in 0..h as usize {
            rgb[3 * (y * w as usize + 1) + 2] = 65535;
        }
        let p = ycbcr(&rgb, w, h, Layout::Yuv422p10).unwrap();
        let blue = ycbcr(&flat([0, 0, 65535], 2, 1), 2, 1, Layout::Yuv422p10)
            .unwrap()
            .cb[0];
        let quarter = 512 + (i64::from(blue) - 512) / 4;
        assert!((i64::from(p.cb[0]) - quarter).abs() <= 1, "{}", p.cb[0]);
        assert_eq!(p.cb[1], p.cb[0]);
        assert_eq!(p.cb[2], 512);
    }

    #[test]
    fn sizes_a_layout_cannot_carry_are_refused() {
        for (w, h, layout) in [
            (3, 2, Layout::Yuv420p8),
            (4, 3, Layout::Yuv420p8),
            (3, 3, Layout::Yuv422p10),
            (0, 2, Layout::Yuv422p10),
        ] {
            let e = ycbcr(&flat([0; 3], w, h), w, h, layout).unwrap_err();
            assert_eq!(e.code, MediaCode::Size);
        }
        assert!(ycbcr(&flat([0; 3], 4, 3), 4, 3, Layout::Yuv422p10).is_ok());
        let e = ycbcr(&[0; 5], 2, 2, Layout::Yuv422p10).unwrap_err();
        assert_eq!(e.code, MediaCode::Size);
    }

    #[test]
    fn ten_bit_planes_are_little_endian_words() {
        let p = ycbcr(&flat([65535; 3], 2, 1), 2, 1, Layout::Yuv422p10).unwrap();
        assert_eq!(p.bytes(), [0xac, 0x03, 0xac, 0x03, 0x00, 0x02, 0x00, 0x02]);
        let p = ycbcr(&flat([65535; 3], 2, 2), 2, 2, Layout::Yuv420p8).unwrap();
        assert_eq!(p.bytes(), [235, 235, 235, 235, 128, 128]);
    }
}
