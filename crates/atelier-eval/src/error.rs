//! The evaluator's coded errors.

use std::fmt;

/// Why a frame could not be evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvalCode {
    /// The frame is outside the film's frames.
    FrameRange,
    /// The primitive has no evaluation meaning in the engine yet (`word_swap@1`).
    UnsupportedPrimitive,
    /// A code-backed primitive's module was refused: the message carries `atelier-code`'s code
    /// (ADR 0045).
    CodeRejected,
    /// A motion animates a channel that has no evaluation meaning yet.
    UnsupportedChannel,
    /// The asset is asked for but not provided: the render gate stays closed (`spec/02` §8).
    AssetNotProvided,
    /// The solution does not belong to the document, or the document skipped validation.
    Inconsistent,
}

impl EvalCode {
    /// The code as reports write it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            EvalCode::FrameRange => "frame_range",
            EvalCode::UnsupportedPrimitive => "unsupported_primitive",
            EvalCode::CodeRejected => "code_rejected",
            EvalCode::UnsupportedChannel => "unsupported_channel",
            EvalCode::AssetNotProvided => "asset_not_provided",
            EvalCode::Inconsistent => "inconsistent",
        }
    }
}

/// A coded error at a document path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalError {
    /// What went wrong.
    pub code: EvalCode,
    /// Where, as a document path (`spec/04` §3); `""` is the root.
    pub path: String,
    /// For people.
    pub message: String,
}

impl EvalError {
    pub(crate) fn new(code: EvalCode, path: impl Into<String>, message: impl Into<String>) -> Self {
        EvalError {
            code,
            path: path.into(),
            message: message.into(),
        }
    }

    pub(crate) fn inconsistent(path: impl Into<String>, message: impl Into<String>) -> Self {
        EvalError::new(EvalCode::Inconsistent, path, message)
    }
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} at '{}': {}",
            self.code.as_str(),
            self.path,
            self.message
        )
    }
}

impl std::error::Error for EvalError {}
