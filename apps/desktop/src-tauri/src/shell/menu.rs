//! The app's own menu bar (findings P4, K5), in Turkish and with the app's commands; Tauri's
//! English default is not installed. An item's id is the palette's command id, so a menu item,
//! a palette row and a key run the same code. A key that types (␣, ←, →, ⇧1) is no menu key
//! equivalent: the menu would take it from a text field; the surface and the panels handle it.
//! Quitting is the app's own item, not the system's: a plain JSON document with edits asks
//! before it goes (ADR 0093).

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Runtime};

/// The menu bar.
///
/// # Errors
///
/// When Tauri cannot make an item.
pub(crate) fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let item =
        |id: &str, text: &str, keys: Option<&str>| MenuItem::with_id(app, id, text, true, keys);
    let line = || PredefinedMenuItem::separator(app);
    let about = PredefinedMenuItem::about(app, Some("aurmotion hakkında"), None)?;
    let application = Submenu::with_items(
        app,
        "aurmotion",
        true,
        &[
            &about,
            &line()?,
            &PredefinedMenuItem::services(app, Some("Hizmetler"))?,
            &line()?,
            &PredefinedMenuItem::hide(app, Some("aurmotion'u gizle"))?,
            &PredefinedMenuItem::hide_others(app, Some("Diğerlerini gizle"))?,
            &PredefinedMenuItem::show_all(app, Some("Tümünü göster"))?,
            &line()?,
            &item("quit", "aurmotion'dan çık", Some("CmdOrCtrl+Q"))?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        "Dosya",
        true,
        &[
            &item("open", "Aç…", Some("CmdOrCtrl+O"))?,
            &item("save", "Kaydet", Some("CmdOrCtrl+S"))?,
            &item("save-as", "Paket olarak kaydet…", Some("CmdOrCtrl+Shift+S"))?,
            &item("version", "Sürüm olarak işaretle", None)?,
            &item("hash-report", "Hash raporu…", None)?,
            &line()?,
            &item("assets", "Varlık ekle…", None)?,
            &line()?,
            &PredefinedMenuItem::close_window(app, Some("Pencereyi kapat"))?,
        ],
    )?;
    // Undo and redo are the document's (the operation log, ADR 0073); cut, copy, paste and
    // select all are the text fields'.
    let edit = Submenu::with_items(
        app,
        "Düzen",
        true,
        &[
            &item("undo", "Geri al", Some("CmdOrCtrl+Z"))?,
            &item("redo", "Yinele", Some("CmdOrCtrl+Shift+Z"))?,
            &line()?,
            &PredefinedMenuItem::cut(app, Some("Kes"))?,
            &PredefinedMenuItem::copy(app, Some("Kopyala"))?,
            &PredefinedMenuItem::paste(app, Some("Yapıştır"))?,
            &PredefinedMenuItem::select_all(app, Some("Tümünü seç"))?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "Görünüm",
        true,
        &[
            &item("zoom-in", "Yakınlaştır", Some("CmdOrCtrl+="))?,
            &item("zoom-out", "Uzaklaştır", Some("CmdOrCtrl+-"))?,
            &item("hundred", "%100", Some("CmdOrCtrl+0"))?,
            &item("fit", "Sığdır", None)?,
            &item("pixels", "Piksel piksel", None)?,
            &line()?,
            &item("sidebar", "Kenar çubuğu", Some("Ctrl+Cmd+S"))?,
            &item("inspector", "Özellikler", Some("Alt+Cmd+I"))?,
            &item("compare-last", "Önce/sonra: son düzenleme", None)?,
            &line()?,
            &item("palette", "Komut paleti", Some("CmdOrCtrl+K"))?,
            &item("tints", "Rol tonları", None)?,
            &line()?,
            &PredefinedMenuItem::fullscreen(app, Some("Tam ekran"))?,
        ],
    )?;
    let playback = Submenu::with_items(
        app,
        "Oynatma",
        true,
        &[
            &item("play", "Oynat ya da durdur", None)?,
            &item("start", "Başa git", None)?,
            &item("end", "Sona git", None)?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Pencere",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("Küçült"))?,
            &PredefinedMenuItem::maximize(app, Some("Büyüt"))?,
            &line()?,
            &PredefinedMenuItem::bring_all_to_front(app, Some("Tümünü öne getir"))?,
        ],
    )?;
    Menu::with_items(
        app,
        &[&application, &file, &edit, &view, &playback, &window],
    )
}
