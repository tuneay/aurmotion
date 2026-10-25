//! The frame cache: frames the engine rendered, kept as the codes the canvas uploads, under a
//! memory budget. A cached frame is the engine's frame; nothing is re-rendered for preview
//! (ADR 0068).

use std::collections::BTreeMap;
use std::sync::Arc;

use atelier_doc::StateHash;
use atelier_render::{FrameHash, RenderRecord};

/// One rendered frame as the canvas needs it.
#[derive(Clone, Debug)]
pub struct Cached {
    /// Which open document it belongs to; frames of a closed document are dropped.
    pub generation: u64,
    /// The document state it is a frame of: an edit makes a new state, its undo goes back to
    /// the old one, whose frames are still the same bits.
    pub state: StateHash,
    /// The frame number.
    pub n: i64,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `Frame::rgba16`: the codes, alpha full, rows top to bottom.
    pub texels: Arc<[u16]>,
    /// `Frame::hash`.
    pub hash: FrameHash,
    /// The render record of the frame.
    pub record: Arc<RenderRecord>,
    /// How long `render_frame` took, in milliseconds.
    pub render_ms: f64,
}

impl Cached {
    /// Bytes the texels take.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.texels.len() * 2
    }
}

/// The cache's budget: one gibibyte of texels, about six seconds of 1280 × 720 at 30 fps or
/// twenty 4K frames (ADR 0068). The report measures the resident size it leads to.
pub const BUDGET: usize = 1 << 30;

/// Frames by state and number, within [`BUDGET`]; frames of other states than the current one
/// go first, then the frames farthest from the playhead.
#[derive(Debug, Default)]
pub struct FrameCache {
    frames: BTreeMap<(StateHash, i64), Arc<Cached>>,
    bytes: usize,
    budget: usize,
}

impl FrameCache {
    /// An empty cache with [`BUDGET`].
    #[must_use]
    pub fn new() -> FrameCache {
        FrameCache::with_budget(BUDGET)
    }

    /// An empty cache with its own budget.
    #[must_use]
    pub fn with_budget(budget: usize) -> FrameCache {
        FrameCache {
            frames: BTreeMap::new(),
            bytes: 0,
            budget,
        }
    }

    /// Frame `n` of `state`, if cached.
    #[must_use]
    pub fn get(&self, state: StateHash, n: i64) -> Option<&Arc<Cached>> {
        self.frames.get(&(state, n))
    }

    /// Whether frame `n` of `state` is cached.
    #[must_use]
    pub fn has(&self, state: StateHash, n: i64) -> bool {
        self.frames.contains_key(&(state, n))
    }

    /// How many frames are cached.
    #[must_use]
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Whether nothing is cached.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Bytes held.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Keeps `frame`, evicting until the budget holds: first the frames of states other than
    /// `current`, then the frames of `current` farthest from `playhead`. A frame larger than the
    /// whole budget is kept alone.
    pub fn insert(&mut self, frame: Cached, current: StateHash, playhead: i64) {
        let key = (frame.state, frame.n);
        if let Some(old) = self.frames.remove(&key) {
            self.bytes -= old.bytes();
        }
        self.bytes += frame.bytes();
        self.frames.insert(key, Arc::new(frame));
        while self.bytes > self.budget && self.frames.len() > 1 {
            // Other states first (`false` sorts first), then the farthest from the playhead.
            let victim = self
                .frames
                .keys()
                .filter(|&&k| k != key)
                .min_by_key(|&&(state, n)| (state == current, -(n - playhead).abs()))
                .copied();
            let Some(k) = victim else {
                break;
            };
            if let Some(gone) = self.frames.remove(&k) {
                self.bytes -= gone.bytes();
            }
        }
    }

    /// Drops everything.
    pub fn clear(&mut self) {
        self.frames.clear();
        self.bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: StateHash = StateHash([1; 32]);
    const B: StateHash = StateHash([2; 32]);

    fn frame(n: i64, texels: usize) -> Cached {
        of(A, n, texels)
    }

    fn of(state: StateHash, n: i64, texels: usize) -> Cached {
        Cached {
            generation: 1,
            state,
            n,
            width: 1,
            height: 1,
            texels: vec![0; texels].into(),
            hash: FrameHash([0; 32]),
            record: Arc::new(record()),
            render_ms: 0.0,
        }
    }

    fn record() -> RenderRecord {
        RenderRecord {
            engine: String::new(),
            wgpu: String::new(),
            vector: String::new(),
            overlaps: String::new(),
            antialiasing: String::new(),
            shaders: String::new(),
            text: String::new(),
            code: String::new(),
            shutter: String::new(),
            grain: String::new(),
            fonts: Vec::new(),
            backend: String::new(),
            adapter: String::new(),
            vendor: 0,
            device: 0,
            device_type: String::new(),
            driver: String::new(),
            driver_info: String::new(),
            os: String::new(),
            os_build: String::new(),
            working_space: String::new(),
            output: String::new(),
        }
    }

    #[test]
    fn the_budget_evicts_the_frames_farthest_from_the_playhead() {
        // Each frame is 100 bytes; four fit.
        let mut cache = FrameCache::with_budget(400);
        for n in [0, 10, 20, 30] {
            cache.insert(frame(n, 50), A, 0);
        }
        assert_eq!(cache.len(), 4);
        assert_eq!(cache.bytes(), 400);
        // The playhead is at 12: frame 30 is farthest and goes; the new frame stays.
        cache.insert(frame(11, 50), A, 12);
        assert_eq!(cache.len(), 4);
        assert!(!cache.has(A, 30));
        assert!(cache.has(A, 11) && cache.has(A, 0));
        // Replacing a frame does not double count it.
        cache.insert(frame(11, 50), A, 12);
        assert_eq!(cache.bytes(), 400);
        // After an edit the old state's frames go first, the farthest of them first, before
        // any of the current state's.
        cache.insert(of(B, 0, 50), B, 12);
        assert!(cache.has(B, 0));
        assert!(!cache.has(A, 0), "the old state's farthest frame went");
        assert!(cache.has(A, 11) && cache.has(A, 10) && cache.has(A, 20));
        cache.insert(of(B, 1, 50), B, 12);
        assert!(cache.has(B, 0) && cache.has(B, 1) && !cache.has(A, 20));
        // A frame beyond the whole budget is kept alone.
        cache.insert(frame(5, 300), A, 5);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get(A, 5).unwrap().bytes(), 600);
        cache.clear();
        assert!(cache.is_empty());
        assert_eq!(cache.bytes(), 0);
    }
}
