//! The surface's input: presses, drags, hover and its tips, the scroll wheel, keys; what the
//! child windows ask; the command palette's commands. Selection and hover are instant
//! (`motion.instant`); the playhead follows a scrub on `motion.drag`. On the canvas a press on a
//! layer selects it and a drag moves it, a handle resizes it, the text tool marks where a text
//! layer goes, and the curtain between two states moves (ADR 0093, ADR 0094).

use objc2_foundation::NSPoint;

use super::{Drag, Shell, with};
use crate::bridge::ProblemView;
use crate::chrome::{self, Action, CardSpec, Command as PaletteCommand, Item};
use crate::direct::Corner;
use crate::draw::{Ground, Tool, What};
use crate::layout::Scale;
use crate::session::Source;
use crate::time::{float, round_frame};
use crate::view::{Key, Pointer};

/// Arrow keys arrive as `AppKit`'s private-use characters; Home and End too.
const LEFT: char = '\u{f702}';
const RIGHT: char = '\u{f703}';
const HOME: char = '\u{f729}';
const END: char = '\u{f72b}';
const ESCAPE: char = '\u{1b}';
const TAB: char = '\t';
/// The 1 key's code (`kVK_ANSI_1`).
const KEY_1: u16 = 18;
/// ⇧Tab's character.
const BACKTAB: char = '\u{19}';

/// How long after an input the drawables keep skipping the display's refresh: a key repeat or
/// a click's answer (an engine frame, the layer bounds) lands in it; playback starts after it.
const INTERACTIVE_S: f64 = 0.25;

/// A press in the surface.
pub(crate) fn pointer_down(p: Pointer) {
    with(|s| s.pointer_down(p));
}

/// A drag in the surface.
pub(crate) fn pointer_drag(p: Pointer) {
    with(|s| s.pointer_drag(p));
}

/// A release in the surface.
pub(crate) fn pointer_up(p: Pointer) {
    with(|s| s.pointer_up(p));
}

/// The pointer moved over the surface.
pub(crate) fn pointer_move(p: Pointer) {
    with(|s| s.pointer_move(p));
}

/// The pointer left the surface.
pub(crate) fn pointer_exit() {
    with(|s| {
        s.pointer = None;
        if s.hover.take().is_some() {
            s.dirty = true;
        }
        let now = Shell::now();
        chrome::with(|c| c.hide_tip(now));
    });
}

/// The scroll wheel or two fingers over the surface: the tracks scroll, a zoomed sheet moves.
pub(crate) fn scroll(p: Pointer, dx: f64, dy: f64) {
    with(|s| s.scroll(p, dx, dy));
}

/// A key in the surface; `false` when the shell leaves it to the responder chain.
pub(crate) fn key_down(key: &Key) -> bool {
    with(|s| s.key_down(key)).unwrap_or(false)
}

/// The words of a marker's suggestion for its card: a suggestion branch is applied whole or
/// tried beside the current state (ADR 0098).
fn card_of(s: &crate::session::Session, i: usize) -> Option<CardSpec> {
    let sug = s.suggestions.get(i)?;
    let director = matches!(sug.source, Source::Director { .. });
    let applicable = s.applicable(i);
    Some(CardSpec {
        suggestion: i,
        director,
        title: if director { "Yönetmen" } else { "Uyarı" }.into(),
        body: sug.text(),
        apply: applicable.then(|| {
            if director {
                "Uygula".to_owned()
            } else {
                "Kütüphanenin değerine döndür".to_owned()
            }
        }),
        try_branch: (applicable && sug.branch().is_some()).then(|| "Dal olarak dene".to_owned()),
    })
}

impl Shell {
    fn hit(&self, x: f64, y: f64) -> Option<What> {
        self.targets
            .iter()
            .find(|t| t.rect.contains(x, y))
            .map(|t| t.what)
    }

    pub(super) fn note_input(&mut self, kind: &'static str, timestamp: f64) {
        if self.pending_input.is_none() {
            self.pending_input = Some((kind, timestamp));
        }
        self.last_input = Some((kind, timestamp));
    }

