//! The director's panel (ADR 0098–0099): asking the brain on the current state (click and say,
//! the feel sliders), its answer as suggestion branches, a suggestion tried beside the current
//! state with the curtain, taken whole or in part through the director moment, or turned down.
//! The brain runs on the director's own thread; its reply comes back to the main thread.

use serde_json::json;

use super::{Shell, with};
use crate::brain::{Answer, Ask, BrainReply, BrainRequest, FeelStep, Unreached, steps_words};
use crate::bridge::{
    AskingView, ChangeView, CostView, DirectorView, FramesView, PlaceView, ProblemView,
    SuggestionView,
};
use crate::proof::Proof;
use crate::session::Session;
use crate::suggest::{Decision, Origin, SuggestionBranch};
use crate::telemetry;
use atelier_doc::StateHash;

/// A feel request in words: `daha sakin (biraz), daha premium (belirgin) · sh02`.
fn feel_words(feels: &[FeelStep], scope: &str) -> String {
    let parts: Vec<String> = feels
        .iter()
        .map(|f| format!("{} ({})", f.feel.words(), steps_words(f.steps)))
        .collect();
    let on = if scope == "film" {
        "bütün film".to_owned()
    } else {
        format!("sahne {scope}")
    };
    format!("{} · {on}", parts.join(", "))
}

/// A proof as the panel counts it.
fn frames_of(proof: Option<&Proof>, done: usize, total: usize) -> FramesView {
    match proof {
        Some(p) => FramesView::Ready {
            changed: p.changed,
            unchanged: p.unchanged,
            outside: p.mismatched,
        },
        None => FramesView::Computing { done, total },
    }
}

/// Frames hashed of the current state and of `state`, and how many both have.
fn progress(s: &Session, state: StateHash) -> (usize, usize) {
    [s.state, state]
        .iter()
        .filter_map(|k| s.hashes.get(k))
        .fold((0, 0), |(d, n), h| {
            (d + h.done(), n + h.frames.clone().count())
        })
}

/// Suggestion branch `i` as the panels list it: its changes with the frames each would change
/// while it is tried (`proofs`: every change, then each alone).
fn suggestion_view(
    s: &Session,
    proofs: Option<&(Option<Proof>, Vec<Option<Proof>>)>,
    i: usize,
    b: &SuggestionBranch,
) -> SuggestionView {
    let trying = s.trying.as_ref().filter(|t| t.branch == i).and(proofs);
    let over = b.over.as_ref();
    let open = b.decision == Decision::Open;
    let refused = open
        .then(|| over.and_then(|o| o.head.as_ref().err().cloned()))
        .flatten();
    let frames = match (trying, s.compare.as_ref()) {
        (Some((head, _)), Some(c)) => {
            let (done, total) = progress(s, c.before);
            frames_of(head.as_ref(), done, total)
        }
        _ => FramesView::Unmeasured,
    };
    let taken: &[usize] = match &b.decision {
        Decision::Taken { pieces, .. } => pieces,
        _ => &[],
    };
    let changes = b
        .pieces
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let frames = match (open, over.and_then(|o| o.alone.get(k)), trying) {
                (true, Some(Err(why)), _) => FramesView::Refused { text: why.clone() },
                (true, Some(Ok((state, _))), Some((_, alone))) => {
                    let (done, total) = progress(s, *state);
                    frames_of(alone.get(k).and_then(Option::as_ref), done, total)
                }
                _ => FramesView::Unmeasured,
            };
            ChangeView {
                label: p.label.clone(),
                taken: taken.contains(&k),
                frames,
            }
        })
        .collect();
    let (source, ask, alternative, cost) = match &b.origin {
        Origin::Critique { .. } => ("critique", None, false, None),
        Origin::Director {
            ask,
            alternative,
            cost,
            ..
        } => (
            "director",
            Some(ask.clone()),
            *alternative,
            (!*alternative).then(|| CostView {
                usd: cost.usd,
                seconds: cost.ms / 1e3,
                calls: cost.calls,
                tokens: cost.input_tokens
                    + cost.output_tokens
                    + cost.cache_read_tokens
                    + cost.cache_write_tokens,
            }),
        ),
    };
    SuggestionView {
        index: i,
        title: b.title.clone(),
        source: source.into(),
        ask,
        alternative,
        status: b.decision.status(b.pieces.len()).into(),
        trying: trying.is_some(),
        refused,
        frames,
        changes,
        cost,
    }
}

impl Shell {
    /// Click and say: the user's words, at the playhead and the selected layer.
    pub(super) fn ask_director(&mut self, words: &str) {
        let words = words.trim();
        if words.is_empty() {
            return;
        }
        self.send_ask(
            Ask::Say {
                words: words.to_owned(),
            },
            words,
        );
    }

