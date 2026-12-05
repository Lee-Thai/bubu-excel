//! Find and Replace (Ctrl+F / Ctrl+H).

use bubu_engine::{FindOptions, Replaced};
use bubu_model::CellAddr;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::{edit_engine, with_engine, CmdResult};
use crate::state::AppState;

/// Most cells returned by one search (the total is still reported).
const MAX_FOUND: usize = 10_000;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct FindArgs {
    pub match_case: bool,
    pub match_marks: bool,
    pub whole_cell: bool,
    pub in_formulas: bool,
}

impl From<FindArgs> for FindOptions {
    fn from(a: FindArgs) -> Self {
        FindOptions {
            match_case: a.match_case,
            match_marks: a.match_marks,
            whole_cell: a.whole_cell,
            in_formulas: a.in_formulas,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct CellRef {
    pub sheet: u32,
    pub row: u32,
    pub col: u32,
}

#[derive(Serialize)]
pub struct FoundView {
    pub cells: Vec<CellRef>,
    pub total: usize,
}

#[derive(Serialize)]
pub struct ReplacedView {
    pub cells: usize,
    pub skipped: usize,
}

fn found(
    state: &State<AppState>,
    sheets: &[u32],
    query: &str,
    opts: FindOptions,
) -> CmdResult<Vec<CellAddr>> {
    with_engine(state, |e| {
        e.find_cells(sheets, query, &opts).map_err(|err| err.to_string())
    })
}

/// The cells of `sheets` holding `query`, in the order to visit them.
#[tauri::command(async)]
pub fn find_cells(
    state: State<'_, AppState>,
    sheets: Vec<u32>,
    query: String,
    opts: FindArgs,
) -> CmdResult<FoundView> {
    let all = found(&state, &sheets, &query, opts.into())?;
    Ok(FoundView {
        total: all.len(),
        cells: all
            .into_iter()
            .take(MAX_FOUND)
            .map(|a| CellRef {
                sheet: a.sheet,
                row: a.row,
                col: a.col,
            })
            .collect(),
    })
}

/// Replaces in `cells` if given (Replace), else in every match of `sheets` (Replace All).
#[tauri::command(async)]
pub fn replace_cells(
    state: State<'_, AppState>,
    sheets: Vec<u32>,
    cells: Option<Vec<CellRef>>,
    query: String,
    with: String,
    opts: FindArgs,
) -> CmdResult<ReplacedView> {
    let opts: FindOptions = opts.into();
    let targets = match cells {
        Some(c) => c.iter().map(|c| CellAddr::new(c.sheet, c.row, c.col)).collect(),
        None => found(&state, &sheets, &query, opts)?,
    };
    if targets.is_empty() {
        return Ok(ReplacedView { cells: 0, skipped: 0 });
    }
    let mut done = Replaced::default();
    edit_engine(&state, |e| {
        done = e
            .replace_in(&targets, &query, &with, &opts)
            .map_err(|err| err.to_string())?;
        Ok(())
    })?;
    Ok(ReplacedView {
        cells: done.cells,
        skipped: done.skipped,
    })
}
