//! Where things sit in the window, in points and device pixels: the panels' columns
//! (`tasarim-sistemi.md` §9), the canvas sheet at a continuous scale, and the timeline's
//! geometry (§12.2). Every length is a token of `atelier-tokens`; nothing here is a design
//! choice of its own.

use atelier_tokens::{size, space};

/// A size in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// An axis-aligned rectangle; in points unless the field says pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

impl Rect {
    /// Whether `(x, y)` is inside.
    #[must_use]
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    /// The right edge.
    #[must_use]
    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    /// The bottom edge.
    #[must_use]
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    /// The same rectangle in device pixels, edges rounded to whole pixels.
    #[must_use]
    pub fn px(&self, scale: f64) -> PxRect {
        let x = (self.x * scale).round();
        let y = (self.y * scale).round();
        PxRect {
            x: to_px(x),
            y: to_px(y),
            w: to_px(((self.x + self.w) * scale).round() - x),
            h: to_px(((self.y + self.h) * scale).round() - y),
        }
    }
}

/// A rectangle in whole device pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PxRect {
    /// Left edge.
    pub x: i64,
    /// Top edge.
    pub y: i64,
    /// Width.
    pub w: i64,
    /// Height.
    pub h: i64,
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded coordinate in device pixels, far below i64's range"
)]
fn to_px(v: f64) -> i64 {
    v as i64
}

fn pt(token: f32) -> f64 {
    f64::from(token)
}

/// `⌈a / b⌉` for positive `a` and `b`.
fn ceil_div(a: i64, b: i64) -> i64 {
    (a + b - 1) / b
}

/// Which side panels are shown (ADR 0091 §3): the user's, never the window's. A hidden panel's
/// column is the canvas's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Panels {
    /// The scene sidebar, on the left.
    pub sidebar: bool,
    /// The inspector, on the right.
    pub inspector: bool,
}

impl Panels {
    /// Both shown.
    pub const BOTH: Panels = Panels {
        sidebar: true,
        inspector: true,
    };
}

/// The window's regions (`tasarim-sistemi.md` §9): the title bar, the scene sidebar, the
/// inspector and the status bar are HTML panels; the canvas and the full-width timeline are
/// the engine's surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regions {
    /// Across the top, `size.titlebar` tall.
    pub titlebar: Rect,
    /// Down the left, `size.sidebar` wide, above the timeline.
    pub sidebar: Rect,
    /// Down the right, `size.inspector` wide, above the timeline.
    pub inspector: Rect,
    /// Across the bottom, `size.statusbar` tall.
    pub statusbar: Rect,
    /// Between the sidebar and the inspector, above the timeline.
    pub canvas: Rect,
    /// Across the whole width above the status bar, `size.timeline` tall.
    pub timeline: Rect,
}

impl Regions {
    /// The regions of a window `window` points large, both panels shown.
    #[must_use]
    pub fn of(window: Size) -> Regions {
        Regions::with(window, Panels::BOTH)
    }

    /// The regions of a window `window` points large with `panels` shown: a hidden panel is
    /// zero wide and the canvas takes its column (ADR 0091 §3). The timeline keeps the whole
    /// width.
    #[must_use]
    pub fn with(window: Size, panels: Panels) -> Regions {
        let (titlebar, statusbar) = (pt(size::TITLEBAR), pt(size::STATUSBAR));
        let shown = |on: bool, token: f32| if on { pt(token) } else { 0.0 };
        let (sidebar, inspector) = (
            shown(panels.sidebar, size::SIDEBAR),
            shown(panels.inspector, size::INSPECTOR),
        );
        let timeline_h = pt(size::TIMELINE);
        let timeline_y = (window.height - statusbar - timeline_h).max(titlebar);
        let middle_h = (timeline_y - titlebar).max(0.0);
        let canvas_w = (window.width - sidebar - inspector).max(0.0);
        Regions {
            titlebar: Rect {
                x: 0.0,
                y: 0.0,
                w: window.width,
                h: titlebar,
            },
            sidebar: Rect {
                x: 0.0,
                y: titlebar,
                w: sidebar,
                h: middle_h,
            },
            inspector: Rect {
                x: sidebar + canvas_w,
                y: titlebar,
                w: inspector,
                h: middle_h,
            },
            statusbar: Rect {
                x: 0.0,
                y: window.height - statusbar,
                w: window.width,
                h: statusbar,
            },
            canvas: Rect {
                x: sidebar,
                y: titlebar,
                w: canvas_w,
                h: middle_h,
            },
            timeline: Rect {
                x: 0.0,
                y: timeline_y,
                w: window.width,
                h: (window.height - statusbar - timeline_y).max(0.0),
            },
        }
    }
}

