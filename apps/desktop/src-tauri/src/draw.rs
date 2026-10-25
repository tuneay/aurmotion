//! What the surface shows (`tasarim-sistemi.md` §12, ADR 0043, ADR 0072): on the canvas the
//! ground, the sheet with the film's frame, the selection with its handles and size tag, and the
//! tool pill; along the bottom the timeline: the transport's timecode, the ruler and its labels,
//! markers and the change band, the beat grid, the name column, clips, keys, the selected clip's
//! entry curve, waveforms, the playhead and its time label, the thinking line. Builds one paint
//! ordered list of quads, the film, text runs (set by the platform in the system font, ADR 0024)
//! and icons (`icons.json`, rasterized by the platform), each with the clip it is drawn in; and
//! the targets the pointer and the accessibility elements use, from the same geometry. The
//! panels' columns are left clear: the web view shows through them. Every length, color and
//! type style is a token of `atelier-tokens`.

use std::ops::Range;

use atelier_doc::Fps;
use atelier_tokens::{
    Oklch, Palette, Shadow, TypeStyle, canvas, opacity, radius, shadow, size, space, typography,
};

use crate::direct::Corner;
use crate::layout::{Panels, PxRect, Rect, Regions, Scale, Sheet, Timeline, sheet_at};
use crate::present::{Quad, oklab};
use crate::time::float;
use crate::tracks::{KeyId, Role, Track};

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

/// The canvas ground (`teknoloji-yigini.md` §4.1): what is around the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// A checkerboard.
    Checker,
    /// Black.
    Black,
    /// White.
    White,
    /// 18 % reflectance gray.
    Gray,
}

impl Ground {
    /// Every ground, in the menu's order.
    pub const ALL: [Ground; 4] = [Ground::Checker, Ground::Black, Ground::White, Ground::Gray];

    /// The bridge's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Ground::Checker => "checker",
            Ground::Black => "black",
            Ground::White => "white",
            Ground::Gray => "gray",
        }
    }

    /// The ground of a bridge name.
    #[must_use]
    pub fn of(name: &str) -> Option<Ground> {
        Ground::ALL.into_iter().find(|g| g.name() == name)
    }

    /// The words, as the panels' palette says them.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Ground::Checker => "Dama",
            Ground::Black => "Siyah",
            Ground::White => "Beyaz",
            Ground::Gray => "%18 gri",
        }
    }

    fn color(self) -> [f32; 4] {
        let srgb = match self {
            Ground::Checker => canvas::CHECKER_LIGHT,
            Ground::Black => canvas::BLACK,
            Ground::White => canvas::WHITE,
            Ground::Gray => canvas::GRAY_18,
        };
        opaque(srgb.to_srgb())
    }
}

/// A canvas tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Select a layer by clicking it.
    Select,
    /// Move the sheet when it is larger than the canvas.
    Hand,
    /// Add a text layer where the sheet is pressed (ADR 0093).
    Text,
}

impl Tool {
    /// The pill's tools, in order.
    pub const ALL: [Tool; 3] = [Tool::Select, Tool::Hand, Tool::Text];

    /// The bridge's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Tool::Select => "select",
            Tool::Hand => "hand",
            Tool::Text => "text",
        }
    }

    /// The tool of a bridge name.
    #[must_use]
    pub fn of(name: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| t.name() == name)
    }

    /// Its name in words: its tip and its accessibility label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Tool::Select => "Seç",
            Tool::Hand => "El",
            Tool::Text => "Metin",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Tool::Select => "pointer",
            Tool::Hand => "hand",
            Tool::Text => "text",
        }
    }
}

/// What an icon is painted with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// One token color.
    Solid(Oklch),
    /// The Kutup gradient, corner to corner: the director at work.
    Kutup,
}

/// An icon to draw: its name in `icons.json`, its square in device pixels, its paint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconRun {
    /// The icon.
    pub name: &'static str,
    /// Its square, `size.icon` or the marker's glyph size at the display's scale.
    pub rect: PxRect,
    /// Its paint.
    pub paint: Paint,
}

/// How a text run is anchored horizontally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// `x` is the run's left edge.
    Left,
    /// `x` is the run's center.
    Center,
}

/// A chip behind a text run: the playhead label and the size tag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chip {
    /// The chip's fill.
    pub fill: Oklch,
    /// A hairline around it, in this color.
    pub edge: Option<Oklch>,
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

/// One thing to draw.
pub enum Item<'a> {
    /// Quads in one color pass.
    Quads(Vec<Quad>),
    /// The film's frame and its texture.
    Film(&'a wgpu::Texture, Quad),
    /// A text run.
    Text(Text),
    /// An icon.
    Icon(IconRun),
}

/// What is under a point: the surface's own controls and regions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A tool of the pill.
    Tool(Tool),
    /// The pill's zoom.
    Zoom,
    /// The pill's ground chip.
    Ground,
    /// A marker on the ruler, by its index.
    Marker(usize),
    /// A track's name, by its index.
    Name(usize),
    /// A track's clip.
    Clip(usize),
    /// A key: the track and the key's index.
    Key(usize, usize),
    /// The ruler: a press scrubs.
    Ruler,
    /// The lanes outside a clip: a press scrubs.
    Lanes,
    /// The transport bar.
    Transport,
    /// The canvas.
    Canvas,
    /// A handle of the selection: a press resizes the layer (ADR 0093).
    Handle(Corner),
    /// The sheet while two states are on it: a press moves the curtain (ADR 0094).
    Curtain,
}

/// A place the pointer can act on, with the name an accessibility element reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    /// Where, in points from the window's top-left corner.
    pub rect: Rect,
    /// What.
    pub what: What,
    /// Its name, the same as the panels' (`tasarim-sistemi.md` §12).
    pub label: String,
}

/// What a marker is (`Marker`'s kinds in `packages/ui`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerKind {
    /// A suggestion of the director; `working` while the director applies it.
    Director {
        /// The director is at work: the sparkle is the Kutup gradient.
        working: bool,
    },
    /// A linter's finding.
    Warning,
}

/// A marker on the ruler.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    /// The frame it points at.
    pub frame: i64,
    /// What it is.
    pub kind: MarkerKind,
    /// What it says, for its tip and its accessibility label.
    pub label: String,
}

/// The change band on the ruler: the changed frames of the last edit.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    /// The changed frames.
    pub ranges: Vec<Range<i64>>,
    /// How much of it is the Kutup glow: 1 while it glows, 0 once it is the neutral proof.
    pub glow: f64,
}

/// The director's thinking line along the timeline's top edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Think {
    /// How far it has crossed, 0–1.
    pub progress: f64,
    /// How visible it is, 0–1.
    pub opacity: f64,
}

/// The timeline's state.
pub struct TimelineView<'a> {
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
    /// The tracks, topmost first.
    pub tracks: &'a [Track],
    /// Each track's drawn span when it differs from its frames: a clip on its way to its new
    /// place (`motion.move`).
    pub drawn: &'a [Option<[f64; 2]>],
    /// The selected layer.
    pub selected: Option<&'a str>,
    /// The selected key: its track and index.
    pub key: Option<(usize, usize)>,
    /// The markers.
    pub markers: &'a [Marker],
    /// The change band, if an edit changed frames.
    pub band: Option<&'a Band>,
    /// The thinking line, while the director works.
    pub think: Option<Think>,
    /// Role tints on.
    pub role_tints: bool,
    /// How far the tracks are scrolled up, in points.
    pub scroll: f64,
}

/// The canvas's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasView {
    /// The ground.
    pub ground: Ground,
    /// The tool.
    pub tool: Tool,
    /// The chosen scale; `None` fits.
    pub zoom: Option<Scale>,
    /// How far the sheet is moved, in pixels.
    pub pan: [i64; 2],
    /// The selected layer's ink on the frame shown, and whether it has handles.
    pub selection: Option<Selection>,
    /// Where the text tool was pressed, film pixels: a caret there until the words come.
    pub caret: Option<[f64; 2]>,
}

/// The selection on the sheet (§12.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    /// The layer's ink, `[left, top, right, bottom]` in film pixels.
    pub ink: [f64; 4],
    /// Handles on its corners: the layer's size is a parameter the hand can write (ADR 0093).
    pub handles: bool,
}

/// An earlier state on the sheet beside the current one (ADR 0094): left of the curtain.
#[derive(Clone, Copy)]
pub struct CompareSheet<'a> {
    /// The other state's frame, or none while it is rendered.
    pub texture: Option<&'a wgpu::Texture>,
    /// Where the curtain is, 0–1 of the sheet's width from its left edge.
    pub split: f64,
    /// The other state's name, on its side of the curtain.
    pub before: &'a str,
    /// What the frame's two hashes say, under the curtain.
    pub note: &'a str,
    /// The other state is right of the curtain: a suggestion tried beside the current state,
    /// the champion left (ADR 0098). Otherwise an earlier state is left of it (ADR 0094).
    pub right: bool,
}

