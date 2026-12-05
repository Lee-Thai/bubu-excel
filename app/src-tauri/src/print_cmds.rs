//! Page setup, print area and titles, page breaks; export to PDF and CSV;
//! printing (a PDF in a temp folder opened in the system viewer, deleted
//! when the app quits). Page settings are not undo steps, as in Excel.

use std::path::{Path, PathBuf};

use bubu_engine::print_names::{area_text, parse_area_text, parse_cols_text, parse_rows_text};
use bubu_engine::Engine;
use bubu_export::{PdfSheet, PrintSettings, SheetDefaults};
use bubu_model::{column_to_letters, PageSetup, PrintTitles};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::commands::{with_engine, CmdResult};
use crate::state::AppState;

/// The page setup dialog's content.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetupView {
    pub setup: PageSetup,
    /// "A1:G50, I1:K20", empty for none.
    pub print_area: String,
    /// "1:2", empty for none.
    pub title_rows: String,
    /// "A:B", empty for none.
    pub title_cols: String,
}

#[tauri::command(async)]
pub fn get_page_setup(state: State<'_, AppState>, sheet: u32) -> CmdResult<PageSetupView> {
    with_engine(&state, |e| {
        let setup = e.page_setup(sheet).map_err(|err| err.to_string())?;
        let areas = e.print_areas(sheet).map_err(|err| err.to_string())?;
        let titles = e.print_titles(sheet).map_err(|err| err.to_string())?;
        Ok(PageSetupView {
            setup,
            print_area: area_text(&areas),
            title_rows: titles.rows.map(|(a, b)| format!("{a}:{b}")).unwrap_or_default(),
            title_cols: titles
                .cols
                .map(|(a, b)| format!("{}:{}", column_to_letters(a), column_to_letters(b)))
                .unwrap_or_default(),
        })
    })
}

/// Runs a change to the page settings: marks the workbook changed (not an undo step).
fn edit_print(state: &State<AppState>, f: impl FnOnce(&mut Engine) -> CmdResult<()>) -> CmdResult<()> {
    let mut engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    f(&mut engine)?;
    state.bump();
    state.set_dirty(true);
    Ok(())
}

#[tauri::command(async)]
pub fn set_page_setup(state: State<'_, AppState>, sheet: u32, view: PageSetupView) -> CmdResult<()> {
    let p = parse_view(view, sheet)?;
    edit_print(&state, |e| {
        e.set_page_setup(sheet, p.setup).map_err(|err| err.to_string())?;
        e.set_print_areas(sheet, p.areas).map_err(|err| err.to_string())?;
        e.set_print_titles(sheet, p.titles).map_err(|err| err.to_string())
    })
}

/// The dialog's content as print settings; the error names the field that cannot be read.
fn parse_view(view: PageSetupView, sheet: u32) -> CmdResult<PrintSettings> {
    let areas = parse_area_text(&view.print_area, sheet).map_err(|_| "vùng in không hợp lệ".to_string())?;
    let rows = parse_rows_text(&view.title_rows).map_err(|_| "hàng lặp lại không hợp lệ".to_string())?;
    let cols = parse_cols_text(&view.title_cols).map_err(|_| "cột lặp lại không hợp lệ".to_string())?;
    Ok(PrintSettings {
        setup: view.setup,
        areas,
        titles: PrintTitles { rows, cols },
    })
}

/// Pages the sheet would print on with the dialog's settings, before OK.
#[tauri::command(async)]
pub fn preview_page_count(state: State<'_, AppState>, sheet: u32, view: PageSetupView) -> CmdResult<usize> {
    let p = parse_view(view, sheet)?;
    let engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    let s = pdf_sheet(&state, &engine, sheet);
    bubu_export::page_count_with(&engine, &s, p).map_err(|e| e.to_string())
}

/// Inserts a page break above and left of the cell (row 1 / column A add none).
#[tauri::command(async)]
pub fn insert_page_break(state: State<'_, AppState>, sheet: u32, row: u32, col: u32) -> CmdResult<()> {
    edit_print(&state, |e| {
        e.insert_page_break(sheet, row, col)
            .map_err(|err| err.to_string())
    })
}

/// Removes the page breaks at the cell; false if there was none.
#[tauri::command(async)]
pub fn remove_page_break(state: State<'_, AppState>, sheet: u32, row: u32, col: u32) -> CmdResult<bool> {
    let mut removed = false;
    edit_print(&state, |e| {
        removed = e
            .remove_page_break(sheet, row, col)
            .map_err(|err| err.to_string())?;
        Ok(())
    })?;
    Ok(removed)
}