/// How the frame maps onto the sheet, in device pixels a film pixel (ADR 0068 §2 as ADR 0072
/// changes it). A whole number up keeps the codes: each texel's codes fill `n × n` pixels, so
/// one to one is the frame exactly (ADR 0068 §3). Every other scale, a whole number down
/// included, averages the texels under each pixel by the area they cover, in linear light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// Each texel is `n × n` pixels; 1 is one to one.
    Up(u32),
    /// Each pixel averages `n × n` texels.
    Down(u32),
    /// `k` pixels a texel, any other ratio: each pixel averages the texels its footprint covers.
    Ratio(f64),
}

impl Scale {
    /// The zoom steps, film pixels a point as `(num, den)`, smallest first: one eighth to eight.
    pub const STEPS: [(u32, u32); 11] = [
        (1, 8),
        (1, 4),
        (1, 3),
        (1, 2),
        (2, 3),
        (1, 1),
        (3, 2),
        (2, 1),
        (3, 1),
        (4, 1),
        (8, 1),
    ];

    /// `num / den` pixels a texel: a whole number either way when it is one.
    #[must_use]
    pub fn of_ratio(num: u32, den: u32) -> Scale {
        let g = gcd(num.max(1), den.max(1));
        let (num, den) = (num.max(1) / g, den.max(1) / g);
        match (num, den) {
            (n, 1) => Scale::Up(n),
            (1, n) => Scale::Down(n),
            (n, d) => Scale::Ratio(f64::from(n) / f64::from(d)),
        }
    }

    /// `k` pixels a texel (the scale that fits): a whole number either way only when it is one
    /// exactly.
    #[must_use]
    pub fn of(k: f64) -> Scale {
        let whole = |v: f64| v >= 1.0 && v.fract() == 0.0 && v <= f64::from(u32::MAX);
        if whole(k) {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a whole number in u32's range, checked above"
            )]
            return Scale::Up(k as u32);
        }
        if k > 0.0 && whole(1.0 / k) && (1.0 / (1.0 / k)).to_bits() == k.to_bits() {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a whole number in u32's range, checked above"
            )]
            return Scale::Down((1.0 / k) as u32);
        }
        Scale::Ratio(k)
    }

    /// One film pixel a point (the user's 100 %, findings K2) on a display of `backing` device
    /// pixels a point: 2:1 on a Retina display, a whole number, so the codes are kept.
    #[must_use]
    pub fn hundred(backing: f64) -> Scale {
        Scale::of_ratio(points_to_pixels(backing), 1)
    }

    /// Device pixels a film pixel.
    #[must_use]
    pub fn pixels(self) -> f64 {
        match self {
            Scale::Up(n) => f64::from(n),
            Scale::Down(n) => 1.0 / f64::from(n.max(1)),
            Scale::Ratio(k) => k,
        }
    }

    /// The user's zoom: film pixels a point as a percentage, on a display of `backing` device
    /// pixels a point. `Up(2)` on a Retina display is 100.
    #[must_use]
    pub fn percent(self, backing: f64) -> f64 {
        100.0 * self.pixels() / backing.max(1.0)
    }

    /// The step `by` steps larger (positive) or smaller from this scale, on a display of
    /// `backing` device pixels a point, clamped to the steps. A scale between two steps (the one
    /// that fits) takes the next step in that direction first.
    #[must_use]
    pub fn step(self, by: i64, backing: f64) -> Scale {
        let here = self.percent(backing) / 100.0;
        let value = |(n, d): (u32, u32)| f64::from(n) / f64::from(d);
        let last = i64::try_from(Scale::STEPS.len() - 1).unwrap_or(0);
        let at = if by > 0 {
            let above = Scale::STEPS
                .iter()
                .position(|&s| value(s) > here * (1.0 + 1e-9))
                .map_or(last + 1, |i| i64::try_from(i).unwrap_or(last));
            above + by - 1
        } else {
            let below = Scale::STEPS
                .iter()
                .rposition(|&s| value(s) < here * (1.0 - 1e-9))
                .map_or(-1, |i| i64::try_from(i).unwrap_or(0));
            below + by + 1
        };
        let (n, d) = Scale::STEPS[usize::try_from(at.clamp(0, last)).unwrap_or(0)];
        let backing = points_to_pixels(backing);
        Scale::of_ratio(n * backing, d)
    }

    /// The sheet's size in device pixels for a `frame_w × frame_h` frame: whole numbers
    /// exactly, a downscaled box rounded up, any other ratio rounded to the nearest pixel.
    #[must_use]
    pub fn extent(self, frame_w: u32, frame_h: u32) -> (i64, i64) {
        let (fw, fh) = (i64::from(frame_w), i64::from(frame_h));
        match self {
            Scale::Up(n) => (fw * i64::from(n), fh * i64::from(n)),
            Scale::Down(n) => (
                ceil_div(fw, i64::from(n.max(1))),
                ceil_div(fh, i64::from(n.max(1))),
            ),
            Scale::Ratio(k) => (
                to_px((float(fw) * k).round()).max(1),
                to_px((float(fh) * k).round()).max(1),
            ),
        }
    }
}