/// The state the surface draws.
pub struct View<'a> {
    /// The window's size in points.
    pub window: crate::layout::Size,
    /// The display's scale.
    pub scale: f64,
    /// The theme.
    pub palette: &'a Palette,
    /// The popover shadow of the theme.
    pub shadow: &'a [Shadow],
    /// The open film, if any.
    pub film: Option<Film<'a>>,
    /// An earlier state beside the film's, if any.
    pub compare: Option<CompareSheet<'a>>,
    /// Which side panels are shown: a hidden one's column is the canvas's.
    pub panels: Panels,
    /// The canvas.
    pub canvas: CanvasView,
    /// The timeline.
    pub timeline: TimelineView<'a>,
    /// What the pointer is over.
    pub hover: Option<What>,
    /// The surface holds the keyboard by the keyboard's own move: the focus ring shows.
    pub focus: bool,
    /// A text run's width in points, as the platform sets it.
    pub measure: &'a dyn Fn(&str, TypeStyle) -> f64,
}

/// What to draw, in paint order, each with the clip it is drawn in (device pixels).
pub struct Drawing<'a> {
    /// The surface outside the quads: transparent, so the panels show through.
    pub clear: wgpu::Color,
    /// The items, in paint order.
    pub items: Vec<(Option<PxRect>, Item<'a>)>,
    /// Where the sheet is, for hit testing and the report.
    pub sheet: Option<Sheet>,
    /// The timeline's geometry, for hit testing.
    pub timeline: Timeline,
    /// The targets, topmost first.
    pub targets: Vec<Target>,
}

impl Drawing<'_> {
    /// What is under `(x, y)`, points from the window's top-left corner: the topmost target.
    #[must_use]
    pub fn hit(&self, x: f64, y: f64) -> Option<&Target> {
        self.targets.iter().find(|t| t.rect.contains(x, y))
    }
}

/// A token color as the presenter takes it: premultiplied, sRGB-encoded.
#[must_use]
pub fn rgba(color: Oklch) -> [f32; 4] {
    rgba_times(color, 1.0)
}

/// A token color with its alpha times `k`, premultiplied, sRGB-encoded.
#[must_use]
pub fn rgba_times(color: Oklch, k: f64) -> [f32; 4] {
    let [red, green, blue] = color.to_srgb();
    let alpha = f64::from(color.alpha) * k;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "color components in [0, 1] lose nothing a display shows"
    )]
    let f = |v: f64| v as f32;
    [f(red * alpha), f(green * alpha), f(blue * alpha), f(alpha)]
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

/// The paint ordered list being built, with the clip of what comes next.
struct List<'a> {
    items: Vec<(Option<PxRect>, Item<'a>)>,
    clip: Option<PxRect>,
}

impl<'a> List<'a> {
    fn quad(&mut self, q: Quad) {
        if let Some((clip, Item::Quads(quads))) = self.items.last_mut()
            && *clip == self.clip
        {
            quads.push(q);
            return;
        }
        self.items.push((self.clip, Item::Quads(vec![q])));
    }

    fn text(&mut self, t: Text) {
        self.items.push((self.clip, Item::Text(t)));
    }

    fn icon(&mut self, name: &'static str, rect: PxRect, paint: Paint) {
        self.items
            .push((self.clip, Item::Icon(IconRun { name, rect, paint })));
    }

    fn film(&mut self, texture: &'a wgpu::Texture, q: Quad) {
        self.items.push((self.clip, Item::Film(texture, q)));
    }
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

/// A rectangle in points as whole device pixels.
fn device(r: Rect, scale: f64) -> PxRect {
    r.px(scale)
}

/// The popover shadow (`shadow.popover`) of a box in device pixels, corners `radius_pt`: the
/// drop shadows first, then the hairline rings, as CSS paints `box-shadow` under the box.
fn popover_shadow(
    list: &mut List<'_>,
    box_: [f64; 4],
    radius_pt: f32,
    shadows: &[Shadow],
    scale: f64,
) {
    for s in shadows {
        let spread = pt(s.spread) * scale;
        let grown = [
            box_[0] - spread + pt(s.x) * scale,
            box_[1] - spread + pt(s.y) * scale,
            box_[2] + 2.0 * spread,
            box_[3] + 2.0 * spread,
        ];
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a radius in device pixels, far below f32's range"
        )]
        let corner = ((pt(radius_pt) + pt(s.spread)) * scale) as f32;
        // CSS blur radius is twice the Gaussian's sigma.
        let sigma = pt(s.blur) * scale / 2.0;
        list.quad(Quad::shadow(grown, corner, sigma, rgba(s.color)));
    }
}

/// `text` cut with an ellipsis to fit `max` points, as the platform measures it.
fn fit(text: &str, style: TypeStyle, max: f64, measure: &dyn Fn(&str, TypeStyle) -> f64) -> String {
    if measure(text, style) <= max {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    for n in (0..chars.len()).rev() {
        let cut: String = chars[..n].iter().collect::<String>() + "…";
        if measure(&cut, style) <= max {
            return cut;
        }
    }
    "…".to_owned()
}

/// Builds the drawing of `view`.
#[must_use]
pub fn draw<'a>(view: &View<'a>) -> Drawing<'a> {
    let regions = Regions::with(view.window, view.panels);
    let mut list = List {
        items: Vec::new(),
        clip: None,
    };
    let mut targets = Vec::new();
    let placed = draw_canvas(view, &regions, &mut list, &mut targets);
    let timeline = Timeline::of(regions.timeline, view.timeline.first, view.timeline.end);
    draw_timeline(view, &timeline, &mut list, &mut targets);
    if view.focus {
        draw_focus(view, &regions, &mut list);
    }
    // Topmost first for hit testing: the pill over the sheet, markers and keys over clips.
    targets.reverse();
    Drawing {
        clear: wgpu::Color::TRANSPARENT,
        items: list.items,
        sheet: placed,
        timeline,
        targets,
    }
}

/// The focus ring (§8) around the canvas and the timeline while the surface holds the keyboard:
/// `size.ring` of `ring`, `size.ring-offset` inside each region's edge.
fn draw_focus(view: &View<'_>, regions: &Regions, list: &mut List<'_>) {
    let scale = view.scale;
    let inset = pt(size::RING_OFFSET);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a ring's width in device pixels, far below f32's range"
    )]
    let width = (pt(size::RING) * scale) as f32;
    list.clip = None;
    for region in [regions.canvas, regions.timeline] {
        let r = Rect {
            x: region.x + inset,
            y: region.y + inset,
            w: region.w - 2.0 * inset,
            h: region.h - 2.0 * inset,
        };
        if r.w > 0.0 && r.h > 0.0 {
            list.quad(Quad::ring(
                device(r, scale),
                rgba(view.palette.ring),
                0.0,
                width,
            ));
        }
    }
}

/// The canvas: the ground, the sheet and the film, the selection, the tool pill.
fn draw_canvas<'a>(
    view: &View<'a>,
    regions: &Regions,
    list: &mut List<'a>,
    targets: &mut Vec<Target>,
) -> Option<Sheet> {
    let (scale, p) = (view.scale, view.palette);
    let canvas_px = device(regions.canvas, scale);
    if canvas_px.w <= 0 || canvas_px.h <= 0 {
        return None;
    }
    targets.push(Target {
        rect: regions.canvas,
        what: What::Canvas,
        label: "Tuval".into(),
    });
    let ground = view.canvas.ground;
    match ground {
        Ground::Checker => list.quad(Quad::checker(
            canvas_px,
            pt(space::S) * scale,
            [float(canvas_px.x), float(canvas_px.y)],
            opaque(canvas::CHECKER_LIGHT.to_srgb()),
            opaque(canvas::CHECKER_DARK.to_srgb()),
            0.0,
        )),
        _ => list.quad(Quad::solid(canvas_px, ground.color(), 0.0)),
    }
    let film = view.film?;
    let s = sheet_at(
        canvas_px,
        scale,
        film.width,
        film.height,
        view.canvas.zoom,
        view.canvas.pan,
    )?;
    list.clip = Some(canvas_px);
    let edge = px(pt(size::HAIRLINE) * scale).max(1);
    let corner = radius_px(radius::L, scale);
    list.quad(Quad::solid(
        PxRect {
            x: s.film.x - edge,
            y: s.film.y - edge,
            w: s.film.w + 2 * edge,
            h: s.film.h + 2 * edge,
        },
        rgba(p.line),
        corner + radius_px(size::HAIRLINE, scale),
    ));
    match film.texture {
        Some(texture) => list.film(
            texture,
            Quad::frame(s.film, s.scale, film.width, film.height, corner),
        ),
        None => list.quad(Quad::solid(s.film, rgba(p.fill), corner)),
    }
    if let Some(compare) = view.compare {
        draw_compare(view, &s, film, compare, canvas_px, list, targets);
    } else if let Some(selection) = view.canvas.selection {
        draw_selection(view, &s, selection, list, targets);
    }
    if let Some([x, y]) = view.canvas.caret {
        draw_caret(view, &s, x, y, list);
    }
    list.clip = None;
    draw_pill(view, regions, list, targets);
    Some(s)
}

