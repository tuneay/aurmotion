//! The native open and save panels (`NSOpenPanel`, `NSSavePanel`) and alert (`NSAlert`), as
//! sheets on the window: the document (a package folder or a JSON file) and its asset files in
//! one pick, more asset files for the open document, where a new project package or a hash
//! report goes, and the question before edits in memory are left.

use std::path::{Path, PathBuf};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSModalResponse, NSModalResponseOK, NSOpenPanel,
    NSSavePanel, NSWindow,
};
use objc2_foundation::{NSString, NSURL};

/// Opens the panel on `window`; `done` gets the chosen paths, none if the user cancelled.
/// `folders`: a folder can be chosen too (a project package is a folder until the packaged app
/// declares its type). Main thread only.
pub(crate) fn pick(
    window: &NSWindow,
    message: &str,
    folders: bool,
    done: impl Fn(Vec<PathBuf>) + 'static,
) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setAllowsMultipleSelection(true);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(folders);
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

/// Opens the save panel on `window` with `name` in `directory`; `done` gets the chosen path,
/// `None` if the user cancelled. The panel asks before replacing an existing item. Main thread
/// only.
pub(crate) fn save(
    window: &NSWindow,
    name: &str,
    directory: Option<&Path>,
    message: &str,
    done: impl Fn(Option<PathBuf>) + 'static,
) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let panel = NSSavePanel::savePanel(mtm);
    panel.setNameFieldStringValue(&NSString::from_str(name));
    panel.setMessage(Some(&NSString::from_str(message)));
    panel.setPrompt(Some(&NSString::from_str("Kaydet")));
    panel.setCanCreateDirectories(true);
    if let Some(dir) = directory {
        let url = NSURL::fileURLWithPath(&NSString::from_str(&dir.to_string_lossy()));
        panel.setDirectoryURL(Some(&url));
    }
    let chosen = panel.clone();
    let handler = RcBlock::new(move |response: isize| {
        let path = (response == NSModalResponseOK)
            .then(|| chosen.URL().and_then(|u| u.path()))
            .flatten()
            .map(|p| PathBuf::from(p.to_string()));
        done(path);
    });
    panel.beginSheetModalForWindow_completionHandler(window, &handler);
}

/// Asks `message` (and `informative` under it) in an alert sheet on `window` with `buttons`,
/// the first the default (↵), the last esc's; `done` gets the index of the button pressed.
/// Main thread only.
pub(crate) fn ask(
    window: &NSWindow,
    message: &str,
    informative: &str,
    buttons: &[&str],
    done: impl Fn(isize) + 'static,
) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(message));
    alert.setInformativeText(&NSString::from_str(informative));
    for (i, title) in buttons.iter().enumerate() {
        let button = alert.addButtonWithTitle(&NSString::from_str(title));
        if i + 1 == buttons.len() && i > 0 {
            button.setKeyEquivalent(&NSString::from_str("\u{1b}"));
        }
    }
    let handler = RcBlock::new(move |response: NSModalResponse| {
        done(response - NSAlertFirstButtonReturn);
    });
    alert.beginSheetModalForWindow_completionHandler(window, Some(&handler));
}