/// A display's device pixels a point, a whole number on macOS (1 or 2).
fn points_to_pixels(backing: f64) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a display's scale, 1 to 3"
    )]
    let n = backing.round().clamp(1.0, 8.0) as u32;
    n
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a sheet's size in pixels, far below 2^53"
)]
fn float(v: i64) -> f64 {
    v as f64
}

/// The sheet: where the film's frame sits on the canvas, in device pixels, and at what scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// The frame's pixels.
    pub film: PxRect,
    /// Texels to pixels.
    pub scale: Scale,
}

/// The sheet of a `frame_w × frame_h` frame on a canvas region `canvas` (pixels), inset by
/// `space.xl` and the sheet's `size.hairline` edge, centered, at the largest scale that fits:
/// continuous, so the sheet follows the window as it is resized (findings S1). `None` when
/// there is no room.
#[must_use]
pub fn sheet(canvas: PxRect, scale: f64, frame_w: u32, frame_h: u32) -> Option<Sheet> {
    if frame_w == 0 || frame_h == 0 {
        return None;
    }
    let inset = ((pt(space::XL) + pt(size::HAIRLINE)) * scale).round();
    let avail_w = canvas.w - 2 * to_px(inset);
    let avail_h = canvas.h - 2 * to_px(inset);
    if avail_w < 1 || avail_h < 1 {
        return None;
    }
    let k = (float(avail_w) / f64::from(frame_w)).min(float(avail_h) / f64::from(frame_h));
    let fit = Scale::of(k);
    let (w, h) = fit.extent(frame_w, frame_h);
    Some(Sheet {
        film: PxRect {
            x: canvas.x + (canvas.w - w) / 2,
            y: canvas.y + (canvas.h - h) / 2,
            w,
            h,
        },
        scale: fit,
    })
}

/// The sheet at a chosen scale, centered on the canvas and moved by `pan` pixels: it may be
/// larger than the canvas, which clips it. Without a scale, the scale that fits ([`sheet`]).
#[must_use]
pub fn sheet_at(
    canvas: PxRect,
    scale: f64,
    frame_w: u32,
    frame_h: u32,
    zoom: Option<Scale>,
    pan: [i64; 2],
) -> Option<Sheet> {
    let Some(zoom) = zoom else {
        return sheet(canvas, scale, frame_w, frame_h);
    };
    if frame_w == 0 || frame_h == 0 || canvas.w < 1 || canvas.h < 1 {
        return None;
    }
    let (w, h) = zoom.extent(frame_w, frame_h);
    Some(Sheet {
        film: PxRect {
            x: canvas.x + (canvas.w - w) / 2 + pan[0],
            y: canvas.y + (canvas.h - h) / 2 + pan[1],
            w,
            h,
        },
        scale: zoom,
    })
}

