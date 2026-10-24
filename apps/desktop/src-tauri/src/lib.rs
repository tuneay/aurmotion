//! The desktop shell (A2.6, ADR 0067, ADR 0068): a Tauri 2 window whose canvas and timeline are
//! one native Metal surface the engine's frames are presented on, with React panels on a typed
//! bridge. This library holds what does not need the window: the bridge's types, film time,
//! the layout, the frame cache, the engine thread and the presenter. The macOS shell itself is
//! `shell`, built on macOS only; elsewhere the crate is its pure parts and the schema binary.
//!
//! Architecture: `docs/teknoloji-yigini.md` §3, `docs/tasarim-sistemi.md` §9 and §12.

pub mod bridge;
pub mod cache;
pub mod draw;
pub mod engine;
pub mod host;
pub mod layout;
pub mod present;
pub mod telemetry;
pub mod time;
