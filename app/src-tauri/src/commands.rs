//! Tauri commands called from the UI. They only convert data; the logic lives in crates/.

use bubu_engine::{Engine, FormulaProblem};
use std::collections::HashMap;

use bubu_model::{CellAddr, CellRange, CellStyle, CellValue, DataBar, ErrorStyle, Invalid};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::state::AppState;

pub type CmdResult<T> = Result<T, String>;

#[derive(Serialize)]
pub struct SheetInfo {
    pub index: u32,
    /// Stays the same when the sheet is renamed or moved.
    pub id: u32,
    pub name: String,
    pub hidden: bool,
    /// Tab colour "#RRGGBB".
    pub color: Option<String>,
}

/// A cell sent to the grid for drawing: one with data, or an empty one with a fill or borders.
#[derive(Serialize)]
pub struct CellView {
    pub row: u32,
    pub col: u32,
    pub text: String,
    /// "number" | "text" | "bool" | "error" | "empty"
    pub kind: &'static str,
    /// Index into `RangeData::styles`.
    pub style: usize,
    /// Colour chosen by the number format (e.g. [Red]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Data bar from conditional formatting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bar: Option<DataBar>,
}

/// The cells of a range plus the distinct styles they use.
#[derive(Serialize)]
pub struct RangeData {
    pub cells: Vec<CellView>,
    pub styles: Vec<CellStyle>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct RangeArg {
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
}

impl RangeArg {
    pub fn to_range(self, sheet: u32) -> CellRange {
        CellRange::new(
            sheet,
            self.first_row,
            self.first_col,
            self.last_row,
            self.last_col,
        )
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsView {
    pub count: usize,
    pub numeric_count: usize,
    pub sum: f64,
    pub average: Option<f64>,
}

pub fn with_engine<T>(state: &State<AppState>, f: impl FnOnce(&mut Engine) -> CmdResult<T>) -> CmdResult<T> {
    let mut engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    f(&mut engine)
}

/// Like `with_engine` but for commands that edit data: marks the workbook as changed
/// (so the background recalculation does not overwrite it), then recalculates affected cells.
/// Everything one command changes is a single undo step.
pub fn edit_engine(state: &State<AppState>, f: impl FnOnce(&mut Engine) -> CmdResult<()>) -> CmdResult<()> {
    let mut engine = state.engine.lock().map_err(|_| "engine đang lỗi".to_string())?;
    state.bump();
    state.set_dirty(true);
    let mut failed = None;
    let _ = engine.grouped(|e| {
        failed = f(e).err();
        Ok(())
    });
    engine.recalculate_changed();
    failed.map_or(Ok(()), Err)
}

fn kind_of(v: &CellValue) -> Option<&'static str> {
    match v {
        CellValue::Empty => None,
        CellValue::Text(s) if s.is_empty() => None,
        CellValue::Number(_) => Some("number"),
        CellValue::Text(_) => Some("text"),
        CellValue::Bool(_) => Some("bool"),
        CellValue::Error(_) => Some("error"),
    }
}

/// Cells with data or visible formatting in the range, with their display text and style.
pub fn cells_view(engine: &Engine, range: &CellRange) -> CmdResult<RangeData> {
    let mut cells = Vec::new();
    let mut styles: Vec<CellStyle> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for addr in engine.cells_in(range).map_err(|e| e.to_string())? {
        let value = engine.value(addr).map_err(|e| e.to_string())?;
        // The style with conditional formatting applied.
        let (style, bar) = engine.cell_look(addr).map_err(|e| e.to_string())?;
        let kind = match kind_of(&value) {
            Some(k) => k,
            None if style.fill.is_some() || style.borders != Default::default() || bar.is_some() => "empty",
            None => continue,
        };
        let (text, color) = if kind == "empty" {
            (String::new(), None)
        } else {
            let d = engine.cell_display(addr).map_err(|e| e.to_string())?;
            (d.text, d.color)
        };
        let key = format!("{style:?}");
        let style = *index.entry(key).or_insert_with(|| {
            styles.push(style);
            styles.len() - 1
        });
        cells.push(CellView {
            row: addr.row,
            col: addr.col,
            text,
            kind,
            style,
            color,
            bar,
        });
    }
    Ok(RangeData { cells, styles })
}

#[tauri::command(async)]
pub fn sheet_list(state: State<'_, AppState>) -> CmdResult<Vec<SheetInfo>> {
    with_engine(&state, |e| {
        Ok(e.sheets()
            .into_iter()
            .enumerate()
            .map(|(i, s)| SheetInfo {
                index: i as u32,
                id: s.id,
                name: s.name,
                hidden: s.hidden,
                color: s.color,
            })
            .collect())
    })
}

#[tauri::command(async)]
pub fn get_range(state: State<'_, AppState>, sheet: u32, range: RangeArg) -> CmdResult<RangeData> {
    with_engine(&state, |e| cells_view(e, &range.to_range(sheet)))
}

#[tauri::command(async)]
pub fn get_cell_input(state: State<'_, AppState>, sheet: u32, row: u32, col: u32) -> CmdResult<String> {
    with_engine(&state, |e| {
        e.input_text(CellAddr::new(sheet, row, col))
            .map_err(|err| err.to_string())
    })
}

/// The formula of the dynamic array spilled into the cell (shown greyed in the formula bar).
#[tauri::command(async)]
pub fn get_spill_formula(
    state: State<'_, AppState>,
    sheet: u32,
    row: u32,
    col: u32,
) -> CmdResult<Option<String>> {
    with_engine(&state, |e| Ok(e.spill_formula(CellAddr::new(sheet, row, col))))
}

/// Why a typed formula was refused, or a warning about one that was written.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FormulaIssue {
    /// Not written: the formula does not parse.
    Syntax,
    /// Not written: the formula refers to a sheet that does not exist.
    MissingSheet { sheet: String },
    /// Not written: the cell is part of a legacy array of several cells.
    PartOfArray,
    /// Written, but the cell is part of a circular reference.
    Circular,
    /// Refused by the cell's data validation (not written). For Warning and
    /// Information the UI may ask and send it again with `force`.
    #[serde(rename_all = "camelCase")]
    Invalid {
        style: ErrorStyle,
        title: String,
        message: String,
    },
}

impl From<Invalid> for FormulaIssue {
    fn from(i: Invalid) -> Self {
        FormulaIssue::Invalid {
            style: i.style,
            title: i.title,
            message: i.message,
        }
    }
}

/// Writes what the user typed into the cell, then recalculates. An empty string clears the cell.
/// A formula that does not parse or names a missing sheet is not written, nor a value the
/// cell's data validation refuses, unless `force` and the rule only warns.
#[tauri::command(async)]
pub fn set_cell(
    state: State<'_, AppState>,
    sheet: u32,
    row: u32,
    col: u32,
    input: String,
    force: Option<bool>,
) -> CmdResult<Option<FormulaIssue>> {
    let addr = CellAddr::new(sheet, row, col);
    let force = force.unwrap_or(false);
    let refused = |i: &Invalid| !force || i.style == ErrorStyle::Stop;
    let before = with_engine(&state, |e| {
        Ok(match e.check_input(addr, &input) {
            Some(FormulaProblem::Syntax) => Some(FormulaIssue::Syntax),
            Some(FormulaProblem::MissingSheet(sheet)) => Some(FormulaIssue::MissingSheet { sheet }),
            Some(FormulaProblem::PartOfArray) => Some(FormulaIssue::PartOfArray),
            None => e.check_validation(addr, &input).filter(refused).map(Into::into),
        })
    })?;
    if before.is_some() {
        return Ok(before);
    }
    edit_engine(&state, |e| {
        if input.is_empty() {
            e.clear_range(&CellRange::new(sheet, row, col, row, col))
                .map_err(|err| err.to_string())?;
        } else {
            e.set_input(addr, &input).map_err(|err| err.to_string())?;
        }
        Ok(())
    })?;
    // Formulas and Custom rules are checked once written; a refused value is undone.
    let after = with_engine(&state, |e| {
        let Some(invalid) = e.check_written(addr).filter(refused) else {
            return Ok(None);
        };
        e.undo().map_err(|err| err.to_string())?;
        e.recalculate_changed();
        Ok(Some(invalid))
    })?;
    if let Some(invalid) = after {
        return Ok(Some(invalid.into()));
    }
    let circular = with_engine(&state, |e| Ok(e.is_circular(addr)))?;
    Ok(circular.then_some(FormulaIssue::Circular))
}

#[tauri::command(async)]
pub fn clear_ranges(state: State<'_, AppState>, sheet: u32, ranges: Vec<RangeArg>) -> CmdResult<()> {
    edit_engine(&state, |e| {
        for r in ranges {
            e.clear_range(&r.to_range(sheet)).map_err(|err| err.to_string())?;
        }
        Ok(())
    })
}

#[tauri::command(async)]
pub fn selection_stats(
    state: State<'_, AppState>,
    sheet: u32,
    ranges: Vec<RangeArg>,
) -> CmdResult<StatsView> {
    with_engine(&state, |e| {
        let ranges: Vec<CellRange> = ranges.iter().map(|r| r.to_range(sheet)).collect();
        let s = e.stats(&ranges).map_err(|err| err.to_string())?;
        Ok(StatsView {
            count: s.count,
            numeric_count: s.numeric_count,
            sum: s.sum,
            average: s.average(),
        })
    })
}

/// Debug builds only: fills fake data to test scrolling many rows.
#[cfg(debug_assertions)]
#[tauri::command(async)]
pub fn debug_fill_rows(state: State<'_, AppState>, sheet: u32, rows: u32) -> CmdResult<()> {
    edit_engine(&state, |e| {
        for r in 1..=rows {
            let set = |e: &mut Engine, c: u32, v: String| e.set_input(CellAddr::new(sheet, r, c), &v);
            set(e, 1, format!("Dòng thử {r}")).map_err(|err| err.to_string())?;
            set(e, 2, (r * 1000).to_string()).map_err(|err| err.to_string())?;
            set(e, 3, ((r % 97) as i64 * -250).to_string()).map_err(|err| err.to_string())?;
            set(e, 4, format!("Ghi chú {}", r % 13)).map_err(|err| err.to_string())?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_skips_empty_and_marks_kind() {
        let mut e = Engine::new_empty().unwrap();
        e.set_input(CellAddr::new(0, 1, 1), "Nguyễn Văn Á").unwrap();
        e.set_input(CellAddr::new(0, 1, 2), "12").unwrap();
        e.set_input(CellAddr::new(0, 2, 1), "=1/0").unwrap();
        e.recalculate();
        let v = cells_view(&e, &CellRange::new(0, 1, 1, 5, 5)).unwrap();
        assert_eq!(v.styles.len(), 1);
        let kinds: Vec<_> = v
            .cells
            .iter()
            .map(|c| (c.row, c.col, c.kind, c.text.as_str()))
            .collect();
        assert_eq!(
            kinds,
            vec![
                (1, 1, "text", "Nguyễn Văn Á"),
                (1, 2, "number", "12"),
                (2, 1, "error", "#DIV/0!")
            ]
        );
    }
}
