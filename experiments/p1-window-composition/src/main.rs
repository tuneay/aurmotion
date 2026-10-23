//! P1 spike: can one Tauri 2 window host a wgpu/Metal canvas and a React panel side by side
//! with no visible seam? See `docs/p1-pencere-kompozisyonu-raporu.md`.

mod canvas;
mod log;

use serde_json::{Value, json};
use tauri::Manager;

/// Telemetry from the web panel. Stamped on arrival with the native clock.
#[tauri::command]
fn log_event(kind: String, data: Value) {
    log::event(&format!("web_{kind}"), data);
}

/// Lets the web panel hand keyboard focus to the canvas.
#[tauri::command]
fn focus_canvas(app: tauri::AppHandle) {
    let _ = app.run_on_main_thread(canvas::focus);
}

fn main() {
    let path = log::open();
    log::event("start", json!({ "log": path.display().to_string() }));
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![log_event, focus_canvas])
        .setup(|app| {
            let window = app.get_webview_window("main").expect("main window");
            if std::env::var_os("P1_OPEN_POPOVER").is_some() {
                // Opens the HTML popover without OS input, for a z-order screenshot.
                let w = window.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    let _ = w.eval("document.querySelector('[data-name=popover]').click()");
                });
            }
            window.with_webview(|webview| {
                // SAFETY: Tauri runs this on the main thread with the window's own WKWebView and NSWindow.
                unsafe { canvas::install(webview.inner().cast(), webview.ns_window().cast()) };
            })?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("run tauri app");
}