/// Film pixels to device pixels on the sheet.
fn on_sheet(s: &Sheet, x: f64, y: f64) -> [f64; 2] {
    let k = s.scale.pixels();
    [float(s.film.x) + x * k, float(s.film.y) + y * k]
}

/// The selection (§12.1): `space.xs` outside the ink, a `selection-line` hairline inside a
/// `selection-halo` hairline, a handle on each corner when the layer resizes (ADR 0093), the
/// size tag under it.
fn draw_selection(
    view: &View<'_>,
    sheet: &Sheet,
    selection: Selection,
    list: &mut List<'_>,
    targets: &mut Vec<Target>,
) {
    let (scale, p) = (view.scale, view.palette);
    let ink = selection.ink;
    let [left, top] = on_sheet(sheet, ink[0], ink[1]);
    let [right, bottom] = on_sheet(sheet, ink[2], ink[3]);
    let pad = pt(space::XS) * scale;
    let hair = (pt(size::HAIRLINE) * scale).round().max(1.0);
    let sel = PxRect {
        x: px(left - pad),
        y: px(top - pad),
        w: px(right + pad) - px(left - pad),
        h: px(bottom + pad) - px(top - pad),
    };
    let grow = |rect: PxRect, by: i64| PxRect {
        x: rect.x - by,
        y: rect.y - by,
        w: rect.w + 2 * by,
        h: rect.h + 2 * by,
    };
    let hair_px = px(hair);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a hairline's width in device pixels"
    )]
    let hair_f = hair as f32;
    list.quad(Quad::ring(
        grow(sel, 2 * hair_px),
        rgba(p.selection_halo),
        0.0,
        hair_f,
    ));
    list.quad(Quad::ring(
        grow(sel, hair_px),
        rgba(p.selection_line),
        0.0,
        hair_f,
    ));
    let side = px(pt(size::HANDLE) * scale);
    let corners = [
        (Corner::TopLeft, sel.x, sel.y),
        (Corner::TopRight, sel.x + sel.w, sel.y),
        (Corner::BottomLeft, sel.x, sel.y + sel.h),
        (Corner::BottomRight, sel.x + sel.w, sel.y + sel.h),
    ];
    for (corner, cx, cy) in corners.into_iter().filter(|_| selection.handles) {
        let handle = PxRect {
            x: cx - side / 2,
            y: cy - side / 2,
            w: side,
            h: side,
        };
        list.quad(Quad::solid(handle, rgba(p.selection_halo), 0.0));
        list.quad(Quad::solid(
            grow(handle, -hair_px),
            rgba(p.selection_line),
            0.0,
        ));
        // The handle takes a press `space.2xs` around its square: eight points are small.
        let reach = pt(space::XXS);
        targets.push(Target {
            rect: Rect {
                x: float(handle.x) / scale - reach,
                y: float(handle.y) / scale - reach,
                w: float(handle.w) / scale + 2.0 * reach,
                h: float(handle.h) / scale + 2.0 * reach,
            },
            what: What::Handle(corner),
            label: corner.label().into(),
        });
    }
    let tag = format!(
        "{} × {}",
        px(ink[2] - ink[0]).max(0),
        px(ink[3] - ink[1]).max(0)
    );
    let style = typography::PLAYHEAD;
    let pad_y = pt(space::XXS) * scale;
    let line_h = pt(style.line_height) * scale;
    let tag_top = float(sel.y + sel.h) + pt(space::S) * scale;
    list.text(Text {
        segments: vec![Segment {
            text: tag,
            color: p.selection_text,
        }],
        style,
        x: float(sel.x) + float(sel.w) / 2.0,
        y: tag_top + pad_y + line_h / 2.0,
        anchor: Anchor::Center,
        chip: Some(Chip {
            fill: p.selection_line,
            edge: Some(p.selection_halo),
            radius: radius_px(radius::XS, scale),
            pad_x: pt(space::XS) * scale,
            pad_y,
            within: (f64::NEG_INFINITY, f64::INFINITY),
        }),
        within: None,
    });
}

/// A chip with a line of `selection-text` on `selection-line`, as the size tag's (§12.1):
/// the compare's names and its note.
fn chip_text(
    view: &View<'_>,
    text: &str,
    x: f64,
    y: f64,
    anchor: Anchor,
    within: (f64, f64),
) -> Text {
    let (scale, p) = (view.scale, view.palette);
    Text {
        segments: vec![Segment {
            text: text.to_owned(),
            color: p.selection_text,
        }],
        style: typography::PLAYHEAD,
        x,
        y,
        anchor,
        chip: Some(Chip {
            fill: p.selection_line,
            edge: Some(p.selection_halo),
            radius: radius_px(radius::XS, scale),
            pad_x: pt(space::XS) * scale,
            pad_y: pt(space::XXS) * scale,
            within,
        }),
        within: None,
    }
}

/// Two states on the sheet (ADR 0094): the earlier frame left of the curtain, the current one
/// right of it; the curtain a `selection-line` hairline in a `selection-halo` one with a grip
/// at its middle; each side's name at the top, the frame's hash note under the curtain. The
/// sheet is one target: a press moves the curtain.
#[expect(clippy::too_many_lines, reason = "the curtain's parts, in paint order")]
fn draw_compare<'a>(
    view: &View<'a>,
    sh: &Sheet,
    film: Film<'a>,
    compare: CompareSheet<'a>,
    canvas_px: PxRect,
    list: &mut List<'a>,
    targets: &mut Vec<Target>,
) {
    let (scale, palette) = (view.scale, view.palette);
    let corner = radius_px(radius::L, scale);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a sheet's width in pixels, small"
    )]
    let split = sh.film.x + px(compare.split.clamp(0.0, 1.0) * sh.film.w as f64);
    let (from_x, to_x) = if compare.right {
        (
            canvas_px.x.max(split),
            (canvas_px.x + canvas_px.w).min(sh.film.x + sh.film.w),
        )
    } else {
        (
            canvas_px.x.max(sh.film.x),
            (canvas_px.x + canvas_px.w).min(split),
        )
    };
    let (from_y, to_y) = (
        canvas_px.y.max(sh.film.y),
        (canvas_px.y + canvas_px.h).min(sh.film.y + sh.film.h),
    );
    if to_x > from_x && to_y > from_y {
        list.clip = Some(PxRect {
            x: from_x,
            y: from_y,
            w: to_x - from_x,
            h: to_y - from_y,
        });
        match compare.texture {
            Some(texture) => list.film(
                texture,
                Quad::frame(sh.film, sh.scale, film.width, film.height, corner),
            ),
            None => list.quad(Quad::solid(sh.film, rgba(palette.fill), corner)),
        }
        list.clip = Some(canvas_px);
    }
    let hair = px(pt(size::HAIRLINE) * scale).max(1);
    let line = |x: i64, w: i64| PxRect {
        x,
        y: sh.film.y,
        w,
        h: sh.film.h,
    };
    list.quad(Quad::solid(
        line(split - hair, 3 * hair),
        rgba(palette.selection_halo),
        0.0,
    ));
    list.quad(Quad::solid(
        line(split, hair),
        rgba(palette.selection_line),
        0.0,
    ));
    let side = px(pt(size::HANDLE) * scale);
    let grip = PxRect {
        x: split + hair / 2 - side / 2,
        y: sh.film.y + sh.film.h / 2 - side / 2,
        w: side,
        h: side,
    };
    list.quad(Quad::solid(grip, rgba(palette.selection_halo), 0.0));
    list.quad(Quad::solid(
        PxRect {
            x: grip.x + hair,
            y: grip.y + hair,
            w: grip.w - 2 * hair,
            h: grip.h - 2 * hair,
        },
        rgba(palette.selection_line),
        0.0,
    ));
    let style = typography::PLAYHEAD;
    let (left, right) = (float(sh.film.x), float(sh.film.x + sh.film.w));
    let inset = pt(space::S) * scale;
    let line_h = pt(style.line_height) * scale;
    let pad_y = pt(space::XXS) * scale;
    let top = float(sh.film.y) + inset + pad_y + line_h / 2.0;
    let now = "şimdi";
    let (on_left, on_right) = if compare.right {
        (now, compare.before)
    } else {
        (compare.before, now)
    };
    list.text(chip_text(
        view,
        on_left,
        left + inset + pt(space::XS) * scale,
        top,
        Anchor::Left,
        (left, right),
    ));
    let right_w = ((view.measure)(on_right, style) + pt(space::XS)) * scale;
    list.text(chip_text(
        view,
        on_right,
        (right - inset - right_w).max(left + inset),
        top,
        Anchor::Left,
        (left, right),
    ));
    let bottom = float(sh.film.y + sh.film.h) - inset - pad_y - line_h / 2.0;
    list.text(chip_text(
        view,
        compare.note,
        float(split),
        bottom,
        Anchor::Center,
        (left, right),
    ));
    let shown_x = sh.film.x.max(canvas_px.x);
    let sheet = Rect {
        x: float(shown_x) / scale,
        y: float(from_y) / scale,
        w: float((canvas_px.x + canvas_px.w).min(sh.film.x + sh.film.w) - shown_x) / scale,
        h: float(to_y - from_y) / scale,
    };
    if sheet.w > 0.0 && sheet.h > 0.0 {
        targets.push(Target {
            rect: sheet,
            what: What::Curtain,
            label: format!("Perde: solda {on_left}, sağda {on_right}"),
        });
    }
}

