//! Asks to save unsaved changes before the window closes or the app quits.
//!
//! The window's close button, Alt+F4, ⌘W and ⌘Q all end up in `request_close`: with
//! unsaved changes the close is stopped and the frontend shows "Lưu thay đổi trước khi
//! đóng?"; it then calls `quit_app` (after saving, or "Không lưu") or does nothing ("Huỷ").

use std::sync::atomic::Ordering;

use tauri::{AppHandle, Emitter, Manager, Runtime, Window, WindowEvent};

use crate::state::AppState;

/// Event asking the frontend to confirm closing.
const CLOSE_REQUESTED_EVENT: &str = "close-requested";
#[cfg(target_os = "macos")]
const QUIT_ID: &str = "bubu-quit";

/// On macOS, the default app menu's Quit ends the app at once (it cannot be stopped),
/// so it is replaced by our own item that asks first.
pub fn setup<R: Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        use tauri::menu::{Menu, MenuItem, MenuItemKind};
        let menu = Menu::default(app.handle())?;
        if let Some(MenuItemKind::Submenu(app_menu)) = menu.items()?.into_iter().next() {
            if let Some(quit) = app_menu.items()?.pop() {
                app_menu.remove(&quit)?;
            }
            app_menu.append(&MenuItem::with_id(
                app,
                QUIT_ID,
                "Thoát Bubu Excel",
                true,
                Some("CmdOrCtrl+Q"),
            )?)?;
        }
        app.set_menu(menu)?;
        app.on_menu_event(|app, event| {
            if event.id() == QUIT_ID {
                request_close(app);
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
    Ok(())
}

pub fn on_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        if is_dirty(window.app_handle()) {
            api.prevent_close();
            let _ = window.emit(CLOSE_REQUESTED_EVENT, ());
        }
    }
}

fn is_dirty<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.state::<AppState>().dirty.load(Ordering::SeqCst)
}

#[cfg(target_os = "macos")]
fn request_close<R: Runtime>(app: &AppHandle<R>) {
    if is_dirty(app) {
        let _ = app.emit(CLOSE_REQUESTED_EVENT, ());
    } else {
        app.exit(0);
    }
}

/// Quits without asking again (the frontend has confirmed).
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
