//! The desktop app: `atelier-desktop [document.json [asset file…]]`.

use std::process::ExitCode;

#[cfg(target_os = "macos")]
fn main() -> ExitCode {
    atelier_desktop::shell::run();
    ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() -> ExitCode {
    use std::io::Write as _;
    let _ = writeln!(
        std::io::stderr(),
        "atelier-desktop: the shell runs on macOS (ADR 0007); this build holds its bridge and presenter only"
    );
    ExitCode::FAILURE
}
