//! Input posted through the app's own event queue, for the measurements (ADR 0093): a drag on
//! a layer, clicks on the canvas, arrow keys. Each is an `NSEvent` stamped with the
//! presentation clock's time and posted to `NSApplication`; `AppKit` dispatches it as it does a
//! person's (`sendEvent:`, the window, the surface's own handler), so the measurement covers
//! the app's whole path from the event to the photon. It does not cover the HID system's and
//! the window server's delivery before the app's queue: the founder's hand does. The tour's
//! keys (⌘Q, ⌘+, esc…) go the same way, to the key window: a menu's key equivalent, an alert's.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSButton, NSEvent, NSEventModifierFlags, NSEventType, NSView};
use objc2_foundation::NSString;
use serde_json::json;

use super::Shell;
use crate::telemetry;

/// How often a posted click or key comes, seconds: slower than any key repeat and twice the
/// time the drawables skip the refresh after an input, so each is a lone input with the app at
/// rest in between (ADR 0091 §2's question).
const EVERY_S: f64 = 0.5;

/// The posted input's state.
#[derive(Default)]
pub(super) struct Posting {
    /// The drag's press, top-left points, once it is down.
    pressed: Option<[f64; 2]>,
    /// When the last click or key was posted.
    last: f64,
    /// Inputs posted, for the event numbers and the alternation.
    n: isize,
}

