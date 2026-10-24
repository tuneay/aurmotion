//! The 8-bit bound of ADR 0041, measured through [`atelier_media::color`].

use atelier_media::color::{delta_e2000, hex, rgb};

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
