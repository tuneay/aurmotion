//! Exact time in integer ticks (`spec/01` §6.3). A tick is `1 / (192 · B)` ms, where B is
//! the tempo's `bpm_milli`, or 1 without a tempo. The solver (A1.3) computes in these units;
//! this crate uses them to compare durations exactly.

use crate::model::{Beats, Ms, Tempo, Time};

/// The beat denominators schema 1 allows: the divisors of 192 up to 64 (`spec/01` §6.2).
pub const DIVISORS: [i64; 12] = [1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64];

/// Ticks of one millisecond: `192 · B`.
#[must_use]
pub fn ticks_per_ms(tempo: Option<&Tempo>) -> i128 {
    192 * i128::from(tempo.map_or(1, |t| t.bpm_milli))
}

/// A time in ticks; `None` for beats without a tempo (`tempo_missing`) or a denominator
/// outside [`DIVISORS`].
#[must_use]
pub fn ticks(time: &Time, tempo: Option<&Tempo>) -> Option<i128> {
    match *time {
        Time::Ms(Ms { ms }) => Some(i128::from(ms) * ticks_per_ms(tempo)),
        Time::Beats(Beats { beats, div }) => {
            tempo?;
            if !DIVISORS.contains(&div) {
                return None;
            }
            Some(i128::from(beats) * i128::from(192 / div) * 60_000_000)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T90: Tempo = Tempo {
        bpm_milli: 90_000,
        origin_ms: 0,
        beats_per_bar: 4,
    };

    #[test]
    fn a_beat_at_90_bpm_is_2000_over_3_ms() {
        let beat = ticks(&Time::beats(1, 1), Some(&T90)).unwrap();
        // 2000/3 ms · 192 · 90 000 ticks/ms
        assert_eq!(beat * 3, 2000 * ticks_per_ms(Some(&T90)));
    }

    #[test]
    fn ms_and_beats_agree_at_120_bpm() {
        let t120 = Tempo {
            bpm_milli: 120_000,
            ..T90
        };
        assert_eq!(
            ticks(&Time::beats(1, 2), Some(&t120)),
            ticks(&Time::ms(250), Some(&t120))
        );
    }

    #[test]
    fn beats_need_a_tempo_and_a_known_divisor() {
        assert_eq!(ticks(&Time::beats(1, 1), None), None);
        assert_eq!(ticks(&Time::beats(1, 5), Some(&T90)), None);
        assert_eq!(ticks(&Time::ms(7), None), Some(7 * 192));
    }

    #[test]
    fn the_largest_anchor_fits_far_below_i64() {
        let max_b = Tempo {
            bpm_milli: 400_000,
            ..T90
        };
        let t = ticks(&Time::ms(3_600_000), Some(&max_b)).unwrap();
        assert!(t < 1 << 49);
    }
}
