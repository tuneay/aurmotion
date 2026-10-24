//! What the surface shows (`tasarim-sistemi.md` §12): on the canvas the ground and the sheet
//! with the film's frame; along the bottom the timeline in its smallest form, the transport's
//! timecode, the ruler and its labels, the beat grid, the playhead and its time label. Builds
//! the presenter's quads and the text runs the platform sets in the system font (ADR 0024). The
//! panels' columns are left clear: the web view shows through them.

use atelier_doc::Fps;
use atelier_tokens::{Oklch, Palette, TypeStyle, canvas, radius, size, space, typography};

use crate::layout::{PxRect, Rect, Regions, Scale, Sheet, Timeline, sheet};
use crate::present::Quad;
use crate::time::float;

/// The film on the canvas.
#[derive(Clone, Copy)]
pub struct Film<'a> {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// The frame on the sheet, or none while the first is rendered.
    pub texture: Option<&'a wgpu::Texture>,
}

/// The state the surface draws.
pub struct View<'a> {
    /// The window's size in points.
    pub window: crate::layout::Size,
    /// The display's scale.
    pub scale: f64,
    /// The theme.
    pub palette: &'a Palette,
    /// The open film, if any.
    pub film: Option<Film<'a>>,
    /// The playhead, between frames while it follows the pointer.
    pub playhead: f64,
    /// The film's first frame.
    pub first: i64,
    /// One past the film's last frame.
    pub end: i64,
    /// The film's rate.
    pub fps: Fps,
    /// The beat grid's frames.
    pub beats: &'a [i64],
    /// The transport's timecode of the playhead's frame.
    pub timecode: &'a str,
    /// The film's whole length as a timecode.
    pub duration: &'a str,
    /// The playhead label, `"0:03,8"`.
    pub clock: &'a str,
}

/// How a text run is anchored horizontally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// `x` is the run's left edge.
    Left,
    /// `x` is the run's center.
    Center,
}

/// A chip behind a text run: the playhead label and, in A7, the size tag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chip {
    /// The chip's fill.
    pub fill: Oklch,
    /// Corner radius in pixels.
    pub radius: f32,
    /// Horizontal padding in pixels.
    pub pad_x: f64,
    /// Vertical padding in pixels.
    pub pad_y: f64,
    /// The chip stays within these x bounds, in pixels.
    pub within: (f64, f64),
}

/// One piece of a text run, in its own color.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    /// The text.
    pub text: String,
    /// Its color.
    pub color: Oklch,
}

/// A line of text the platform sets with CoreText and hands back as an overlay (ADR 0024):
/// positions in device pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// The pieces, left to right.
    pub segments: Vec<Segment>,
    /// The type style, in points; the platform scales it.
    pub style: TypeStyle,
    /// The anchor's x.
    pub x: f64,
    /// The vertical center of the line box.
    pub y: f64,
    /// How `x` anchors the run.
    pub anchor: Anchor,
    /// A chip behind it.
    pub chip: Option<Chip>,
    /// The run stays within these x bounds, in pixels, when it has no chip to clamp it.
    pub within: Option<(f64, f64)>,
}

/// What to draw, in paint order: solids, the film, lines, then the text.
pub struct Drawing<'a> {
    /// The surface outside the quads: transparent, so the panels show through.
    pub clear: wgpu::Color,
    /// The ground, the sheet's edge and the timeline's plane.
    pub solids: Vec<Quad>,
    /// The film's frame and its texture.
    pub film: Option<(&'a wgpu::Texture, Quad)>,
    /// Ticks, grid, hairlines and the playhead, over the film.
    pub lines: Vec<Quad>,
    /// Text runs, over everything.
    pub texts: Vec<Text>,
    /// Where the sheet is, for hit testing and the report.
    pub sheet: Option<Sheet>,
    /// The timeline's geometry, for hit testing.
    pub timeline: Timeline,
}

/// A token color as the presenter takes it: premultiplied, sRGB-encoded.
#[must_use]
pub fn rgba(color: Oklch) -> [f32; 4] {
    let [red, green, blue] = color.to_srgb();
    let alpha = f64::from(color.alpha);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "color components in [0, 1] lose nothing a display shows"
    )]
    let premultiplied = |v: f64| (v * alpha) as f32;
    [
        premultiplied(red),
        premultiplied(green),
        premultiplied(blue),
        color.alpha,
    ]
}

