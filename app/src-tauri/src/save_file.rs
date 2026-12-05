//! Saving: Save writes over the open file, Save As asks for a path first.
//! The OS save dialog asks before replacing an existing file.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::state::AppState;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedView {
    pub file_name: String,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Adds ".xlsx" when the user typed a name without it.
fn with_xlsx_extension(mut path: PathBuf) -> PathBuf {
    let ok = path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("xlsx"))
        .unwrap_or(false);
    if !ok {
        let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
        name.push(".xlsx");
        path.set_file_name(name);
    }
    path
}

fn save_to(state: &AppState, target: &Path) -> Result<SavedView, String> {
    // Settings are copied back from the original only for an xlsx package (not an old .xls).
    let original = state
        .file
        .lock()
        .map_err(|_| "engine đang lỗi".to_string())?
        .clone()
        .filter(|p| {
            p.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("xlsx") || e.eq_ignore_ascii_case("xlsm"))
        });
    {
        let mut engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
        bubu_xlsx::save_workbook(&engine, original.as_deref(), target)?;
        engine.remember_sheet_names();
    }
    *state.file.lock().map_err(|_| "engine đang lỗi".to_string())? = Some(target.to_path_buf());
    state.set_dirty(false);
    Ok(SavedView {
        file_name: file_name(target),
    })
}

/// Save As: asks for a path (None if cancelled).
#[tauri::command]
pub async fn save_workbook_as(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<SavedView>, String> {
    let current = state
        .file
        .lock()
        .map_err(|_| "engine đang lỗi".to_string())?
        .clone();
    let mut dialog = app.dialog().file().add_filter("Excel", &["xlsx"]);
    if let Some(p) = &current {
        if let Some(dir) = p.parent() {
            dialog = dialog.set_directory(dir);
        }
        dialog = dialog.set_file_name(file_name(&p.with_extension("xlsx")));
    } else {
        dialog = dialog.set_file_name("Bang tinh moi.xlsx");
    }
    let Some(path) = dialog.blocking_save_file().and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let path = with_xlsx_extension(path);
    let state_ref: &AppState = &state;
    save_to(state_ref, &path).map(Some)
}

/// Save: overwrites the open file; a new workbook or an .xlsm file goes through Save As
/// (macros cannot be kept, so the original .xlsm is never overwritten).
#[tauri::command]
pub async fn save_workbook(app: AppHandle, state: State<'_, AppState>) -> Result<Option<SavedView>, String> {
    let current = state
        .file
        .lock()
        .map_err(|_| "engine đang lỗi".to_string())?
        .clone();
    match current {
        Some(p)
            if p.extension()
                .map(|e| e.eq_ignore_ascii_case("xlsx"))
                .unwrap_or(false) =>
        {
            let state_ref: &AppState = &state;
            save_to(state_ref, &p).map(Some)
        }
        _ => save_workbook_as(app, state).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_extension() {
        assert_eq!(
            with_xlsx_extension(PathBuf::from("/a/b")),
            PathBuf::from("/a/b.xlsx")
        );
        assert_eq!(
            with_xlsx_extension(PathBuf::from("/a/b.XLSX")),
            PathBuf::from("/a/b.XLSX")
        );
        assert_eq!(
            with_xlsx_extension(PathBuf::from("/a/b.xlsm")),
            PathBuf::from("/a/b.xlsm.xlsx")
        );
    }
}
