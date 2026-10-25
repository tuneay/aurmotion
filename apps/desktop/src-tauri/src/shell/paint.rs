//! Drawing and presenting the surface: the session and the view state into `draw::draw`'s list,
//! the list into the presenter's batches (text and icons rasterized by the platform, each with
//! its clip), one present. And the accessibility elements of the surface's own controls, from
//! the same targets the pointer uses (`tasarim-sistemi.md` §12).

use super::{Drag, Shell, with};
use crate::draw::{
    self, CanvasView, CompareSheet, Film, Marker, Selection, Target, TimelineView, View, What,
};
use crate::time;
use crate::view::Cause;

/// One accessibility element: its role, its name, where it is (points, top-left origin) and
/// whether pressing it acts.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Element {
    /// The `AppKit` role: `AXButton`, `AXSlider`, `AXGroup`, `AXImage`.
    pub(crate) role: &'static str,
    /// The name the panels give the same thing.
    pub(crate) label: String,
    /// Where it is.
    pub(crate) rect: crate::layout::Rect,
    /// Its index in the targets, for a press.
    pub(crate) index: usize,
    /// What it holds now, said: the playhead's frame and time, the sheet's size and zoom.
    pub(crate) value: Option<String>,
}

/// The surface's controls as accessibility elements.
pub(crate) fn accessibility() -> Vec<Element> {
    with(|s| {
        let playback = &s.projection.playback;
        let playhead = s
            .film
            .as_ref()
            .map(|_| format!("kare {}, {}", playback.frame, playback.timecode));
        let sheet = s
            .film
            .as_ref()
            .map(|f| format!("{} × {}, {}", f.width, f.height, s.projection.canvas.zoom));
        let mut elements = accessibility_of(&s.targets);
        for e in &mut elements {
            e.value = match e.role {
                "AXSlider" => playhead.clone(),
                "AXImage" => sheet.clone(),
                _ => None,
            };
        }
        elements
    })
    .unwrap_or_default()
}

/// Steps the playhead from the timeline's slider: a screen reader's increment and decrement.
pub(crate) fn adjust(index: usize, frames: i64) {
    with(|s| {
        if s.targets.get(index).is_some_and(|t| t.what == What::Ruler) {
            s.step(frames, Shell::now());
        }
    });
}

/// Targets as accessibility elements: the controls, not the regions behind them.
fn accessibility_of(targets: &[Target]) -> Vec<Element> {
    {
        targets
            .iter()
            .enumerate()
            .filter_map(|(index, t)| {
                let role = match t.what {
                    What::Tool(_)
                    | What::Zoom
                    | What::Ground
                    | What::Marker(_)
                    | What::Clip(_)
                    | What::Key(..)
                    | What::Handle(_) => "AXButton",
                    What::Ruler | What::Curtain => "AXSlider",
                    What::Canvas => "AXImage",
                    What::Name(_) | What::Lanes | What::Transport => return None,
                };
                Some(Element {
                    role,
                    label: t.label.clone(),
                    rect: t.rect,
                    index,
                    value: None,
                })
            })
            .collect()
    }
}

/// Presses the target at `index`, as a click in its middle would.
pub(crate) fn press(index: usize) {
    let target = with(|s| s.targets.get(index).cloned()).flatten();
    if let Some(t) = target {
        let p = crate::view::Pointer {
            x: t.rect.x + t.rect.w / 2.0,
            y: t.rect.y + t.rect.h / 2.0,
            timestamp: crate::telemetry::now(),
        };
        super::input::pointer_down(p);
        super::input::pointer_up(p);
    }
}

/// The markers' kinds and labels with the moment's working director.
fn markers(film: &super::OpenFilm) -> Vec<Marker> {
    film.session.markers().into_iter().map(|(_, m)| m).collect()
}