/// The text tool's caret where the sheet was pressed: a `selection-line` hairline in a
/// `selection-halo` one, `size.row` tall, until the words come (ADR 0093).
fn draw_caret(view: &View<'_>, sheet: &Sheet, film_x: f64, film_y: f64, list: &mut List<'_>) {
    let (scale, palette) = (view.scale, view.palette);
    let [cx, cy] = on_sheet(sheet, film_x, film_y);
    let hair = px(pt(size::HAIRLINE) * scale).max(1);
    let tall = px(pt(size::ROW) * scale);
    let at = |left: i64, wide: i64| PxRect {
        x: left,
        y: px(cy) - tall / 2,
        w: wide,
        h: tall,
    };
    list.quad(Quad::solid(
        at(px(cx) - hair, 3 * hair),
        rgba(palette.selection_halo),
        0.0,
    ));
    list.quad(Quad::solid(
        at(px(cx), hair),
        rgba(palette.selection_line),
        0.0,
    ));
}

/// The tool pill (§12.1): under the sheet, centered, `space.l` above the canvas's bottom edge.
#[expect(clippy::too_many_lines, reason = "the pill's items, in order")]
fn draw_pill(view: &View<'_>, regions: &Regions, list: &mut List<'_>, targets: &mut Vec<Target>) {
    let (scale, p) = (view.scale, view.palette);
    let zoom = view.canvas.zoom.map_or_else(
        || {
            // Fit: the scale the sheet is shown at.
            view.film
                .and_then(|f| {
                    crate::layout::sheet(device(regions.canvas, scale), scale, f.width, f.height)
                })
                .map_or(100.0, |s| s.scale.percent(scale))
        },
        |z| z.percent(scale),
    );
    let zoom_text = format!("%{}", px(zoom));
    let label = typography::LABEL;
    let tool = pt(size::TOOL);
    let (pad, gap) = (pt(space::XS), pt(space::XXS));
    let divider = pt(space::XS) * 2.0 + pt(size::HAIRLINE);
    let zoom_w = (view.measure)(&zoom_text, label) + 2.0 * pt(space::S);
    // The tools and the ground chip are tool-sized; a gap after each but the last.
    #[expect(clippy::cast_precision_loss, reason = "a handful of tools")]
    let tools = Tool::ALL.len() as f64;
    let width = 2.0 * pad + (tools + 1.0) * tool + 2.0 * divider + zoom_w + (tools + 3.0) * gap;
    let height = 2.0 * pad + tool;
    let canvas = regions.canvas;
    let pill = Rect {
        x: (canvas.x + (canvas.w - width) / 2.0).round(),
        y: canvas.bottom() - pt(space::L) - height,
        w: width,
        h: height,
    };
    if pill.y < canvas.y || pill.w > canvas.w {
        return;
    }
    let pill_px = device(pill, scale);
    let box_ = [
        float(pill_px.x),
        float(pill_px.y),
        float(pill_px.w),
        float(pill_px.h),
    ];
    popover_shadow(list, box_, radius::XL, view.shadow, scale);
    list.quad(Quad::solid(
        pill_px,
        rgba(p.raised),
        radius_px(radius::XL, scale),
    ));
    let mut x = pill.x + pad;
    let y = pill.y + pad;
    let icon = pt(size::ICON);
    let button = |list: &mut List<'_>, x: f64, w: f64, on: bool, what: What| {
        let rect = Rect { x, y, w, h: tool };
        let hovered = view.hover == Some(what);
        if on || hovered {
            let fill = if on { p.selected } else { p.hover };
            list.quad(Quad::solid(
                device(rect, scale),
                rgba(fill),
                radius_px(radius::M, scale),
            ));
        }
        rect
    };
    for t in Tool::ALL {
        let on = view.canvas.tool == t;
        let rect = button(list, x, tool, on, What::Tool(t));
        let color = if on || view.hover == Some(What::Tool(t)) {
            p.text
        } else {
            p.text_secondary
        };
        list.icon(
            t.icon(),
            device(
                Rect {
                    x: x + (tool - icon) / 2.0,
                    y: y + (tool - icon) / 2.0,
                    w: icon,
                    h: icon,
                },
                scale,
            ),
            Paint::Solid(color),
        );
        targets.push(Target {
            rect,
            what: What::Tool(t),
            label: t.label().into(),
        });
        x += tool + gap;
    }
    let div = |list: &mut List<'_>, x: f64| {
        list.quad(Quad::solid(
            device(
                Rect {
                    x: x + pt(space::XS),
                    y: y + (tool - icon) / 2.0,
                    w: pt(size::HAIRLINE),
                    h: icon,
                },
                scale,
            ),
            rgba(p.line),
            0.0,
        ));
    };
    div(list, x);
    x += divider + gap;
    let rect = button(list, x, zoom_w, false, What::Zoom);
    let hovered = view.hover == Some(What::Zoom);
    list.text(Text {
        segments: vec![Segment {
            text: zoom_text.clone(),
            color: if hovered { p.text } else { p.text_secondary },
        }],
        style: label,
        x: (x + zoom_w / 2.0) * scale,
        y: (y + tool / 2.0) * scale,
        anchor: Anchor::Center,
        chip: None,
        within: None,
    });
    targets.push(Target {
        rect,
        what: What::Zoom,
        label: format!("Yakınlaştırma {zoom_text}"),
    });
    x += zoom_w + gap;
    div(list, x);
    x += divider + gap;
    let rect = button(list, x, tool, false, What::Ground);
    let chip = device(
        Rect {
            x: x + (tool - icon) / 2.0,
            y: y + (tool - icon) / 2.0,
            w: icon,
            h: icon,
        },
        scale,
    );
    let chip_r = radius_px(radius::XS, scale);
    list.quad(Quad::solid(chip, view.canvas.ground.color(), chip_r));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a hairline in device pixels"
    )]
    let hair = (pt(size::HAIRLINE) * scale).round().max(1.0) as f32;
    list.quad(Quad::ring(chip, rgba(p.edge), chip_r, hair));
    targets.push(Target {
        rect,
        what: What::Ground,
        label: format!(
            "Tuval zemini: {}",
            view.canvas.ground.label().to_lowercase()
        ),
    });
}

