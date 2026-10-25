//! The channels (ADR 0028's kinds, their meaning ADR 0084): what a motion does to a layer goes
//! through the property its slot declares, and the property's channel says how values compose.
//!
//! | Channel | A value | Composes |
//! |---|---|---|
//! | `opacity` | 0–1 | multiplied |
//! | `translate` | `[x, y]` design px | added |
//! | `scale` | a factor about the layer's origin | multiplied |
//! | `rotate` | degrees, clockwise | added |
//! | `blur` | Gaussian σ, design px | variances added: σ = √(Σσ²) |
//! | `mask` | a [`Mask`] | one per layer |
//! | `color` | a mix between two tokens | the text's own runs |
//! | `content` | what is drawn | the primitive's own |
//!
//! A meaning may only write a property its slot (or the slot's enum symbol) declares, on the
//! channel declared for it: the reduced-motion rule (A3.5) reads the channels, so they must be
//! what moves.

use std::collections::BTreeMap;

use atelier_doc::Id;
use atelier_motion::Channel;

use crate::{EvalError, Mask};

/// The channels' values a layer's motions give it at one instant.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Effects {
    pub(crate) opacity: f64,
    pub(crate) translate: [f64; 2],
    pub(crate) scale: f64,
    pub(crate) rotate: f64,
    /// Σσ².
    pub(crate) variance: f64,
    pub(crate) mask: Option<Mask>,
}

impl Effects {
    pub(crate) const NONE: Effects = Effects {
        opacity: 1.0,
        translate: [0.0, 0.0],
        scale: 1.0,
        rotate: 0.0,
        variance: 0.0,
        mask: None,
    };

    /// The blur's σ.
    pub(crate) fn blur(&self) -> f64 {
        self.variance.sqrt()
    }
}

/// One motion's writes, checked against what its slot declares.
pub(crate) struct Writer<'a> {
    pub(crate) effects: &'a mut Effects,
    pub(crate) animates: &'a BTreeMap<&'a Id, Channel>,
    /// `nodes/<id>/motions/<slot>`, for errors.
    pub(crate) path: &'a str,
}

impl Writer<'_> {
    fn channel(&self, property: &str, want: Channel) -> Result<(), EvalError> {
        match self.animates.iter().find(|(p, _)| p.as_str() == property) {
            Some((_, &c)) if c == want => Ok(()),
            Some((_, &c)) => Err(EvalError::inconsistent(
                self.path,
                format!("{property} is declared {c:?}, written as {want:?}"),
            )),
            None => Err(EvalError::inconsistent(
                self.path,
                format!("{property} is not declared by the slot"),
            )),
        }
    }

    /// Whether the slot declares `property` on `channel`: a meaning that writes per glyph
    /// (a text's runs) asks first.
    pub(crate) fn declares(&self, property: &str, channel: Channel) -> Result<(), EvalError> {
        self.channel(property, channel)
    }

    pub(crate) fn opacity(&mut self, property: &str, v: f64) -> Result<(), EvalError> {
        self.channel(property, Channel::Opacity)?;
        self.effects.opacity *= v;
        Ok(())
    }

    pub(crate) fn translate(&mut self, property: &str, v: [f64; 2]) -> Result<(), EvalError> {
        self.channel(property, Channel::Translate)?;
        self.effects.translate[0] += v[0];
        self.effects.translate[1] += v[1];
        Ok(())
    }

    pub(crate) fn scale(&mut self, property: &str, v: f64) -> Result<(), EvalError> {
        self.channel(property, Channel::Scale)?;
        self.effects.scale *= v;
        Ok(())
    }

    pub(crate) fn rotate(&mut self, property: &str, degrees: f64) -> Result<(), EvalError> {
        self.channel(property, Channel::Rotate)?;
        self.effects.rotate += degrees;
        Ok(())
    }

    pub(crate) fn mask(&mut self, property: &str, mask: Mask) -> Result<(), EvalError> {
        self.channel(property, Channel::Mask)?;
        if self.effects.mask.is_some() {
            return Err(EvalError::inconsistent(
                self.path,
                "a layer takes one mask at a time",
            ));
        }
        self.effects.mask = Some(mask);
        Ok(())
    }
}
