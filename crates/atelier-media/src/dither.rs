//! Dither at the 8-bit quantization (`render-mimarisi.md` §0 rule 2 and 6, §8; ADR 0069).
//!
//! Without dither, 8-bit H.264 holds a slow gradient still in plateaus and steps between them
//! (ADR 0057: 1.16 codes, 24 px plateaus on a dark ramp). Dither moves each sample's rounding
//! threshold so the plateaus break into a fine pattern whose local mean is the source.
//!
//! The thresholds are blue noise: a 64 × 64 rank matrix made by void-and-cluster (Ulichney
//! 1993) in integers, its energy kernel binomial (a Gaussian's integer twin, σ² = 2.5), so the
//! matrix is the same bits on every platform and no texture file is kept.
//!
//! What ships ([`Dither`]) was chosen by measurement through libx264 at CRF 10 (ADR 0069,
//! `examples/dither_sweep`):
//! - **Still:** the pattern is fixed to the screen, each plane at its own constant offset. A
//!   pattern that moves every frame is temporal noise to the encoder: some 20 times the bit
//!   rate on a still ramp, and libx264 smooths enough of it away that bands come back.
//! - **Three codes wide:** a threshold spreads over `(−1, 2)` codes around the value, so a
//!   sample takes one of three or four codes around it. One code wide (the least dither) and
//!   two leave bands after the encoder at some frame sizes; three leaves none. A whole number
//!   of codes keeps the mean exact at every value.
//! - **Only where the source changes:** a sample is dithered where its source is not constant
//!   across the 5 × 5 pixels around it. A flat area keeps its rounded code, so a brand color is
//!   what it was (ADR 0041) and a flat film costs what it did.
//!
//! Thresholds are in `1/65536` of a code: `floor(v + t / 65536)`. `HALF` is plain rounding.

use std::sync::OnceLock;

/// A threshold of exactly half a code: round half up, no dither.
pub const HALF: i32 = 1 << 15;

/// The shipped dither's width, codes: thresholds spread over `(−1, 2)`.
pub const WIDTH: i32 = 3;

/// The blue-noise matrix's side.
pub const SIDE: usize = 64;

/// The energy kernel along one axis: the binomial row `C(10, 5 + d)`, `|d| ≤ M`, variance 2.5.
const KERNEL: [i64; 2 * M + 1] = [1, 10, 45, 120, 210, 252, 210, 120, 45, 10, 1];

/// The kernel's half width.
const M: usize = 5;

/// The planes a threshold is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plane {
    /// Luma.
    Y,
    /// Blue difference.
    Cb,
    /// Red difference.
    Cr,
}

/// Where each sample's rounding threshold comes from.
pub trait Thresholds {
    /// The threshold for a sample of `plane` at `(x, y)`, in `1/65536` of a code; the sample is
    /// `floor(v + t / 65536)`.
    fn threshold(&self, plane: Plane, x: usize, y: usize) -> i32;
}

/// Round half up: the conversion without dither.
#[derive(Clone, Copy, Debug)]
pub struct Rounding;

impl Thresholds for Rounding {
    fn threshold(&self, _: Plane, _: usize, _: usize) -> i32 {
        HALF
    }
}

/// The product's 8-bit dither for one 4:2:0 frame (ADR 0069): still blue noise, [`WIDTH`]
/// codes wide, on the samples whose source changes nearby; every other sample rounds half up.
#[derive(Clone, Debug)]
pub struct Dither {
    blue: BlueNoise,
    changing: Vec<bool>,
    width: usize,
    height: usize,
}

impl Dither {
    /// The dither of a frame of interleaved 16-bit sRGB codes.
    #[must_use]
    pub fn of(rgb16: &[u16], width: u32, height: u32) -> Dither {
        Dither {
            blue: BlueNoise::seeded(0),
            changing: changing(rgb16, width, height),
            width: width as usize,
            height: height as usize,
        }
    }