/// The timeline (§12.2).
#[expect(
    clippy::too_many_lines,
    reason = "the timeline's layers, in paint order"
)]
fn draw_timeline(view: &View<'_>, t: &Timeline, list: &mut List<'_>, targets: &mut Vec<Target>) {
    let (scale, p) = (view.scale, view.palette);
    let strip = t.strip;
    if strip.h <= 0.0 {
        return;
    }
    let tl = &view.timeline;
    list.quad(Quad::solid(device(strip, scale), rgba(p.frame), 0.0));
    list.quad(horizontal(
        strip.y,
        strip.x,
        strip.right(),
        scale,
        rgba(p.line),
    ));
    targets.push(Target {
        rect: t.transport,
        what: What::Transport,
        label: "Oynatma".into(),
    });
    if view.film.is_none() || t.lanes.h <= 0.0 {
        return;
    }

    // The transport's timecode, the whole length after it in `text-tertiary`.
    list.text(Text {
        segments: vec![
            Segment {
                text: tl.timecode.to_owned(),
                color: p.text,
            },
            Segment {
                text: format!(" / {}", tl.duration),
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
    let fps = float(tl.fps.num) / float(tl.fps.den);
    let mut second = (float(tl.first) / fps).ceil();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "whole seconds of a film, far below i64's range"
    )]
    while second * fps <= float(tl.end) {
        let x = t.frame_to_x(second * fps);
        list.quad(vertical(
            x,
            t.ruler.bottom() - pt(space::XS),
            t.ruler.bottom(),
            scale,
            rgba(p.line),
        ));
        let line_h = pt(typography::CAPTION.line_height);
        list.text(Text {
            segments: vec![Segment {
                text: crate::time::ruler_label(second as i64),
                color: p.text_tertiary,
            }],
            style: typography::CAPTION,
            x: x * scale,
            y: (t.ruler.bottom() - pt(space::XS) - pt(space::XXS) - line_h / 2.0) * scale,
            anchor: Anchor::Center,
            chip: None,
            // Within the lanes: the last label ends at the last tick, `space.m` short of the
            // window's edge (findings G6).
            within: Some((t.lane_x0 * scale, t.lane_x1 * scale)),
        });
        second += 1.0;
    }
    targets.push(Target {
        rect: Rect {
            x: t.lane_x0,
            y: t.ruler.y,
            w: t.lane_x1 - t.lane_x0,
            h: t.ruler.h,
        },
        what: What::Ruler,
        label: "Zaman çizelgesi, oynatma kafası".into(),
    });

    // The change band: the changed frames, the Kutup glow fading into the neutral proof.
    if let Some(band) = tl.band {
        for r in &band.ranges {
            let x0 = t.frame_to_x(float(r.start));
            let x1 = t.frame_to_x(float(r.end));
            let rect = device(
                Rect {
                    x: x0,
                    y: t.ruler.y + pt(space::XXS),
                    w: (x1 - x0).max(pt(size::HAIRLINE)),
                    h: t.ruler.h - 2.0 * pt(space::XXS),
                },
                scale,
            );
            let corner = radius_px(radius::S, scale);
            let neutral = 1.0 - band.glow;
            if neutral > 0.0 {
                list.quad(Quad::solid(rect, rgba_times(p.selected, neutral), corner));
            }
            if band.glow > 0.0 {
                let k = pt(opacity::BAND_GLOW) * band.glow;
                list.quad(Quad::gradient(
                    rect,
                    oklab(p.ai_start, k),
                    oklab(p.ai_end, k),
                    [x0 * scale, 0.0],
                    [x1 * scale, 0.0],
                    corner,
                ));
            }
        }
    }

    // The tracks, clipped to the lanes.
    let row = pt(size::TRACK);
    let n = tl.tracks.len();
    let tracks_bottom = (t.lanes.y + float(i64::try_from(n).unwrap_or(0)) * row - tl.scroll)
        .min(t.lanes.bottom())
        .max(t.lanes.y);
    let lanes_px = device(t.lanes, scale);
    list.clip = Some(lanes_px);
    // The beat grid behind the clips, the tracks' full height.
    for &beat in tl.beats {
        list.quad(vertical(
            t.frame_to_x(float(beat)),
            t.lanes.y,
            tracks_bottom,
            scale,
            rgba(p.beat),
        ));
    }
    targets.push(Target {
        rect: t.lanes,
        what: What::Lanes,
        label: "İzler".into(),
    });
    for (i, track) in tl.tracks.iter().enumerate() {
        let top = t.lanes.y + float(i64::try_from(i).unwrap_or(0)) * row - tl.scroll;
        if top + row <= t.lanes.y || top >= t.lanes.bottom() {
            continue;
        }
        draw_track(view, t, i, track, top, list, targets);
    }
    list.clip = None;
    list.quad(horizontal(
        t.ruler.bottom() - pt(size::HAIRLINE),
        t.lane_x0,
        t.lane_x1,
        scale,
        rgba(p.line),
    ));

    // Markers on the ruler, covering the label under them with a frame-colored disc.
    let disc = pt(size::MARKER);
    let glyph = disc - pt(space::XS);
    for (i, m) in tl.markers.iter().enumerate() {
        let cx = t.frame_to_x(float(m.frame));
        let cy = t.ruler.y + t.ruler.h / 2.0;
        let rect = Rect {
            x: cx - disc / 2.0,
            y: cy - disc / 2.0,
            w: disc,
            h: disc,
        };
        let full = radius_px(radius::FULL, scale);
        list.quad(Quad::solid(device(rect, scale), rgba(p.frame), full));
        if view.hover == Some(What::Marker(i)) {
            list.quad(Quad::solid(device(rect, scale), rgba(p.hover), full));
        }
        let at = device(
            Rect {
                x: cx - glyph / 2.0,
                y: cy - glyph / 2.0,
                w: glyph,
                h: glyph,
            },
            scale,
        );
        match m.kind {
            MarkerKind::Director { working: true } => list.icon("sparkle", at, Paint::Kutup),
            MarkerKind::Director { working: false } => {
                list.icon("sparkle", at, Paint::Solid(p.text));
            }
            MarkerKind::Warning => list.icon("warning", at, Paint::Solid(p.warn)),
        }
        // The target is wider than the mark: a row's height less a space.
        let target = pt(size::ROW) - pt(space::XS);
        targets.push(Target {
            rect: Rect {
                x: cx - target / 2.0,
                y: t.ruler.y,
                w: target,
                h: t.ruler.h,
            },
            what: What::Marker(i),
            label: m.label.clone(),
        });
    }

    // The playhead from the ruler's bottom to the tracks' end, its time label above.
    let x = t.frame_to_x(tl.playhead);
    list.quad(vertical(
        x,
        t.ruler.bottom(),
        tracks_bottom.max(t.ruler.bottom()),
        scale,
        rgba(p.text),
    ));
    let label_h = pt(typography::PLAYHEAD.line_height) + 2.0 * pt(space::XXS);
    list.text(Text {
        segments: vec![Segment {
            text: tl.clock.to_owned(),
            color: p.frame,
        }],
        style: typography::PLAYHEAD,
        x: x * scale,
        y: (t.ruler.bottom() - pt(space::XXS) - label_h / 2.0) * scale,
        anchor: Anchor::Center,
        chip: Some(Chip {
            fill: p.text,
            edge: None,
            radius: radius_px(radius::XS, scale),
            pad_x: pt(space::XS) * scale,
            pad_y: pt(space::XXS) * scale,
            within: (t.lane_x0 * scale, (t.strip.right() - pt(space::XS)) * scale),
        }),
        within: None,
    });

    // The thinking line along the top edge, from the name column to the right edge.
    if let Some(think) = tl.think
        && think.opacity > 0.0
        && think.progress > 0.0
    {
        let x0 = t.lane_x0;
        let x1 = strip.right();
        let rect = device(
            Rect {
                x: x0,
                y: strip.y,
                w: (x1 - x0) * think.progress.clamp(0.0, 1.0),
                h: pt(size::THINK_LINE),
            },
            scale,
        );
        list.quad(Quad::gradient(
            rect,
            oklab(p.ai_start, think.opacity),
            oklab(p.ai_end, think.opacity),
            [x0 * scale, 0.0],
            [x1 * scale, 0.0],
            0.0,
        ));
    }
}

/// One track: its row, its name, its clip with keys, curve and waveform.
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "a track's parts in paint order; t the timeline, i the track, k a key"
)]
fn draw_track(
    view: &View<'_>,
    t: &Timeline,
    i: usize,
    track: &Track,
    top: f64,
    list: &mut List<'_>,
    targets: &mut Vec<Target>,
) {
    let (scale, p) = (view.scale, view.palette);
    let tl = &view.timeline;
    let row = pt(size::TRACK);
    let on = tl.selected == Some(track.id.as_str());
    let hovered = matches!(view.hover, Some(What::Name(k) | What::Clip(k)) if k == i);
    if on || hovered {
        list.quad(Quad::solid(
            device(
                Rect {
                    x: t.strip.x,
                    y: top,
                    w: t.strip.w,
                    h: row,
                },
                scale,
            ),
            rgba(p.hover),
            0.0,
        ));
    }

    // The name column: the role icon in `text-tertiary`, the name in `text-secondary`; the
    // selected track's in `text`.
    let icon = pt(size::ICON);
    let name_x = pt(space::L) + icon + pt(space::S);
    list.icon(
        track.role.name(),
        device(
            Rect {
                x: pt(space::L),
                y: top + (row - icon) / 2.0,
                w: icon,
                h: icon,
            },
            scale,
        ),
        Paint::Solid(if on { p.text } else { p.text_tertiary }),
    );
    let room = t.lane_x0 - name_x - pt(space::L);
    list.text(Text {
        segments: vec![Segment {
            text: fit(&track.id, typography::BODY, room, view.measure),
            color: if on { p.text } else { p.text_secondary },
        }],
        style: typography::BODY,
        x: name_x * scale,
        y: (top + row / 2.0) * scale,
        anchor: Anchor::Left,
        chip: None,
        within: None,
    });
    let span_start = track.span.start;
    let span_end = track.span.end;
    targets.push(Target {
        rect: Rect {
            x: t.strip.x,
            y: top,
            w: t.lane_x0 - t.strip.x,
            h: row,
        },
        what: What::Name(i),
        label: track.id.clone(),
    });

    // The clip: inset `space.xs` in the track, `radius.s`.
    let [from, to] = tl
        .drawn
        .get(i)
        .copied()
        .flatten()
        .unwrap_or([float(span_start), float(span_end)]);
    let shift = from - float(span_start);
    let x0 = t.frame_to_x(from);
    let x1 = t.frame_to_x(to);
    let clip = Rect {
        x: x0,
        y: top + pt(space::XS),
        w: (x1 - x0).max(pt(size::HAIRLINE)),
        h: row - 2.0 * pt(space::XS),
    };
    let clip_px = device(clip, scale);
    let corner = radius_px(radius::S, scale);
    let fill = if on {
        p.clip_selected
    } else if tl.role_tints {
        match track.role {
            Role::Text => p.role_text,
            Role::Shape => p.role_shape,
            Role::Media => p.role_media,
            Role::Audio => p.role_audio,
        }
    } else {
        p.clip
    };
    list.quad(Quad::solid(clip_px, rgba(fill), corner));
    if on {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a hairline in device pixels"
        )]
        let hair = (pt(size::HAIRLINE) * scale).round().max(1.0) as f32;
        list.quad(Quad::ring(clip_px, rgba(p.ring), corner, hair));
    }
    targets.push(Target {
        rect: clip,
        what: What::Clip(i),
        label: format!("{}, kareler {}–{}", track.id, span_start, span_end),
    });

    // The waveform: bars `size.wave-bar` wide, `space.2xs` apart, from the sound's analysis.
    if let Some(wave) = &track.wave {
        let bar = pt(size::WAVE_BAR);
        let step = bar + pt(space::XXS);
        let mid = top + row / 2.0;
        let half = clip.h / 2.0 - pt(space::XXS);
        let color = if tl.role_tints {
            rgba_times(p.text, 0.3)
        } else {
            rgba(p.waveform)
        };
        let mut bx = x0;
        for &a in wave {
            if bx + bar > x1 {
                break;
            }
            let h = f64::from(a).clamp(0.0, 1.0) * half;
            list.quad(Quad::solid(
                device(
                    Rect {
                        x: bx,
                        y: mid - h,
                        w: bar,
                        h: 2.0 * h,
                    },
                    scale,
                ),
                color,
                0.0,
            ));
            bx += step;
        }
    }

    // The entry curve, on the selected clip only: 1.5 px `text-secondary`, `space.2xs` inside.
    if on
        && let Some(entry) = track.entry
        && track.role != Role::Audio
    {
        let inner_top = (top + pt(space::XS) + pt(space::XXS)) * scale;
        let inner_bottom = (top + row - pt(space::XS) - pt(space::XXS)) * scale;
        let left = (x0 + pt(space::XXS)) * scale;
        let right = (x1 - pt(space::XXS)) * scale;
        let start = float(entry.start) + shift;
        // A spring's tail runs to the clip's end; other curves rest at 1 after their end.
        let stop = if matches!(entry.curve, atelier_solver::Curve::Spring { .. }) {
            to
        } else {
            float(entry.end) + shift
        };
        let width = pt(size::ICON_STROKE) * scale;
        let color = rgba(p.text_secondary);
        let samples = ((t.frame_to_x(stop) - t.frame_to_x(start)) * scale / 2.0)
            .ceil()
            .clamp(1.0, 256.0);
        let mut previous: Option<[f64; 2]> = None;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "at most 256 samples"
        )]
        for k in 0..=samples as usize {
            let u = float(i64::try_from(k).unwrap_or(0)) / samples;
            let frame = start + (stop - start) * u;
            let v = entry.progress(frame - shift, tl.fps);
            let point = [
                (t.frame_to_x(frame) * scale).clamp(left, right),
                inner_bottom - (inner_bottom - inner_top) * v,
            ];
            if let Some(prev) = previous {
                list.quad(Quad::segment(prev, point, width, color));
            }
            previous = Some(point);
        }
        if let Some(prev) = previous
            && prev[0] < right
        {
            list.quad(Quad::segment(prev, [right, prev[1]], width, color));
        }
    }

    // Keys: diamonds `size.keyframe`, the selected one in `text` in a `frame` halo.
    let side = pt(size::KEYFRAME) * scale;
    let ring = pt(size::RING) * scale;
    for (k, key) in track.keys.iter().enumerate() {
        let frame = float(key.frame) + shift;
        let cx = t.frame_to_x(frame);
        let cy = top + row / 2.0;
        let chosen = tl.key == Some((i, k));
        if chosen {
            list.quad(Quad::diamond(
                [cx * scale, cy * scale],
                side + 2.0 * ring,
                rgba(p.frame),
            ));
        }
        let color = if chosen { p.text } else { p.keyframe };
        list.quad(Quad::diamond([cx * scale, cy * scale], side, rgba(color)));
        let target = pt(size::MARKER);
        targets.push(Target {
            rect: Rect {
                x: cx - target / 2.0,
                y: cy - target / 2.0,
                w: target,
                h: target,
            },
            what: What::Key(i, k),
            label: format!(
                "{}: {}, kare {}",
                track.id,
                match &key.id {
                    KeyId::Keyframe(id) => format!("anahtar kare {id}"),
                    KeyId::MotionStart(slot) => format!("{slot} başı"),
                    KeyId::MotionEnd(slot) => format!("{slot} sonu"),
                },
                key.frame
            ),
        });
    }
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
        Scale::Ratio(k) => format!("{k:.3}:1"),
    }
}