fn opaque(srgb: [f64; 3]) -> [f32; 4] {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "color components in [0, 1] lose nothing a display shows"
    )]
    let f = |v: f64| v as f32;
    [f(srgb[0]), f(srgb[1]), f(srgb[2]), 1.0]
}

fn pt(token: f32) -> f64 {
    f64::from(token)
}

/// A coordinate in device pixels, rounded to the nearest whole pixel.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded coordinate in device pixels, far below i64's range"
)]
pub fn px(v: f64) -> i64 {
    v.round() as i64
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a radius in device pixels, far below f32's range"
)]
fn radius_px(token: f32, scale: f64) -> f32 {
    (pt(token) * scale) as f32
}

/// A vertical hairline at `x` (points) from `y0` to `y1` (points), `size.hairline` wide.
fn vertical(x: f64, y0: f64, y1: f64, scale: f64, color: [f32; 4]) -> Quad {
    let w = (pt(size::HAIRLINE) * scale).round().max(1.0);
    Quad::solid(
        PxRect {
            x: px(x * scale - w / 2.0),
            y: px(y0 * scale),
            w: px(w),
            h: px(y1 * scale) - px(y0 * scale),
        },
        color,
        0.0,
    )
}

/// A horizontal hairline at `y` (points) from `x0` to `x1` (points).
fn horizontal(y: f64, x0: f64, x1: f64, scale: f64, color: [f32; 4]) -> Quad {
    let h = (pt(size::HAIRLINE) * scale).round().max(1.0);
    Quad::solid(
        PxRect {
            x: px(x0 * scale),
            y: px(y * scale),
            w: px(x1 * scale) - px(x0 * scale),
            h: px(h),
        },
        color,
        0.0,
    )
}

/// Builds the drawing of `view`.
#[must_use]
pub fn draw<'a>(view: &View<'a>) -> Drawing<'a> {
    let (scale, p) = (view.scale, view.palette);
    let regions = Regions::of(view.window);
    let mut solids = Vec::new();
    let mut lines = Vec::new();
    let mut texts = Vec::new();

    // The canvas: the ground over the whole region, the sheet with its hairline edge inside.
    let canvas_px = regions.canvas.px(scale);
    let mut film = None;
    let mut placed = None;
    if canvas_px.w > 0 && canvas_px.h > 0 {
        solids.push(Quad::solid(canvas_px, opaque(canvas::BLACK.to_srgb()), 0.0));
        if let Some(f) = view.film
            && let Some(s) = sheet(canvas_px, scale, f.width, f.height)
        {
            let edge = px(pt(size::HAIRLINE) * scale).max(1);
            let corner = radius_px(radius::L, scale);
            solids.push(Quad::solid(
                PxRect {
                    x: s.film.x - edge,
                    y: s.film.y - edge,
                    w: s.film.w + 2 * edge,
                    h: s.film.h + 2 * edge,
                },
                rgba(p.line),
                corner + radius_px(size::HAIRLINE, scale),
            ));
            match f.texture {
                Some(texture) => {
                    film = Some((
                        texture,
                        Quad::frame(s.film, s.scale, f.width, f.height, corner),
                    ));
                }
                None => solids.push(Quad::solid(s.film, rgba(p.fill), corner)),
            }
            placed = Some(s);
        }
    }

    // The timeline: the same plane as the panels, a hairline above it.
    let strip = regions.timeline;
    let timeline = Timeline::of(strip, view.first, view.end);
    if strip.h > 0.0 {
        solids.push(Quad::solid(strip.px(scale), rgba(p.frame), 0.0));
        lines.push(horizontal(
            strip.y,
            strip.x,
            strip.right(),
            scale,
            rgba(p.line),
        ));
    }
    if view.film.is_some() && timeline.lanes.h > 0.0 {
        draw_timeline(view, &timeline, scale, &mut lines, &mut texts);
    }

    Drawing {
        clear: wgpu::Color::TRANSPARENT,
        solids,
        film,
        lines,
        texts,
        sheet: placed,
        timeline,
    }
}

