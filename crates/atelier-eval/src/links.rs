//! Layers that change other layers at an instant (ADR 0085), read before any layer resolves:
//! - `word_swap@1`'s `bg_sync` ground takes the palette of the word shown (T13), on the frame
//!   the word changes.
//! - `mark@1`'s `push` parts its `target` sentence around it (T15): the words up to
//!   `split_after_word` move left by half the mark's growth, the rest right.

use std::collections::BTreeMap;

use atelier_doc::{Canvas, Document, Id, Node, PropValue, TokenId};

use crate::channel::Effects;
use crate::clock::Clock;
use crate::{EvalError, Parting, motion, primitive, text};

/// What the instant's linking layers do to others.
#[derive(Default)]
pub(crate) struct Links {
    /// A ground's palette while a word swap drives it: ground id → palette token.
    pub(crate) palettes: BTreeMap<Id, TokenId>,
    /// A sentence parted by a mark: text id → its parting.
    pub(crate) pushes: BTreeMap<Id, Push>,
}

/// A sentence parted around a growing mark.
pub(crate) struct Push {
    /// How many words stay left.
    after_word: usize,
    /// The mark's center, canvas x.
    center: f64,
    /// The mark's width now, canvas px.
    width: f64,
    /// The push's progress.
    amount: f64,
}

impl Links {
    /// The links of the visible layers at the clock's instant.
    pub(crate) fn of(
        doc: &Document,
        clock: &Clock<'_>,
        visible: &[&Id],
        canvas: Canvas,
    ) -> Result<Links, EvalError> {
        let mut links = Links::default();
        for &id in visible {
            let Some(Node::Layer(layer)) = doc.nodes.get(id) else {
                continue;
            };
            let Some(contract) = atelier_motion::contract(layer.primitive.as_str()) else {
                continue;
            };
            match layer.primitive.as_str() {
                "word_swap@1" => {
                    let (Some(PropValue::Node(ground)), Some(PropValue::List(palettes))) =
                        (layer.props.get("bg_sync"), layer.props.get("palettes"))
                    else {
                        continue;
                    };
                    let timed = motion::timed(doc, clock, id, layer, contract)?;
                    let tempo = primitive::film(doc)?.tempo.as_ref();
                    let mut scratch = Effects::NONE;
                    let swap = text::swap(
                        id,
                        layer,
                        &timed,
                        clock,
                        tempo,
                        primitive::real(canvas.height_px),
                        &mut scratch,
                    )?;
                    if let Some(PropValue::Token(palette)) = palettes.get(swap.word) {
                        links.palettes.insert(ground.clone(), palette.clone());
                    }
                }
                "mark@1" => {
                    let Some(push) = layer.motions.get("push") else {
                        continue;
                    };
                    let (
                        Some(PropValue::Node(target)),
                        Some(PropValue::Int(after)),
                        Some(PropValue::Px(to)),
                        Some(PropValue::Px(size)),
                        Some(PropValue::Milli(scale)),
                    ) = (
                        push.props.get("target"),
                        push.props.get("split_after_word"),
                        push.props.get("to_size"),
                        layer.props.get("size"),
                        layer.props.get("scale"),
                    )
                    else {
                        continue;
                    };
                    let timed = motion::timed(doc, clock, id, layer, contract)?;
                    let Some(m) = timed.iter().find(|m| m.slot.as_str() == "push") else {
                        continue;
                    };
                    let p = m.at(clock, motion::hold(m, &timed));
                    if p == 0.0 {
                        continue;
                    }
                    let (size, to) = (primitive::real(*size), primitive::real(*to));
                    let center = text::anchor(doc, clock, id)?[0];
                    links.pushes.insert(
                        target.clone(),
                        Push {
                            after_word: usize::try_from(*after).unwrap_or(0),
                            center,
                            width: (size + (to - size) * p) * primitive::real(*scale) / 1000.0,
                            amount: p,
                        },
                    );
                }
                _ => {}
            }
        }
        Ok(links)
    }
}

impl Push {
    /// The parting of `text`: its words up to `after_word` on the left.
    pub(crate) fn parting(&self, text: &str) -> Parting {
        let mut words = 0;
        let mut in_word = false;
        let mut split = text.len();
        for (i, c) in text.char_indices() {
            if c.is_whitespace() {
                if in_word {
                    words += 1;
                    if words == self.after_word {
                        split = i;
                        break;
                    }
                }
                in_word = false;
            } else {
                in_word = true;
            }
        }
        Parting {
            split,
            center: self.center,
            width: self.width,
            amount: self.amount,
        }
    }
}