/// The popover shadow of the theme.
#[must_use]
pub fn popover(palette: &Palette) -> &'static [Shadow] {
    if *palette == atelier_tokens::LIGHT {
        shadow::POPOVER_LIGHT
    } else {
        shadow::POPOVER_DARK
    }
}

#[cfg(test)]
#[expect(
    clippy::float_cmp,
    clippy::single_range_in_vec_init,
    reason = "device pixels and token colors are exact; a band of one range"
)]
mod tests {
    use super::*;
    use crate::layout::Size;
    use crate::tracks::{Entry, Key};

    /// A run's width as a fixed advance a character: enough for layout tests.
    fn measure(text: &str, style: TypeStyle) -> f64 {
        float(i64::try_from(text.chars().count()).unwrap_or(0)) * f64::from(style.size) * 0.6
    }

    fn tracks() -> Vec<Track> {
        vec![
            Track {
                id: "fade".into(),
                primitive: "solid@1".into(),
                role: Role::Shape,
                span: 42..60,
                keys: vec![
                    Key {
                        frame: 42,
                        id: KeyId::MotionStart("enter".into()),
                    },
                    Key {
                        frame: 60,
                        id: KeyId::MotionEnd("enter".into()),
                    },
                ],
                entry: Some(Entry {
                    start: 42,
                    end: 60,
                    duration_ms: 600.0,
                    curve: atelier_solver::Curve::Linear,
                }),
                wave: None,
            },
            Track {
                id: "mark".into(),
                primitive: "mark@1".into(),
                role: Role::Shape,
                span: 0..60,
                keys: vec![],
                entry: None,
                wave: Some(vec![0.5; 400]),
            },
        ]
    }

    struct Fixture {
        tracks: Vec<Track>,
        markers: Vec<Marker>,
        band: Band,
    }

    fn fixture() -> Fixture {
        Fixture {
            tracks: tracks(),
            markers: vec![Marker {
                frame: 20,
                kind: MarkerKind::Director { working: false },
                label: "Yönetmen önerisi".into(),
            }],
            band: Band {
                ranges: vec![42..60],
                glow: 1.0,
            },
        }
    }

