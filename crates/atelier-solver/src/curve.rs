//! Curve evaluation (`spec/01` §6.4–§6.5, `spec/02` §7): a motion's progress at a frame.
//!
//! Evaluation is frame-pure: the progress is a function of the frame index and the motion's
//! quantized frames, nothing else. Values use floating point and are bit-identical on one
//! backend (`render-mimarisi.md` §0, rule 7); *which* frame a motion starts and ends on is
//! exact and the same everywhere. Every curve goes from 0 to 1.

use atelier_doc::{Fps, Rational, Token};

/// A motion curve with its numbers read from the token.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    /// Apple's perceptual spring: `k = (2π/T)²`, `c = (1 − b)·4π/T`, `m = 1`.
    Spring {
        /// T in milliseconds.
        period_ms: f64,
        /// b, 0 ≤ b < 1.
        bounce: f64,
    },
    /// A cubic bezier from (0, 0) to (1, 1).
    Bezier {
        /// First control point x, 0–1.
        x1: f64,
        /// First control point y.
        y1: f64,
        /// Second control point x, 0–1.
        x2: f64,
        /// Second control point y.
        y2: f64,
    },
    /// Exponential acceleration: `p(u) = (e^(uD/τ) − 1)/(e^(D/τ) − 1)`.
    ExpIn {
        /// D/τ: the motion's duration over the token's τ.
        ratio: f64,
    },
    /// `p(u) = u`.
    Linear,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "token values, durations and frame counts are far below 2^53"
)]
fn real(n: i64) -> f64 {
    n as f64
}

impl Curve {
    /// The curve of a motion token. `duration` is the motion's duration, which only `exp_in`
    /// reads; `None` for a token that is not a motion curve.
    #[must_use]
    pub fn of(token: &Token, duration: Rational) -> Option<Curve> {
        let milli = |v: i64| real(v) / 1000.0;
        match token {
            Token::Spring(s) => Some(Curve::Spring {
                period_ms: real(s.duration_ms),
                bounce: milli(s.bounce_milli),
            }),
            Token::Bezier(b) => Some(Curve::Bezier {
                x1: milli(b.x1_milli),
                y1: milli(b.y1_milli),
                x2: milli(b.x2_milli),
                y2: milli(b.y2_milli),
            }),
            Token::ExpIn(e) => Some(Curve::ExpIn {
                ratio: real(duration.num) / real(duration.den) / real(e.tau_ms),
            }),
            Token::Linear(_) => Some(Curve::Linear),
            _ => None,
        }
    }

    /// The progress at `frame` of a motion whose quantized start and end frames are `start`
    /// and `end` (`spec/01` §6.4):
    /// - bezier, `exp_in`, linear: 0 before `start`, along the curve between the two, 1 from
    ///   `end` on; if both are the same frame the motion is instant;
    /// - spring: physical time from `start`, its tail running on past `end`.
    #[must_use]
    pub fn at(&self, start: i64, end: i64, frame: i64, fps: Fps) -> f64 {
        if frame < start {
            return 0.0;
        }
        if let Curve::Spring { period_ms, bounce } = *self {
            let t_ms = real(frame - start) * 1000.0 * real(fps.den) / real(fps.num);
            return spring(t_ms, period_ms, bounce);
        }
        if frame >= end {
            return 1.0;
        }
        let u = real(frame - start) / real(end - start);
        match *self {
            Curve::Bezier { x1, y1, x2, y2 } => cubic_bezier(x1, y1, x2, y2, u),
            Curve::ExpIn { ratio } => exp_in(u, ratio),
            Curve::Spring { .. } | Curve::Linear => u,
        }
    }
}

/// A spring at rest at 0, released toward 1, `t_ms` later. With b = 0 it is critically
/// damped: about 98.6 % of the way at t = T (`spec/02` §5).
#[must_use]
pub fn spring(t_ms: f64, period_ms: f64, bounce: f64) -> f64 {
    if t_ms <= 0.0 || period_ms <= 0.0 {
        return 0.0;
    }
    let omega = std::f64::consts::TAU / period_ms;
    let zeta = 1.0 - bounce;
    let x = omega * t_ms;
    if zeta >= 1.0 {
        1.0 - (1.0 + x) * (-x).exp()
    } else {
        let root = (1.0 - zeta * zeta).sqrt();
        let wd = x * root;
        1.0 - (-zeta * x).exp() * (wd.cos() + zeta / root * wd.sin())
    }
}

