//! Film time in the viewer: timecodes, the playback clock, the playhead's drag spring and the
//! beat grid. Frames are the solver's (`spec/01` §6.4); nothing here re-quantizes time.

use atelier_doc::{Fps, Tempo};
use atelier_solver::{Solution, TICKS_PER_BEAT, cubic_bezier};
use atelier_tokens::{Motion, Spring};

/// `n` as a float; frame numbers stay far below 2⁵³.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "frame numbers stay far below 2^53"
)]
pub fn float(n: i64) -> f64 {
    n as f64
}

/// The whole number at or below `v`, as a frame number.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the value is a frame number, bounded by the film's range"
)]
pub fn floor_frame(v: f64) -> i64 {
    v.floor() as i64
}

/// The nearest whole frame to `v`, the later one at a tie (as the solver quantizes).
#[must_use]
pub fn round_frame(v: f64) -> i64 {
    floor_frame(v + 0.5)
}

/// Whole seconds at `frame`: `⌊frame · den / num⌋`.
fn seconds_at(frame: i64, fps: Fps) -> i64 {
    (frame * fps.den).div_euclid(fps.num)
}

/// The first frame at or after `seconds` seconds: `⌈seconds · num / den⌉`.
fn frame_at_second(seconds: i64, fps: Fps) -> i64 {
    (seconds * fps.num + fps.den - 1).div_euclid(fps.den)
}

/// `"00:03:18"`: minutes, seconds and the frames into the second, as the transport shows it
/// (`tasarim-sistemi.md` §12.2). At a fractional rate the frame count is the frames since the
/// second's first frame.
#[must_use]
pub fn timecode(frame: i64, fps: Fps) -> String {
    let s = seconds_at(frame, fps);
    let f = frame - frame_at_second(s, fps);
    format!("{:02}:{:02}:{:02}", s.div_euclid(60), s.rem_euclid(60), f)
}

/// `"0:03,8"`: seconds with one decimal, Turkish comma, for the playhead's label.
#[must_use]
pub fn clock(frame: i64, fps: Fps) -> String {
    let s = seconds_at(frame, fps);
    let tenths = (frame * fps.den * 10).div_euclid(fps.num).rem_euclid(10);
    format!("{}:{:02},{tenths}", s.div_euclid(60), s.rem_euclid(60))
}

/// `"0:03"`: a ruler label for whole seconds.
#[must_use]
pub fn ruler_label(seconds: i64) -> String {
    format!("{}:{:02}", seconds.div_euclid(60), seconds.rem_euclid(60))
}

/// `"0:00 – 0:02"`: a span in whole seconds, each end rounded to the nearest second.
#[must_use]
pub fn span(first: i64, end: i64, fps: Fps) -> String {
    let at = |frame: i64| {
        let s = (2 * frame * fps.den + fps.num).div_euclid(2 * fps.num);
        ruler_label(s)
    };
    format!("{} – {}", at(first), at(end))
}

/// The playback clock: while playing, the frame is the one the film is at `now`, looping over
/// `[first, end)` at the film's own rate. Scrubbing and stepping move the clock's origin.
#[derive(Clone, Debug, PartialEq)]
pub struct Playback {
    /// The film's first frame.
    pub first: i64,
    /// One past the film's last frame.
    pub end: i64,
    /// The film's rate.
    pub fps: Fps,
    /// While playing: when playback started and at which frame.
    started: Option<(f64, i64)>,
    /// The frame while paused.
    paused_at: i64,
}

impl Playback {
    /// A paused clock at `first`.
    #[must_use]
    pub fn new(first: i64, end: i64, fps: Fps) -> Playback {
        Playback {
            first,
            end,
            fps,
            started: None,
            paused_at: first,
        }
    }

    /// Whether the clock runs.
    #[must_use]
    pub fn playing(&self) -> bool {
        self.started.is_some()
    }

