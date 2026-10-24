//! The host's clock. On macOS it is `CACurrentMediaTime`, the clock of `NSEvent.timestamp`
//! and `MTLDrawable.presentedTime`, so telemetry lines compare directly with them. Elsewhere a
//! monotonic clock from the process's start; the shell does not run there.

/// Seconds on the host's presentation clock.
#[cfg(not(target_os = "macos"))]
#[must_use]
pub fn now() -> f64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Seconds on the host's presentation clock.
#[cfg(target_os = "macos")]
#[must_use]
pub fn now() -> f64 {
    objc2_quartz_core::CACurrentMediaTime()
}
