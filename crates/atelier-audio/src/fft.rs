//! Iterative radix-2 FFT, enough for spectral analysis frames.
//!
//! Written here instead of pulling a crate (ADR 0021): onset analysis needs only magnitude
//! spectra of power-of-two frames, and a fixed butterfly order keeps the output bit-exact.

use std::f64::consts::PI;

/// Precomputed plan for one power-of-two size.
#[derive(Debug, Clone)]
pub(crate) struct Fft {
    size: usize,
    bit_reverse: Vec<usize>,
    /// `e^{-2πik/size}` for `k < size / 2`.
    twiddles: Vec<(f64, f64)>,
}

impl Fft {
    /// Plans an FFT of `size` points. `size` must be a power of two.
    pub(crate) fn new(size: usize) -> Self {
        assert!(
            size.is_power_of_two(),
            "FFT size {size} is not a power of two"
        );
        let bits = size.trailing_zeros();
        let bit_reverse = (0..size)
            .map(|i| {
                if bits == 0 {
                    0
                } else {
                    i.reverse_bits() >> (usize::BITS - bits)
                }
            })
            .collect();
        let twiddles = (0..size / 2)
            .map(|k| {
                let angle =
                    -2.0 * PI * crate::pcm::frames_to_f64(k) / crate::pcm::frames_to_f64(size);
                (angle.cos(), angle.sin())
            })
            .collect();
        Self {
            size,
            bit_reverse,
            twiddles,
        }
    }

    /// Writes `|X_k|` for `k` in `0..=size / 2` of a real input of `size` samples.
    pub(crate) fn magnitudes(&self, input: &[f64], out: &mut [f64]) {
        assert_eq!(input.len(), self.size, "input length");
        assert_eq!(out.len(), self.size / 2 + 1, "output length");
        let mut re: Vec<f64> = self.bit_reverse.iter().map(|&j| input[j]).collect();
        let mut im = vec![0.0; self.size];
        let mut half = 1;
        while half < self.size {
            let stride = self.size / (2 * half);
            for start in (0..self.size).step_by(2 * half) {
                for k in 0..half {
                    let (wr, wi) = self.twiddles[k * stride];
                    let (a, b) = (start + k, start + k + half);
                    let tr = wr * re[b] - wi * im[b];
                    let ti = wr * im[b] + wi * re[b];
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            half *= 2;
        }
        for (k, m) in out.iter_mut().enumerate() {
            *m = re[k].hypot(im[k]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::frames_to_f64;

    #[test]
    fn matches_naive_dft() {
        let n = 64;
        let input: Vec<f64> = (0..n)
            .map(|i| {
                let t = frames_to_f64(i);
                (0.3 * t).sin() + 0.5 * (1.7 * t).cos() + if i == 5 { 1.0 } else { 0.0 }
            })
            .collect();
        let mut fast = vec![0.0; n / 2 + 1];
        Fft::new(n).magnitudes(&input, &mut fast);
        for (k, m) in fast.iter().enumerate() {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, x) in input.iter().enumerate() {
                let angle = -2.0 * PI * frames_to_f64(k * i) / frames_to_f64(n);
                re += x * angle.cos();
                im += x * angle.sin();
            }
            assert!(
                (m - re.hypot(im)).abs() < 1e-9,
                "bin {k}: {m} vs {}",
                re.hypot(im)
            );
        }
    }
}
