//! Conditional formatting, data validation and unmatched lookup keys (Sprint 7).

use bubu_model::{CellAddr, CondFormat, CondHighlight, CondRule, Validation};
use serde::Serialize;
use tauri::State;

use crate::commands::{edit_engine, with_engine, CmdResult, RangeArg};
use crate::state::AppState;

#[derive(Serialize)]
pub struct ListItemView {
    pub text: String,
    pub input: String,
}

/// VLOOKUP/MATCH/XLOOKUP formulas of a sheet whose key was not found.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LookupMissView {
    /// Rows holding at least one such formula, ascending.
    pub rows: Vec<u32>,
    pub cells: usize,
}

#[tauri::command(async)]
pub fn cond_formats(state: State<'_, AppState>, sheet: u32) -> CmdResult<Vec<CondFormat>> {
    with_engine(&state, |e| {
        e.conditional_formats(sheet).map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn add_cond_format(
    state: State<'_, AppState>,
    sheet: u32,
    ranges: Vec<RangeArg>,
    rule: CondRule,
    highlight: CondHighlight,
) -> CmdResult<()> {
    let ranges: Vec<_> = ranges.iter().map(|r| r.to_range(sheet)).collect();
    edit_engine(&state, |e| {
        e.add_conditional_format(&ranges, &rule, &highlight)
            .map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn delete_cond_format(state: State<'_, AppState>, sheet: u32, index: usize) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.delete_conditional_format(sheet, index)
            .map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn validations(state: State<'_, AppState>, sheet: u32) -> CmdResult<Vec<Validation>> {
    with_engine(&state, |e| Ok(e.validations(sheet)))
}

/// The rule of a cell (for its input message and the dialog).
#[tauri::command(async)]
pub fn validation_at(
    state: State<'_, AppState>,
    sheet: u32,
    row: u32,
    col: u32,
) -> CmdResult<Option<Validation>> {
    with_engine(&state, |e| Ok(e.validation_at(CellAddr::new(sheet, row, col))))
}

/// Puts `rule` on the ranges (replacing what was there), or removes validation when None.
#[tauri::command(async)]
pub fn set_validation(
    state: State<'_, AppState>,
    sheet: u32,
    ranges: Vec<RangeArg>,
    rule: Option<Validation>,
) -> CmdResult<()> {
    let ranges: Vec<_> = ranges.iter().map(|r| r.to_range(sheet)).collect();
    edit_engine(&state, |e| {
        e.set_validation(&ranges, rule.as_ref())
            .map_err(|err| err.to_string())
    })
}

/// The ▾ list of a cell, or None when it has none.
#[tauri::command(async)]
pub fn validation_list(
    state: State<'_, AppState>,
    sheet: u32,
    row: u32,
    col: u32,
) -> CmdResult<Option<Vec<ListItemView>>> {
    with_engine(&state, |e| {
        Ok(e.validation_list(CellAddr::new(sheet, row, col)).map(|items| {
            items
                .into_iter()
                .map(|i| ListItemView {
                    text: i.text,
                    input: i.input,
                })
                .collect()
        }))
    })
}

#[tauri::command(async)]
pub fn lookup_misses(state: State<'_, AppState>, sheet: u32) -> CmdResult<LookupMissView> {
    with_engine(&state, |e| {
        Ok(LookupMissView {
            rows: e.lookup_miss_rows(sheet),
            cells: e.lookup_miss_cells(sheet).len(),
        })
    })
}
