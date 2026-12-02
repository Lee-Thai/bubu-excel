//! Mở file xlsx: hộp thoại chọn file, nạp workbook (dùng giá trị Excel đã lưu
//! nên hiện ngay), rồi tính lại toàn bộ ở luồng nền và thay vào khi xong.

use std::path::{Path, PathBuf};

use bubu_engine::{Engine, Mismatch};
use bubu_model::CellValue;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::state::AppState;

/// Sự kiện gửi giao diện khi việc tính lại chạy nền kết thúc (đã thay vào hay bỏ).
pub const RECALCULATED_EVENT: &str = "workbook-recalculated";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedView {
    pub file_name: String,
}

/// Tối đa số ô lệch gửi lên giao diện (tổng số vẫn báo đủ).
const MAX_MISMATCHES: usize = 500;

/// Kết quả tính lại chạy nền và tự kiểm so với Excel.
#[derive(Serialize, Clone)]
pub struct RecalcDone {
    /// Bản tính lại đã thay vào (false nếu người dùng đã sửa trong lúc chờ).
    pub applied: bool,
    /// Đã kiểm được so với giá trị Excel lưu trong file.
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

/// Giá trị thô: số gửi nguyên dạng để giao diện tự định dạng.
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

/// Hiện hộp thoại chọn file rồi mở. Trả None nếu người dùng bấm Huỷ.
#[tauri::command]
pub async fn open_workbook(app: AppHandle, state: State<'_, AppState>) -> Result<Option<OpenedView>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Excel", &["xlsx", "xlsm"])
        .blocking_pick_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let loaded = {
        let path = path.clone();
        tauri::async_runtime::spawn_blocking(move || Engine::open_xlsx(&path))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?
    };
    let generation = install(&state, loaded, &path)?;
    recalc_in_background(app, path.clone(), generation);
    Ok(Some(OpenedView {
        file_name: file_name(&path),
    }))
}

fn install(state: &AppState, engine: Engine, path: &Path) -> Result<u64, String> {
    let mut current = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    *current = engine;
    *state.file.lock().map_err(|_| "engine đang lỗi".to_string())? = Some(path.to_path_buf());
    Ok(state.bump())
}

/// Nạp bản thứ hai, tính lại toàn bộ, rồi thay vào nếu từ lúc mở chưa có ai sửa.
/// Nếu đã sửa thì bỏ: các ô bị sửa và ô phụ thuộc đã được tính lại tăng dần.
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

/// Tính lại bản mới, so với giá trị Excel đã lưu, rồi thay vào nếu chưa ai sửa.
fn recalc_and_swap(app: &AppHandle, path: &Path, generation: u64) -> Option<RecalcDone> {
    let mut fresh = Engine::open_xlsx(path).ok()?;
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
