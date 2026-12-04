//! Formatting commands: cell styles, merged cells, column widths and row heights.
//! Sizes cross the bridge in pixels; the engine stores Excel units.

use bubu_engine::Engine;
use bubu_model::{CellAddr, CellRange, CellStyle, StylePatch};
use bubu_xlsx::SheetDefaults;
use serde::Serialize;
use tauri::State;

use crate::commands::{edit_engine, with_engine, CellView, CmdResult, RangeArg};
use crate::state::AppState;

/// Maximum digit width of Calibri 11 at 96 dpi: Excel's unit for column widths.
const DIGIT_PX: f64 = 7.0;
/// Excel's column width when the file gives none (8.43 characters).
const DEFAULT_COL_PX: f64 = 64.0;
const DEFAULT_ROW_PT: f64 = 15.0;

/// Column width as stored in xlsx -> pixels (ECMA-376 18.3.1.13).
pub fn col_px(width: f64) -> f64 {
    (((256.0 * width + (128.0 / DIGIT_PX).trunc()) / 256.0) * DIGIT_PX).trunc()
}

/// Pixels -> column width as stored in xlsx.
pub fn col_width(px: f64) -> f64 {
    (px * 256.0 / DIGIT_PX).trunc() / 256.0
}

pub fn row_px(pt: f64) -> f64 {
    (pt * 96.0 / 72.0).round()
}

pub fn row_pt(px: f64) -> f64 {
    // Excel heights are multiples of 0.75pt (1px).
    (px.round() * 72.0 / 96.0 * 4.0).round() / 4.0
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AxisView {
    pub first: u32,
    pub last: u32,
    pub size: f64,
    pub custom: bool,
    pub hidden: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeView {
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
}

impl From<&CellRange> for RangeView {
    fn from(r: &CellRange) -> Self {
        Self {
            first_row: r.first_row,
            first_col: r.first_col,
            last_row: r.last_row,
            last_col: r.last_col,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutView {
    pub default_col_width: f64,
    pub default_row_height: f64,
    pub columns: Vec<AxisView>,
    pub rows: Vec<AxisView>,
    pub merged: Vec<RangeView>,
    pub frozen_rows: u32,
    pub frozen_cols: u32,
}

pub fn layout_view(engine: &Engine, sheet: u32, defaults: SheetDefaults) -> CmdResult<LayoutView> {
    let l = engine.sheet_layout(sheet).map_err(|e| e.to_string())?;
    let (frozen_rows, frozen_cols) = engine.frozen(sheet).map_err(|e| e.to_string())?;
    let axis = |a: &bubu_engine::AxisSize, px: f64| AxisView {
        first: a.first,
        last: a.last,
        size: if a.hidden { 0.0 } else { px },
        custom: a.custom,
        hidden: a.hidden,
    };
    Ok(LayoutView {
        default_col_width: defaults.col_width.map(col_px).unwrap_or(DEFAULT_COL_PX),
        default_row_height: row_px(defaults.row_height.unwrap_or(DEFAULT_ROW_PT)),
        columns: l.columns.iter().map(|c| axis(c, col_px(c.size))).collect(),
        rows: l.rows.iter().map(|r| axis(r, row_px(r.size))).collect(),
        merged: l.merged.iter().map(RangeView::from).collect(),
        frozen_rows,
        frozen_cols,
    })
}

#[tauri::command(async)]
pub fn sheet_layout(state: State<'_, AppState>, sheet: u32) -> CmdResult<LayoutView> {
    with_engine(&state, |e| {
        let id = e
            .sheets()
            .get(sheet as usize)
            .map(|s| s.id)
            .ok_or("không có sheet này")?;
        layout_view(e, sheet, state.sheet_defaults(id))
    })
}

#[tauri::command(async)]
pub fn cell_style(state: State<'_, AppState>, sheet: u32, row: u32, col: u32) -> CmdResult<CellStyle> {
    with_engine(&state, |e| {
        e.cell_style(CellAddr::new(sheet, row, col))
            .map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn apply_style(
    state: State<'_, AppState>,
    sheet: u32,
    ranges: Vec<RangeArg>,
    patch: StylePatch,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        let ranges: Vec<CellRange> = ranges.iter().map(|r| r.to_range(sheet)).collect();
        e.apply_style(&ranges, &patch).map_err(|err| err.to_string())
    })
}

/// Whether merging would discard values other than the top-left one (the UI asks first).
#[tauri::command(async)]
pub fn merge_loses_data(state: State<'_, AppState>, sheet: u32, range: RangeArg) -> CmdResult<bool> {
    with_engine(&state, |e| {
        e.merge_loses_data(&range.to_range(sheet))
            .map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn merge_cells(state: State<'_, AppState>, sheet: u32, range: RangeArg, center: bool) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.merge_cells(&range.to_range(sheet), center)
            .map_err(|err| err.to_string())
    })
}

#[tauri::command(async)]
pub fn unmerge_cells(state: State<'_, AppState>, sheet: u32, range: RangeArg) -> CmdResult<()> {
    edit_engine(&state, |e| {
        e.unmerge_cells(&range.to_range(sheet))
            .map_err(|err| err.to_string())
    })
}

/// Sets the width (pixels) of columns `first..=last`.
#[tauri::command(async)]
pub fn set_col_width(
    state: State<'_, AppState>,
    sheet: u32,
    first: u32,
    last: u32,
    px: f64,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        for c in first..=last {
            e.set_column_width(sheet, c, col_width(px.max(0.0)))
                .map_err(|err| err.to_string())?;
        }
        Ok(())
    })
}

/// Sets the height (pixels) of rows `first..=last`; `custom` false = fitted to content.
#[tauri::command(async)]
pub fn set_row_height(
    state: State<'_, AppState>,
    sheet: u32,
    first: u32,
    last: u32,
    px: f64,
    custom: bool,
) -> CmdResult<()> {
    edit_engine(&state, |e| {
        for r in first..=last {
            e.set_row_height(sheet, r, row_pt(px.max(0.0)), custom)
                .map_err(|err| err.to_string())?;
        }
        Ok(())
    })
}

/// Formats a sample number with a format code, for the Format Cells preview.
#[tauri::command(async)]
pub fn format_preview(value: f64, num_fmt: String) -> CmdResult<CellView> {
    let d = bubu_engine::format_display(value, &num_fmt).map_err(|e| e.to_string())?;
    Ok(CellView {
        row: 0,
        col: 0,
        text: d.text,
        kind: "number",
        style: 0,
        color: d.color,
        bar: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excel_size_conversions() {
        assert_eq!(col_px(9.140625), 64.0);
        assert_eq!(col_px(8.7109375), 61.0);
        for px in [10.0, 64.0, 100.0, 237.0] {
            assert_eq!(col_px(col_width(px)), px);
        }
        assert_eq!(row_px(15.0), 20.0);
        assert_eq!(row_pt(20.0), 15.0);
        assert_eq!(row_px(row_pt(33.0)), 33.0);
    }
}
