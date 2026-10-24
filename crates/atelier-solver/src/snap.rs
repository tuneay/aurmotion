//! The beat grid (`spec/03` §5).

use atelier_doc::{Grid, Tempo};

use crate::frame::TICKS_PER_BEAT;

/// The first point of `G(grid, shift)` at or after `t`, all in ticks.
pub(crate) fn grid_point(tempo: &Tempo, grid: Grid, shift: i128, tpm: i128, t: i128) -> i128 {
    let period = match grid {
        Grid::Beat => TICKS_PER_BEAT,
        Grid::Bar => TICKS_PER_BEAT * i128::from(tempo.beats_per_bar.max(1)),
    };
    let base = i128::from(tempo.origin_ms) * tpm + shift;
    // The smallest k with base + k·period ≥ t.
    let k = -(base - t).div_euclid(period);
    base + k * period
}

#[cfg(test)]
mod tests {
    use super::*;

    const T120: Tempo = Tempo {
        bpm_milli: 120_000,
        origin_ms: 0,
        beats_per_bar: 4,
    };

    #[test]
    fn forward_only() {
        let tpm = 192 * 120_000;
        let at = |ms: i128| ms * tpm;
        assert_eq!(grid_point(&T120, Grid::Bar, 0, tpm, at(2730)), at(4000));
        assert_eq!(grid_point(&T120, Grid::Bar, 0, tpm, at(4000)), at(4000));
        assert_eq!(grid_point(&T120, Grid::Beat, 0, tpm, at(2730)), at(3000));
        assert_eq!(
            grid_point(&T120, Grid::Beat, at(-100), tpm, at(2730)),
            at(2900)
        );
        let early = Tempo {
            origin_ms: -250,
            ..T120
        };
        assert_eq!(grid_point(&early, Grid::Bar, 0, tpm, 0), at(1750));
        assert_eq!(grid_point(&early, Grid::Beat, 0, tpm, at(-300)), at(-250));
    }
}
