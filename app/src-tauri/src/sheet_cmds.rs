//! Worksheet commands: add, delete, rename, move, hide/unhide, tab colour.

use tauri::State;

use crate::commands::{edit_engine, with_engine, CmdResult};
use crate::state::AppState;

/// Adds an empty sheet after `after`; returns its index.
#[tauri::command(async)]
pub fn add_sheet(state: State<'_, AppState>, after: u32) -> CmdResult<u32> {
    let mut index = 0;
    edit_engine(&state, |e| {
        index = e.add_sheet(after).map_err(|err| err.to_string())?;
        Ok(())
    })?;
    Ok(index)
}

/// Number of formulas in other sheets that use `sheet` (the UI warns before deleting).
#[tauri::command(async)]
pub fn sheet_references(state: State<'_, AppState>, sheet: u32) -> CmdResult<usize> {
    with_engine(&state, |e| {
        e.sheet_references(sheet).map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn delete_sheet(state: State<'_, AppState>, sheet: u32) -> CmdResult<()> {
    edit_engine(&state, |e| e.delete_sheet(sheet).map_err(|err| err.to_string()))
}

#[tauri::command(async)]
pub fn rename_sheet(state: State<'_, AppState>, sheet: u32, name: String) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.rename_sheet(sheet, &name).map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn move_sheet(state: State<'_, AppState>, from: u32, to: u32) -> CmdResult<()> {
    edit_engine(&state, |e| e.move_sheet(from, to).map_err(|err| err.to_string()))
}

#[tauri::command(async)]
pub fn set_sheet_hidden(state: State<'_, AppState>, sheet: u32, hidden: bool) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.set_sheet_hidden(sheet, hidden).map_err(|err| err.to_string())
    })
}

/// Sets the tab colour "#RRGGBB", or removes it with null.
#[tauri::command(async)]
pub fn set_sheet_color(state: State<'_, AppState>, sheet: u32, color: Option<String>) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.set_sheet_color(sheet, color.as_deref())
            .map_err(|err| err.to_string())
    })
}