/// The cubic bezier through (0, 0), (x1, y1), (x2, y2), (1, 1) at time fraction `u`: x is
/// solved for its parameter by a fixed number of bisection steps, so the result depends on
/// nothing but the inputs.
#[must_use]
pub fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, u: f64) -> f64 {
    let at = |p1: f64, p2: f64, s: f64| {
        let r = 1.0 - s;
        3.0 * r * r * s * p1 + 3.0 * r * s * s * p2 + s * s * s
    };
    if u <= 0.0 {
        return 0.0;
    }
    if u >= 1.0 {
        return 1.0;
    }
    // x(s) rises monotonically for x1, x2 in [0, 1].
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..64 {
        let mid = f64::midpoint(lo, hi);
        if at(x1, x2, mid) < u {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(y1, y2, f64::midpoint(lo, hi))
}

/// Exponential acceleration at time fraction `u`; `ratio` is D/τ. It never slows down.
#[must_use]
pub fn exp_in(u: f64, ratio: f64) -> f64 {
    if u <= 0.0 {
        return 0.0;
    }
    if u >= 1.0 || ratio <= 0.0 {
        return u.min(1.0);
    }
    (u * ratio).exp_m1() / ratio.exp_m1()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn the_default_spring_is_986_thousandths_home_at_t() {
        // b = 0: 1 − (1 + 2π)·e^(−2π).
        let x = spring(500.0, 500.0, 0.0);
        assert!(close(x, 0.986_399, 1e-6), "{x}");
        // Critically damped: never past 1.
        assert!((1..=4000).all(|t| spring(f64::from(t), 500.0, 0.0) <= 1.0));
    }

    #[test]
    fn a_bouncy_spring_overshoots_and_settles() {
        // b = 0.3 (spring.bouncy): ζ = 0.7, peak overshoot e^(−πζ/√(1−ζ²)) ≈ 4.6 %.
        let peak = (1..=2000)
            .map(|t| spring(f64::from(t), 500.0, 0.3))
            .fold(0.0, f64::max);
        assert!(close(
            peak,
            1.0 + (-std::f64::consts::PI * 0.7 / 0.51f64.sqrt()).exp(),
            1e-4
        ));
        assert!(close(spring(5000.0, 500.0, 0.3), 1.0, 1e-9));
        assert_eq!(spring(0.0, 500.0, 0.3), 0.0);
    }

    #[test]
    fn the_spring_matches_its_differential_equation() {
        // x'' = −k(x − 1) − c·x', by central differences.
        for bounce in [0.0, 0.15, 0.2, 0.3] {
            let period = 500.0;
            let stiffness = (std::f64::consts::TAU / period).powi(2);
            let damping = (1.0 - bounce) * 2.0 * std::f64::consts::TAU / period;
            for t in [50.0, 200.0, 420.0] {
                let step = 1e-3;
                let before = spring(t - step, period, bounce);
                let now = spring(t, period, bounce);
                let after = spring(t + step, period, bounce);
                let velocity = (after - before) / (2.0 * step);
                let accel = (after - 2.0 * now + before) / (step * step);
                let want = -stiffness * (now - 1.0) - damping * velocity;
                assert!(close(accel, want, 1e-7), "b {bounce} t {t}");
            }
        }
    }

    #[test]
    fn the_glide_curve_starts_vertical_and_ends_home() {
        // ease.glide: (0, 0.25, 0, 0.95).
        let g = |u| cubic_bezier(0.0, 0.25, 0.0, 0.95, u);
        assert_eq!(g(0.0), 0.0);
        assert_eq!(g(1.0), 1.0);
        assert!(g(0.05) > 0.4, "{}", g(0.05));
        let mut last = 0.0;
        for i in 1..100 {
            let v = g(f64::from(i) / 100.0);
            assert!(v > last && v < 1.0);
            last = v;
        }
        // The diagonal is linear.
        assert!(close(cubic_bezier(0.25, 0.25, 0.75, 0.75, 0.3), 0.3, 1e-12));
    }

    #[test]
    fn the_exit_curve_accelerates() {
        // ease.exit, 300 ms, τ 125.
        let ratio = 300.0 / 125.0;
        let want = (1.2f64.exp() - 1.0) / (2.4f64.exp() - 1.0);
        assert!(close(exp_in(0.5, ratio), want, 1e-12));
        assert_eq!(exp_in(0.0, ratio), 0.0);
        assert_eq!(exp_in(1.0, ratio), 1.0);
        let steps: Vec<f64> = (0..=10)
            .map(|i| exp_in(f64::from(i) / 10.0, ratio))
            .collect();
        assert!(steps.windows(3).all(|w| w[2] - w[1] > w[1] - w[0]));
    }

    #[test]
    fn evaluation_is_frame_pure() {
        let fps = Fps { num: 60, den: 1 };
        let glide = Curve::Bezier {
            x1: 0.0,
            y1: 0.25,
            x2: 0.0,
            y2: 0.95,
        };
        assert_eq!(glide.at(30, 66, 29, fps), 0.0);
        assert_eq!(glide.at(30, 66, 30, fps), 0.0);
        assert_eq!(glide.at(30, 66, 66, fps), 1.0);
        assert_eq!(glide.at(30, 66, 90, fps), 1.0);
        assert_eq!(glide.at(30, 30, 30, fps), 1.0, "same frame: instant");
        assert_eq!(
            glide.at(30, 66, 48, fps).to_bits(),
            glide.at(30, 66, 48, fps).to_bits()
        );
        let smooth = Curve::Spring {
            period_ms: 500.0,
            bounce: 0.0,
        };
        // 30 frames at 60 fps is T: the tail runs on past the end frame.
        assert!(close(smooth.at(0, 30, 30, fps), 0.986_399, 1e-6));
        assert!(smooth.at(0, 30, 45, fps) > smooth.at(0, 30, 30, fps));
    }
}
