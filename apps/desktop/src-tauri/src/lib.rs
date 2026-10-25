//! The desktop shell (A2.6, ADR 0067, ADR 0068): a Tauri 2 window whose canvas and timeline are
//! one native Metal surface the engine's frames are presented on, with React panels on a typed
//! bridge. This library holds what does not need the window: the bridge's types, film time,
//! the layout, the frame cache, the engine thread and the presenter. The macOS shell itself is
//! `shell`, built on macOS only; elsewhere the crate is its pure parts and the schema binary.
//!
//! Architecture: `docs/teknoloji-yigini.md` §3, `docs/tasarim-sistemi.md` §9 and §12.

#![cfg_attr(
    target_os = "macos",
    allow(
        unsafe_code,
        reason = "the shell crosses into AppKit, Core Animation and Metal (CLAUDE.md §5)"
    )
)]

pub mod account;
pub mod brain;
pub mod bridge;
pub mod cache;
pub mod direct;
pub mod draw;
pub mod edit;
pub mod engine;
pub mod host;
pub mod icons;
pub mod layout;
pub mod leave;
pub mod package;
pub mod present;
pub mod proof;
pub mod session;
pub mod suggest;
pub mod telemetry;
pub mod time;
pub mod tracks;

#[cfg(target_os = "macos")]
mod chrome;
#[cfg(target_os = "macos")]
mod compose;
#[cfg(target_os = "macos")]
mod dialog;
#[cfg(target_os = "macos")]
mod glyph;
#[cfg(target_os = "macos")]
pub mod shell;
#[cfg(target_os = "macos")]
pub mod snapshot;
#[cfg(target_os = "macos")]
mod text;
#[cfg(target_os = "macos")]
mod view;
