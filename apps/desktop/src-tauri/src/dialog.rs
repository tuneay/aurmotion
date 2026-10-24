//! The native open panel (`NSOpenPanel`), as a sheet on the window: the document and its asset
//! files in one pick, or more asset files for the open document.

use std::path::PathBuf;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSModalResponseOK, NSOpenPanel, NSWindow};
use objc2_foundation::NSString;

/// Opens the panel on `window`; `done` gets the chosen paths, none if the user cancelled. Main
/// thread only.
pub(crate) fn pick(window: &NSWindow, message: &str, done: impl Fn(Vec<PathBuf>) + 'static) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setAllowsMultipleSelection(true);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(false);
    panel.setMessage(Some(&NSString::from_str(message)));
    panel.setPrompt(Some(&NSString::from_str("Aç")));
    let chosen = panel.clone();
    let handler = RcBlock::new(move |response: isize| {
        let mut paths = Vec::new();
        if response == NSModalResponseOK {
            for url in &chosen.URLs() {
                if let Some(path) = url.path() {
                    paths.push(PathBuf::from(path.to_string()));
                }
            }
        }
        done(paths);
    });
    panel.beginSheetModalForWindow_completionHandler(window, &handler);
}
