//! Colour as the rules read it: sRGB codes and linear light, relative luminance and contrast
//! (WCAG 2.x, `TYP-07`), APCA's lightness contrast (`TYP-07`'s warning), and a token's colour
//! after 8-bit H.264 (ADR 0041 §5).
//!
//! Compositing is the renderer's: source-over in linear light (ADR 0031). A colour is a coded
//! sRGB triple in `[0, 1]` unless a name says linear.

use atelier_doc::Srgb;
use atelier_media::color::{delta_e2000, hex, rgb};
use atelier_media::{Layout, ycbcr};

/// A token's coded sRGB in `[0, 1]`.
#[must_use]
pub fn coded(color: &Srgb) -> [f64; 3] {
    hex(u32::from_str_radix(color.as_str().trim_start_matches('#'), 16).unwrap_or(0))
}

/// The sRGB EOTF (IEC 61966-2-1), the linear light the renderer composites in.
#[must_use]
pub fn linear(coded: [f64; 3]) -> [f64; 3] {
    coded.map(|c| {
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// The inverse of [`linear`].
#[must_use]
pub fn encode(linear: [f64; 3]) -> [f64; 3] {
    linear.map(|l| {
        let l = l.clamp(0.0, 1.0);
        if l <= 0.003_130_8 {
            12.92 * l
        } else {
            1.055 * l.powf(1.0 / 2.4) - 0.055
        }
    })
}

/// `top` over `below` at opacity `a`, in linear light (source-over, ADR 0031).
#[must_use]
pub fn over(below: [f64; 3], top: [f64; 3], a: f64) -> [f64; 3] {
    [0, 1, 2].map(|i| below[i] * (1.0 - a) + top[i] * a)
}

/// Relative luminance of a linear colour, Rec. 709 coefficients (WCAG 2.x).
#[must_use]
pub fn luminance(linear: [f64; 3]) -> f64 {
    0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
}

/// WCAG's contrast ratio of two linear colours: `(L1 + 0.05) / (L2 + 0.05)`, lighter over
/// darker, 1–21.
#[must_use]
pub fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// APCA-W3's lightness contrast `Lc` of text over a background, both coded sRGB: positive
/// for dark text on light, negative for light on dark (the 0.0.98G-4g constants; the eight
/// test values of its README are a test here).
#[must_use]
pub fn apca(text: [f64; 3], background: [f64; 3]) -> f64 {
    let y = |c: [f64; 3]| {
        let y = 0.212_672_9 * c[0].powf(2.4)
            + 0.715_152_2 * c[1].powf(2.4)
            + 0.072_175 * c[2].powf(2.4);
        // Soft clamp near black.
        if y < 0.022 {
            y + (0.022 - y).powf(1.414)
        } else {
            y
        }
    };
    let (t, b) = (y(text), y(background));
    if (b - t).abs() < 0.0005 {
        return 0.0;
    }
    let lc = if b > t {
        let s = (b.powf(0.56) - t.powf(0.57)) * 1.14;
        if s < 0.1 { 0.0 } else { s - 0.027 }
    } else {
        let s = (b.powf(0.65) - t.powf(0.62)) * 1.14;
        if s > -0.1 { 0.0 } else { s + 0.027 }
    };
    lc * 100.0
}

/// A token's colour after 8-bit H.264, analytically (ADR 0041 §5): the renderer's 16-bit code
/// of a flat colour (the 8-bit code times 257), limited-range BT.709 4:2:0 at 8 bits as the
/// product writes it, and back by what the tags say. The encoder adds nothing to a flat area
/// and the dither leaves it alone (ADR 0069); the difference is 8-bit quantization alone.
/// Returns the decoded colour, coded, and its ΔE2000 from the token.
#[must_use]
pub fn h264(color: &Srgb) -> ([f64; 3], f64) {
    let code = u32::from_str_radix(color.as_str().trim_start_matches('#'), 16).unwrap_or(0);
    let [r, g, b] = [code >> 16, (code >> 8) & 0xff, code & 0xff]
        .map(|c| u16::try_from(c * 257).unwrap_or(u16::MAX));
    // A 2 × 2 frame is the smallest 4:2:0 takes whole; a flat one keeps its exact value.
    let frame = [r, g, b].repeat(4);
    let Ok(planes) = ycbcr(&frame, 2, 2, Layout::Yuv420p8) else {
        return (coded(color), 0.0);
    };
    let decoded = rgb(planes.y[0], planes.cb[0], planes.cr[0], 8);
    (decoded, delta_e2000(coded(color), decoded))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(hex: &str) -> [f64; 3] {
        coded(&Srgb::new(hex).unwrap_or_else(|e| panic!("{e}")))
    }

    #[test]
    fn apca_gives_its_published_test_values() {
        // APCA-W3's README, "Test values": text, background, Lc.
        for (text, bg, want) in [
            ("#888888", "#ffffff", 63.056_469_930_209_424),
            ("#ffffff", "#888888", -68.541_464_366_449_62),
            ("#000000", "#aaaaaa", 58.146_262_578_561_334),
            ("#aaaaaa", "#000000", -56.241_133_368_397_42),
            ("#112233", "#ddeeff", 91.668_308_114_816_31),
            ("#ddeeff", "#112233", -93.067_700_494_842_75),
            ("#112233", "#444444", 8.323_261_369_573_93),
            ("#444444", "#112233", -7.526_878_460_278_154),
        ] {
            let lc = apca(c(text), c(bg));
            assert!(
                (lc - want).abs() < 1e-9,
                "{text} on {bg}: {lc}, want {want}"
            );
        }
    }

    #[test]
    fn wcag_contrast_spans_one_to_twenty_one() {
        let black = linear(c("#000000"));
        let white = linear(c("#ffffff"));
        assert!((contrast(black, white) - 21.0).abs() < 1e-12);
        assert!((contrast(white, white) - 1.0).abs() < 1e-12);
        // #767676 on white is the classic 4.54:1, the lightest grey that passes 4.5.
        let grey = linear(c("#767676"));
        assert!(
            (contrast(grey, white) - 4.54).abs() < 0.005,
            "{}",
            contrast(grey, white)
        );
    }

    #[test]
    fn the_tokens_of_adr_0041_come_out_as_measured() {
        // ADR 0041 §5's table: H.264's ΔE2000 for the first film's tokens and a red.
        for (token, decoded, de) in [
            ("#f2efe8", 0x00f2_eee8, 0.85),
            ("#141311", 0x0014_1211, 0.76),
            ("#2f4bd8", 0x002f_4bd8, 0.07),
            ("#d8322f", 0x00d8_322f, 0.03),
        ] {
            let (got, delta) = h264(&Srgb::new(token).unwrap_or_else(|e| panic!("{e}")));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 0–255 first"
            )]
            let as_code = got.map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u32);
            assert_eq!(
                (as_code[0] << 16) | (as_code[1] << 8) | as_code[2],
                decoded,
                "{token}"
            );
            assert!((delta - de).abs() < 0.005, "{token}: {delta}");
        }
    }
}