    fn pointer_down(&mut self, p: Pointer) {
        let now = Self::now();
        chrome::with(|c| {
            c.input(false);
            c.hide_tip(now);
            c.close_card(now);
        });
        let Some(what) = self.hit(p.x, p.y) else {
            return;
        };
        self.view.set_interactive(true);
        self.interactive_until = now + INTERACTIVE_S;
        self.note_input("press", p.timestamp);
        crate::telemetry::event("ui", serde_json::json!({ "press": format!("{what:?}") }));
        match what {
            What::Tool(t) => {
                self.canvas.tool = t;
            }
            What::Zoom => {
                // The zoom toggles the scale that fits and 100 %.
                self.canvas.zoom = match self.canvas.zoom {
                    None => Some(Scale::hundred(self.view.scale())),
                    Some(_) => None,
                };
                self.canvas.pan = [0, 0];
            }
            What::Ground => self.open_ground_menu(now),
            What::Marker(i) => self.open_card(i, now),
            What::Key(i, k) => {
                if let Some(film) = &mut self.film {
                    let id = film.session.track_id(i);
                    film.session.select(id.clone());
                    if let (Some(id), Some(key)) =
                        (id, film.session.tracks.get(i).and_then(|t| t.keys.get(k)))
                    {
                        film.session.key = Some((id, key.id.clone()));
                    }
                }
            }
            What::Clip(i) | What::Name(i) => {
                if let Some(film) = &mut self.film {
                    let id = film.session.track_id(i);
                    film.session.select(id);
                }
            }
            What::Ruler | What::Lanes => {
                self.drag = Drag::Scrub;
                self.view.set_interactive(true);
                if self.film.as_ref().is_some_and(|f| f.playback.playing()) {
                    self.pause(now);
                }
                self.note_input("scrub", p.timestamp);
                self.scrub_to(p.x, now);
            }
            What::Canvas => self.press_canvas(p, now),
            What::Handle(corner) => self.press_handle(corner, p),
            What::Curtain => {
                self.drag = Drag::Curtain;
                self.view.set_interactive(true);
                self.move_curtain(p);
            }
            What::Transport => {}
        }
        self.dirty = true;
        self.at_event();
    }

    /// Where a point of the surface (points) is on the film, in film pixels.
    fn film_point(&self, p: &Pointer) -> Option<[f64; 2]> {
        let sheet = self.sheet?;
        let (scale, k) = (self.view.scale(), sheet.scale.pixels());
        Some([
            (p.x * scale - float(sheet.film.x)) / k,
            (p.y * scale - float(sheet.film.y)) / k,
        ])
    }

    /// A press on the canvas: the hand moves the sheet; the text tool marks where a text layer
    /// goes; the pointer selects the topmost layer under it, or none on the ground, and a drag
    /// from there moves it (ADR 0093). The frame's bounds are usually in already (they are
    /// wanted while the playhead rests); otherwise the selection waits for them.
    fn press_canvas(&mut self, p: Pointer, _now: f64) {
        if self.canvas.tool == Tool::Hand {
            self.drag = Drag::Pan {
                x: p.x,
                y: p.y,
                pan: self.canvas.pan,
            };
            self.view.set_interactive(true);
            return;
        }
        let Some([fx, fy]) = self.film_point(&p) else {
            return;
        };
        let text = self.canvas.tool == Tool::Text;
        let Some(film) = &mut self.film else {
            return;
        };
        let outside =
            fx < 0.0 || fy < 0.0 || fx >= f64::from(film.width) || fy >= f64::from(film.height);
        let shown = film.shown();
        if text {
            if !outside {
                film.text_at = Some(([fx, fy], shown));
                // The words are asked in the inspector: a hidden one comes back for them.
                if !self.panels.inspector {
                    self.toggle_panel("inspector");
                }
            }
            return;
        }
        if outside {
            film.session.select(None);
            return;
        }
        let ready = film
            .session
            .bounds
            .as_ref()
            .is_some_and(|b| b.state == film.session.state && b.frame == shown);
        if ready {
            let layer = film.session.layer_at(fx, fy);
            film.session.select(layer.clone());
            if let Some(id) = layer {
                self.drag = match film.session.hand(&id, [fx, fy], None, shown) {
                    Ok(hand) => {
                        let ink = film.session.ink(&id, shown).unwrap_or_default();
                        Drag::Layer {
                            hand: Box::new(hand),
                            frame: shown,
                            ink,
                            pace: crate::direct::Pace::default(),
                        }
                    }
                    Err(why) => Drag::Refused(why),
                };
            }
        } else {
            film.click = Some([fx, fy]);
            self.sync_engine();
        }
    }

