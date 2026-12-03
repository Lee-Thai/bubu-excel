//! Undo/redo commands. The history itself lives in bubu-engine (IronCalc's UserModel).

use serde::Serialize;
use tauri::State;

use crate::commands::{with_engine, CmdResult};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryView {
    pub can_undo: bool,
    pub can_redo: bool,
}

#[tauri::command(async)]
pub fn history_state(state: State<'_, AppState>) -> CmdResult<HistoryView> {
    with_engine(&state, |e| {
        Ok(HistoryView {
            can_undo: e.can_undo(),
            can_redo: e.can_redo(),
        })
    })
}

fn step(state: &State<AppState>, redo: bool) -> CmdResult<bool> {
    let mut engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    let done = if redo { engine.redo() } else { engine.undo() }.map_err(|e| e.to_string())?;
    if done {
        state.bump();
        state.set_dirty(true);
        engine.recalculate_changed();
    }
    Ok(done)
}

/// Undoes the last edit. Returns false if there was nothing to undo.
#[tauri::command(async)]
pub fn undo(state: State<'_, AppState>) -> CmdResult<bool> {
    step(&state, false)
}

/// Redoes the last undone edit. Returns false if there was nothing to redo.
#[tauri::command(async)]
pub fn redo(state: State<'_, AppState>) -> CmdResult<bool> {
    step(&state, true)
}
