//! Inserting, deleting and hiding rows/columns; frozen panes.

use bubu_engine::Axis;
use serde::Deserialize;
use tauri::State;

use crate::commands::{edit_engine, CmdResult};
use crate::state::AppState;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum AxisArg {
    Rows,
    Cols,
}

impl From<AxisArg> for Axis {
    fn from(a: AxisArg) -> Self {
        match a {
            AxisArg::Rows => Axis::Rows,
            AxisArg::Cols => Axis::Columns,
        }
    }
}

/// Inserts `count` rows/columns before `at`.
#[tauri::command(async)]
pub fn insert_cells(
    state: State<'_, AppState>,
    sheet: u32,
    axis: AxisArg,
    at: u32,
    count: u32,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.insert(sheet, axis.into(), at, count)
            .map_err(|err| err.to_string())
    })
}

/// Deletes `count` rows/columns from `at`.
#[tauri::command(async)]
pub fn delete_cells(
    state: State<'_, AppState>,
    sheet: u32,
    axis: AxisArg,
    at: u32,
    count: u32,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.delete(sheet, axis.into(), at, count)
            .map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn set_hidden(
    state: State<'_, AppState>,
    sheet: u32,
    axis: AxisArg,
    first: u32,
    last: u32,
    hidden: bool,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.set_hidden(sheet, axis.into(), first, last, hidden)
            .map_err(|err| err.to_string())
    })
}

/// Freezes the first `rows` rows and `cols` columns (0, 0 unfreezes).
#[tauri::command(async)]
pub fn set_frozen(state: State<'_, AppState>, sheet: u32, rows: u32, cols: u32) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.set_frozen(sheet, rows, cols).map_err(|err| err.to_string())
    })
}