    /// A press on a handle of the selection: a drag resizes the layer about the opposite
    /// corner (ADR 0093).
    fn press_handle(&mut self, corner: Corner, p: Pointer) {
        let Some(at) = self.film_point(&p) else {
            return;
        };
        let Some(film) = &mut self.film else {
            return;
        };
        let Some(id) = film.session.selected.clone() else {
            return;
        };
        let shown = film.shown();
        self.drag = match film.session.hand(&id, at, Some(corner), shown) {
            Ok(hand) => Drag::Layer {
                ink: film.session.ink(&id, shown).unwrap_or_default(),
                hand: Box::new(hand),
                frame: shown,
                pace: crate::direct::Pace::default(),
            },
            Err(why) => Drag::Refused(why),
        };
    }

    /// The curtain goes under the pointer: the earlier state left of it.
    fn move_curtain(&mut self, p: Pointer) {
        let (Some(sheet), Some(film)) = (self.sheet, &mut self.film) else {
            return;
        };
        if let Some(c) = &mut film.session.compare {
            let x = p.x * self.view.scale() - float(sheet.film.x);
            c.split = (x / float(sheet.film.w.max(1))).clamp(0.0, 1.0);
        }
    }

    /// One step of a drag on a layer: the outline goes where the hand put the ink and is
    /// presented at once; then the step is a record (ADR 0093), whose frame the engine renders.
    /// While the engine still draws the previous step's frame the step waits, the newest one
    /// replacing it: the frame on the sheet stays one render behind the hand, and a drag writes
    /// a record a frame, not an event.
    fn drag_layer(&mut self, p: Pointer) {
        let Some(at) = self.film_point(&p) else {
            return;
        };
        let Drag::Layer {
            hand,
            frame,
            ink,
            pace,
        } = &mut self.drag
        else {
            return;
        };
        let step = hand.step(at);
        *ink = step.ink;
        let now = pace.moved((at, p.timestamp));
        let (hand, frame) = (hand.clone(), *frame);
        self.note_input("drag", p.timestamp);
        self.dirty = true;
        self.at_event();
        if let Some(place) = now {
            self.write_step(&hand, place, frame);
        }
    }

    /// Writes a drag step as a record; its state's frame is then awaited.
    fn write_step(
        &mut self,
        hand: &crate::direct::Hand,
        (at, input): crate::direct::Place,
        frame: i64,
    ) {
        let before = self.film.as_ref().map(|f| f.session.state);
        let hand = hand.clone();
        self.edit(move |s, now| s.drag_layer(&hand, at, frame, now));
        let after = self.film.as_ref().map(|f| f.session.state);
        if let (Some(state), Drag::Layer { pace, .. }) = (after, &mut self.drag)
            && after != before
        {
            pace.wrote(state, input);
        }
    }

    /// The step that waited for the engine is written once its previous step's frame is on the
    /// sheet.
    pub(super) fn drag_on(&mut self) {
        if let Drag::Layer {
            hand, frame, pace, ..
        } = &mut self.drag
            && let Some(place) = pace.ready()
        {
            let (hand, frame) = (hand.clone(), *frame);
            self.write_step(&hand, place, frame);
        }
    }

    fn pointer_drag(&mut self, p: Pointer) {
        match self.drag.clone() {
            Drag::Layer { .. } => self.drag_layer(p),
            Drag::Refused(why) => {
                self.projection.error = Some(ProblemView::said(why));
                self.drag = Drag::None;
                self.dirty = true;
            }
            Drag::Curtain => {
                self.move_curtain(p);
                self.note_input("curtain", p.timestamp);
                self.dirty = true;
                self.at_event();
            }
            Drag::Scrub => {
                self.note_input("scrub", p.timestamp);
                self.scrub_to(p.x, Self::now());
                self.at_event();
            }
            Drag::Pan { x, y, pan } => {
                let scale = self.view.scale();
                self.canvas.pan = [
                    pan[0] + crate::draw::px((p.x - x) * scale),
                    pan[1] + crate::draw::px((p.y - y) * scale),
                ];
                if self.canvas.zoom.is_none() {
                    self.canvas.zoom = self.sheet.map(|s| s.scale);
                }
                self.note_input("pan", p.timestamp);
                self.dirty = true;
                self.at_event();
            }
            Drag::None => {}
        }
    }