    /// Starts playing from the current frame at `now`.
    pub fn play(&mut self, now: f64) {
        if self.started.is_none() {
            self.started = Some((now, self.paused_at));
        }
    }

    /// Stops at the frame the film is at `now`.
    pub fn pause(&mut self, now: f64) {
        self.paused_at = self.frame_at(now);
        self.started = None;
    }

    /// Moves to `frame` (clamped into the film) at `now`; a running clock keeps running from
    /// there.
    pub fn seek(&mut self, frame: i64, now: f64) {
        let frame = frame.clamp(self.first, self.end - 1);
        self.paused_at = frame;
        if self.started.is_some() {
            self.started = Some((now, frame));
        }
    }

    /// The frame at `now`.
    #[must_use]
    pub fn frame_at(&self, now: f64) -> i64 {
        let Some((at, from)) = self.started else {
            return self.paused_at;
        };
        let len = (self.end - self.first).max(1);
        let elapsed = (now - at).max(0.0) * float(self.fps.num) / float(self.fps.den);
        self.first + (from - self.first + floor_frame(elapsed)).rem_euclid(len)
    }
}

/// Position and velocity of a spring released toward 0 from `x0` with velocity `v0`, `t`
/// seconds later: Apple's perceptual model, the closed form `packages/tokens/src/spring.ts`
/// uses, so the native playhead follows the pointer exactly as the panels' values do.
#[must_use]
pub fn spring_state(spring: Spring, x0: f64, v0: f64, t: f64) -> (f64, f64) {
    if t <= 0.0 {
        return (x0, v0);
    }
    let omega = std::f64::consts::TAU / f64::from(spring.response);
    let zeta = 1.0 - f64::from(spring.bounce);
    if zeta >= 1.0 {
        // Critically damped: x = (x0 + (v0 + ω·x0)·t)·e^(−ωt).
        let slope = v0 + omega * x0;
        let decay = (-omega * t).exp();
        return (
            (x0 + slope * t) * decay,
            (slope - omega * (x0 + slope * t)) * decay,
        );
    }
    let damped = omega * (1.0 - zeta * zeta).sqrt();
    let coef = (v0 + zeta * omega * x0) / damped;
    let decay = (-zeta * omega * t).exp();
    let (sin, cos) = (damped * t).sin_cos();
    let swing = x0 * cos + coef * sin;
    (
        decay * swing,
        decay * (-zeta * omega * swing + damped * (coef * cos - x0 * sin)),
    )
}

/// The band a spring settles in: `packages/tokens/src/spring.ts`'s `SETTLE_EPSILON`.
const SETTLE_EPSILON: f64 = 0.001;

/// A spring released from 0 toward 1, `t` seconds later.
#[must_use]
pub fn spring_progress(spring: Spring, t: f64) -> f64 {
    1.0 - spring_state(spring, 1.0, 0.0, t).0
}

/// When a spring stays within [`SETTLE_EPSILON`] of its target, in milliseconds: the duration a
/// UI motion takes, as `springSettleMs` measures it (`tasarim-sistemi.md` §3.1).
#[must_use]
pub fn settle_ms(spring: Spring) -> f64 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a UI spring's settle time in milliseconds is a few thousand at most"
    )]
    let limit = (f64::from(spring.response) * 20.0 * 1000.0).ceil() as i64;
    for ms in (1..=limit).rev() {
        if (1.0 - spring_progress(spring, float(ms) / 1000.0)).abs() >= SETTLE_EPSILON {
            return float(ms + 1);
        }
    }
    1.0
}

/// How long a motion token takes, in milliseconds: a spring until it settles, a bezier or a
/// hold its own duration, an instant nothing.
#[must_use]
pub fn motion_ms(motion: Motion) -> f64 {
    match motion {
        Motion::Instant => 0.0,
        Motion::Spring(s) => settle_ms(s),
        Motion::Bezier { ms, .. } | Motion::Hold { ms } => f64::from(ms),
    }
}

