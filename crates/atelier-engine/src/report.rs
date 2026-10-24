//! The hash report (ADR 0005, ADR 0050): every frame hash of a render with its determinism
//! constants, and the document they came from. The proof that pixels outside an edit's scope
//! did not change is two reports whose hashes agree there (FELSEFE, principle 7).

use atelier_doc::{Document, StateHash, canonical_bytes};
use atelier_render::{FRAME_HASH_CONTEXT, FrameHash, RenderRecord};
use serde::Serialize;

use crate::EngineError;

/// A render's frame hashes and the constants that made them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HashReport {
    /// The document's state hash (`spec/05` §1).
    pub document: String,
    /// The frames rendered, `[first, end)`.
    pub frames: [i64; 2],
    /// The frame hash's context string (`spec/05` §2).
    pub frame_hash: String,
    /// One hash per frame, in order.
    pub hashes: Vec<FrameHash>,
    /// The renderer's record. Its fonts are every frame's, merged.
    pub render: RenderRecord,
}

impl HashReport {
    pub(crate) fn new(
        doc: &Document,
        frames: [i64; 2],
        hashes: Vec<FrameHash>,
        render: RenderRecord,
    ) -> Result<HashReport, EngineError> {
        let canonical = canonical_bytes(doc)
            .map_err(|e| EngineError::Frames(format!("the document does not encode: {e:?}")))?;
        Ok(HashReport {
            document: StateHash::of(&canonical).to_string(),
            frames,
            frame_hash: FRAME_HASH_CONTEXT.into(),
            hashes,
            render,
        })
    }

    /// The frame `n`'s hash, if the report has it.
    #[must_use]
    pub fn hash(&self, n: i64) -> Option<FrameHash> {
        let i = usize::try_from(n.checked_sub(self.frames[0])?).ok()?;
        self.hashes.get(i).copied()
    }

    /// The frames whose hashes differ between two reports of the same range: what an edit
    /// changed. `None` when the ranges differ.
    #[must_use]
    pub fn changed(&self, other: &HashReport) -> Option<Vec<i64>> {
        (self.frames == other.frames).then(|| {
            (self.frames[0]..self.frames[1])
                .zip(self.hashes.iter().zip(&other.hashes))
                .filter(|(_, (a, b))| a != b)
                .map(|(n, _)| n)
                .collect()
        })
    }

    /// As pretty JSON, keys in byte order.
    ///
    /// # Errors
    ///
    /// A string the document's text rules refuse.
    pub fn to_json(&self) -> Result<String, EngineError> {
        atelier_doc::to_value(self)
            .map(|v| atelier_doc::encode_pretty(&v))
            .map_err(|e| EngineError::Frames(format!("hash report: {e:?}")))
    }
}