/// The timeline's geometry (`tasarim-sistemi.md` §12.2): the transport bar, the ruler and the
/// lanes stacked in the strip; the lanes start under the sidebar's right edge, as the name
/// column will, and end `space.m` before the window's edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timeline {
    /// The whole strip.
    pub strip: Rect,
    /// The transport bar, `size.timeline-bar` tall.
    pub transport: Rect,
    /// The ruler, `size.ruler` tall.
    pub ruler: Rect,
    /// The lanes, the rest.
    pub lanes: Rect,
    /// Where frame `first` sits.
    pub lane_x0: f64,
    /// Where frame `end` sits.
    pub lane_x1: f64,
    /// The film's first frame.
    pub first: i64,
    /// One past the film's last frame.
    pub end: i64,
}

impl Timeline {
    /// The geometry in `strip` for a film over `[first, end)`.
    #[must_use]
    pub fn of(strip: Rect, first: i64, end: i64) -> Timeline {
        let bar = pt(size::TIMELINE_BAR);
        let ruler = pt(size::RULER);
        let lane_x0 = pt(size::SIDEBAR);
        let lane_x1 = (strip.right() - pt(space::M)).max(lane_x0 + 1.0);
        Timeline {
            strip,
            transport: Rect {
                x: strip.x,
                y: strip.y,
                w: strip.w,
                h: bar,
            },
            ruler: Rect {
                x: strip.x,
                y: strip.y + bar,
                w: strip.w,
                h: ruler,
            },
            lanes: Rect {
                x: strip.x,
                y: strip.y + bar + ruler,
                w: strip.w,
                h: (strip.h - bar - ruler).max(0.0),
            },
            lane_x0,
            lane_x1,
            first,
            end: end.max(first + 1),
        }
    }

    /// The x of a (possibly fractional) frame.
    #[must_use]
    pub fn frame_to_x(&self, frame: f64) -> f64 {
        let span = crate::time::float(self.end - self.first);
        self.lane_x0
            + (frame - crate::time::float(self.first)) / span * (self.lane_x1 - self.lane_x0)
    }

    /// The frame under `x`, clamped into `[first, end]`.
    #[must_use]
    pub fn x_to_frame(&self, x: f64) -> f64 {
        let span = crate::time::float(self.end - self.first);
        let t = ((x - self.lane_x0) / (self.lane_x1 - self.lane_x0)).clamp(0.0, 1.0);
        crate::time::float(self.first) + t * span
    }
}

/// What is under a point of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// An HTML panel: the event belongs to the web view.
    Panel,
    /// The canvas.
    Canvas,
    /// The timeline's transport bar.
    Transport,
    /// The ruler: a press scrubs.
    Ruler,
    /// The lanes: a press scrubs.
    Lanes,
}

