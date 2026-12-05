//! Opening xlsx files: file dialog, loading the workbook (showing the values Excel saved
//! so it appears at once), then a full recalculation on a background thread, swapped in when done.
//! Old .xls files are read with calamine and recalculated while opening (see bubu-xlsx/src/xls.rs).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bubu_engine::{Engine, Mismatch};
use bubu_model::CellValue;
use bubu_xlsx::SheetDefaults;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::state::AppState;

/// Event sent to the UI when the background recalculation ends (swapped in or discarded).
pub const RECALCULATED_EVENT: &str = "workbook-recalculated";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedView {
    pub file_name: String,
    /// A background recalculation was started (its end is sent as RECALCULATED_EVENT).
    pub recalculating: bool,
    /// For an .xls file: formulas kept as their last value because the engine cannot read them.
    pub formulas_as_values: Option<usize>,
    /// Parts of the file that saving over it would drop (see bubu_xlsx::unsupported_parts).
    pub unsupported: Vec<&'static str>,
}

/// Maximum number of mismatching cells sent to the UI (the total is still reported in full).
const MAX_MISMATCHES: usize = 500;

/// Result of the background recalculation and of the self-check against Excel.
#[derive(Serialize, Clone)]
pub struct RecalcDone {
    /// Whether the recalculated copy was swapped in (false if the user edited in the meantime).
    pub applied: bool,
    /// Whether the check against the values Excel saved in the file ran.
    pub checked: bool,
    pub total: usize,
    pub mismatches: Vec<MismatchView>,
}

#[derive(Serialize, Clone)]
pub struct MismatchView {
    pub sheet: u32,
    pub row: u32,
    pub col: u32,
    pub excel: ValueView,
    pub engine: ValueView,
}

/// Raw value: numbers are sent unformatted so the UI formats them.
#[derive(Serialize, Clone)]
pub struct ValueView {
    /// "empty" | "number" | "text" | "bool" | "error"
    pub kind: &'static str,
    pub text: String,
}

fn value_view(v: &CellValue) -> ValueView {
    let (kind, text) = match v {
        CellValue::Empty => ("empty", String::new()),
        CellValue::Number(n) => ("number", n.to_string()),
        CellValue::Text(s) => ("text", s.clone()),
        CellValue::Bool(b) => ("bool", if *b { "TRUE".into() } else { "FALSE".into() }),
        CellValue::Error(e) => ("error", e.code().to_string()),
    };
    ValueView { kind, text }
}

fn mismatch_view(m: &Mismatch) -> MismatchView {
    MismatchView {
        sheet: m.addr.sheet,
        row: m.addr.row,
        col: m.addr.col,
        excel: value_view(&m.excel),
        engine: value_view(&m.engine),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Shows the file dialog and opens the file. Returns None if the user cancels.
#[tauri::command]
pub async fn open_workbook(app: AppHandle, state: State<'_, AppState>) -> Result<Option<OpenedView>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Excel", &["xlsx", "xlsm", "xls"])
        .blocking_pick_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    load(app, &state, path).await.map(Some)
}

/// Opens the file at `path` (a file double-clicked in Finder/Explorer, see file_assoc.rs).
#[tauri::command]
pub async fn open_workbook_at(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<OpenedView, String> {
    load(app, &state, PathBuf::from(path)).await
}

/// Loads the file and makes it the open workbook. On failure the open workbook is kept
/// and the file is left untouched (it is only read).
async fn load(app: AppHandle, state: &AppState, path: PathBuf) -> Result<OpenedView, String> {
    let is_xls = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xls"));
    let (loaded, defaults, formulas_as_values, unsupported) = {
        let path = path.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if is_xls {
                let (engine, report) = bubu_xlsx::open_xls(&path)?;
                let parts = Vec::new();
                return Ok::<_, String>((engine, HashMap::new(), Some(report.formulas_as_values), parts));
            }
            let engine = bubu_xlsx::open_workbook(&path)?;
            let defaults = sheet_defaults(&engine, &path);
            let parts = bubu_xlsx::unsupported_parts(&path).unwrap_or_default();
            Ok((engine, defaults, None, parts))
        })
        .await
        .map_err(|e| e.to_string())??
    };
    let generation = install(state, loaded, &path)?;
    *state.defaults.lock().map_err(|_| "engine đang lỗi".to_string())? = defaults;
    state.set_dirty(false);
    if !is_xls {
        recalc_in_background(app, path.clone(), generation);
    }
    Ok(OpenedView {
        file_name: file_name(&path),
        recalculating: !is_xls,
        formulas_as_values,
        unsupported,
    })
}

/// Default column width/row height of each sheet (by sheet id), read from the file (IronCalc does not keep them).
fn sheet_defaults(engine: &Engine, path: &Path) -> HashMap<u32, SheetDefaults> {
    let found = std::fs::read(path)
        .ok()
        .and_then(|b| bubu_xlsx::sheet_defaults(&b).ok())
        .unwrap_or_default();
    engine
        .sheets()
        .into_iter()
        .map(|s| (s.id, found.get(&s.name).copied().unwrap_or_default()))
        .collect()
}

fn install(state: &AppState, engine: Engine, path: &Path) -> Result<u64, String> {
    let mut current = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    *current = engine;
    *state.file.lock().map_err(|_| "engine đang lỗi".to_string())? = Some(path.to_path_buf());
    Ok(state.bump())
}

/// Loads a second copy, recalculates it fully, and swaps it in if nobody edited since opening.
/// If there were edits it is discarded: edited cells and their dependents were already recalculated incrementally.
fn recalc_in_background(app: AppHandle, path: PathBuf, generation: u64) {
    std::thread::spawn(move || {
        let done = recalc_and_swap(&app, &path, generation).unwrap_or(RecalcDone {
            applied: false,
            checked: false,
            total: 0,
            mismatches: Vec::new(),
        });
        let _ = app.emit(RECALCULATED_EVENT, done);
    });
}

/// Recalculates the new copy, compares it with the values Excel saved, then swaps it in if nobody edited.
fn recalc_and_swap(app: &AppHandle, path: &Path, generation: u64) -> Option<RecalcDone> {
    let mut fresh = bubu_xlsx::open_workbook(path).ok()?;
    let saved = fresh.saved_formula_values().ok()?;
    fresh.recalculate();
    let mismatches = fresh.compare_with_saved(&saved).ok()?;
    let done = |applied| RecalcDone {
        applied,
        checked: true,
        total: mismatches.len(),
        mismatches: mismatches
            .iter()
            .take(MAX_MISMATCHES)
            .map(mismatch_view)
            .collect(),
    };
    let state = app.state::<AppState>();
    let mut current = state.engine.lock().ok()?;
    if state.current() != generation {
        return Some(done(false));
    }
    let old = std::mem::replace(&mut *current, fresh);
    drop(current);
    drop(old);
    Some(done(true))
}