    /// Whether `plane`'s sample at `(x, y)` is dithered: a luma sample where its pixel's
    /// source changes nearby, a chroma sample where any of the 2 × 2 pixels it stands for does.
    #[must_use]
    pub fn dithers(&self, plane: Plane, x: usize, y: usize) -> bool {
        let at = |x: usize, y: usize| {
            self.changing[y.min(self.height - 1) * self.width + x.min(self.width - 1)]
        };
        match plane {
            Plane::Y => at(x, y),
            Plane::Cb | Plane::Cr => (0..4).any(|k| at(2 * x + k % 2, 2 * y + k / 2)),
        }
    }
}

impl Thresholds for Dither {
    fn threshold(&self, plane: Plane, x: usize, y: usize) -> i32 {
        if self.dithers(plane, x, y) {
            self.blue.wide(plane, x, y, WIDTH)
        } else {
            HALF
        }
    }
}

/// Per pixel: whether the source changes, in any channel, across the 5 × 5 pixels around it.
/// Nothing changes in a frame whose sample count is not `3 · width · height`.
#[must_use]
pub fn changing(rgb16: &[u16], width: u32, height: u32) -> Vec<bool> {
    const REACH: usize = 2;
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![false; w * h];
    if rgb16.len() != 3 * w * h {
        return out;
    }
    let (mut lo, mut hi) = (vec![0u16; w * h], vec![0u16; w * h]);
    for c in 0..3 {
        // Rows, then columns: the 5 × 5 window's extremes, separably.
        for y in 0..h {
            for x in 0..w {
                let window = x.saturating_sub(REACH)..=(x + REACH).min(w - 1);
                let values = window.map(|xx| rgb16[3 * (y * w + xx) + c]);
                let (a, b) = values.fold((u16::MAX, 0), |(a, b), v| (a.min(v), b.max(v)));
                (lo[y * w + x], hi[y * w + x]) = (a, b);
            }
        }
        for x in 0..w {
            for y in 0..h {
                let window = y.saturating_sub(REACH)..=(y + REACH).min(h - 1);
                let (a, b) = window.fold((u16::MAX, 0), |(a, b), yy| {
                    (a.min(lo[yy * w + x]), b.max(hi[yy * w + x]))
                });
                out[y * w + x] |= b > a;
            }
        }
    }
    out
}

/// Blue-noise thresholds: the matrix read at one offset per plane.
#[derive(Clone, Copy, Debug)]
pub struct BlueNoise {
    offsets: [(usize, usize); 3],
}

impl BlueNoise {
    /// Each plane at its own offset into the matrix, from `seed`. The product's dither is seed
    /// 0 for every frame; others are the measurement's (ADR 0069).
    #[must_use]
    pub fn seeded(seed: i64) -> BlueNoise {
        let offsets = [0u64, 1, 2].map(|plane| {
            let h = mix(mix(seed.cast_unsigned() ^ 0x6174_656c_6965_7200) ^ plane);
            (below_side(h), below_side(h >> 32))
        });
        BlueNoise { offsets }
    }
}

impl BlueNoise {
    /// The threshold `width` codes wide around half a code: `½ + width · (t − ½)` for the
    /// matrix's own threshold `t` in `(0, 1)`.
    #[must_use]
    pub fn wide(&self, plane: Plane, x: usize, y: usize, width: i32) -> i32 {
        HALF + width * (self.threshold(plane, x, y) - HALF)
    }
}

impl Thresholds for BlueNoise {
    fn threshold(&self, plane: Plane, x: usize, y: usize) -> i32 {
        let (ox, oy) = self.offsets[plane as usize];
        let rank = matrix()[((y + oy) % SIDE) * SIDE + (x + ox) % SIDE];
        // The rank's own interval's midpoint: (r + ½) / 4096 of a code.
        i32::from(rank) * 16 + 8
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the remainder is below SIDE"
)]
fn below_side(v: u64) -> usize {
    (v % SIDE as u64) as usize
}

/// `SplitMix64`'s finalizer: a well-mixed integer from an integer.
#[must_use]
pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The blue-noise rank matrix, `SIDE × SIDE`, rows first: every rank in `0..4096` once.
#[must_use]
pub fn matrix() -> &'static [u16] {
    static MATRIX: OnceLock<Vec<u16>> = OnceLock::new();
    MATRIX.get_or_init(void_and_cluster)
}

