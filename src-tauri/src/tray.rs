//! Notification-area (tray) icon. The app starts hidden: the main window only
//! appears (with its taskbar button) when opened from the tray, and closing it
//! hides it back to the tray.

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Emitter, Manager, Window, WindowEvent};

const MAIN_LABEL: &str = "main";

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Gear button of the overlay: the main window, on its Options view. With a search: the options
/// searched for it (a line of the overlay pointing to its setting).
#[tauri::command]
pub fn open_options(app: AppHandle, search: Option<String>) {
    let payload = from_overlay(&app);
    show_main_window(&app);
    let _ = app.emit_to(MAIN_LABEL, "open-options", payload);
    if let Some(search) = search {
        let _ = app.emit_to(MAIN_LABEL, "options-search", search);
    }
}

/// "?" button of the overlay: the main window, on its Help view.
#[tauri::command]
pub fn open_help(app: AppHandle) {
    let payload = from_overlay(&app);
    show_main_window(&app);
    let _ = app.emit_to(MAIN_LABEL, "open-help", payload);
}

/// Opened from the overlay: "Back" in the main window goes back to it, and hides the main window
/// if it wasn't shown before.
fn from_overlay(app: &AppHandle) -> serde_json::Value {
    let was_visible = app.get_webview_window(MAIN_LABEL).and_then(|w| w.is_visible().ok()).unwrap_or(false);
    serde_json::json!({ "fromOverlay": true, "wasVisible": was_visible })
}

/// "Back" from options or help opened from the overlay: the overlay again, over the game.
#[tauri::command]
pub fn back_to_overlay(app: AppHandle, hide_main: bool) {
    if hide_main && let Some(window) = app.get_webview_window(MAIN_LABEL) {
        let _ = window.hide();
    }
    crate::overlay::reopen(&app);
}

pub fn create(app: &App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open LazyPoe2", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("LazyPoe2")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Closing the main window hides it to the tray instead of quitting.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event
        && window.label() == MAIN_LABEL
    {
        api.prevent_close();
        crate::labels::hide_labels(window.app_handle().clone());
        let _ = window.hide();
    }
}
