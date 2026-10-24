//! Where things sit in the window, in points and device pixels: the panels' columns
//! (`tasarim-sistemi.md` §9), the canvas sheet at a whole-number scale, and the timeline's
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
    /// The regions of a window `window` points large.
    #[must_use]
    pub fn of(window: Size) -> Regions {
        let (titlebar, statusbar) = (pt(size::TITLEBAR), pt(size::STATUSBAR));
        let (sidebar, inspector) = (pt(size::SIDEBAR), pt(size::INSPECTOR));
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

/// How the frame maps onto the sheet: a whole number of pixels a texel, or a whole number of
/// texels a pixel (ADR 0068). Never a fraction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    /// Each texel is `n × n` pixels; 1 is one to one.
    Up(u32),
    /// Each pixel is the average of `n × n` texels.
    Down(u32),
}

impl Scale {
    /// Device pixels a film pixel, as a percentage: `Up(1)` is 100, `Down(3)` is 33⅓.
    #[must_use]
    pub fn percent(self) -> f64 {
        match self {
            Scale::Up(n) => 100.0 * f64::from(n),
            Scale::Down(n) => 100.0 / f64::from(n.max(1)),
        }
    }

    /// The scales the canvas steps through, smallest first: whole numbers only (ADR 0068).
    pub const STEPS: [Scale; 11] = [
        Scale::Down(8),
        Scale::Down(6),
        Scale::Down(4),
        Scale::Down(3),
        Scale::Down(2),
        Scale::Up(1),
        Scale::Up(2),
        Scale::Up(3),
        Scale::Up(4),
        Scale::Up(6),
        Scale::Up(8),
    ];

    /// The next step larger (`by` > 0) or smaller (`by` < 0), clamped to the steps.
    #[must_use]
    pub fn step(self, by: i64) -> Scale {
        let here = Scale::STEPS
            .iter()
            .position(|s| s.percent() >= self.percent())
            .unwrap_or(Scale::STEPS.len() - 1);
        let at = i64::try_from(here).unwrap_or(0) + by;
        let last = i64::try_from(Scale::STEPS.len() - 1).unwrap_or(0);
        Scale::STEPS[usize::try_from(at.clamp(0, last)).unwrap_or(0)]
    }
}

/// The sheet: where the film's frame sits on the canvas, in device pixels, and at what scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// The frame's pixels.
    pub film: PxRect,
    /// Texels to pixels.
    pub scale: Scale,
}

/// The sheet of a `frame_w × frame_h` frame on a canvas region `canvas` (pixels), inset by
/// `space.xl` and the sheet's `size.hairline` edge, centered, at the largest whole-number
/// scale that fits. `None` when not even one texel a pixel fits.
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
    let (fw, fh) = (i64::from(frame_w), i64::from(frame_h));
    let up = (avail_w / fw).min(avail_h / fh);
    let (w, h, scale) = if up >= 1 {
        let up = u32::try_from(up).ok()?;
        (fw * i64::from(up), fh * i64::from(up), Scale::Up(up))
    } else {
        let down = ceil_div(fw, avail_w).max(ceil_div(fh, avail_h));
        let n = u32::try_from(down).ok()?;
        (ceil_div(fw, down), ceil_div(fh, down), Scale::Down(n))
    };
    Some(Sheet {
        film: PxRect {
            x: canvas.x + (canvas.w - w) / 2,
            y: canvas.y + (canvas.h - h) / 2,
            w,
            h,
        },
        scale,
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
    let (fw, fh) = (i64::from(frame_w), i64::from(frame_h));
    let (w, h) = match zoom {
        Scale::Up(n) => (fw * i64::from(n), fh * i64::from(n)),
        Scale::Down(n) => (ceil_div(fw, i64::from(n)), ceil_div(fh, i64::from(n))),
    };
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
    fn the_sheet_fits_at_a_whole_number_scale_or_not_at_all() {
        let canvas = PxRect {
            x: 464,
            y: 88,
            w: 1400,
            h: 924,
        };
        // 1280 × 720 fits once at 2×: inset 2 · (24 + 1) · 2 = 100 px.
        let s = sheet(canvas, 2.0, 1280, 720).unwrap();
        assert_eq!(s.scale, Scale::Up(1));
        assert_eq!(
            s.film,
            PxRect {
                x: 464 + 60,
                y: 88 + 102,
                w: 1280,
                h: 720
            }
        );
        // A small frame scales up by whole numbers only.
        let s = sheet(canvas, 2.0, 320, 180).unwrap();
        assert_eq!(s.scale, Scale::Up(4));
        assert_eq!((s.film.w, s.film.h), (1280, 720));
        // 4K does not fit: every pixel averages 3 × 3 texels (1280 × 720).
        let s = sheet(canvas, 2.0, 3840, 2160).unwrap();
        assert_eq!(s.scale, Scale::Down(3));
        assert_eq!((s.film.w, s.film.h), (1280, 720));
        // An odd size rounds its downscaled box up; the shader averages only the texels there.
        let s = sheet(canvas, 2.0, 2561, 1441).unwrap();
        assert_eq!(s.scale, Scale::Down(2));
        assert_eq!((s.film.w, s.film.h), (1281, 721));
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
    fn zoom_steps_are_whole_numbers_and_a_chosen_scale_may_overflow() {
        assert_eq!(Scale::Up(1).percent(), 100.0);
        assert!((Scale::Down(3).percent() - 100.0 / 3.0).abs() < 1e-12);
        assert_eq!(Scale::Up(1).step(1), Scale::Up(2));
        assert_eq!(Scale::Up(1).step(-1), Scale::Down(2));
        assert_eq!(Scale::Up(8).step(1), Scale::Up(8));
        assert_eq!(Scale::Down(8).step(-3), Scale::Down(8));
        // A scale between steps steps from the next one up.
        assert_eq!(Scale::Down(5).step(1), Scale::Down(3));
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
