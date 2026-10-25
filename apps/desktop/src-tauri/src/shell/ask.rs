//! The question before edits in memory are left (ADR 0093, `leave`): closing the window,
//! quitting (⌘Q, the menu's own item) and opening another document first ask a plain JSON
//! document with edits whether to save it as a package. The alert is a sheet on the window; a
//! package never asks, since it saved every record as it was accepted.

use serde_json::json;
use tauri::Manager;

use super::{Shell, with};
use crate::leave::{self, Answer, BUTTONS, Leaving, Next};
use crate::{dialog, telemetry};

impl Shell {
    /// Does `leaving` now, or once the question is answered when edits are only in memory.
    /// While a sheet is on the window (the question, the save panel it opened, an open panel)
    /// nothing happens: a second sheet would wait behind the first, and the save panel's answer
    /// already decides what comes next.
    pub(super) fn leave(&mut self, leaving: Leaving) {
        if self.asking || self.ns_window.attachedSheet().is_some() {
            telemetry::event("ui", json!({ "leave_while_sheet": format!("{leaving:?}") }));
            return;
        }
        let question = self
            .film
            .as_ref()
            .and_then(|f| leave::question(f.session.package.is_some(), f.session.editor.edits()));
        let Some(question) = question else {
            self.go(leaving);
            return;
        };
        self.asking = true;
        let name = self
            .film
            .as_ref()
            .map(|f| f.session.view.name.clone())
            .unwrap_or_default();
        telemetry::event("ui", json!({ "ask": format!("{leaving:?}") }));
        dialog::ask(
            &self.ns_window,
            &format!("«{name}» paket olarak kaydedilsin mi?"),
            &question,
            &BUTTONS,
            move |index| {
                let leaving = leaving.clone();
                with(|s| s.answered(leave::answer_of(index), leaving));
            },
        );
    }

    fn answered(&mut self, answer: Answer, leaving: Leaving) {
        self.asking = false;
        telemetry::event("ui", json!({ "answer": format!("{answer:?}") }));
        match leave::after(answer, leaving) {
            Next::Go(leaving) => self.go(leaving),
            Next::SaveThen(leaving) => {
                self.after_save = Some(leaving);
                self.prompt_save_as();
            }
            Next::Stay => {}
        }
    }

    /// Does it: the window closes (its close request lets it through this once), the app
    /// quits, or the other document opens.
    pub(super) fn go(&mut self, leaving: Leaving) {
        match leaving {
            Leaving::Close => {
                self.closing = true;
                let _ = self.window.close();
            }
            Leaving::Quit => {
                self.closing = true;
                self.window.app_handle().exit(0);
            }
            Leaving::Open(doc, assets) => self.open_now(doc, assets),
        }
    }

    /// The window was asked to close (its button, the menu, ⌘W): `true` when the shell keeps
    /// it open to ask first.
    pub(super) fn close_requested(&mut self) -> bool {
        if self.closing {
            return false;
        }
        let asks = self.film.as_ref().is_some_and(|f| {
            leave::question(f.session.package.is_some(), f.session.editor.edits()).is_some()
        });
        if asks {
            self.leave(Leaving::Close);
        }
        asks
    }
}