/// Void-and-cluster on a torus with the binomial kernel: a start pattern relaxed until its
/// tightest cluster is its largest void, then ranked by removing clusters down to none and
/// filling voids up to all. Ties go to the lowest index.
#[expect(
    clippy::cast_possible_truncation,
    reason = "ranks are below SIDE² = 4096"
)]
fn void_and_cluster() -> Vec<u16> {
    let n = SIDE * SIDE;
    let mut on = vec![false; n];
    // A tenth of the pixels from a fixed integer sequence.
    let mut z = 0u64;
    let mut placed = 0;
    while placed < n / 10 {
        z = mix(z);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "below n after the remainder"
        )]
        let i = (z % n as u64) as usize;
        if !on[i] {
            on[i] = true;
            placed += 1;
        }
    }
    let mut energy = Energy::of(&on);
    loop {
        let cluster = energy.extreme(&on, true, true);
        energy.toggle(&mut on, cluster);
        let void = energy.extreme(&on, false, false);
        if void == cluster {
            energy.toggle(&mut on, cluster);
            break;
        }
        energy.toggle(&mut on, void);
    }
    let start = on.clone();
    let ones = start.iter().filter(|&&b| b).count();
    let mut rank = vec![0u16; n];
    // Down: remove the tightest cluster, rank it last of those left.
    let mut energy = Energy::of(&on);
    for r in (0..ones).rev() {
        let cluster = energy.extreme(&on, true, true);
        energy.toggle(&mut on, cluster);
        rank[cluster] = r as u16;
    }
    // Up: fill the largest void, rank it next.
    let mut on = start;
    let mut energy = Energy::of(&on);
    for r in ones..n {
        let void = energy.extreme(&on, false, false);
        energy.toggle(&mut on, void);
        rank[void] = r as u16;
    }
    rank
}

/// Each pixel's kernel-weighted count of the set pixels around it, on the torus.
struct Energy {
    e: Vec<i64>,
}

impl Energy {
    fn of(on: &[bool]) -> Energy {
        let mut energy = Energy {
            e: vec![0; on.len()],
        };
        for (i, &b) in on.iter().enumerate() {
            if b {
                energy.add(i, 1);
            }
        }
        energy
    }

    fn add(&mut self, i: usize, sign: i64) {
        let (x, y) = (i % SIDE, i / SIDE);
        for (dy, wy) in KERNEL.iter().enumerate() {
            let yy = (y + SIDE + dy - M) % SIDE;
            for (dx, wx) in KERNEL.iter().enumerate() {
                let xx = (x + SIDE + dx - M) % SIDE;
                self.e[yy * SIDE + xx] += sign * wy * wx;
            }
        }
    }

    fn toggle(&mut self, on: &mut [bool], i: usize) {
        on[i] = !on[i];
        self.add(i, if on[i] { 1 } else { -1 });
    }