fn draw_timeline(
    view: &View<'_>,
    t: &Timeline,
    scale: f64,
    lines: &mut Vec<Quad>,
    texts: &mut Vec<Text>,
) {
    let p = view.palette;
    let lanes_bottom = t.lanes.bottom();

    // The transport's timecode, the whole length after it in `text-tertiary`.
    texts.push(Text {
        segments: vec![
            Segment {
                text: view.timecode.to_owned(),
                color: p.text,
            },
            Segment {
                text: format!(" / {}", view.duration),
                color: p.text_tertiary,
            },
        ],
        style: typography::TIMECODE,
        x: (t.transport.x + pt(space::M)) * scale,
        y: (t.transport.y + t.transport.h / 2.0) * scale,
        anchor: Anchor::Left,
        chip: None,
        within: None,
    });

    // The ruler: a tick each second, its label above, a hairline along its bottom.
    let fps = float(view.fps.num) / float(view.fps.den);
    let mut second = (float(view.first) / fps).ceil();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "whole seconds of a film, far below i64's range"
    )]
    while second * fps <= float(view.end) {
        let x = t.frame_to_x(second * fps);
        lines.push(vertical(
            x,
            t.ruler.bottom() - pt(space::XS),
            t.ruler.bottom(),
            scale,
            rgba(p.line),
        ));
        let line_h = pt(typography::CAPTION.line_height);
        texts.push(Text {
            segments: vec![Segment {
                text: crate::time::ruler_label(second as i64),
                color: p.text_tertiary,
            }],
            style: typography::CAPTION,
            x: x * scale,
            y: (t.ruler.bottom() - pt(space::XS) - pt(space::XXS) - line_h / 2.0) * scale,
            anchor: Anchor::Center,
            chip: None,
            within: Some((t.lane_x0 * scale, t.strip.right() * scale)),
        });
        second += 1.0;
    }
    lines.push(horizontal(
        t.ruler.bottom() - pt(size::HAIRLINE),
        t.lane_x0,
        t.lane_x1,
        scale,
        rgba(p.line),
    ));

    // The beat grid, the lanes' full height.
    for &beat in view.beats {
        lines.push(vertical(
            t.frame_to_x(float(beat)),
            t.lanes.y,
            lanes_bottom,
            scale,
            rgba(p.beat),
        ));
    }

    // The playhead from the ruler's bottom to the lanes' end, its time label above.
    let x = t.frame_to_x(view.playhead);
    lines.push(vertical(
        x,
        t.ruler.bottom(),
        lanes_bottom,
        scale,
        rgba(p.text),
    ));
    let label_h = pt(typography::PLAYHEAD.line_height) + 2.0 * pt(space::XXS);
    texts.push(Text {
        segments: vec![Segment {
            text: view.clock.to_owned(),
            color: p.frame,
        }],
        style: typography::PLAYHEAD,
        x: x * scale,
        y: (t.ruler.bottom() - pt(space::XXS) - label_h / 2.0) * scale,
        anchor: Anchor::Center,
        chip: Some(Chip {
            fill: p.text,
            radius: radius_px(radius::XS, scale),
            pad_x: pt(space::XS) * scale,
            pad_y: pt(space::XXS) * scale,
            within: (t.lane_x0 * scale, (t.strip.right() - pt(space::XS)) * scale),
        }),
        within: None,
    });
}

/// The sheet's corner radius: `radius.l`, as the film quad rounds it.
#[must_use]
pub fn sheet_radius(scale: f64) -> f32 {
    radius_px(radius::L, scale)
}

/// Where a texel of the film sits on screen, for the report: the scale the sheet is shown at.
#[must_use]
pub fn scale_name(scale: Scale) -> String {
    match scale {
        Scale::Up(1) => "1:1".into(),
        Scale::Up(n) => format!("{n}:1"),
        Scale::Down(n) => format!("1:{n}"),
    }
}

/// The regions a point falls in, for the view's hit testing.
#[must_use]
pub fn regions(window: crate::layout::Size) -> Regions {
    Regions::of(window)
}

