//! The frame hash and the hash report (ADR 0050): what the hash is of, checked by a decoder
//! that is not ours, and the proof an edit gives: the frames outside its scope keep their
//! hashes (FELSEFE, principle 7).

use std::process::Command;

use atelier_doc::parse_document;
use atelier_engine::{hash_report, render_still};
use atelier_render::{FRAME_HASH_CONTEXT, Renderer};

use crate::gates::tmp;
use crate::{MID_FADE, assets, document};

/// The frame hash is of the PNG's samples: FFmpeg decodes the PNG to 16-bit little-endian RGB,
/// and those bytes after the width and the height hash to the frame's hash. This is the
/// independent check `spec/05` §2 gives, with `b3sum --derive-key` in place of the crate.
#[test]
fn the_frame_hash_is_the_png_samples_after_the_size() {
    let mut renderer = Renderer::new().unwrap();
    let (frame, report) = render_still(&document(), MID_FADE, &assets(), &mut renderer).unwrap();
    assert_eq!(report.hashes, [frame.hash()]);
    assert_eq!(report.frames, [MID_FADE, MID_FADE + 1]);
    let png = tmp().join("hashed-frame.png");
    std::fs::write(&png, frame.png().unwrap()).unwrap();
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&png)
        .args(["-f", "rawvideo", "-pix_fmt", "rgb48le", "-"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut bytes = Vec::new();
    bytes.extend(frame.width.to_le_bytes());
    bytes.extend(frame.height.to_le_bytes());
    bytes.extend(&out.stdout);
    assert_eq!(
        blake3::derive_key(FRAME_HASH_CONTEXT, &bytes),
        frame.hash().0
    );
}

/// An edit to the fade's color changes the frames the fade is on and no other: the hash
/// report says which, and the frames before it keep their hashes.
#[test]
fn an_edit_changes_only_the_frames_in_its_scope() {
    let doc = document();
    let json = String::from_utf8(include_bytes!("first-frame.json").to_vec())
        .unwrap()
        .replace("\"#2f4bd8\"", "\"#d8322f\"");
    let edited = parse_document(json.as_bytes()).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let before = hash_report(&doc, 0..60, &assets(), &mut renderer).unwrap();
    let after = hash_report(&edited, 0..60, &assets(), &mut renderer).unwrap();
    assert_ne!(before.document, after.document, "a new state hash");
    // The fade runs over [42, 60): its first frame is at opacity 0 and draws nothing.
    let changed = before.changed(&after).unwrap();
    assert_eq!(changed, (43..60).collect::<Vec<i64>>());
    assert_eq!(before.hash(0), after.hash(0));
    let json = before.to_json().unwrap();
    assert!(json.contains(FRAME_HASH_CONTEXT), "{json}");
    assert!(json.contains(&before.hashes[0].to_string()));
    assert!(!before.render.os_build.is_empty() || !cfg!(target_os = "macos"));
    std::fs::write(tmp().join("first-film.hashes.json"), json).unwrap();
}
