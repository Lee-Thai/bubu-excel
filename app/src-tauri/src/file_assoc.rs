//! Opening an .xlsx double-clicked in Finder or Explorer (the bundle registers the
//! file types, see tauri.conf.json). Windows passes the path on the command line;
//! macOS sends an "opened" event, also while the app is already running.
//!
//! The path waits here until the frontend takes it (`take_pending_open`), so a file
//! that arrives before the window has loaded is not lost.

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::State;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use tauri::{AppHandle, Emitter, Manager, Runtime};

/// Event telling the frontend a file is waiting to be opened.
#[cfg(any(target_os = "macos", target_os = "ios"))]
const OPEN_FILE_EVENT: &str = "open-file";

#[derive(Default)]
pub struct PendingOpen(Mutex<Option<PathBuf>>);

fn is_workbook(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["xlsx", "xlsm", "xls"].iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// The workbook named on the command line, if any (Windows "Open with").
pub fn from_command_line() -> PendingOpen {
    let path = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| is_workbook(p));
    PendingOpen(Mutex::new(path))
}

/// Files opened from Finder (macOS): keeps the last workbook and tells the frontend.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn opened<R: Runtime>(app: &AppHandle<R>, urls: &[tauri::Url]) {
    let Some(path) = urls
        .iter()
        .rev()
        .filter_map(|u| u.to_file_path().ok())
        .find(|p| is_workbook(p))
    else {
        return;
    };
    if let Ok(mut pending) = app.state::<PendingOpen>().0.lock() {
        *pending = Some(path);
    }
    let _ = app.emit(OPEN_FILE_EVENT, ());
}

/// The file waiting to be opened, if any; taking it clears it.
#[tauri::command]
pub fn take_pending_open(pending: State<'_, PendingOpen>) -> Option<String> {
    pending
        .0
        .lock()
        .ok()?
        .take()
        .map(|p| p.to_string_lossy().into_owned())
}