/// A motion token's progress `t_ms` after it starts, 0–1 (a spring may overshoot): the curve
/// itself, so the surface moves as the panels' CSS does.
#[must_use]
pub fn ease(motion: Motion, t_ms: f64) -> f64 {
    match motion {
        Motion::Instant => 1.0,
        Motion::Spring(s) => {
            if t_ms >= settle_ms(s) {
                1.0
            } else {
                spring_progress(s, t_ms / 1000.0)
            }
        }
        Motion::Bezier { curve, ms } => {
            let [x1, y1, x2, y2] = curve.map(f64::from);
            cubic_bezier(x1, y1, x2, y2, t_ms / f64::from(ms.max(1)))
        }
        Motion::Hold { ms } => {
            if t_ms >= f64::from(ms) {
                1.0
            } else {
                0.0
            }
        }
    }
}

/// Below this distance and speed (in frames) the follower snaps to its target: the same rest
/// band as `useSpringFollower`.
const REST: f64 = 1e-3;

/// A value that follows a moving target on a spring, retargeted from its current position and
/// velocity on every move (`motion.drag` for the playhead, `tasarim-sistemi.md` §3). Under
/// reduced motion, or when told, it jumps.
#[derive(Clone, Debug, PartialEq)]
pub struct Follower {
    spring: Spring,
    /// Displacement from the target and velocity when the current leg started.
    x0: f64,
    v0: f64,
    target: f64,
    start: f64,
    moving: bool,
}

impl Follower {
    /// At rest at `value`.
    #[must_use]
    pub fn new(spring: Spring, value: f64) -> Follower {
        Follower {
            spring,
            x0: 0.0,
            v0: 0.0,
            target: value,
            start: 0.0,
            moving: false,
        }
    }

    /// Where it is heading.
    #[must_use]
    pub fn target(&self) -> f64 {
        self.target
    }

    /// Whether it is still on its way.
    #[must_use]
    pub fn moving(&self) -> bool {
        self.moving
    }

    /// Puts it at `value`, at rest.
    pub fn reset(&mut self, value: f64) {
        *self = Follower::new(self.spring, value);
    }

    /// Aims at `target` from the current position and velocity at `now`; `immediate` jumps.
    pub fn to(&mut self, target: f64, immediate: bool, now: f64) {
        if immediate {
            self.reset(target);
            return;
        }
        let (x, v) = self.state(now);
        self.x0 = x - target;
        self.v0 = v;
        self.target = target;
        self.start = now;
        self.moving = true;
    }

    /// Position and velocity at `now`.
    fn state(&self, now: f64) -> (f64, f64) {
        if !self.moving {
            return (self.target, 0.0);
        }
        let (x, v) = spring_state(self.spring, self.x0, self.v0, now - self.start);
        (self.target + x, v)
    }

    /// The value at `now`; once within the rest band it is the target itself and the follower
    /// stops.
    pub fn at(&mut self, now: f64) -> f64 {
        if !self.moving {
            return self.target;
        }
        let (x, v) = self.state(now);
        if (x - self.target).abs() < REST && v.abs() < REST {
            self.moving = false;
            return self.target;
        }
        x
    }
}