    fn pointer_up(&mut self, _p: Pointer) {
        if let Drag::Layer {
            hand, frame, pace, ..
        } = &mut self.drag
        {
            // The hand's last place is the drag's end: written whether or not a frame waits.
            if let Some(place) = pace.released() {
                let (hand, frame) = (hand.clone(), *frame);
                self.write_step(&hand, place, frame);
            }
            self.dirty = true;
        }
        self.drag = Drag::None;
        self.interactive_until = Self::now() + INTERACTIVE_S;
        if let Some(film) = &mut self.film {
            film.session.editor.end_run();
        }
    }

    /// Hover is instant; a tip opens after `motion.hint`, or at once while one is open.
    fn pointer_move(&mut self, p: Pointer) {
        self.pointer = Some((p.x, p.y));
        let what = self.hit(p.x, p.y);
        if what != self.hover {
            self.hover = what;
            self.dirty = true;
            let now = Self::now();
            let tip = what.and_then(|w| {
                self.targets
                    .iter()
                    .find(|t| t.what == w)
                    .filter(|_| {
                        matches!(
                            w,
                            What::Tool(_) | What::Zoom | What::Ground | What::Marker(_)
                        )
                    })
                    .map(|t| (t.label.clone(), t.rect))
            });
            chrome::with(|c| match tip {
                Some((label, _rect)) => {
                    crate::telemetry::event("ui", serde_json::json!({ "tip": label }));
                    let immediate = c.tip_open();
                    c.show_tip(&label, NSPoint::new(p.x, p.y), now, immediate);
                }
                None => c.hide_tip(now),
            });
        }
    }

    fn scroll(&mut self, p: Pointer, dx: f64, dy: f64) {
        match self.hit(p.x, p.y) {
            Some(What::Lanes | What::Clip(_) | What::Name(_) | What::Key(..)) => {
                let n = self.film.as_ref().map_or(0, |f| f.session.tracks.len());
                let room = self.timeline.map_or(0.0, |t| t.lanes.h);
                let content =
                    float(i64::try_from(n).unwrap_or(0)) * f64::from(atelier_tokens::size::TRACK);
                self.scroll = (self.scroll - dy).clamp(0.0, (content - room).max(0.0));
                self.dirty = true;
            }
            Some(What::Canvas) if self.canvas.zoom.is_some() => {
                let scale = self.view.scale();
                self.canvas.pan[0] += crate::draw::px(dx * scale);
                self.canvas.pan[1] += crate::draw::px(dy * scale);
                self.dirty = true;
            }
            _ => {}
        }
    }

    /// Scrubs to the frame under `x`: the clock goes there at once, the drawn playhead follows.
    pub(super) fn scrub_to(&mut self, x: f64, now: f64) {
        let frame = self.timeline().x_to_frame(x);
        let reduced = self.reduced_motion;
        if let Some(film) = &mut self.film {
            let target = film.clamp(round_frame(frame));
            film.playback.seek(target, now);
            film.follower.to(float(target), reduced, now);
            self.dirty = true;
        }
    }