    /// The feel sliders: each feel moved 1–3 steps, on the film or one scene. A feel and its
    /// opposite at once ask for nothing.
    pub(super) fn ask_feel(&mut self, feels: Vec<FeelStep>, scope: String) {
        use crate::brain::Feel;
        let feels: Vec<FeelStep> = feels
            .into_iter()
            .filter(|f| f.steps > 0)
            .map(|f| FeelStep {
                steps: f.steps.min(3),
                ..f
            })
            .collect();
        if feels.is_empty() {
            return;
        }
        let has = |feel: Feel| feels.iter().any(|f| f.feel == feel);
        if has(Feel::Energetic) && has(Feel::Calm) {
            self.projection.error = Some(ProblemView::said(
                "Daha enerjik ve daha sakin birbirinin tersi; birini seç.",
            ));
            self.dirty = true;
            return;
        }
        let words = feel_words(&feels, &scope);
        self.send_ask(Ask::Feel { feels, scope }, &words);
    }

    fn send_ask(&mut self, ask: Ask, words: &str) {
        let Some(film) = &mut self.film else {
            return;
        };
        if let Some(why) = self.director.off() {
            self.projection.error = Some(ProblemView::said(why));
            self.dirty = true;
            return;
        }
        let frame = film.shown();
        match film.session.ask(ask, words, frame) {
            Ok(request) => {
                telemetry::event(
                    "director_ask",
                    json!({
                        "id": request.id,
                        "words": words,
                        "frame": frame,
                        "layer": request.place.layer,
                        "state": request.state,
                    }),
                );
                if !self.director.ask(request) {
                    film.session.forget_request();
                    self.projection.error = Some(ProblemView::said("Yönetmen şu an meşgul."));
                }
                self.projection.director.said = None;
            }
            Err(why) => self.projection.error = Some(ProblemView::said(why)),
        }
        self.dirty = true;
    }

    /// Shows the director's box: the side panel opens on its tab and the box takes the
    /// keyboard (the palette's "Yönetmene sor").
    pub(super) fn focus_director(&mut self) {
        if !self.panels.sidebar {
            self.toggle_panel("sidebar");
        }
        self.projection.director.focus += 1;
        self.dirty = true;
    }

    /// Stops the request on its way: the brain is stopped, its answer is not taken.
    pub(super) fn stop_asking(&mut self) {
        self.director.stop();
        if let Some(film) = &mut self.film {
            film.session.forget_request();
        }
        self.dirty = true;
    }

    /// The director's replies that came since the last look: each answer becomes suggestion
    /// branches, the most likely of them tried beside the current state at once.
    pub(super) fn director_replied(&mut self) {
        for (request, reply, ms) in self.director.poll() {
            self.take_reply(&request, reply, ms);
        }
        self.dirty = true;
    }

    fn take_reply(
        &mut self,
        request: &BrainRequest,
        reply: Result<BrainReply, Unreached>,
        ms: f64,
    ) {
        let Some(film) = &mut self.film else {
            return;
        };
        if film
            .session
            .asked
            .as_ref()
            .is_none_or(|a| a.request.id != request.id)
        {
            // Stopped, or the film it was for is closed.
            telemetry::event("director_dropped", json!({ "id": request.id, "ms": ms }));
            return;
        }
        let reply = match reply {
            Ok(r) => r,
            Err(e) => {
                film.session.forget_request();
                telemetry::event(
                    "director_answer",
                    json!({ "id": request.id, "ms": ms, "error": e.words }),
                );
                self.projection.error = Some(ProblemView::new(e.words, e.detail));
                return;
            }
        };
        let cost = reply.cost.clone();
        let mut event = json!({
            "id": request.id,
            "ms": ms,
            "brain_ms": cost.ms,
            "calls": cost.calls,
            "usd": cost.usd,
            "input_tokens": cost.input_tokens,
            "output_tokens": cost.output_tokens,
            "cache_read_tokens": cost.cache_read_tokens,
            "cache_write_tokens": cost.cache_write_tokens,
        });
        match reply.answer {
            Answer::Proposed { proposals } => {
                let readings = proposals.len();
                let started = Self::now();
                match film.session.answer(&request.id, proposals, &cost) {
                    Ok(made) => {
                        event["readings"] = json!(readings);
                        event["branches"] = json!(made.len());
                        event["changes"] = json!(
                            made.iter()
                                .map(|&b| film.session.branches[b].pieces.len())
                                .collect::<Vec<_>>()
                        );
                        event["branch_ms"] = json!((Self::now() - started) * 1e3);
                        if let Some(&first) = made.first() {
                            self.try_suggestion(first);
                        }
                        self.projection.error = None;
                    }
                    Err(why) => {
                        event["refused"] = json!(why);
                        self.projection.error = Some(ProblemView::new(
                            "Yönetmenin önerisi kabul hattından geçmedi; belge değişmedi.",
                            why,
                        ));
                    }
                }
            }
            Answer::Declined { words } => {
                film.session.forget_request();
                event["declined"] = json!(words);
                self.projection.director.said = Some(words);
            }
            Answer::Failed { words, detail } => {
                film.session.forget_request();
                event["failed"] = json!(words);
                self.projection.error = Some(ProblemView::new(words, detail));
            }
        }
        telemetry::event("director_answer", event);
    }

