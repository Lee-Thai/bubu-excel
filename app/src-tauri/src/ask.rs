//! Yes/no question in a native dialog. `window.confirm` does not show anything in the
//! macOS webview (it answers yes on its own), so the UI asks through Rust instead.

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

/// Shows `message` with an OK button labelled `ok` and a cancel button labelled `cancel`.
/// Returns true only when the user picks OK.
#[tauri::command(async)]
pub fn ask_confirm(app: AppHandle, message: String, ok: String, cancel: String) -> bool {
    app.dialog()
        .message(message)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(ok, cancel))
        .blocking_show()
}