impl Shell {
    /// Draws and presents the surface.
    #[expect(
        clippy::too_many_lines,
        reason = "the view, field by field, then the present"
    )]
    pub(super) fn present(&mut self, cause: Cause) {
        self.dirty = false;
        let size = self.size();
        let scale = self.view.scale();
        let palette = self.palette;
        let film_state = self.film.as_ref();
        let strings = film_state.map(|f| {
            let fps = f.session.fps;
            (
                time::timecode(f.shown(), fps),
                f.session.view.film.duration.clone(),
                time::clock(time::round_frame(f.follower_value_now()), fps),
            )
        });
        let (timecode, duration, clock) = strings.unwrap_or_default();
        let marks = film_state.map(markers).unwrap_or_default();
        let band = film_state.and_then(|f| f.session.band(self.moment.glow));
        let drawn = film_state
            .map(|f| f.session.drawn(self.moment.moved))
            .unwrap_or_default();
        // While the hand drags, the outline is where it put the ink; then the session's.
        let selection = film_state.and_then(|f| {
            let ink = match &self.drag {
                Drag::Layer { ink, .. } => Some(*ink),
                _ => f.session.selection_ink(f.shown()),
            }?;
            let handles = f
                .session
                .selected
                .as_deref()
                .and_then(|id| f.session.grip(id))
                .is_some_and(|g| g.size.is_some());
            Some(Selection { ink, handles })
        });
        let caret = film_state.and_then(|f| f.text_at.map(|(at, _)| at));
        let note = self.compare_note();
        let before = film_state
            .and_then(|f| f.session.compare.as_ref())
            .map(|c| c.label.clone())
            .unwrap_or_default();
        let empty = Vec::new();
        let (first, end, fps, beats, tracks) = film_state.map_or(
            (
                0,
                1,
                atelier_doc::Fps { num: 30, den: 1 },
                &[][..],
                &empty[..],
            ),
            |f| {
                (
                    f.session.frames.start,
                    f.session.frames.end,
                    f.session.fps,
                    f.session.beats.as_slice(),
                    f.session.tracks.as_slice(),
                )
            },
        );
        let measure =
            |text: &str, style: atelier_tokens::TypeStyle| crate::text::measure(text, style);
        let view = View {
            window: size,
            scale,
            palette,
            shadow: draw::popover(palette),
            film: film_state.map(|f| Film {
                width: f.width,
                height: f.height,
                texture: f.uploaded.as_ref().map(|u| &u.texture),
            }),
            compare: film_state.and_then(|f| {
                let c = f.session.compare.as_ref()?;
                Some(CompareSheet {
                    texture: f.compare_uploaded.as_ref().map(|u| &u.texture),
                    split: c.split,
                    before: &before,
                    note: &note,
                    right: c.branch.is_some(),
                })
            }),
            panels: self.panels,
            canvas: CanvasView {
                ground: self.canvas.ground,
                tool: self.canvas.tool,
                zoom: self.canvas.zoom,
                pan: self.canvas.pan,
                selection,
                caret,
            },
            timeline: TimelineView {
                playhead: film_state.map_or(0.0, super::OpenFilm::follower_value_now),
                first,
                end,
                fps,
                beats,
                timecode: &timecode,
                duration: &duration,
                clock: &clock,
                tracks,
                drawn: &drawn,
                selected: film_state.and_then(|f| f.session.selected.as_deref()),
                key: film_state.and_then(|f| f.session.key_index()),
                markers: &marks,
                band: band.as_ref(),
                think: self.moment.think,
                role_tints: self.role_tints,
                scroll: self.scroll,
            },
            hover: self.hover,
            focus: self.focus == super::SurfaceFocus::Keyboard,
            measure: &measure,
        };
        let drawing = draw::draw(&view);
        let device = self.engine.device.clone();
        let queue = self.engine.queue.clone();
        let input = self.pending_input.take();
        let scale_name = drawing.sheet.map(|s| draw::scale_name(s.scale));
        let details = self.details(scale_name.as_deref());
        let presenter = &self.presenter;
        let clear = drawing.clear;
        let surface = &self.view;
        let acquired =
            self.composer
                .compose(&device, &queue, &drawing, scale, palette, |batches| {
                    surface.present(&device, &queue, cause, input, details, |target, size| {
                        presenter.draw(&device, &queue, target, size, clear, batches);
                    })
                });
        if acquired.is_none() {
            crate::telemetry::event(
                "no_drawable",
                serde_json::json!({ "cause": format!("{cause:?}") }),
            );
        }
        self.sheet = drawing.sheet;
        self.timeline = Some(drawing.timeline);
        let changed = self.targets.len() != drawing.targets.len()
            || self
                .targets
                .iter()
                .zip(&drawing.targets)
                .any(|(a, b)| a.label != b.label || a.what != b.what);
        self.targets = drawing.targets;
        if changed {
            self.view.accessibility_changed();
            let elements: Vec<serde_json::Value> = accessibility_of(&self.targets)
                .into_iter()
                .map(|e| serde_json::json!([e.role, e.label]))
                .collect();
            crate::telemetry::event("accessibility", serde_json::json!({ "elements": elements }));
        }
    }

    /// What a present line carries about the film.
    pub(super) fn details(
        &self,
        scale: Option<&str>,
    ) -> serde_json::Map<String, serde_json::Value> {
        use serde_json::json;
        let mut details = serde_json::Map::new();
        if let Some(f) = &self.film {
            details.insert("n".into(), json!(f.uploaded.as_ref().map(|u| u.n)));
            details.insert(
                "clock".into(),
                json!(f.playback.frame_at(self.view.target_timestamp())),
            );
            details.insert("playing".into(), json!(f.playback.playing()));
            details.insert(
                "render_ms".into(),
                json!(f.uploaded.as_ref().map(|u| u.cached.render_ms)),
            );
            details.insert("upload_ms".into(), json!(f.upload_ms));
            details.insert("cached".into(), json!(self.cache.len()));
            details.insert("scale".into(), json!(scale));
            details.insert("selected".into(), json!(f.session.selected));
        }
        details.insert("emits".into(), json!(self.emits));
        details.insert("emit_bytes".into(), json!(self.emit_bytes));
        details
    }
}
