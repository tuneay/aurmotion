//! The frame cache: frames the engine rendered, kept as the codes the canvas uploads, under a
//! memory budget. A cached frame is the engine's frame; nothing is re-rendered for preview
//! (ADR 0068).

use std::collections::BTreeMap;
use std::sync::Arc;

use atelier_render::{FrameHash, RenderRecord};

/// One rendered frame as the canvas needs it.
#[derive(Clone, Debug)]
pub struct Cached {
    /// Which open document it belongs to; frames of a closed document are dropped.
    pub generation: u64,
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

/// Frames by number, within [`BUDGET`]; the frames farthest from the playhead go first.
#[derive(Debug, Default)]
pub struct FrameCache {
    frames: BTreeMap<i64, Arc<Cached>>,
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

    /// The frame, if cached.
    #[must_use]
    pub fn get(&self, n: i64) -> Option<&Arc<Cached>> {
        self.frames.get(&n)
    }

    /// Whether frame `n` is cached.
    #[must_use]
    pub fn has(&self, n: i64) -> bool {
        self.frames.contains_key(&n)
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

    /// Keeps `frame`, evicting the frames farthest from `playhead` until the budget holds; a
    /// frame larger than the whole budget is kept alone.
    pub fn insert(&mut self, frame: Cached, playhead: i64) {
        let n = frame.n;
        if let Some(old) = self.frames.remove(&n) {
            self.bytes -= old.bytes();
        }
        self.bytes += frame.bytes();
        self.frames.insert(n, Arc::new(frame));
        while self.bytes > self.budget && self.frames.len() > 1 {
            let farthest = self
                .frames
                .keys()
                .filter(|&&k| k != n)
                .max_by_key(|&&k| (k - playhead).abs())
                .copied();
            let Some(k) = farthest else {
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

    fn frame(n: i64, texels: usize) -> Cached {
        Cached {
            generation: 1,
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
            cache.insert(frame(n, 50), 0);
        }
        assert_eq!(cache.len(), 4);
        assert_eq!(cache.bytes(), 400);
        // The playhead is at 12: frame 30 is farthest and goes; the new frame stays.
        cache.insert(frame(11, 50), 12);
        assert_eq!(cache.len(), 4);
        assert!(!cache.has(30));
        assert!(cache.has(11) && cache.has(0));
        // Replacing a frame does not double count it.
        cache.insert(frame(11, 50), 12);
        assert_eq!(cache.bytes(), 400);
        // A frame beyond the whole budget is kept alone.
        cache.insert(frame(5, 300), 5);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get(5).unwrap().bytes(), 600);
        cache.clear();
        assert!(cache.is_empty());
        assert_eq!(cache.bytes(), 0);
    }
}
