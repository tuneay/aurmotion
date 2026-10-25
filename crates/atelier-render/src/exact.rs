//! Functions the frame's geometry and kernels need, written with `+ − × ÷` only, so their bits
//! are the same on every platform (`crates/atelier-render/CLAUDE.md`: no libm on the frame's
//! path). They are accurate to a few ulps; what matters is that they are the same everywhere.
//!
//! - [`sin_cos_deg`]: a rotation's sine and cosine, from degrees.
//! - [`exp`]: `e^x` for the Gaussian kernel.
//! - [`gaussian`]: a Gaussian kernel's taps, summing to exactly 1 in order (ADR 0084).
//! - [`circle`]: a circle as cubic arcs, far within the flattening tolerance.

use crate::resolve::Taps;
use crate::vector::PathEl;

/// π, the f64 nearest it.
const PI: f64 = std::f64::consts::PI;

/// `sin` and `cos` of an angle in degrees. The angle is reduced to `[−45°, 45°]` by whole
/// quarter turns in degrees (`%` is exact), then a Taylor series to the 17th power: its error
/// at π/4 is below 10⁻¹⁷.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the series' own notation: d = 90·q + r, x in radians, s and c its sums"
)]
pub fn sin_cos_deg(degrees: f64) -> (f64, f64) {
    let d = degrees % 360.0;
    // The nearest quarter turn: d = 90·q + r, |r| ≤ 45.
    let q = (d / 90.0).round();
    let r = d - 90.0 * q;
    let x = r * (PI / 180.0);
    let x2 = x * x;
    // sin x = x (1 − x²/3! (1 − x²/(4·5) (1 − …))), likewise cos.
    let mut s = 1.0;
    let mut c = 1.0;
    for k in (1..=8).rev() {
        let k = f64::from(k);
        s = 1.0 - x2 / ((2.0 * k) * (2.0 * k + 1.0)) * s;
        c = 1.0 - x2 / ((2.0 * k - 1.0) * (2.0 * k)) * c;
    }
    let (s, c) = (x * s, c);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "q is a whole number of quarter turns within ±4"
    )]
    match (q as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// `e^x`. `x = k·ln 2 + r` with `|r| ≤ ln 2 / 2` (ln 2 in two parts, Cody–Waite), a Taylor
/// series for `e^r` to the 20th power, then `2^k` by its bits. Below `−700` it is 0.
#[must_use]
pub fn exp(x: f64) -> f64 {
    const LN2_HI: f64 = 6.931_471_803_691_238e-1;
    const LN2_LO: f64 = 1.908_214_929_270_587_7e-10;
    if x < -700.0 {
        return 0.0;
    }
    let k = (x / std::f64::consts::LN_2).round();
    let r = (x - k * LN2_HI) - k * LN2_LO;
    let mut e = 1.0;
    for n in (1..=20).rev() {
        e = 1.0 + r / f64::from(n) * e;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "k is a whole number in [−1010, 1024): its biased exponent is in range"
    )]
    let two_k = f64::from_bits(((k as i64 + 1023) as u64) << 52);
    e * two_k
}

/// The taps of a Gaussian of standard deviation `sigma` px, one per pixel from `−r` to `r`,
/// `r = ⌈3σ⌉`: `w_k ∝ e^(−k²/(2σ²))`, normalized so that their in-order sum is exactly 1, as the
/// resolve's weights are (ADR 0069). `k²` steps by the recurrence `w_k = w_(k−1) · q^(2k−1)`, so
/// one [`exp`] decides every weight.
#[must_use]
pub fn gaussian(sigma: f64) -> Taps<f64> {
    if sigma <= 0.0 {
        return Taps {
            first: 0,
            weights: vec![1.0],
        };
    }
    let reach = (3.0 * sigma).ceil();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a blur's reach is a few hundred pixels"
    )]
    let r = reach as i32;
    let q = exp(-1.0 / (2.0 * sigma * sigma));
    let q2 = q * q;
    let mut half = vec![1.0];
    let (mut w, mut step) = (1.0, q);
    for _ in 1..=r {
        w *= step;
        step *= q2;
        half.push(w);
    }
    let mut weights: Vec<f64> = half
        .iter()
        .rev()
        .chain(half.iter().skip(1))
        .copied()
        .collect();
    let total: f64 = weights.iter().sum();
    for v in &mut weights {
        *v /= total;
    }
    crate::resolve::exact_one(&mut weights);
    Taps { first: -r, weights }
}

/// [`gaussian`]'s taps in f32, as the shader takes them, their in-order f32 sum exactly 1.
#[must_use]
pub fn gaussian_f32(sigma: f64) -> Taps<f32> {
    let Taps { first, weights } = gaussian(sigma);
    #[expect(clippy::cast_possible_truncation, reason = "the shader's precision")]
    let mut weights: Vec<f32> = weights.iter().map(|&w| w as f32).collect();
    crate::resolve::exact_one(&mut weights);
    Taps { first, weights }
}

