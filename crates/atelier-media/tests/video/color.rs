//! The decoder's side of the color contract: Y'CbCr → sRGB codes by the tags' meaning, and
//! CIEDE2000 between the decoded color and the token. Test code: `powf` is fine here, it never
//! touches a frame.

#![expect(
    clippy::many_single_char_names,
    reason = "the color science's own names: r g b, x y z, L a b"
)]

/// Limited-range BT.709 Y'CbCr at `bits` → sRGB-coded RGB in `[0, 1]`, unclamped.
pub(crate) fn rgb(y: u16, cb: u16, cr: u16, bits: u32) -> [f64; 3] {
    let s = f64::from(1u32 << (bits - 8));
    let luma = (f64::from(y) - 16.0 * s) / (219.0 * s);
    let pb = (f64::from(cb) - 128.0 * s) / (224.0 * s);
    let pr = (f64::from(cr) - 128.0 * s) / (224.0 * s);
    let r = luma + 1.5748 * pr;
    let b = luma + 1.8556 * pb;
    let g = (luma - 0.2126 * r - 0.0722 * b) / 0.7152;
    [r, g, b]
}

/// sRGB-coded `[0, 1]` → CIELAB (D65).
fn lab([r, g, b]: [f64; 3]) -> [f64; 3] {
    let lin = |c: f64| {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
    let z = (0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.088_83;
    let f = |t: f64| {
        if t > 216.0 / 24_389.0 {
            t.cbrt()
        } else {
            (24_389.0 / 27.0 * t + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIEDE2000 between two sRGB-coded colors.
pub(crate) fn delta_e2000(a: [f64; 3], b: [f64; 3]) -> f64 {
    de2000(lab(a), lab(b))
}

/// CIEDE2000 between two CIELAB colors (Sharma, Wu and Dalal 2005).
fn de2000([l1, a1, b1]: [f64; 3], [l2, a2, b2]: [f64; 3]) -> f64 {
    let c1 = a1.hypot(b1);
    let c2 = a2.hypot(b2);
    let cm = f64::midpoint(c1, c2);
    let g = 0.5 * (1.0 - (cm.powi(7) / (cm.powi(7) + 25f64.powi(7))).sqrt());
    let (a1p, a2p) = ((1.0 + g) * a1, (1.0 + g) * a2);
    let (c1p, c2p) = (a1p.hypot(b1), a2p.hypot(b2));
    let hue = |b: f64, a: f64| {
        if a == 0.0 && b == 0.0 {
            0.0
        } else {
            b.atan2(a).to_degrees().rem_euclid(360.0)
        }
    };
    let (h1, h2) = (hue(b1, a1p), hue(b2, a2p));
    let dl = l2 - l1;
    let dc = c2p - c1p;
    let dh = if c1p * c2p == 0.0 {
        0.0
    } else if (h2 - h1).abs() <= 180.0 {
        h2 - h1
    } else if h2 - h1 > 180.0 {
        h2 - h1 - 360.0
    } else {
        h2 - h1 + 360.0
    };
    let dhh = 2.0 * (c1p * c2p).sqrt() * (dh.to_radians() / 2.0).sin();
    let lm = f64::midpoint(l1, l2);
    let cmp = f64::midpoint(c1p, c2p);
    let hm = if c1p * c2p == 0.0 {
        h1 + h2
    } else if (h1 - h2).abs() <= 180.0 {
        f64::midpoint(h1, h2)
    } else if h1 + h2 < 360.0 {
        (h1 + h2 + 360.0) / 2.0
    } else {
        (h1 + h2 - 360.0) / 2.0
    };
    let t = 1.0 - 0.17 * (hm - 30.0).to_radians().cos()
        + 0.24 * (2.0 * hm).to_radians().cos()
        + 0.32 * (3.0 * hm + 6.0).to_radians().cos()
        - 0.20 * (4.0 * hm - 63.0).to_radians().cos();
    let dtheta = 30.0 * (-((hm - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (cmp.powi(7) / (cmp.powi(7) + 25f64.powi(7))).sqrt();
    let sl = 1.0 + 0.015 * (lm - 50.0).powi(2) / (20.0 + (lm - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * cmp;
    let sh = 1.0 + 0.015 * cmp * t;
    let rt = -(2.0 * dtheta).to_radians().sin() * rc;
    ((dl / sl).powi(2) + (dc / sc).powi(2) + (dhh / sh).powi(2) + rt * (dc / sc) * (dhh / sh))
        .sqrt()
}

/// `#RRGGBB` → sRGB-coded `[0, 1]`.
pub(crate) fn hex(code: u32) -> [f64; 3] {
    [16, 8, 0].map(|s| f64::from((code >> s) & 0xff) / 255.0)
}

#[test]
fn ciede2000_matches_sharmas_test_pairs() {
    // Pairs 1, 7, 17 and 25 of Sharma, Wu and Dalal's table.
    for (a, b, want) in [
        ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
        ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669),
        ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
        (
            [60.2574, -34.0099, 36.2677],
            [60.4626, -34.1751, 39.4387],
            1.2644,
        ),
    ] {
        let got = de2000(a, b);
        assert!((got - want).abs() < 5e-5, "{a:?} {b:?}: {got} for {want}");
    }
    assert!(delta_e2000(hex(0x2f_4b_d8), hex(0x2f_4b_d8)) < 1e-12);
}

/// Every `STEP`th 8-bit code per channel. The full cube (step 1) was measured once in release
/// (ADR 0041); the suite walks a lattice so it stays quick in debug builds.
const STEP: usize = 5;

/// The bound ADR 0041 sets for H.264: 8-bit limited-range Y'CbCr cannot carry every sRGB code,
/// even before compression. Nearest rounding, decoded by the tags' meaning, stays within it.
#[test]
fn eight_bit_limited_range_stays_within_its_measured_bound() {
    use atelier_media::{Layout, ycbcr};
    let (mut worst, mut over, mut n) = ((0.0f64, 0u32), 0u64, 0u64);
    for r in (0..256u32).step_by(STEP) {
        for g in (0..256u32).step_by(STEP) {
            for b in (0..256u32).step_by(STEP) {
                let rgb16 = [r, g, b].map(|c| u16::try_from(c * 257).unwrap());
                let flat: Vec<u16> = (0..4).flat_map(|_| rgb16).collect();
                let p = ycbcr(&flat, 2, 2, Layout::Yuv420p8).unwrap();
                let code = (r << 16) | (g << 8) | b;
                let de = delta_e2000(hex(code), rgb(p.y[0], p.cb[0], p.cr[0], 8));
                n += 1;
                over += u64::from(de >= 0.5);
                if de > worst.0 {
                    worst = (de, code);
                }
            }
        }
    }
    let line = format!(
        "8-bit limited, step {STEP}: {n} colors, worst ΔE2000 {:.4} on #{:06x}, {over} ≥ 0.5\n",
        worst.0, worst.1
    );
    std::fs::write(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("eight-bit-bound.txt"),
        &line,
    )
    .unwrap();
    assert!(worst.0 <= crate::H264_DELTA_E, "{line}");
}