/// The window region a rectangle in points covers, in pixels.
#[must_use]
pub fn region_px(rect: Rect, scale: f64) -> PxRect {
    rect.px(scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Size;

    fn view<'a>(film: Option<Film<'a>>, beats: &'a [i64]) -> View<'a> {
        View {
            window: Size {
                width: 1200.0,
                height: 760.0,
            },
            scale: 2.0,
            palette: &atelier_tokens::DARK,
            film,
            playhead: 36.5,
            first: 0,
            end: 60,
            fps: Fps { num: 30, den: 1 },
            beats,
            timecode: "00:01:06",
            duration: "00:02:00",
            clock: "0:01,2",
        }
    }

    #[test]
    fn colors_are_premultiplied_srgb() {
        let c = rgba(Oklch::new(1.0, 0.0, 0.0, 0.5));
        assert!(
            (c[0] - 0.5).abs() < 1e-3 && (c[3] - 0.5).abs() < 1e-6,
            "{c:?}"
        );
        let black = opaque(canvas::BLACK.to_srgb());
        assert_eq!(black, [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn without_a_film_only_the_ground_and_the_timelines_plane_are_drawn() {
        let d = draw(&view(None, &[]));
        assert_eq!(d.solids.len(), 2);
        assert_eq!(d.solids[0].rect, [464.0, 88.0, 1400.0, 924.0]);
        assert_eq!(d.solids[1].rect, [0.0, 1012.0, 2400.0, 448.0]);
        assert!(d.film.is_none());
        assert_eq!(d.lines.len(), 1, "the strip's top hairline");
        assert_eq!(d.texts, Vec::new());
        assert!(d.sheet.is_none());
    }

    #[test]
    fn with_a_film_the_sheet_the_ruler_the_grid_and_the_playhead_are_drawn() {
        let beats = [0, 12, 24, 36, 48];
        let film = Film {
            width: 1280,
            height: 720,
            texture: None,
        };
        let d = draw(&view(Some(film), &beats));
        let s = d.sheet.unwrap();
        assert_eq!(s.scale, Scale::Up(1));
        // The edge is a hairline (2 px at 2×) around the film; the film fills it with `fill`
        // until a frame is cached.
        let edge = d.solids[1];
        assert_eq!(edge.rect, [524.0 - 2.0, 190.0 - 2.0, 1284.0, 724.0]);
        assert_eq!(d.solids[2].rect, [524.0, 190.0, 1280.0, 720.0]);
        assert!((edge.radius - 22.0).abs() < 1e-6);
        assert!(d.film.is_none());
        // Ticks at 0, 1 and 2 s; a hairline under the ruler; five beats; the playhead; the
        // strip's top hairline.
        assert_eq!(d.lines.len(), 1 + 3 + 1 + 5 + 1);
        let playhead = d.lines.last().unwrap();
        let t = &d.timeline;
        let x = t.frame_to_x(36.5) * 2.0;
        assert!(
            (f64::from(playhead.rect[0]) + 1.0 - x).abs() <= 1.0,
            "{:?} vs {x}",
            playhead.rect
        );
        assert_eq!(
            f64::from(playhead.rect[1]),
            (t.ruler.bottom() * 2.0).round()
        );
        // The timecode, three labels and the clock chip.
        assert_eq!(d.texts.len(), 5);
        assert_eq!(d.texts[0].segments[0].text, "00:01:06");
        assert_eq!(d.texts[0].segments[1].text, " / 00:02:00");
        assert_eq!(d.texts[1].segments[0].text, "0:00");
        assert_eq!(d.texts[3].segments[0].text, "0:02");
        let clock = d.texts.last().unwrap();
        assert_eq!(clock.segments[0].text, "0:01,2");
        assert!(clock.chip.is_some());
        assert_eq!(clock.anchor, Anchor::Center);
    }

    #[test]
    fn a_4k_film_is_shown_at_a_third_and_names_its_scale() {
        let film = Film {
            width: 3840,
            height: 2160,
            texture: None,
        };
        let d = draw(&view(Some(film), &[]));
        assert_eq!(d.sheet.unwrap().scale, Scale::Down(3));
        assert_eq!(scale_name(Scale::Down(3)), "1:3");
        assert_eq!(scale_name(Scale::Up(1)), "1:1");
        assert_eq!(scale_name(Scale::Up(2)), "2:1");
    }
}