    /// Puts suggestion `b` beside the current state; the side panel opens on it if it was
    /// hidden: the user asked to see it.
    pub(super) fn try_suggestion(&mut self, b: usize) {
        let Some(film) = &mut self.film else {
            return;
        };
        let started = Self::now();
        match film.session.try_branch(b) {
            Ok(()) => {
                film.compare_asked = Some(Self::now());
                film.compare_uploaded = None;
                film.trying_since = Some((b, started));
                telemetry::event(
                    "suggestion_try",
                    json!({ "branch": b, "ms": (Self::now() - started) * 1e3 }),
                );
                if !self.panels.sidebar {
                    self.toggle_panel("sidebar");
                }
                self.projection.error = None;
            }
            Err(why) => self.projection.error = Some(ProblemView::said(why)),
        }
        self.dirty = true;
    }

    /// Takes `changes` of suggestion `b` through the director moment (`tasarim-sistemi.md`
    /// §3.3): the moment's third step logs them.
    pub(super) fn take_suggestion(&mut self, b: usize, changes: Vec<usize>) {
        let reduced = self.reduced_motion;
        let now = Self::now();
        let Some(film) = &mut self.film else {
            return;
        };
        let Some(i) = film.session.suggestion_of(b) else {
            return;
        };
        let all = film.session.branches.get(b).map_or(0, |s| s.pieces.len());
        let pieces = (changes.len() != all).then_some(changes);
        if film.session.apply_some(i, pieces, reduced, now) {
            telemetry::event("suggestion_take", json!({ "branch": b, "at": now }));
        } else {
            self.projection.error = Some(ProblemView::said(
                "Bu öneri şimdiki durumda alınamıyor; listede nedeni yazıyor.",
            ));
        }
        self.dirty = true;
    }

    /// Turns suggestion `b` down.
    pub(super) fn reject_suggestion(&mut self, b: usize) {
        if let Some(film) = &mut self.film {
            film.session.reject_branch(b);
            film.compare_uploaded = None;
            telemetry::event("suggestion_reject", json!({ "branch": b }));
        }
        self.dirty = true;
    }

    /// The director as the panels see it.
    pub(super) fn director_view(&self) -> DirectorView {
        let off = self.director.off().map(str::to_owned);
        let Some(film) = &self.film else {
            return DirectorView {
                off,
                focus: self.projection.director.focus,
                ..DirectorView::default()
            };
        };
        let s = &film.session;
        let frame = film.shown();
        let asking = s
            .asked
            .as_ref()
            .zip(self.director.asking())
            .map(|(a, (_, secs))| AskingView {
                words: a.words.clone(),
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "whole seconds of a request, far below u64's range"
                )]
                seconds: secs.floor() as u64,
            });
        let proofs = s.trying_proofs();
        let suggestions = s
            .branches
            .iter()
            .enumerate()
            .rev()
            .map(|(i, b)| suggestion_view(s, proofs.as_ref(), i, b))
            .collect();
        DirectorView {
            off,
            asking,
            place: PlaceView {
                layer: s.selected.clone(),
                frame,
                scene: s.place_scene(frame),
            },
            suggestions,
            said: self.projection.director.said.clone(),
            focus: self.projection.director.focus,
        }
    }

    /// Logs how long a tried suggestion's proof took, once every frame it needs is hashed.
    pub(super) fn log_trying(&mut self) {
        let Some(film) = &mut self.film else {
            return;
        };
        let Some((b, since)) = film.trying_since else {
            return;
        };
        let Some((head, alone)) = film.session.trying_proofs() else {
            return;
        };
        let done = head.is_some()
            && film.session.trying.as_ref().is_some_and(|t| {
                t.alone
                    .iter()
                    .zip(&alone)
                    .all(|(a, p)| a.is_none() || p.is_some())
            });
        if done {
            film.trying_since = None;
            telemetry::event(
                "suggestion_proof",
                json!({
                    "branch": b,
                    "ms": (Self::now() - since) * 1e3,
                    "changed": head.as_ref().map(|p| p.changed),
                    "unchanged": head.as_ref().map(|p| p.unchanged),
                    "outside": head.as_ref().map(|p| p.mismatched),
                    "pieces": alone.iter().map(|p| p.as_ref().map(|p| p.changed)).collect::<Vec<_>>(),
                }),
            );
        }
    }
}

/// The director's reply came: taken on the main thread, whether or not the display link ticks.
pub(crate) fn replied() {
    with(Shell::director_replied);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Feel;

    #[test]
    fn a_feel_request_is_said_in_words() {
        let feels = [
            FeelStep {
                feel: Feel::Calm,
                steps: 1,
            },
            FeelStep {
                feel: Feel::Premium,
                steps: 2,
            },
        ];
        assert_eq!(
            feel_words(&feels, "film"),
            "daha sakin (biraz), daha premium (belirgin) · bütün film"
        );
        assert_eq!(
            feel_words(&feels[..1], "sh02"),
            "daha sakin (biraz) · sahne sh02"
        );
    }
}