    fn key_down(&mut self, key: &Key) -> bool {
        let now = Self::now();
        // A step of the playhead answers at once; play keeps the refresh's cadence.
        if matches!(key.chars.chars().next(), Some(LEFT | RIGHT | HOME | END)) {
            self.view.set_interactive(true);
            self.interactive_until = now + INTERACTIVE_S;
        }
        chrome::with(|c| c.input(true));
        let step = if key.shift { 10 } else { 1 };
        let c = key.chars.chars().next();
        if matches!(c, Some(TAB | BACKTAB)) && !key.command {
            // The surface is one stop in the panels' order (tasarim-sistemi.md §8).
            self.focus_panels(key.shift || c == Some(BACKTAB));
            return true;
        }
        match c {
            Some(' ') if !key.command => self.toggle_play(now),
            Some(LEFT) => self.step(-step, now),
            Some(RIGHT) => self.step(step, now),
            Some(HOME) => {
                if let Some(first) = self.film.as_ref().map(|f| f.session.frames.start) {
                    self.seek(first, true, now);
                }
            }
            Some(END) => {
                if let Some(last) = self.film.as_ref().map(|f| f.session.frames.end - 1) {
                    self.seek(last, true, now);
                }
            }
            Some(ESCAPE) => {
                // The text point first, then the comparison, then the selection.
                if let Some(film) = &mut self.film {
                    if film.text_at.is_some() {
                        film.text_at = None;
                    } else if film.session.compare.is_some() {
                        self.close_compare();
                    } else {
                        film.session.select(None);
                    }
                }
            }
            Some('o' | 'O') if key.command => self.handle(crate::bridge::Command::OpenDialog),
            Some('k' | 'K') if key.command => self.open_palette(now),
            Some('z' | 'Z') if key.command && key.shift => {
                self.handle(crate::bridge::Command::Redo);
            }
            Some('z' | 'Z') if key.command => self.handle(crate::bridge::Command::Undo),
            Some('=' | '+') if key.command => self.zoom(1),
            Some('-') if key.command => self.zoom(-1),
            Some('0') if key.command => self.zoom_to(Scale::hundred(self.view.scale())),
            // ⇧1 fits, by the key's place: the character under ⇧ differs between layouts.
            _ if key.code == KEY_1 && key.shift && !key.command => self.zoom(0),
            _ => return false,
        }
        self.note_input("key", key.timestamp);
        self.dirty = true;
        self.at_event();
        true
    }

    /// Ends the interactive present once no input has come for [`INTERACTIVE_S`] and nothing
    /// drags.
    pub(super) fn settle_input(&mut self, now: f64) {
        if self.drag == Drag::None && self.interactive_until > 0.0 && now > self.interactive_until {
            self.interactive_until = 0.0;
            self.view.set_interactive(false);
        }
    }

    /// An input is drawn and presented when it arrives, not at the next display link tick (ADR
    /// 0019's open item, ADR 0072). `ATELIER_DESKTOP_EVENT_RENDER=0` waits for the tick, for the
    /// comparison.
    fn at_event(&mut self) {
        if !std::env::var("ATELIER_DESKTOP_EVENT_RENDER").is_ok_and(|v| v == "0") {
            let now = Self::now();
            if let Some(frame) = self.playhead(self.view.target_timestamp(), now) {
                self.want(frame);
                self.upload(frame);
            }
            self.present(crate::view::Cause::Event);
        }
    }

    /// Opens a marker's card under it, `space.xs` below the ruler.
    fn open_card(&mut self, marker: usize, now: f64) {
        let Some(film) = &self.film else {
            return;
        };
        let markers = film.session.markers();
        let Some((i, m)) = markers.get(marker) else {
            return;
        };
        let Some(spec) = card_of(&film.session, *i) else {
            return;
        };
        let t = self.timeline();
        let x = t.frame_to_x(float(m.frame));
        let width = self.size().width;
        let card = f64::from(atelier_tokens::size::CARD);
        let room = f64::from(atelier_tokens::space::M);
        let left =
            (x - f64::from(atelier_tokens::size::ROW) / 2.0 - f64::from(atelier_tokens::space::XS))
                .clamp(room, (width - card - room).max(room));
        let top = t.ruler.bottom() + f64::from(atelier_tokens::space::XS);
        // The playhead goes to the marker, as the panels' card does.
        let frame = m.frame;
        self.seek(frame, true, now);
        chrome::with(|c| c.open_card(spec, NSPoint::new(left, top), now));
    }

    fn open_ground_menu(&mut self, now: f64) {
        let Some(t) = self.targets.iter().find(|t| t.what == What::Ground) else {
            return;
        };
        let at = NSPoint::new(t.rect.x, t.rect.y);
        let items = Ground::ALL
            .iter()
            .map(|g| Item {
                id: g.name().into(),
                label: g.label().into(),
                checked: *g == self.canvas.ground,
            })
            .collect();
        chrome::with(|c| c.open_menu(items, at, now));
    }

    /// Opens the command palette over the window.
    pub(super) fn open_palette(&mut self, now: f64) {
        crate::telemetry::event("ui", serde_json::json!({ "open": "palette" }));
        let commands = self.palette_commands();
        chrome::with(|c| c.open_palette(commands, now));
    }

