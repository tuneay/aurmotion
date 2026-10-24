//! Tauri's build step: the window config and the embedded panel (`apps/desktop/dist`). The
//! shell is macOS only (ADR 0007); elsewhere the crate is its pure parts and nothing is generated.

fn main() {
    #[cfg(target_os = "macos")]
    tauri_build::build();
}
