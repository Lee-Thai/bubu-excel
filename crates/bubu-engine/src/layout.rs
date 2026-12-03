//! Sheet layout: column widths, row heights, hidden rows/columns, merged cells.
//! Sizes are in Excel units (column width in characters, row height in points);
//! the UI converts them to pixels.

use bubu_model::{CellAddr, CellRange};
use ironcalc::base::expressions::types::Area;

use crate::{Engine, EngineError, Result};

/// Excel's default column width (characters) and row height (points).
pub const DEFAULT_COLUMN_WIDTH: f64 = 8.43;
pub const DEFAULT_ROW_HEIGHT: f64 = 15.0;

/// A run of rows or columns `first..=last` with a size stored in the file, or hidden.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisSize {
    pub first: u32,
    pub last: u32,
    /// Width in characters as stored in xlsx (columns) or height in points (rows).
    pub size: f64,
    /// Set by the user (customWidth/customHeight); rows without it may grow to fit wrapped text.
    pub custom: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SheetLayout {
    pub columns: Vec<AxisSize>,
    pub rows: Vec<AxisSize>,
    pub merged: Vec<CellRange>,
}

impl Engine {
    pub fn sheet_layout(&self, sheet: u32) -> Result<SheetLayout> {
        let ws = self
            .model
            .workbook
            .worksheet(sheet)
            .map_err(EngineError::Engine)?;
        let columns = ws
            .cols
            .iter()
            .map(|c| AxisSize {
                first: c.min.max(1) as u32,
                last: c.max.max(1) as u32,
                size: c.width,
                custom: c.custom_width,
                hidden: c.hidden,
            })
            .collect();
        let rows = ws
            .rows
            .iter()
            .filter(|r| r.custom_height || r.hidden || r.height > 0.0)
            .map(|r| AxisSize {
                first: r.r as u32,
                last: r.r as u32,
                size: r.height,
                custom: r.custom_height,
                hidden: r.hidden,
            })
            .collect();
        let merged = ws
            .merged_cells
            .iter()
            .map(|m| {
                CellRange::new(
                    sheet,
                    m.row as u32,
                    m.column as u32,
                    m.last_row() as u32,
                    (m.column + m.width - 1) as u32,
                )
            })
            .collect();
        Ok(SheetLayout {
            columns,
            rows,
            merged,
        })
    }

    /// Sets a column width in characters.
    pub fn set_column_width(&mut self, sheet: u32, col: u32, width: f64) -> Result<()> {
        let ws = self
            .model
            .workbook
            .worksheet_mut(sheet)
            .map_err(EngineError::Engine)?;
        ws.set_column_width(col as i32, width * ironcalc::base::COLUMN_WIDTH_FACTOR)
            .map_err(EngineError::Engine)
    }

    /// Sets a row height in points. `custom` false means the height was fitted
    /// automatically to the content (Excel then keeps adjusting it).
    pub fn set_row_height(&mut self, sheet: u32, row: u32, height: f64, custom: bool) -> Result<()> {
        let ws = self
            .model
            .workbook
            .worksheet_mut(sheet)
            .map_err(EngineError::Engine)?;
        ws.set_row_height(row as i32, height * ironcalc::base::ROW_HEIGHT_FACTOR)
            .map_err(EngineError::Engine)?;
        if let Some(r) = ws.rows.iter_mut().find(|r| r.r == row as i32) {
            r.custom_height = custom;
        }
        Ok(())
    }

    fn area(range: &CellRange) -> Area {
        Area {
            sheet: range.sheet,
            row: range.first_row as i32,
            column: range.first_col as i32,
            width: (range.last_col - range.first_col + 1) as i32,
            height: (range.last_row - range.first_row + 1) as i32,
        }
    }

    /// Merges the range into one cell. Like Excel, only the top-left value is kept
    /// (the UI warns before discarding the others, see `merge_loses_data`).
    pub fn merge_cells(&mut self, range: &CellRange) -> Result<()> {
        // Merging over existing merged cells: unmerge them first.
        self.unmerge_cells(range)?;
        for addr in self.cells_in(range)? {
            let anchor = addr.row == range.first_row && addr.col == range.first_col;
            if !anchor && self.formula(addr)?.is_some()
                || !anchor && !matches!(self.value(addr)?, bubu_model::CellValue::Empty)
            {
                self.clear_range(&CellRange::new(
                    addr.sheet, addr.row, addr.col, addr.row, addr.col,
                ))?;
            }
        }
        self.model
            .merge_cells(&Self::area(range))
            .map_err(EngineError::Engine)?;
        let anchor = CellAddr::new(range.sheet, range.first_row, range.first_col);
        self.note_change(anchor, true);
        Ok(())
    }

    /// Whether merging the range would discard values other than the top-left one.
    pub fn merge_loses_data(&self, range: &CellRange) -> Result<bool> {
        for addr in self.cells_in(range)? {
            let anchor = addr.row == range.first_row && addr.col == range.first_col;
            if !anchor && !matches!(self.value(addr)?, bubu_model::CellValue::Empty) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Removes every merged cell that overlaps the range.
    pub fn unmerge_cells(&mut self, range: &CellRange) -> Result<()> {
        let overlapping: Vec<CellRange> = self
            .sheet_layout(range.sheet)?
            .merged
            .into_iter()
            .filter(|m| {
                m.first_row <= range.last_row
                    && m.last_row >= range.first_row
                    && m.first_col <= range.last_col
                    && m.last_col >= range.first_col
            })
            .collect();
        for m in overlapping {
            self.model
                .unmerge_cells(&Self::area(&m))
                .map_err(EngineError::Engine)?;
        }
        Ok(())
    }
}
