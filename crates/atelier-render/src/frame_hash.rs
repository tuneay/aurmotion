//! The frame hash (`spec/05` §2, ADR 0050) and the host's OS build, Metal's driver.

use std::fmt;

use serde::Serialize;

use crate::Frame;

/// The frame hash domain (`spec/05` §2: every hash kind has its own context string).
pub const FRAME_HASH_CONTEXT: &str = "atelier 2026-10-24 frame hash v1";

/// A frame's identity: BLAKE3 in [`FRAME_HASH_CONTEXT`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameHash(pub [u8; 32]);

impl fmt::Display for FrameHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl fmt::Debug for FrameHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for FrameHash {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl Frame {
    /// The frame's identity (ADR 0050): the codes it leaves the engine with, nothing before.
    ///
    /// Hashed: width and height as `u32` little endian, then the 16-bit RGB codes of
    /// [`Frame::rgb16`] as `u16` little endian, rows top to bottom. These are the PNG's samples
    /// and the encoder's input, so the same hash means the same PNG and the same video frame.
    #[must_use]
    pub fn hash(&self) -> FrameHash {
        let mut h = blake3::Hasher::new_derive_key(FRAME_HASH_CONTEXT);
        h.update(&self.width.to_le_bytes());
        h.update(&self.height.to_le_bytes());
        let codes: Vec<u8> = self.rgb16().iter().flat_map(|c| c.to_le_bytes()).collect();
        h.update(&codes);
        FrameHash(*h.finalize().as_bytes())
    }
}

/// The OS release and build the engine runs on: on Metal the driver is the OS, and it reports
/// no driver version of its own (ADR 0032, ADR 0050). Empty where neither can be read.
#[must_use]
pub fn os_build() -> String {
    if cfg!(target_os = "macos") {
        let Ok(plist) = std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist")
        else {
            return String::new();
        };
        let value = |key: &str| {
            let after = plist.split(&format!("<key>{key}</key>")).nth(1)?;
            let start = after.find("<string>")? + "<string>".len();
            let end = after.find("</string>")?;
            after.get(start..end).map(str::to_owned)
        };
        match (
            value("ProductName"),
            value("ProductVersion"),
            value("ProductBuildVersion"),
        ) {
            (Some(name), Some(version), Some(build)) => format!("{name} {version} ({build})"),
            _ => String::new(),
        }
    } else {
        std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|r| format!("{} {}", std::env::consts::OS, r.trim()))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(width: u32, height: u32, encoded: Vec<f32>) -> Frame {
        Frame {
            width,
            height,
            linear: vec![0.0; encoded.len()],
            encoded,
        }
    }

    #[test]
    fn the_hash_is_of_the_size_and_the_codes() {
        let a = frame(2, 1, vec![0.0, 0.5, 1.0, 1.0, 0.25, 0.0, 0.0, 1.0]);
        let mut h = blake3::Hasher::new_derive_key(FRAME_HASH_CONTEXT);
        h.update(&[2, 0, 0, 0, 1, 0, 0, 0]);
        for c in [0u16, 32768, 65535, 16384, 0, 0] {
            h.update(&c.to_le_bytes());
        }
        assert_eq!(a.hash().0, *h.finalize().as_bytes());
        // The same samples as one column: another frame.
        let b = frame(1, 2, a.encoded.clone());
        assert_ne!(a.hash(), b.hash());
        // What quantizes to the same codes is the same frame: the linear buffer is not hashed.
        let mut c = a.clone();
        c.linear[0] = 1.0;
        c.encoded[1] += 1e-7;
        assert_eq!(a.hash(), c.hash());
        assert_eq!(a.hash().to_string().len(), 64);
    }

    #[test]
    fn the_os_build_is_read_where_the_os_has_one() {
        let build = os_build();
        if cfg!(any(target_os = "macos", target_os = "linux")) {
            assert_ne!(build, "");
        }
        if cfg!(target_os = "macos") {
            assert!(
                build.starts_with("macOS ") && build.ends_with(')'),
                "{build}"
            );
        }
    }
}
