//! The look metrics on pictures whose light, grain and edges are known (ADR 0083): each
//! measure against a picture that passes and one that fails, in P6's units.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use atelier_perception::look::{GRAIN_SOURCE, Picture, critiques, measure};

const W: usize = 1920;
const H: usize = 1080;

/// A grey picture from a luma code per pixel.
fn grey(luma: impl Fn(usize, usize) -> f64) -> Picture {
    let rgb = (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .map(|(x, y)| [(luma(x, y) - 16.0) / 219.0; 3])
        .collect();
    Picture::from_rgb(W, H, rgb)
}

/// A picture whose linear light along x is `light(x / W)`, the same on every row.
fn lit(light: impl Fn(f64) -> f64) -> Picture {
    let row: Vec<f64> = (0..W)
        .map(|x| light(f64::from(u32::try_from(x).unwrap()) / f64::from(u32::try_from(W).unwrap())))
        .map(|l| l.clamp(0.0, 1.0).powf(1.0 / 2.4))
        .collect();
    let rgb = (0..H).flat_map(|_| row.iter().map(|&v| [v; 3])).collect();
    Picture::from_rgb(W, H, rgb)
}

/// Normal deviates from a fixed seed: xorshift64* and Box–Muller.
fn normals(seed: u64) -> impl FnMut() -> f64 {
    let mut s = seed;
    let mut next = move || {
        s ^= s >> 12;
        s ^= s << 25;
        s ^= s >> 27;
        let v = s.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11;
        #[expect(clippy::cast_precision_loss, reason = "53 bits")]
        let u = (v as f64 + 0.5) / (1u64 << 53) as f64;
        u
    };
    move || (-2.0 * next().ln()).sqrt() * (std::f64::consts::TAU * next()).cos()
}

#[test]
fn a_linear_ramp_into_clipping_is_a_clipped_highlight() {
    // Light rising evenly from 0 to full white over 80 % of the width, then flat white.
    let hard = measure(&lit(|u| u / 0.8));
    assert!(
        hard.clipped() > 0,
        "{:?}",
        &hard.ramps[..hard.ramps.len().min(3)]
    );
    // The same rise rolled off filmically: it nears 0.91 and never clips.
    let soft = measure(&lit(|u| {
        0.91 * (1.0 - (-3.0 * u).exp()) / (1.0 - (-3.0f64).exp())
    }));
    assert_ne!(soft.ramps.len(), 0);
    assert_eq!(soft.clipped(), 0, "{:?}", &soft.ramps[..3]);
    assert!(soft.ramps.iter().all(|r| !r.clip));
    let warned = critiques(
        &hard,
        (
            atelier_doc::Rational { num: 0, den: 1 },
            atelier_doc::Rational { num: 1000, den: 30 },
        ),
    );
    assert!(warned.iter().any(|c| c.rule == "clipped_highlight"));
}

#[test]
fn a_gradient_without_grain_reads_plastic_and_grain_reads_its_sigma() {
    // A gradient from 60 to 200 codes across: 4.7 codes over a patch, so P6 reads it as graded
    // (a surface spanning at least 2 codes; a gentler one is flat).
    let ramp = |x: usize| {
        60.0 + 140.0 * f64::from(u32::try_from(x).unwrap()) / f64::from(u32::try_from(W).unwrap())
    };
    let plain = measure(&grey(|x, _| ramp(x)));
    assert!(plain.plastic() > 0.9, "{}", plain.plastic());
    assert_eq!(plain.grain(), None);
    let c = critiques(
        &plain,
        (
            atelier_doc::Rational { num: 0, den: 1 },
            atelier_doc::Rational { num: 1, den: 1 },
        ),
    );
    assert!(c.iter().any(|c| c.rule == "GRS-03"));
    // The same with white grain of σ 1.0 code.
    let mut noise = normals(20_261_025);
    let mut values = Vec::with_capacity(W * H);
    for _ in 0..H {
        for x in 0..W {
            values.push(ramp(x) + noise());
        }
    }
    let grained = measure(&grey(|x, y| values[y * W + x]));
    assert!(grained.plastic() < 0.01, "{}", grained.plastic());
    let sigma = grained.grain().unwrap();
    assert!((sigma - 1.0).abs() < 0.02, "{sigma}");
    assert!((GRAIN_SOURCE.0..=GRAIN_SOURCE.1).contains(&sigma));
    let c = critiques(
        &grained,
        (
            atelier_doc::Rational { num: 0, den: 1 },
            atelier_doc::Rational { num: 1, den: 1 },
        ),
    );
    assert!(!c.iter().any(|c| c.rule == "GRS-03"));
    #[expect(clippy::cast_possible_truncation, reason = "a σ in thousandths")]
    let thousandths = (sigma * 1000.0).round() as i64;
    assert!(
        c.iter()
            .any(|c| c.rule == "grain_sigma" && c.measured.value.num == thousandths)
    );
}

#[test]
fn a_blurred_edge_separates_depth_and_a_sharp_one_does_not() {
    // A step at x = 960 in linear light, from 0.05 to 0.9: sharp, or a Gaussian of σ 4.7 px
    // (10–90 % = 2.563 σ = 12.05 px, P6's Gaussian ratio).
    let step = |sigma: f64| {
        move |u: f64| {
            let x = u * f64::from(u32::try_from(W).unwrap()) - 960.0;
            let t = if sigma == 0.0 {
                f64::from(u8::from(x >= 0.0))
            } else {
                f64::midpoint(1.0, erf(x / (sigma * 2f64.sqrt())))
            };
            0.05 + 0.85 * t
        }
    };
    let sharp = measure(&lit(step(0.0)));
    assert_ne!(sharp.edges.len(), 0);
    assert_eq!(sharp.blurred(), Some(0.0));
    let soft = measure(&lit(step(4.7)));
    assert_eq!(soft.blurred(), Some(1.0));
    let (w1090, w2575) = soft.edges[0];
    assert!((w1090 - 2.563 * 4.7).abs() < 0.2, "{w1090}");
    assert!((w1090 / w2575 - 1.90).abs() < 0.05, "{}", w1090 / w2575);
}

/// The error function, Abramowitz and Stegun 7.1.26 (|ε| < 1.5e-7).
fn erf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let y = 1.0
        - (((((1.061_405_429 * t - 1.453_152_027) * t) + 1.421_413_741) * t - 0.284_496_736) * t
            + 0.254_829_592)
            * t
            * (-x * x).exp();
    if x >= 0.0 { y } else { -y }
}