    fn view<'a>(film: Option<Film<'a>>, fx: &'a Fixture, beats: &'a [i64]) -> View<'a> {
        View {
            window: Size {
                width: 1200.0,
                height: 760.0,
            },
            scale: 2.0,
            palette: &atelier_tokens::DARK,
            shadow: shadow::POPOVER_DARK,
            film,
            compare: None,
            panels: Panels::BOTH,
            canvas: CanvasView {
                ground: Ground::Black,
                tool: Tool::Select,
                zoom: None,
                pan: [0, 0],
                selection: Some(Selection {
                    ink: [520.0, 240.0, 760.0, 480.0],
                    handles: true,
                }),
                caret: None,
            },
            timeline: TimelineView {
                playhead: 36.5,
                first: 0,
                end: 60,
                fps: Fps { num: 30, den: 1 },
                beats,
                timecode: "00:01:06",
                duration: "00:02:00",
                clock: "0:01,2",
                tracks: &fx.tracks,
                drawn: &[],
                selected: Some("fade"),
                key: Some((0, 0)),
                markers: &fx.markers,
                band: Some(&fx.band),
                think: Some(Think {
                    progress: 0.5,
                    opacity: 1.0,
                }),
                role_tints: true,
                scroll: 0.0,
            },
            hover: None,
            focus: false,
            measure: &measure,
        }
    }

    fn quads<'a>(d: &'a Drawing<'_>) -> Vec<&'a Quad> {
        d.items
            .iter()
            .filter_map(|(_, i)| match i {
                Item::Quads(q) => Some(q.iter()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    fn texts<'a>(d: &'a Drawing<'_>) -> Vec<&'a Text> {
        d.items
            .iter()
            .filter_map(|(_, i)| match i {
                Item::Text(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    fn icons<'a>(d: &'a Drawing<'_>) -> Vec<&'a IconRun> {
        d.items
            .iter()
            .filter_map(|(_, i)| match i {
                Item::Icon(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    const FILM: Film<'static> = Film {
        width: 1280,
        height: 720,
        texture: None,
    };

    #[test]
    fn colors_are_premultiplied_srgb() {
        let c = rgba(Oklch::new(1.0, 0.0, 0.0, 0.5));
        assert!(
            (c[0] - 0.5).abs() < 1e-3 && (c[3] - 0.5).abs() < 1e-6,
            "{c:?}"
        );
        let half = rgba_times(Oklch::new(1.0, 0.0, 0.0, 1.0), 0.3);
        assert!((half[3] - 0.3).abs() < 1e-6 && (half[0] - 0.3).abs() < 1e-3);
        assert_eq!(opaque(canvas::BLACK.to_srgb()), [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn without_a_film_only_the_ground_and_the_timelines_plane_are_drawn() {
        let fx = fixture();
        let d = draw(&view(None, &fx, &[]));
        let q = quads(&d);
        assert_eq!(q[0].rect, [464.0, 88.0, 1400.0, 924.0], "the ground");
        assert_eq!(
            q[1].rect,
            [0.0, 1012.0, 2400.0, 448.0],
            "the timeline's plane"
        );
        assert_eq!(q.len(), 3, "and the strip's top hairline");
        assert!(texts(&d).is_empty() && icons(&d).is_empty());
        assert!(d.sheet.is_none());
        let whats: Vec<What> = d.targets.iter().map(|t| t.what).collect();
        assert_eq!(whats, [What::Transport, What::Canvas]);
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "the sheet, the selection and the pill, in order"
    )]
    fn the_sheet_the_selection_and_the_pill_are_drawn_with_their_tokens() {
        let fx = fixture();
        // The scale that fits is continuous: 1300 px of room for 1280, about 51 %.
        let fitted = draw(&view(Some(FILM), &fx, &[]));
        assert_eq!(fitted.sheet.unwrap().scale, Scale::Ratio(1300.0 / 1280.0));
        let zoom = fitted
            .targets
            .iter()
            .find(|t| t.what == What::Zoom)
            .unwrap();
        assert_eq!(zoom.label, "Yakınlaştırma %51");
        // Pixel for pixel on a Retina display is 50 %: a film pixel is a device pixel.
        let mut v = view(Some(FILM), &fx, &[]);
        v.canvas.zoom = Some(Scale::Up(1));
        let d = draw(&v);
        let s = d.sheet.unwrap();
        assert_eq!(s.scale, Scale::Up(1));
        assert_eq!((s.film.x, s.film.y), (524, 190));
        let q = quads(&d);
        // The selection: 4 pt (8 px) outside the ink, the halo ring outside the line ring.
        let rings: Vec<&&Quad> = q
            .iter()
            .filter(|q| q.kind == 0 && q.extra[0] > 0.0)
            .collect();
        let halo = rings[0];
        let line = rings[1];
        assert_eq!(
            line.rect,
            [
                524.0 + 520.0 - 8.0 - 2.0,
                190.0 + 240.0 - 8.0 - 2.0,
                240.0 + 16.0 + 4.0,
                240.0 + 16.0 + 4.0
            ]
        );
        assert_eq!(halo.rect[0], line.rect[0] - 2.0);
        assert_eq!(halo.color, rgba(atelier_tokens::DARK.selection_halo));
        assert_eq!(line.color, rgba(atelier_tokens::DARK.selection_line));
        // Four handles, 8 pt (16 px) squares in the halo with the line inside.
        let handles: Vec<&&Quad> = q
            .iter()
            .filter(|q| q.kind == 0 && q.extra[0] == 0.0 && q.rect[2] == 16.0 && q.rect[3] == 16.0)
            .collect();
        assert_eq!(handles.len(), 4);
        let tag = texts(&d)
            .into_iter()
            .find(|t| t.segments[0].text == "240 × 240")
            .unwrap();
        assert_eq!(tag.style, typography::PLAYHEAD);
        assert_eq!(
            tag.chip.unwrap().edge,
            Some(atelier_tokens::DARK.selection_halo)
        );
        // The pill: three tools, the zoom, the ground; its shadow before its plane. The four
        // handles are targets over the canvas.
        let whats: Vec<What> = d.targets.iter().map(|t| t.what).collect();
        for w in [
            What::Tool(Tool::Select),
            What::Tool(Tool::Hand),
            What::Tool(Tool::Text),
            What::Zoom,
            What::Ground,
            What::Handle(Corner::TopLeft),
            What::Handle(Corner::BottomRight),
        ] {
            assert!(whats.contains(&w), "{w:?}");
        }
        let handle = d
            .targets
            .iter()
            .find(|t| t.what == What::Handle(Corner::BottomRight))
            .unwrap();
        assert_eq!(handle.rect.w, pt(size::HANDLE) + 2.0 * pt(space::XXS));
        assert!(
            whats
                .iter()
                .position(|w| *w == What::Handle(Corner::TopLeft))
                < whats.iter().position(|w| *w == What::Canvas),
            "a handle is over the canvas"
        );
        let zoom = d.targets.iter().find(|t| t.what == What::Zoom).unwrap();
        assert_eq!(zoom.label, "Yakınlaştırma %50");
        let pill_bottom = zoom.rect.bottom() + pt(space::XS);
        assert_eq!(
            pill_bottom,
            44.0 + 462.0 - pt(space::L),
            "space.l above the canvas's bottom"
        );
        let shadows = q.iter().filter(|q| q.kind == 4).count();
        assert_eq!(shadows, shadow::POPOVER_DARK.len());
        let pointer = icons(&d).into_iter().find(|i| i.name == "pointer").unwrap();
        assert_eq!(
            pointer.paint,
            Paint::Solid(atelier_tokens::DARK.text),
            "the chosen tool"
        );
        let hand = icons(&d).into_iter().find(|i| i.name == "hand").unwrap();
        assert_eq!(
            hand.paint,
            Paint::Solid(atelier_tokens::DARK.text_secondary)
        );
        // The film and what is on it are clipped to the canvas.
        let canvas = PxRect {
            x: 464,
            y: 88,
            w: 1400,
            h: 924,
        };
        assert!(
            d.items
                .iter()
                .any(|(c, i)| *c == Some(canvas) && matches!(i, Item::Text(_)))
        );
    }

    #[test]
    fn a_layer_without_a_size_has_no_handles_and_the_caret_marks_the_text_point() {
        let fx = fixture();
        let mut v = view(Some(FILM), &fx, &[]);
        v.canvas.zoom = Some(Scale::Up(1));
        v.canvas.selection = Some(Selection {
            ink: [520.0, 240.0, 760.0, 480.0],
            handles: false,
        });
        v.canvas.caret = Some([100.0, 50.0]);
        let d = draw(&v);
        assert!(!d.targets.iter().any(|t| matches!(t.what, What::Handle(_))));
        let q = quads(&d);
        assert_eq!(
            q.iter()
                .filter(|q| q.kind == 0 && q.extra[0] == 0.0 && q.rect[2] == 16.0)
                .count(),
            0
        );
        // The caret: a 2 px line in a 6 px halo, 56 px tall, at film (100, 50) on the sheet.
        let caret: Vec<&&Quad> = q
            .iter()
            .filter(|q| q.rect[3] == 56.0 && q.rect[1] == 190.0 + 50.0 - 28.0)
            .collect();
        assert_eq!(caret.len(), 2);
        assert_eq!(caret[1].rect[0], 524.0 + 100.0);
        assert_eq!(caret[1].color, rgba(atelier_tokens::DARK.selection_line));
    }

    #[test]
    fn two_states_share_the_sheet_at_the_curtain() {
        let fx = fixture();
        let mut v = view(Some(FILM), &fx, &[]);
        v.canvas.zoom = Some(Scale::Up(1));
        v.compare = Some(CompareSheet {
            texture: None,
            split: 0.25,
            before: "sürüm 2",
            note: "kare 36 · hash eşit",
            right: false,
        });
        let d = draw(&v);
        // The earlier frame (its placeholder while it renders) is clipped left of the curtain.
        let split = 524 + 320;
        assert!(d.items.iter().any(|(c, i)| {
            c.is_some_and(|c| c.x == 524 && c.x + c.w == split) && matches!(i, Item::Quads(_))
        }));
        let curtain = d.targets.iter().find(|t| t.what == What::Curtain).unwrap();
        assert_eq!((curtain.rect.x, curtain.rect.w), (262.0, 640.0));
        assert!(curtain.label.contains("sürüm 2"));
        // The selection gives way to the curtain.
        assert!(!d.targets.iter().any(|t| matches!(t.what, What::Handle(_))));
        let words: Vec<String> = texts(&d)
            .iter()
            .map(|t| t.segments[0].text.clone())
            .collect();
        for w in ["sürüm 2", "şimdi", "kare 36 · hash eşit"] {
            assert!(words.iter().any(|x| x == w), "{w}: {words:?}");
        }
        let line = quads(&d)
            .into_iter()
            .find(|q| q.rect[0] == 844.0 && q.rect[2] == 2.0)
            .unwrap();
        assert_eq!(line.color, rgba(atelier_tokens::DARK.selection_line));
        // A suggestion tried beside the current state is right of the curtain, the champion
        // left (ADR 0098).
        v.compare = Some(CompareSheet {
            texture: None,
            split: 0.25,
            before: "öneri: işaret sağa",
            note: "kare 36 · değişti",
            right: true,
        });
        let tried = draw(&v);
        assert!(tried.items.iter().any(|(c, i)| {
            c.is_some_and(|c| c.x == split && c.x + c.w == 524 + 1280)
                && matches!(i, Item::Quads(_))
        }));
        let curtain = tried
            .targets
            .iter()
            .find(|t| t.what == What::Curtain)
            .unwrap();
        assert_eq!(
            curtain.label,
            "Perde: solda şimdi, sağda öneri: işaret sağa"
        );
        // A hidden sidebar gives its column to the canvas.
        v.compare = None;
        v.panels = Panels {
            sidebar: false,
            inspector: true,
        };
        let wide = draw(&v);
        let canvas = wide
            .targets
            .iter()
            .find(|t| t.what == What::Canvas)
            .unwrap();
        assert_eq!((canvas.rect.x, canvas.rect.w), (0.0, 1200.0 - 268.0));
    }

    #[test]
    #[expect(clippy::too_many_lines, reason = "one timeline, every element")]
    fn the_timeline_draws_every_element_of_its_table() {
        let fx = fixture();
        let beats = [0, 15, 30, 45];
        let d = draw(&view(Some(FILM), &fx, &beats));
        let t = &d.timeline;
        let q = quads(&d);
        let p = &atelier_tokens::DARK;
        // Two tracks: the selected one has the hover row, its clip `clip-selected` with the
        // ring, its entry curve's segments and its keys; the other its role tint.
        let rows: Vec<&&Quad> = q
            .iter()
            .filter(|q| q.color == rgba(p.hover) && q.rect[2] == 2400.0)
            .collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(f64::from(rows[0].rect[1]), t.lanes.y * 2.0);
        let selected = q.iter().find(|q| q.color == rgba(p.clip_selected)).unwrap();
        let x0 = t.frame_to_x(42.0) * 2.0;
        assert!((f64::from(selected.rect[0]) - x0).abs() <= 1.0);
        assert_eq!(
            selected.rect[3], 40.0,
            "a track less space.xs above and below, at 2×"
        );
        assert!(
            q.iter()
                .any(|q| q.kind == 0 && q.extra[0] > 0.0 && q.color == rgba(p.ring))
        );
        assert!(
            q.iter().any(|q| q.color == rgba(p.role_shape)),
            "the role tint"
        );
        let segments = q.iter().filter(|q| q.kind == 5).count();
        assert!(segments > 10, "the entry curve: {segments}");
        // The linear entry rises from the clip's bottom inner edge to its top inner edge.
        let first = q.iter().find(|q| q.kind == 5).unwrap();
        let top = t.lanes.y * 2.0;
        assert!((f64::from(first.extra[1]) - (top + 56.0 - 8.0 - 4.0)).abs() < 1e-3);
        // Keys: the selected one in `text` over a `frame` halo; the other in `keyframe`.
        let diamonds: Vec<&&Quad> = q.iter().filter(|q| q.kind == 6).collect();
        assert_eq!(diamonds.len(), 3);
        assert_eq!(diamonds[0].color, rgba(p.frame));
        assert_eq!(diamonds[1].color, rgba(p.text));
        assert_eq!(diamonds[2].color, rgba(p.keyframe));
        let side = |q: &Quad| f64::from(q.radius) * std::f64::consts::SQRT_2;
        assert!(
            (side(diamonds[1]) - 16.0).abs() < 1e-3,
            "size.keyframe at 2×"
        );
        assert!(
            (side(diamonds[0]) - 24.0).abs() < 1e-3,
            "and size.ring around it"
        );
        // The waveform's bars: role tints on, `text` at 30 %.
        let bars = q
            .iter()
            .filter(|q| q.rect[2] == 3.0 && q.color == rgba_times(p.text, 0.3))
            .count();
        assert!(bars > 100, "{bars}");
        // The beat grid in `beat`, four lines; the band glows in the Kutup gradient.
        assert_eq!(q.iter().filter(|q| q.color == rgba(p.beat)).count(), 4);
        let gradients: Vec<&&Quad> = q.iter().filter(|q| q.kind == 3).collect();
        assert_eq!(gradients.len(), 2, "the band and the thinking line");
        let band = gradients[0];
        assert!((band.color[3] - opacity::BAND_GLOW).abs() < 1e-6);
        assert_eq!(f64::from(band.rect[1]), (t.ruler.y + 2.0) * 2.0);
        let line = gradients[1];
        assert_eq!(f64::from(line.rect[1]), t.strip.y * 2.0);
        assert_eq!(f64::from(line.rect[3]), pt(size::THINK_LINE) * 2.0);
        assert!(
            (f64::from(line.rect[2]) - (1200.0 - 232.0) / 2.0 * 2.0).abs() <= 1.0,
            "half crossed"
        );
        // The marker: a frame disc and the sparkle; its target is 24 pt wide.
        let sparkle = icons(&d).into_iter().find(|i| i.name == "sparkle").unwrap();
        assert_eq!(sparkle.rect.w, 24, "size.marker less space.xs, at 2×");
        let marker = d
            .targets
            .iter()
            .find(|t| t.what == What::Marker(0))
            .unwrap();
        assert_eq!(marker.rect.w, 24.0);
        assert_eq!(marker.label, "Yönetmen önerisi");
        // Names: icons in `text` for the selected track, `text-tertiary` for the other.
        let shape_icons: Vec<&IconRun> = icons(&d)
            .into_iter()
            .filter(|i| i.name == "shape")
            .collect();
        assert_eq!(shape_icons[0].paint, Paint::Solid(p.text));
        assert_eq!(shape_icons[1].paint, Paint::Solid(p.text_tertiary));
        // The playhead runs to the tracks' end, not the strip's.
        let playhead = q
            .iter()
            .rfind(|q| q.kind == 0 && q.color == rgba(p.text) && q.rect[2] == 2.0)
            .unwrap();
        assert_eq!(
            f64::from(playhead.rect[1] + playhead.rect[3]),
            (t.lanes.y + 2.0 * 28.0) * 2.0
        );
        // Hit testing: topmost first.
        let key = d
            .targets
            .iter()
            .find(|t| t.what == What::Key(0, 0))
            .unwrap();
        let (kx, ky) = (key.rect.x + 8.0, key.rect.y + 8.0);
        assert_eq!(d.hit(kx, ky).map(|t| t.what), Some(What::Key(0, 0)));
        let mid = t.frame_to_x(50.0);
        assert_eq!(
            d.hit(mid, t.lanes.y + 14.0).map(|t| t.what),
            Some(What::Clip(0))
        );
        assert_eq!(
            d.hit(100.0, t.lanes.y + 28.0 + 14.0).map(|t| t.what),
            Some(What::Name(1))
        );
        assert_eq!(
            d.hit(mid, t.lanes.y + 100.0).map(|t| t.what),
            Some(What::Lanes)
        );
        assert_eq!(
            d.hit(mid, t.ruler.y + 4.0).map(|t| t.what),
            Some(What::Ruler)
        );
        assert_eq!(d.hit(600.0, 200.0).map(|t| t.what), Some(What::Canvas));
        assert_eq!(d.hit(100.0, 200.0), None, "a panel");
    }

    #[test]
    fn long_names_are_cut_and_tools_and_grounds_have_names() {
        assert_eq!(fit("short", typography::BODY, 100.0, &measure), "short");
        let cut = fit(
            "a_very_long_layer_name_indeed",
            typography::BODY,
            60.0,
            &measure,
        );
        assert!(
            cut.ends_with('…') && measure(&cut, typography::BODY) <= 60.0,
            "{cut}"
        );
        assert_eq!(Ground::of("gray"), Some(Ground::Gray));
        assert_eq!(Tool::of("hand").map(Tool::label), Some("El"));
        assert_eq!(scale_name(Scale::Down(3)), "1:3");
        assert_eq!(scale_name(Scale::Up(2)), "2:1");
    }

    #[test]
    fn the_rulers_labels_stay_within_the_lanes() {
        let fx = fixture();
        let d = draw(&view(Some(FILM), &fx, &[]));
        let labels: Vec<&Text> = texts(&d)
            .into_iter()
            .filter(|t| t.style == typography::CAPTION && t.within.is_some())
            .collect();
        assert!(labels.len() >= 2, "a label each second");
        for l in labels {
            let (_, right) = l.within.unwrap();
            assert!(right <= d.timeline.lane_x1 * 2.0, "{right}");
        }
    }

    #[test]
    fn the_focus_ring_rounds_the_canvas_and_the_timeline_only_from_the_keyboard() {
        let fx = fixture();
        let rings = |d: &Drawing<'_>| {
            quads(d)
                .into_iter()
                .filter(|q| q.kind == 0 && q.color == rgba(atelier_tokens::DARK.ring))
                .count()
        };
        let without = draw(&view(Some(FILM), &fx, &[]));
        let mut v = view(Some(FILM), &fx, &[]);
        v.focus = true;
        let with = draw(&v);
        assert_eq!(rings(&with), rings(&without) + 2);
    }

    #[test]
    fn a_checker_ground_and_a_zoomed_sheet_are_clipped_to_the_canvas() {
        let fx = fixture();
        let mut v = view(Some(FILM), &fx, &[]);
        v.canvas.ground = Ground::Checker;
        v.canvas.zoom = Some(Scale::Up(2));
        let d = draw(&v);
        let q = quads(&d);
        assert_eq!(q[0].kind, 7);
        assert_eq!(f64::from(q[0].uv[0]), pt(space::S) * 2.0);
        let s = d.sheet.unwrap();
        assert_eq!((s.film.w, s.film.h), (2560, 1440));
        // 2:1 on a Retina display is the user's 100 %: a film pixel a point.
        let zoom = d.targets.iter().find(|t| t.what == What::Zoom).unwrap();
        assert_eq!(zoom.label, "Yakınlaştırma %100");
    }
}