/// What `(x, y)` points at, in points from the window's top-left corner.
#[must_use]
pub fn hit(regions: &Regions, timeline: &Timeline, x: f64, y: f64) -> Hit {
    if regions.canvas.contains(x, y) {
        Hit::Canvas
    } else if timeline.ruler.contains(x, y) {
        Hit::Ruler
    } else if timeline.lanes.contains(x, y) {
        Hit::Lanes
    } else if timeline.transport.contains(x, y) {
        Hit::Transport
    } else {
        Hit::Panel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_regions_are_the_tokens_and_tile_the_window() {
        let r = Regions::of(Size {
            width: 1200.0,
            height: 760.0,
        });
        assert_eq!(r.titlebar.h, 44.0);
        assert_eq!(r.statusbar.h, 30.0);
        assert_eq!(r.sidebar.w, 232.0);
        assert_eq!(r.inspector.w, 268.0);
        assert_eq!(r.timeline.h, 224.0);
        assert_eq!(r.timeline.y + r.timeline.h, r.statusbar.y);
        assert_eq!(
            r.canvas,
            Rect {
                x: 232.0,
                y: 44.0,
                w: 700.0,
                h: 760.0 - 44.0 - 30.0 - 224.0
            }
        );
        assert_eq!(r.inspector.x, 932.0);
        assert_eq!(r.sidebar.bottom(), r.timeline.y);
        // A window too short for the timeline keeps the title bar and clips the rest.
        let tiny = Regions::of(Size {
            width: 300.0,
            height: 100.0,
        });
        assert_eq!(tiny.canvas.h, 0.0);
        assert!(tiny.timeline.h < 224.0);
    }

    #[test]
    fn a_hidden_panel_gives_its_column_to_the_canvas() {
        let window = Size {
            width: 720.0,
            height: 480.0,
        };
        let both = Regions::of(window);
        assert_eq!(both.canvas.w, 720.0 - 232.0 - 268.0);
        let no_sidebar = Regions::with(
            window,
            Panels {
                sidebar: false,
                inspector: true,
            },
        );
        assert_eq!((no_sidebar.sidebar.w, no_sidebar.canvas.x), (0.0, 0.0));
        assert_eq!(no_sidebar.canvas.w, 720.0 - 268.0);
        let neither = Regions::with(
            window,
            Panels {
                sidebar: false,
                inspector: false,
            },
        );
        assert_eq!(neither.canvas.w, 720.0);
        assert_eq!(neither.inspector.x, 720.0);
        // The timeline keeps the whole width and its name column either way.
        assert_eq!(neither.timeline, both.timeline);
        assert_eq!(neither.canvas.h, both.canvas.h);
    }

    #[test]
    fn rects_round_to_whole_pixels_without_gaps() {
        let a = Rect {
            x: 0.0,
            y: 44.0,
            w: 232.5,
            h: 10.0,
        }
        .px(2.0);
        let b = Rect {
            x: 232.5,
            y: 44.0,
            w: 100.0,
            h: 10.0,
        }
        .px(2.0);
        assert_eq!(a.x + a.w, b.x);
        assert_eq!(
            a,
            PxRect {
                x: 0,
                y: 88,
                w: 465,
                h: 20
            }
        );
    }

    #[test]
    fn the_sheet_fits_at_a_continuous_scale_and_keeps_whole_numbers() {
        let canvas = PxRect {
            x: 464,
            y: 88,
            w: 1400,
            h: 924,
        };
        // Inset 2 · (24 + 1) · 2 = 100 px: 1300 × 824 px of room. 1280 × 720 fills the width.
        let s = sheet(canvas, 2.0, 1280, 720).unwrap();
        assert_eq!(s.scale, Scale::Ratio(1300.0 / 1280.0));
        assert_eq!(
            s.film,
            PxRect {
                x: 464 + 50,
                y: 88 + 96,
                w: 1300,
                h: 731
            }
        );
        // A small frame and 4K scale to the same box, no step between.
        for (w, h) in [(320, 180), (3840, 2160)] {
            let s = sheet(canvas, 2.0, w, h).unwrap();
            assert!(matches!(s.scale, Scale::Ratio(_)));
            assert_eq!((s.film.w, s.film.h), (1300, 731));
        }
        // A fit that is a whole number either way keeps today's paths.
        let s = sheet(canvas, 2.0, 650, 412).unwrap();
        assert_eq!(s.scale, Scale::Up(2));
        assert_eq!((s.film.w, s.film.h), (1300, 824));
        let s = sheet(canvas, 2.0, 2600, 1648).unwrap();
        assert_eq!(s.scale, Scale::Down(2));
        assert_eq!((s.film.w, s.film.h), (1300, 824));
        // One pixel narrower, one step smaller, and the sheet is one pixel smaller: no jump.
        let narrower = PxRect { w: 1398, ..canvas };
        let s = sheet(narrower, 2.0, 1280, 720).unwrap();
        assert_eq!((s.film.w, s.film.h), (1298, 730));
        assert_eq!(
            sheet(
                PxRect {
                    x: 0,
                    y: 0,
                    w: 60,
                    h: 60
                },
                2.0,
                16,
                16
            ),
            None
        );
        assert_eq!(sheet(canvas, 2.0, 0, 16), None);
    }

    #[test]
    fn a_hundred_is_a_film_pixel_a_point_and_steps_land_on_whole_numbers() {
        assert_eq!(Scale::hundred(2.0), Scale::Up(2));
        assert_eq!(Scale::hundred(1.0), Scale::Up(1));
        assert_eq!(Scale::Up(2).percent(2.0), 100.0);
        assert_eq!(Scale::Up(1).percent(2.0), 50.0);
        assert!((Scale::Down(3).percent(1.0) - 100.0 / 3.0).abs() < 1e-12);
        assert_eq!(Scale::of(2.0), Scale::Up(2));
        assert_eq!(Scale::of(0.5), Scale::Down(2));
        assert_eq!(Scale::of(1.0 / 3.0), Scale::Down(3));
        assert_eq!(Scale::of(0.7), Scale::Ratio(0.7));
        assert_eq!(Scale::of_ratio(4, 2), Scale::Up(2));
        assert_eq!(Scale::of_ratio(2, 6), Scale::Down(3));
        assert_eq!(Scale::Ratio(1.5).extent(3, 2), (5, 3));
        // Retina: 100 % → 150 % is 3:1; 100 % → 66⅔ % is 4:3, filtered.
        assert_eq!(Scale::Up(2).step(1, 2.0), Scale::Up(3));
        assert_eq!(Scale::Up(2).step(-1, 2.0), Scale::Ratio(4.0 / 3.0));
        assert_eq!(Scale::Up(1).step(-1, 2.0), Scale::Ratio(2.0 / 3.0));
        assert_eq!(Scale::Up(16).step(1, 2.0), Scale::Up(16));
        assert_eq!(Scale::Down(8).step(-3, 1.0), Scale::Down(8));
        // From the scale that fits, 89 %, a step lands on the next step that way.
        assert_eq!(Scale::Ratio(1.78).step(1, 2.0), Scale::Up(2));
        assert_eq!(Scale::Ratio(1.78).step(-1, 2.0), Scale::Ratio(4.0 / 3.0));
        let canvas = PxRect {
            x: 464,
            y: 88,
            w: 1400,
            h: 924,
        };
        let s = sheet_at(canvas, 2.0, 1280, 720, Some(Scale::Up(2)), [10, -4]).unwrap();
        assert_eq!(
            s.film,
            PxRect {
                x: 464 + (1400 - 2560) / 2 + 10,
                y: 88 + (924 - 1440) / 2 - 4,
                w: 2560,
                h: 1440
            }
        );
        assert_eq!(
            sheet_at(canvas, 2.0, 1280, 720, None, [0, 0]),
            sheet(canvas, 2.0, 1280, 720)
        );
    }

    #[test]
    fn the_timeline_maps_frames_to_the_lanes() {
        let strip = Rect {
            x: 0.0,
            y: 462.0,
            w: 1200.0,
            h: 224.0,
        };
        let t = Timeline::of(strip, 0, 60);
        assert_eq!(t.transport.h, 36.0);
        assert_eq!(t.ruler.y, 498.0);
        assert_eq!(t.lanes.y, 522.0);
        assert_eq!(t.lanes.h, 164.0);
        assert_eq!(t.lane_x0, 232.0);
        assert_eq!(t.lane_x1, 1188.0);
        assert_eq!(t.frame_to_x(0.0), 232.0);
        assert_eq!(t.frame_to_x(60.0), 1188.0);
        assert_eq!(t.x_to_frame(232.0), 0.0);
        assert_eq!(t.x_to_frame(1188.0), 60.0);
        assert_eq!(t.x_to_frame(9999.0), 60.0);
        assert_eq!(t.x_to_frame(-5.0), 0.0);
        assert!((t.x_to_frame(t.frame_to_x(33.5)) - 33.5).abs() < 1e-9);
        let r = Regions::of(Size {
            width: 1200.0,
            height: 716.0,
        });
        assert_eq!(hit(&r, &t, 500.0, 200.0), Hit::Canvas);
        assert_eq!(hit(&r, &t, 100.0, 200.0), Hit::Panel);
        assert_eq!(hit(&r, &t, 500.0, 10.0), Hit::Panel);
        assert_eq!(hit(&r, &t, 500.0, 470.0), Hit::Transport);
        assert_eq!(hit(&r, &t, 500.0, 500.0), Hit::Ruler);
        assert_eq!(hit(&r, &t, 500.0, 600.0), Hit::Lanes);
        assert_eq!(hit(&r, &t, 500.0, 700.0), Hit::Panel);
    }
}
