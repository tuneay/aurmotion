//! Exact ticks to milliseconds and frames (`spec/01` §6.3–§6.4).

use atelier_doc::{Fps, MAX_SAFE_INT, Rational};

/// Ticks of one beat at any tempo: `60 000 000 / bpm_milli` ms of `192 · bpm_milli` ticks.
pub const TICKS_PER_BEAT: i128 = 60_000_000 * 192;

/// The frame an instant falls on at `fps`: `⌊t · p / (1000 · q) + 1/2⌋`, the nearest frame,
/// the later one at a tie. `None` only beyond any document's range.
#[must_use]
pub fn frame(ticks: i128, ticks_per_ms: i128, fps: Fps) -> Option<i64> {
    let d = 1000i128
        .checked_mul(i128::from(fps.den))?
        .checked_mul(ticks_per_ms)?;
    if d <= 0 {
        return None;
    }
    let twice = ticks
        .checked_mul(2)?
        .checked_mul(i128::from(fps.num))?
        .checked_add(d)?;
    i64::try_from(twice.div_euclid(2 * d)).ok()
}

/// Ticks as exact milliseconds in lowest terms; `None` if the numerator leaves I-JSON's range.
#[must_use]
pub fn ms(ticks: i128, ticks_per_ms: i128) -> Option<Rational> {
    if ticks_per_ms <= 0 {
        return None;
    }
    let g = gcd(ticks.unsigned_abs(), ticks_per_ms.unsigned_abs());
    let g = i128::try_from(g).ok()?;
    let (num, den) = (ticks / g, ticks_per_ms / g);
    let safe = i128::from(MAX_SAFE_INT);
    if num.abs() > safe || den > safe {
        return None;
    }
    Some(Rational {
        num: i64::try_from(num).ok()?,
        den: i64::try_from(den).ok()?,
    })
}

/// The largest whole millisecond at or below `ticks`.
pub(crate) fn floor_ms(ticks: i128, ticks_per_ms: i128) -> i128 {
    ticks.div_euclid(ticks_per_ms)
}

/// The smallest whole millisecond at or above `ticks`.
pub(crate) fn ceil_ms(ticks: i128, ticks_per_ms: i128) -> i128 {
    -(-ticks).div_euclid(ticks_per_ms)
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn fps(num: i64, den: i64) -> Fps {
        Fps { num, den }
    }

    /// The verified table of `spec/01` §6.4.
    #[test]
    fn the_spec_table() {
        let rates = [
            fps(24, 1),
            fps(25, 1),
            fps(30, 1),
            fps(30_000, 1001),
            fps(60, 1),
            fps(60_000, 1001),
        ];
        // 10000/3 ms needs a tempo whose tick divides by three: 90 BPM.
        let t90 = 192 * 90_000;
        let rows: [(i128, i128, [i64; 6]); 4] = [
            (120 * 192, 192, [3, 3, 4, 4, 7, 7]),
            (500 * 192, 192, [12, 13, 15, 15, 30, 30]),
            (5 * TICKS_PER_BEAT, t90, [80, 83, 100, 100, 200, 200]),
            (54_183 * 192, 192, [1300, 1355, 1625, 1624, 3251, 3248]),
        ];
        for (ticks, tpm, frames) in rows {
            for (rate, want) in rates.iter().zip(frames) {
                assert_eq!(
                    frame(ticks, tpm, *rate),
                    Some(want),
                    "{ticks}/{tpm} at {rate:?}"
                );
            }
        }
    }

    #[test]
    fn a_tie_goes_to_the_later_frame() {
        // 25 fps, 500 ms = 12.5 frames.
        assert_eq!(frame(500 * 192, 192, fps(25, 1)), Some(13));
        assert_eq!(frame(20 * 192, 192, fps(25, 1)), Some(1));
    }

    #[test]
    fn quantization_keeps_order() {
        let rate = fps(24, 1);
        let mut last = 0;
        for ms in 0..2000 {
            let f = frame(ms * 192, 192, rate).unwrap();
            assert!(f >= last);
            last = f;
        }
    }

    #[test]
    fn ms_is_reduced() {
        let tpm = 192 * 90_000;
        assert_eq!(
            ms(TICKS_PER_BEAT, tpm),
            Some(Rational { num: 2000, den: 3 })
        );
        assert_eq!(ms(0, tpm), Some(Rational { num: 0, den: 1 }));
        assert_eq!(ms(-200 * 192, 192), Some(Rational { num: -200, den: 1 }));
        assert_eq!(floor_ms(-1, 192), -1);
        assert_eq!(ceil_ms(-1, 192), 0);
        assert_eq!(ceil_ms(193, 192), 2);
    }
}