    /// Among the pixels whose state is `state`: the highest energy (`highest`) or the lowest;
    /// the first index on a tie.
    fn extreme(&self, on: &[bool], state: bool, highest: bool) -> usize {
        let mut best: Option<(usize, i64)> = None;
        for (i, (&b, &e)) in on.iter().zip(&self.e).enumerate() {
            if b != state {
                continue;
            }
            let better = match best {
                None => true,
                Some((_, v)) => {
                    if highest {
                        e > v
                    } else {
                        e < v
                    }
                }
            };
            if better {
                best = Some((i, e));
            }
        }
        best.map_or(0, |(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_holds_every_rank_once() {
        let m = matrix();
        let mut seen = vec![false; SIDE * SIDE];
        for &r in m {
            assert!(!seen[r as usize], "rank {r} twice");
            seen[r as usize] = true;
        }
        assert!(seen.iter().all(|&s| s));
    }

    /// Mean power of `data`'s DFT over the frequencies within `radius` of zero (DC left out).
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        reason = "indices and sizes of a 64 × 64 matrix"
    )]
    fn low_power(data: &[f64], radius: i64) -> f64 {
        let n = SIDE as i64;
        let (mut sum, mut count) = (0.0, 0.0);
        for ky in -radius..=radius {
            for kx in -radius..=radius {
                if kx * kx + ky * ky > radius * radius || (kx, ky) == (0, 0) {
                    continue;
                }
                let (mut re, mut im) = (0.0, 0.0);
                for (i, v) in data.iter().enumerate() {
                    let (x, y) = (i as i64 % n, i as i64 / n);
                    let a = -std::f64::consts::TAU * (kx * x + ky * y) as f64 / n as f64;
                    re += v * a.cos();
                    im += v * a.sin();
                }
                sum += (re * re + im * im) / data.len() as f64;
                count += 1.0;
            }
        }
        sum / count
    }

    /// Blue noise has next to no power at low frequencies: within radius 12 of 64 (under a
    /// fifth of a cycle per pixel) white noise of the same range has over thirty times more
    /// (measured: some 160 times).
    #[test]
    fn its_power_is_at_high_frequencies() {
        let m = matrix();
        let blue: Vec<f64> = m
            .iter()
            .map(|&r| (f64::from(r) + 0.5) / 4096.0 - 0.5)
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "a 16-bit value")]
        let white: Vec<f64> = (0..SIDE * SIDE)
            .map(|i| (mix(i as u64) & 0xffff) as f64 / 65536.0 - 0.5)
            .collect();
        let (b, w) = (low_power(&blue, 12), low_power(&white, 12));
        assert!(b * 30.0 < w, "blue {b}, white {w}");
    }

    #[test]
    fn thresholds_lie_inside_a_code_and_seeds_move_them() {
        let (a, b) = (BlueNoise::seeded(0), BlueNoise::seeded(1));
        let mut moved = 0;
        for y in 0..SIDE {
            for x in 0..SIDE {
                let t = a.threshold(Plane::Y, x, y);
                assert!((8..65536).contains(&t));
                if t != b.threshold(Plane::Y, x, y) {
                    moved += 1;
                }
            }
        }
        assert!(moved > SIDE * SIDE * 9 / 10, "{moved}");
        // The same seed, the same thresholds; the planes read different places.
        let again = BlueNoise::seeded(0);
        assert_eq!(a.offsets, again.offsets);
        assert_ne!(a.offsets[0], a.offsets[1]);
    }

    /// Eight rows: a gray ramp of 40 16-bit codes per pixel, a hard edge into a flat block,
    /// another into white.
    fn scene(w: u32) -> Vec<u16> {
        let mut out = Vec::new();
        for _ in 0..8 {
            for x in 0..w {
                let v = match x {
                    0..64 => 0x2000 + u16::try_from(x * 40).unwrap(),
                    64..96 => 0x5000,
                    _ => 0xffff,
                };
                out.extend([v, v, v]);
            }
        }
        out
    }

    #[test]
    fn only_what_changes_is_dithered() {
        let (width, height) = (128u32, 8u32);
        let changes = changing(&scene(width), width, height);
        let row = |y: usize| &changes[y * width as usize..(y + 1) * width as usize];
        // The ramp and two pixels on either side of each edge change; the flat block and the
        // white beyond do not.
        assert!(row(3)[..66].iter().all(|&b| b), "{:?}", &row(3)[..70]);
        assert!(row(3)[66..94].iter().all(|&b| !b));
        assert!(row(3)[94..98].iter().all(|&b| b));
        assert!(row(3)[98..].iter().all(|&b| !b));
        let dither = Dither::of(&scene(width), width, height);
        assert!(dither.dithers(Plane::Y, 10, 3) && !dither.dithers(Plane::Y, 80, 3));
        assert_eq!(dither.threshold(Plane::Y, 80, 3), HALF);
        assert!(dither.dithers(Plane::Cb, 5, 1));
        // Three codes wide: every threshold in (−1, 2) codes, their mean half a code.
        let blue = BlueNoise::seeded(0);
        let mut sum = 0i64;
        for y in 0..SIDE {
            for x in 0..SIDE {
                let t = blue.wide(Plane::Y, x, y, WIDTH);
                assert!((-65_536..131_072).contains(&t), "{t}");
                sum += i64::from(t);
            }
        }
        assert_eq!(sum, i64::from(HALF) * i64::try_from(SIDE * SIDE).unwrap());
    }
}