/// Cubic arcs per quarter of a [`circle`]. A cubic arc of angle θ strays from its circle by
/// about `r·θ⁶/2⁸·…`; at π/16 per arc that is below 10⁻⁹ r, far within the flattening tolerance
/// for any radius a canvas holds.
pub const ARCS_PER_QUARTER: u32 = 8;

/// A circle, clockwise on the canvas, as cubic arcs.
#[must_use]
pub fn circle(center: [f64; 2], radius: f64) -> Vec<PathEl> {
    let n = 4 * ARCS_PER_QUARTER;
    let step = 360.0 / f64::from(n);
    // Control distance of a cubic arc of angle θ: 4/3 · tan(θ/4).
    let (s, c) = sin_cos_deg(step / 4.0);
    let k = 4.0 / 3.0 * (s / c) * radius;
    let at = |i: u32| {
        let (s, c) = sin_cos_deg(step * f64::from(i));
        ([center[0] + radius * c, center[1] + radius * s], [-s, c])
    };
    let (start, _) = at(0);
    let mut path = vec![PathEl::MoveTo(start)];
    for i in 0..n {
        let (p0, t0) = at(i);
        let (p1, t1) = at(i + 1);
        path.push(PathEl::CubicTo(
            [p0[0] + k * t0[0], p0[1] + k * t0[1]],
            [p1[0] - k * t1[0], p1[1] - k * t1[1]],
            p1,
        ));
    }
    path.push(PathEl::Close);
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_and_cosine_match_the_library_closely() {
        for i in -1440..=1440 {
            let d = f64::from(i) * 0.37;
            let (s, c) = sin_cos_deg(d);
            // The library's radians carry the angle's own rounding, which grows with it: reduce
            // in degrees first, as `sin_cos_deg` does.
            let x = (d % 360.0).to_radians();
            assert!((s - x.sin()).abs() < 1e-15, "{d}: {s} {}", x.sin());
            assert!((c - x.cos()).abs() < 1e-15, "{d}: {c} {}", x.cos());
        }
        // Whole quarter turns are exact.
        assert_eq!(sin_cos_deg(0.0), (0.0, 1.0));
        assert_eq!(sin_cos_deg(90.0), (1.0, -0.0));
        assert_eq!(sin_cos_deg(-90.0), (-1.0, 0.0));
        assert_eq!(sin_cos_deg(180.0).1, -1.0);
    }

    #[test]
    fn exp_matches_the_library_closely() {
        for i in -2000..=2000 {
            let x = f64::from(i) * 0.013;
            let want = x.exp();
            assert!(((exp(x) - want) / want).abs() < 4e-16, "{x}");
        }
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(exp(-800.0), 0.0);
    }

    #[test]
    fn a_gaussian_kernel_sums_to_exactly_one_and_has_its_sigma() {
        for sigma in [0.5, 1.0, 2.5, 4.9, 12.0] {
            let t = gaussian(sigma);
            assert_eq!(t.weights.iter().fold(0.0, |a, w| a + w), 1.0);
            let f = gaussian_f32(sigma);
            assert_eq!(f.weights.iter().fold(0.0f32, |a, w| a + w), 1.0);
            let n = t.weights.len();
            assert_eq!(n % 2, 1);
            assert_eq!(t.first, -i32::try_from(n / 2).unwrap());
            // Its second moment is σ² (cut at 3σ and sampled per pixel: within 1.5 % from σ = 1
            // on; a sub-pixel σ samples narrower).
            let var: f64 = t
                .weights
                .iter()
                .zip(t.first..)
                .map(|(w, i)| {
                    let x = f64::from(i);
                    w * x * x
                })
                .sum();
            if sigma >= 1.0 {
                assert!(
                    (var.sqrt() / sigma - 1.0).abs() < 0.015,
                    "{sigma}: {}",
                    var.sqrt()
                );
            }
            for k in 0..n / 2 {
                assert!((t.weights[k] - t.weights[n - 1 - k]).abs() < 1e-15);
            }
        }
        assert_eq!(gaussian(0.0).weights, vec![1.0]);
    }

    #[test]
    fn a_circle_stays_on_its_radius() {
        let (center, radius) = ([100.0, 50.0], 1234.5);
        let path = circle(center, radius);
        let mut worst: f64 = 0.0;
        let mut from = [0.0; 2];
        for el in &path {
            match *el {
                PathEl::MoveTo(p) => from = p,
                PathEl::CubicTo(c1, c2, p) => {
                    for i in 0..=16 {
                        let t = f64::from(i) / 16.0;
                        let u = 1.0 - t;
                        let at = |k: usize| {
                            u * u * u * from[k]
                                + 3.0 * u * u * t * c1[k]
                                + 3.0 * u * t * t * c2[k]
                                + t * t * t * p[k]
                        };
                        let d = ((at(0) - center[0]).powi(2) + (at(1) - center[1]).powi(2)).sqrt();
                        worst = worst.max((d - radius).abs());
                    }
                    from = p;
                }
                _ => {}
            }
        }
        assert!(worst < 1e-5, "{worst}");
    }
}