/// The frames the beat grid falls on within `[first, end]`: the film's tempo as the solver
/// quantizes it (`spec/03` §5), one frame a beat, ties to the later frame. Empty without a
/// tempo.
#[must_use]
pub fn beat_frames(
    tempo: Option<Tempo>,
    solution: &Solution,
    first: i64,
    end: i64,
    fps: Fps,
) -> Vec<i64> {
    let Some(tempo) = tempo else {
        return Vec::new();
    };
    let tpm = solution.ticks_per_ms();
    let origin = i128::from(tempo.origin_ms) * tpm;
    let (Some(start), Some(stop)) = (solution.ticks("film.start"), solution.ticks("film.end"))
    else {
        return Vec::new();
    };
    let lowest = (start - origin).div_euclid(TICKS_PER_BEAT);
    let highest = (stop - origin).div_euclid(TICKS_PER_BEAT) + 1;
    let mut frames: Vec<i64> = (lowest..=highest)
        .filter_map(|k| atelier_solver::frame(origin + k * TICKS_PER_BEAT, tpm, fps))
        .filter(|f| (first..=end).contains(f))
        .collect();
    frames.dedup();
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn fps(num: i64, den: i64) -> Fps {
        Fps { num, den }
    }

    #[test]
    fn timecodes_read_as_the_transport_shows_them() {
        let f30 = fps(30, 1);
        assert_eq!(timecode(0, f30), "00:00:00");
        assert_eq!(timecode(108, f30), "00:03:18");
        assert_eq!(timecode(30 * 61, f30), "01:01:00");
        assert_eq!(clock(0, f30), "0:00,0");
        assert_eq!(clock(114, f30), "0:03,8");
        assert_eq!(clock(119, f30), "0:03,9");
        assert_eq!(clock(120, f30), "0:04,0");
        assert_eq!(ruler_label(63), "1:03");
        assert_eq!(span(0, 60, f30), "0:00 – 0:02");
        assert_eq!(span(45, 75, f30), "0:02 – 0:03");
        // 29.97: the second's first frame is the first at or after it.
        let ntsc = fps(30_000, 1001);
        assert_eq!(timecode(30, ntsc), "00:01:00");
        assert_eq!(timecode(29, ntsc), "00:00:29");
        assert_eq!(timecode(60, ntsc), "00:02:00");
        assert_eq!(clock(45, ntsc), "0:01,5");
    }

    #[test]
    fn the_clock_runs_at_the_films_rate_and_loops() {
        let mut p = Playback::new(0, 60, fps(30, 1));
        assert!(!p.playing());
        assert_eq!(p.frame_at(5.0), 0);
        p.play(10.0);
        assert_eq!(p.frame_at(10.0), 0);
        assert_eq!(p.frame_at(10.5), 15);
        assert_eq!(p.frame_at(10.999), 29);
        assert_eq!(p.frame_at(12.0), 0);
        assert_eq!(p.frame_at(12.105), 3);
        p.seek(50, 13.0);
        assert_eq!(p.frame_at(13.0), 50);
        assert_eq!(p.frame_at(13.5), 5);
        p.pause(13.5);
        assert_eq!(p.frame_at(99.0), 5);
        p.seek(-7, 14.0);
        assert_eq!(p.frame_at(14.0), 0);
        p.seek(900, 14.0);
        assert_eq!(p.frame_at(14.0), 59);
        // A fractional rate: 29.97 frames a second.
        let mut n = Playback::new(0, 300, fps(30_000, 1001));
        n.play(0.0);
        assert_eq!(n.frame_at(1.0), 29);
        assert_eq!(n.frame_at(10.0), 299);
        // 300 frames at 30000/1001 last exactly 10.01 s.
        assert_eq!(n.frame_at(10.005), 299);
        assert_eq!(n.frame_at(10.01), 0);
    }

    #[test]
    fn the_spring_matches_the_panels_formula_and_settles() {
        let drag = Spring {
            response: 0.15,
            bounce: 0.14,
        };
        // packages/tokens/src/spring.ts, springState(motion.drag, 1, 0, 0.15): at T the drag
        // spring has overshot by half a percent (x = −0.004 99).
        let (x, _) = spring_state(drag, 1.0, 0.0, 0.15);
        assert!((x + 0.004_99).abs() < 1e-4, "{x}");
        let (x0, v0) = spring_state(drag, 1.0, 0.0, 0.0);
        assert_eq!((x0, v0), (1.0, 0.0));
        let critical = Spring {
            response: 0.25,
            bounce: 0.0,
        };
        let (x, _) = spring_state(critical, 1.0, 0.0, 0.25);
        assert!((x - (1.0 + std::f64::consts::TAU) * (-std::f64::consts::TAU).exp()).abs() < 1e-12);

        let mut f = Follower::new(drag, 10.0);
        assert_eq!(f.at(0.0), 10.0);
        f.to(40.0, false, 1.0);
        assert!(f.moving());
        let early = f.at(1.02);
        assert!(early > 10.0 && early < 40.0, "{early}");
        let late = f.at(1.08);
        assert!(late > early, "{late} after {early}");
        // Retargeting keeps the position and velocity: no jump.
        let before = f.at(1.1);
        f.to(20.0, false, 1.1);
        let after = f.at(1.1);
        assert!((before - after).abs() < 1e-9);
        assert!((f.at(3.0) - 20.0).abs() < 1e-9);
        assert!(!f.moving());
        f.to(0.0, true, 4.0);
        assert_eq!(f.at(4.0), 0.0);
        assert!(!f.moving());
    }

    #[test]
    fn ui_motions_last_as_the_design_system_measures_them() {
        use atelier_tokens::motion;
        // tasarim-sistemi.md §3.1: quick 368 ms, exit 221 ms, move 697 ms, drag 210 ms.
        assert_eq!(motion_ms(motion::QUICK), 368.0);
        assert_eq!(motion_ms(motion::EXIT), 221.0);
        assert_eq!(motion_ms(motion::MOVE), 697.0);
        assert_eq!(motion_ms(motion::DRAG), 210.0);
        assert_eq!(motion_ms(motion::THINK), 700.0);
        assert_eq!(motion_ms(motion::GLOW), 1200.0);
        assert_eq!(motion_ms(motion::INSTANT), 0.0);
        assert_eq!(ease(motion::EXIT, 0.0), 0.0);
        assert_eq!(ease(motion::EXIT, 221.0), 1.0);
        let half = ease(motion::THINK, 350.0);
        assert!(half > 0.5 && half < 1.0, "glide is quick then slow: {half}");
        assert_eq!(ease(motion::GLOW, 1199.0), 0.0);
        assert_eq!(ease(motion::GLOW, 1200.0), 1.0);
        // The move spring overshoots on its way (b 0.15).
        let peak = (0..697)
            .map(|ms| ease(motion::MOVE, float(ms)))
            .fold(0.0, f64::max);
        assert!(peak > 1.0, "{peak}");
    }

    #[test]
    fn beats_come_from_the_tempo_as_the_solver_quantizes_them() {
        let doc = atelier_doc::parse_document(
            br##"{
  "schema": 1,
  "nodes": {
    "film": {
      "kind": "film", "genre": "brand", "narrative_contract": "x", "language": "tr",
      "canvas": { "width_px": 16, "height_px": 16 }, "fps": { "num": 24, "den": 1 },
      "background": "color.paper",
      "tempo": { "bpm_milli": 120000, "origin_ms": 0, "beats_per_bar": 4 },
      "timing": { "mode": "fixed", "duration": { "ms": 2250 } }, "arrange": "parallel"
    }
  },
  "constraints": {}, "tokens": { "color.paper": { "kind": "color", "srgb": "#ffffff", "source": "document" } },
  "assets": {}, "locks": {}
}"##,
        )
        .unwrap();
        let solution = atelier_solver::solve(&doc).unwrap();
        let atelier_doc::Node::Film(film) = &doc.nodes["film"] else {
            unreachable!()
        };
        // 120 bpm at 24 fps: a beat every 12 frames; the film is 54 frames long.
        assert_eq!(
            beat_frames(film.tempo, &solution, 0, 54, film.fps),
            vec![0, 12, 24, 36, 48]
        );
        assert_eq!(
            beat_frames(None, &solution, 0, 54, film.fps),
            Vec::<i64>::new()
        );
    }
}