    /// Every command the palette offers now (`tasarim-sistemi.md` §14.3: suggestions, edit,
    /// playback, view, file).
    #[expect(
        clippy::too_many_lines,
        reason = "the palette's commands, group by group"
    )]
    fn palette_commands(&self) -> Vec<PaletteCommand> {
        let mut out = Vec::new();
        let c = |id: String, label: String, group, icon, shortcut| PaletteCommand {
            id,
            label,
            group,
            icon,
            shortcut,
        };
        if let Some(film) = &self.film {
            for (marker, (i, _)) in film.session.markers().iter().enumerate() {
                let s = &film.session.suggestions[*i];
                let label: String = s.text().chars().take(72).collect();
                let icon = if matches!(s.source, Source::Director { .. }) {
                    "sparkle"
                } else {
                    "warning"
                };
                out.push(c(format!("card:{marker}"), label, "Öneriler", icon, &[]));
            }
            let e = &film.session.editor;
            if e.can_undo() {
                out.push(c(
                    "undo".into(),
                    "Geri al".into(),
                    "Düzenle",
                    "undo",
                    &["⌘", "Z"],
                ));
            }
            if e.can_redo() {
                out.push(c(
                    "redo".into(),
                    "Yinele".into(),
                    "Düzenle",
                    "undo",
                    &["⇧", "⌘", "Z"],
                ));
            }
            let playing = film.playback.playing();
            out.push(c(
                "play".into(),
                if playing { "Durdur" } else { "Oynat" }.into(),
                "Oynat",
                if playing { "pause" } else { "play" },
                &["␣"],
            ));
            out.push(c(
                "start".into(),
                "Başa dön".into(),
                "Oynat",
                "start",
                &["↖"],
            ));
            out.push(c(
                "tints".into(),
                if self.role_tints {
                    "Rol tonlarını kapat"
                } else {
                    "Rol tonlarını aç"
                }
                .into(),
                "Görünüm",
                "media",
                &[],
            ));
            for g in Ground::ALL {
                out.push(c(
                    format!("ground:{}", g.name()),
                    format!("Tuval zemini: {}", g.label().to_lowercase()),
                    "Görünüm",
                    "shape",
                    &[],
                ));
            }
            out.push(c(
                "zoom-in".into(),
                "Yakınlaştır".into(),
                "Görünüm",
                "plus",
                &["⌘", "+"],
            ));
            out.push(c(
                "zoom-out".into(),
                "Uzaklaştır".into(),
                "Görünüm",
                "minus",
                &["⌘", "−"],
            ));
            out.push(c(
                "fit".into(),
                "Sığdır".into(),
                "Görünüm",
                "search",
                &["⇧", "1"],
            ));
            out.push(c(
                "hundred".into(),
                "%100".into(),
                "Görünüm",
                "search",
                &["⌘", "0"],
            ));
            out.push(c(
                "pixels".into(),
                "Piksel piksel".into(),
                "Görünüm",
                "search",
                &[],
            ));
            out.push(c(
                "assets".into(),
                "Varlık ekle…".into(),
                "Dosya",
                "plus",
                &[],
            ));
            if film.session.package.is_some() {
                out.push(c(
                    "version".into(),
                    "Sürüm olarak işaretle".into(),
                    "Dosya",
                    "check",
                    &[],
                ));
                for v in film.session.versions.iter().rev() {
                    out.push(c(
                        format!("look:{}", v.name),
                        format!("Önce/sonra: {}", v.name),
                        "Sürümler",
                        "scenes",
                        &[],
                    ));
                }
            }
            if film.session.last.is_some() {
                out.push(c(
                    "compare-last".into(),
                    "Önce/sonra: son düzenleme".into(),
                    "Düzenle",
                    "scenes",
                    &[],
                ));
            }
            out.push(c(
                "hash-report".into(),
                "Hash raporu…".into(),
                "Dosya",
                "check",
                &[],
            ));
            out.push(c(
                "sidebar".into(),
                if self.panels.sidebar {
                    "Kenar çubuğunu gizle"
                } else {
                    "Kenar çubuğunu göster"
                }
                .into(),
                "Görünüm",
                "sidebar",
                &["⌃", "⌘", "S"],
            ));
            out.push(c(
                "inspector".into(),
                if self.panels.inspector {
                    "Özellikleri gizle"
                } else {
                    "Özellikleri göster"
                }
                .into(),
                "Görünüm",
                "sidebar",
                &["⌥", "⌘", "I"],
            ));
            out.push(c(
                "save-as".into(),
                "Paket olarak kaydet…".into(),
                "Dosya",
                "media",
                &["⇧", "⌘", "S"],
            ));
        }
        out.push(c(
            "open".into(),
            "Belge aç…".into(),
            "Dosya",
            "scenes",
            &["⌘", "O"],
        ));
        if self.film.is_some() && self.director.off().is_none() && self.director.asking().is_none()
        {
            // Its row comes from the query when no command matches it (§14.3).
            out.push(c(
                chrome::ASK.into(),
                "Yönetmene sor".into(),
                "Yönetmen",
                "sparkle",
                &[],
            ));
        }
        out
    }

    /// Runs a command by its id: a palette row's, a menu item's.
    pub(super) fn run(&mut self, id: &str, now: f64) {
        use crate::bridge::Command as C;
        if let Some(marker) = id
            .strip_prefix("card:")
            .and_then(|n| n.parse::<usize>().ok())
        {
            self.open_card(marker, now);
            return;
        }
        if let Some(g) = id.strip_prefix("ground:").and_then(Ground::of) {
            self.canvas.ground = g;
            self.dirty = true;
            return;
        }
        if let Some(name) = id.strip_prefix("look:") {
            self.compare_version(name);
            return;
        }
        if let Some(words) = id.strip_prefix(chrome::ASK) {
            if words.is_empty() {
                self.focus_director();
            } else {
                self.ask_director(words);
            }
            return;
        }
        match id {
            "undo" => self.handle(C::Undo),
            "redo" => self.handle(C::Redo),
            "play" => self.toggle_play(now),
            "start" => self.handle(C::Home),
            "end" => self.handle(C::End),
            "palette" => self.open_palette(now),
            "tints" => {
                self.role_tints = !self.role_tints;
                self.dirty = true;
            }
            "zoom-in" => self.zoom(1),
            "zoom-out" => self.zoom(-1),
            "fit" => self.zoom(0),
            "hundred" => self.zoom_to(Scale::hundred(self.view.scale())),
            "pixels" => self.zoom_to(Scale::Up(1)),
            "assets" => self.handle(C::AddAssetsDialog),
            "open" => self.handle(C::OpenDialog),
            "save" => self.save(),
            "save-as" => self.handle(C::SaveAs),
            "version" => self.handle(C::NameVersion { name: None }),
            "compare-last" => self.compare_last(),
            "hash-report" => self.prompt_report(),
            "sidebar" | "inspector" => self.toggle_panel(id),
            "quit" => self.leave(crate::leave::Leaving::Quit),
            "close" => self.leave(crate::leave::Leaving::Close),
            _ => {}
        }
    }

    /// What the child windows asked since the last tick.
    pub(super) fn act(&mut self, now: f64) {
        let actions = chrome::with(chrome::Chrome::drain).unwrap_or_default();
        for action in actions {
            crate::telemetry::event("ui", serde_json::json!({ "action": format!("{action:?}") }));
            match action {
                Action::Apply(i) => {
                    let reduced = self.reduced_motion;
                    if let Some(film) = &mut self.film
                        && !film.session.apply(i, reduced, now)
                    {
                        chrome::with(|c| c.close_card(now));
                    }
                }
                Action::Dismiss(i) => {
                    if let Some(film) = &mut self.film {
                        film.session.dismiss(i);
                    }
                }
                Action::Try(i) => {
                    if let Some(b) = self
                        .film
                        .as_ref()
                        .and_then(|f| f.session.suggestions.get(i))
                        .and_then(crate::session::Suggestion::branch)
                    {
                        self.try_suggestion(b);
                    }
                }
                Action::Run(id) => self.run(&id, now),
                Action::Choose(id) => {
                    if let Some(g) = Ground::of(&id) {
                        self.canvas.ground = g;
                    }
                }
            }
            self.dirty = true;
        }
    }
}