impl Shell {
    fn post(&self, kind: NSEventType, x: f64, y: f64, n: isize) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let at = self.view.window_point(x, y);
        let pressure = if kind == NSEventType::LeftMouseUp {
            0.0
        } else {
            1.0
        };
        let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind,
            at,
            NSEventModifierFlags::empty(),
            telemetry::now(),
            self.ns_window.windowNumber(),
            None,
            n,
            1,
            pressure,
        );
        if let Some(event) = event {
            NSApplication::sharedApplication(mtm).postEvent_atStart(&event, false);
        }
    }

    fn post_key(&self, chars: &str, code: u16) {
        self.post_key_with(chars, code, NSEventModifierFlags::empty());
    }

    /// A key with `flags` to the sheet on the window if there is one (the question, the save
    /// panel), otherwise to the key window.
    fn post_key_with(&self, chars: &str, code: u16, flags: NSEventModifierFlags) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let app = NSApplication::sharedApplication(mtm);
        let window = self
            .ns_window
            .attachedSheet()
            .or_else(|| app.keyWindow())
            .map_or_else(|| self.ns_window.windowNumber(), |w| w.windowNumber());
        let chars = NSString::from_str(chars);
        for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
            let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                kind,
                objc2_foundation::NSPoint::ZERO,
                flags,
                telemetry::now(),
                window,
                None,
                &chars,
                &chars,
                false,
                code,
            );
            if let Some(event) = event {
                NSApplication::sharedApplication(mtm).postEvent_atStart(&event, false);
            }
        }
    }

    /// The tour's key `name` through the event queue: `cmd-q`, `cmd-w`, `cmd-z`, `cmd-plus`,
    /// `cmd-minus`, `cmd-0`, `esc`, `return`. `false` for another name.
    pub(super) fn post_named_key(&self, name: &str) -> bool {
        let cmd = NSEventModifierFlags::Command;
        let none = NSEventModifierFlags::empty();
        // The characters and the `kVK_*` codes of a US layout.
        let (chars, code, flags) = match name {
            "cmd-q" => ("q", 12, cmd),
            "cmd-w" => ("w", 13, cmd),
            "cmd-z" => ("z", 6, cmd),
            "cmd-plus" => ("=", 24, cmd),
            "cmd-minus" => ("-", 27, cmd),
            "cmd-0" => ("0", 29, cmd),
            "esc" => ("\u{1b}", 53, none),
            "return" => ("\r", 36, none),
            _ => return false,
        };
        telemetry::event("posted", json!({ "key": name }));
        self.post_key_with(chars, code, flags);
        true
    }

    /// Clicks the button titled `title` on the window's sheet (the question's alert) through
    /// the event queue, in the middle of its frame: `false` when there is no such sheet or
    /// button. A posted click comes in outside the shell's turn, as a person's does; pressing
    /// the button from here would answer while the shell is busy, and the answer would be lost.
    pub(super) fn press_sheet_button(&self, title: &str) -> bool {
        fn find(view: &NSView, title: &str) -> Option<Retained<NSButton>> {
            for sub in &view.subviews() {
                if let Some(button) = sub.downcast_ref::<NSButton>()
                    && button.title().to_string() == title
                {
                    return Some(Retained::from(button));
                }
                if let Some(button) = find(&sub, title) {
                    return Some(button);
                }
            }
            None
        }
        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        let Some(sheet) = self.ns_window.attachedSheet() else {
            return false;
        };
        let Some(button) = sheet.contentView().and_then(|c| find(&c, title)) else {
            return false;
        };
        let frame = button.convertRect_toView(button.bounds(), None);
        let at = objc2_foundation::NSPoint::new(
            frame.origin.x + frame.size.width / 2.0,
            frame.origin.y + frame.size.height / 2.0,
        );
        telemetry::event("posted", json!({ "button": title }));
        for (n, kind) in [
            (1, NSEventType::LeftMouseDown),
            (2, NSEventType::LeftMouseUp),
        ] {
            let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                kind,
                at,
                NSEventModifierFlags::empty(),
                telemetry::now(),
                sheet.windowNumber(),
                None,
                n,
                1,
                if kind == NSEventType::LeftMouseUp { 0.0 } else { 1.0 },
            );
            if let Some(event) = event {
                NSApplication::sharedApplication(mtm).postEvent_atStart(&event, false);
            }
        }
        true
    }

    /// The scripted text tool: the tool is chosen, the sheet is pressed in its middle through
    /// the event queue, then the words come as the inspector sends them. `true` once sent.
    pub(super) fn post_text(&mut self, words: &str, elapsed: f64) -> bool {
        if elapsed == 0.0 {
            self.canvas.tool = crate::draw::Tool::Text;
            if let Some(sheet) = self.sheet {
                let scale = self.view.scale();
                #[expect(clippy::cast_precision_loss, reason = "device pixels, small")]
                let (x, y) = (
                    (sheet.film.x as f64 + sheet.film.w as f64 / 2.0) / scale,
                    (sheet.film.y as f64 + sheet.film.h as f64 / 3.0) / scale,
                );
                self.post(NSEventType::LeftMouseDown, x, y, 1);
                self.post(NSEventType::LeftMouseUp, x, y, 2);
            }
            return false;
        }
        if self.film.as_ref().is_some_and(|f| f.text_at.is_some()) {
            self.handle(crate::bridge::Command::InsertText {
                text: words.to_owned(),
            });
            return true;
        }
        elapsed > 5.0
    }

    /// A layer that moves and the middle of its ink, top-left points: the topmost one of the
    /// frame's bounds whose position is a parameter.
    fn movable(&self) -> Option<(String, [f64; 2])> {
        let film = self.film.as_ref()?;
        let sheet = self.sheet?;
        let bounds = film
            .session
            .bounds
            .as_ref()
            .filter(|b| b.state == film.session.state && b.frame == film.shown())?;
        let layer = bounds.layers.iter().rev().find(|l| {
            film.session.grip(&l.id).is_some_and(|g| g.moves())
                && l.rect[2] - l.rect[0] < f64::from(film.width)
        })?;
        let (scale, k) = (self.view.scale(), sheet.scale.pixels());
        let to_pt = |v: f64, origin: i64| {
            #[expect(clippy::cast_precision_loss, reason = "device pixels, small")]
            let o = origin as f64;
            (o + v * k) / scale
        };
        Some((
            layer.id.clone(),
            [
                to_pt(f64::midpoint(layer.rect[0], layer.rect[2]), sheet.film.x),
                to_pt(f64::midpoint(layer.rect[1], layer.rect[3]), sheet.film.y),
            ],
        ))
    }

    /// The scripted drag: a press on the first layer that moves, then one dragged event a tick
    /// on a circle around it, then the release. `true` once released.
    pub(super) fn post_drag(&mut self, elapsed: f64, seconds: f64) -> bool {
        let Some(origin) = self.script.post.pressed else {
            // Wait for the frame's bounds; the press selects the layer and takes it.
            if let Some((layer, at)) = self.movable() {
                telemetry::event("posted", json!({ "drag": layer }));
                self.post(NSEventType::LeftMouseDown, at[0], at[1], 1);
                self.script.post.pressed = Some(at);
            }
            return elapsed > seconds + 2.0;
        };
        let n = self.script.post.n + 2;
        self.script.post.n += 1;
        if elapsed >= seconds {
            self.post(NSEventType::LeftMouseUp, origin[0], origin[1], n);
            self.script.post = Posting::default();
            return true;
        }
        // A circle of `space.xl` a second: a slow, steady hand.
        let r = f64::from(atelier_tokens::space::XL);
        let phase = elapsed * std::f64::consts::TAU;
        self.post(
            NSEventType::LeftMouseDragged,
            origin[0] + r * phase.sin(),
            origin[1] + r * (1.0 - phase.cos()),
            n,
        );
        false
    }

    /// The scripted clicks: every [`EVERY_S`] a click, on a layer and on the ground in turn.
    pub(super) fn post_click(&mut self, elapsed: f64, seconds: f64, now: f64) -> bool {
        if elapsed >= seconds {
            self.script.post = Posting::default();
            return true;
        }
        if now - self.script.post.last < EVERY_S {
            return false;
        }
        let Some([x, y]) = self.click_target() else {
            return false;
        };
        let n = self.script.post.n * 2 + 1;
        self.post(NSEventType::LeftMouseDown, x, y, n);
        self.post(NSEventType::LeftMouseUp, x, y, n + 1);
        self.script.post.n += 1;
        self.script.post.last = now;
        false
    }

    /// The next click's target, top-left points: a layer and the ground in turn.
    fn click_target(&self) -> Option<[f64; 2]> {
        let sheet = self.sheet?;
        let scale = self.view.scale();
        if self.script.post.n % 2 == 0 {
            self.movable().map(|(_, at)| at)
        } else {
            // A film pixel in from the sheet's corner: the ground of the frame, no layer.
            #[expect(clippy::cast_precision_loss, reason = "device pixels, small")]
            Some([
                (sheet.film.x as f64 + sheet.scale.pixels()) / scale,
                (sheet.film.y as f64 + sheet.scale.pixels()) / scale,
            ])
        }
    }

    /// The scripted keys: every [`EVERY_S`] → or ← in turn, the surface holding the keyboard.
    pub(super) fn post_keys(&mut self, elapsed: f64, seconds: f64, now: f64) -> bool {
        if elapsed >= seconds {
            self.script.post = Posting::default();
            return true;
        }
        if elapsed == 0.0 {
            self.ns_window.makeFirstResponder(Some(&self.view));
        }
        if now - self.script.post.last < EVERY_S {
            return false;
        }
        // `kVK_RightArrow` and `kVK_LeftArrow`, as AppKit's private-use characters.
        if self.script.post.n % 2 == 0 {
            self.post_key("\u{f703}", 124);
        } else {
            self.post_key("\u{f702}", 123);
        }
        self.script.post.n += 1;
        self.script.post.last = now;
        false
    }
}