fn pdf_sheet(state: &AppState, engine: &Engine, sheet: u32) -> PdfSheet {
    let id = engine.sheets().get(sheet as usize).map(|s| s.id).unwrap_or(0);
    let d = state.sheet_defaults(id);
    PdfSheet {
        sheet,
        defaults: SheetDefaults {
            col_width: d.col_width,
            row_height: d.row_height,
        },
    }
}

fn open_file_name(state: &AppState) -> String {
    state
        .file
        .lock()
        .ok()
        .and_then(|f| {
            f.as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "Bang tinh moi.xlsx".into())
}

/// The PDF of one sheet and its page count.
fn make_pdf(state: &AppState, sheet: u32) -> CmdResult<bubu_export::PdfOutput> {
    let file = open_file_name(state);
    let engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    let s = pdf_sheet(state, &engine, sheet);
    bubu_export::pdf(&engine, &[s], &file).map_err(|e| e.to_string())
}

/// Number of pages the sheet prints on (for the dialog).
#[tauri::command(async)]
pub fn page_count(state: State<'_, AppState>, sheet: u32) -> CmdResult<usize> {
    let engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    let s = pdf_sheet(&state, &engine, sheet);
    bubu_export::page_count(&engine, &[s]).map_err(|e| e.to_string())
}

/// Asks where to save a file with `ext`, suggesting the open file's name.
fn ask_path(app: &AppHandle, state: &AppState, label: &str, ext: &str) -> Option<PathBuf> {
    let stem = Path::new(&open_file_name(state))
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut dialog = app
        .dialog()
        .file()
        .add_filter(label, &[ext])
        .set_file_name(format!("{stem}.{ext}"));
    if let Some(dir) = state
        .file
        .lock()
        .ok()
        .and_then(|f| f.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf))
    {
        dialog = dialog.set_directory(dir);
    }
    let path = dialog.blocking_save_file().and_then(|p| p.into_path().ok())?;
    let has_ext = path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext));
    Some(if has_ext { path } else { path.with_extension(ext) })
}

/// Error sent when the exported file cannot be written (the UI offers to pick another place).
const WRITE_FAILED: &str = "write-failed";

/// Export to PDF: Some(pages) once written, None if cancelled.
#[tauri::command]
pub async fn export_pdf(app: AppHandle, state: State<'_, AppState>, sheet: u32) -> CmdResult<Option<usize>> {
    let Some(path) = ask_path(&app, &state, "PDF", "pdf") else {
        return Ok(None);
    };
    let out = make_pdf(&state, sheet)?;
    std::fs::write(&path, &out.bytes).map_err(|_| WRITE_FAILED.to_string())?;
    Ok(Some(out.pages))
}

/// Export the sheet to CSV UTF-8: true once written, false if cancelled.
#[tauri::command]
pub async fn export_csv(app: AppHandle, state: State<'_, AppState>, sheet: u32) -> CmdResult<bool> {
    let Some(path) = ask_path(&app, &state, "CSV", "csv") else {
        return Ok(false);
    };
    let bytes = {
        let engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
        bubu_export::csv(&engine, sheet).map_err(|e| e.to_string())?
    };
    std::fs::write(&path, bytes).map_err(|_| WRITE_FAILED.to_string())?;
    Ok(true)
}

/// Folder of the PDFs made for printing; emptied when the app starts and quits.
pub fn print_dir() -> PathBuf {
    std::env::temp_dir().join("bubu-excel-print")
}

pub fn clear_print_dir() {
    let _ = std::fs::remove_dir_all(print_dir());
}

/// Print: makes the PDF and opens it in the system viewer, where the user prints it.
#[tauri::command(async)]
pub fn print_sheet(state: State<'_, AppState>, sheet: u32) -> CmdResult<usize> {
    let out = make_pdf(&state, sheet)?;
    let dir = print_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = dir.join(format!("Bubu-in-{nanos}.pdf"));
    std::fs::write(&path, &out.bytes).map_err(|e| e.to_string())?;
    open_in_viewer(&path)?;
    Ok(out.pages)
}

fn open_in_viewer(path: &Path) -> CmdResult<()> {
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", ""]);
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut cmd = std::process::Command::new("xdg-open");
    cmd.arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("không mở được trình xem PDF: {e}"))
}
