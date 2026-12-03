//! Data menu: sorting and AutoFilter.

use std::collections::BTreeSet;

use serde::Serialize;
use tauri::State;

use crate::commands::{edit_engine, with_engine, CmdResult, RangeArg};
use crate::state::AppState;

/// AutoFilter of a sheet for the grid: where the ▾ buttons go and which columns filter.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterView {
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
    pub filtered: Vec<u32>,
}

#[derive(Serialize)]
pub struct FilterValueView {
    pub text: String,
    pub shown: bool,
}

/// Sorts the data around the selection by column `col`.
#[tauri::command(async)]
pub fn sort_range(
    state: State<'_, AppState>,
    sheet: u32,
    range: RangeArg,
    col: u32,
    descending: bool,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.sort_selection(&range.to_range(sheet), col, descending)
            .map_err(|err| err.to_string())
    })
}

/// Turns the AutoFilter on (over the data around the selection) or off.
#[tauri::command(async)]
pub fn toggle_filter(state: State<'_, AppState>, sheet: u32, range: RangeArg) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.toggle_auto_filter(&range.to_range(sheet))
            .map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn auto_filter(state: State<'_, AppState>, sheet: u32) -> CmdResult<Option<FilterView>> {
    with_engine(&state, |e| {
        let Some(f) = e.auto_filter(sheet) else {
            return Ok(None);
        };
        let r = e
            .auto_filter_extent(sheet)
            .map_err(|err| err.to_string())?
            .unwrap_or(f.range);
        Ok(Some(FilterView {
            first_row: r.first_row,
            first_col: r.first_col,
            last_row: r.last_row,
            last_col: r.last_col,
            filtered: f.hidden.keys().copied().collect(),
        }))
    })
}

/// Distinct texts of a filter column, for the ▾ list.
#[tauri::command(async)]
pub fn filter_values(state: State<'_, AppState>, sheet: u32, col: u32) -> CmdResult<Vec<FilterValueView>> {
    with_engine(&state, |e| {
        Ok(e.filter_values(sheet, col)
            .map_err(|err| err.to_string())?
            .into_iter()
            .map(|v| FilterValueView {
                text: v.text,
                shown: v.shown,
            })
            .collect())
    })
}

/// Hides the rows showing `hidden` in column `col` (empty: clears the column's filter).
#[tauri::command(async)]
pub fn filter_column(state: State<'_, AppState>, sheet: u32, col: u32, hidden: Vec<String>) -> CmdResult<()> {
    let hidden: BTreeSet<String> = hidden.into_iter().collect();
    edit_engine(&state, |e| {
        e.filter_column(sheet, col, hidden).map_err(|err| err.to_string())
    })
}
