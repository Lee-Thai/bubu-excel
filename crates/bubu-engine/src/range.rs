//! Range operations: reading cells with data, clearing, statistics for the status bar.
//! Only visits cells that exist (sparse storage), never scans every cell of a whole column.

use std::collections::HashSet;

use bubu_model::{CellAddr, CellRange, CellValue};
use ironcalc::base::expressions::types::Area;

use crate::{Engine, EngineError, Result};

/// Statistics of the selected range (like Excel's status bar).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RangeStats {
    /// Number of non-empty cells (COUNTA).
    pub count: usize,
    /// Number of numeric cells.
    pub numeric_count: usize,
    pub sum: f64,
}

impl RangeStats {
    pub fn average(&self) -> Option<f64> {
        (self.numeric_count > 0).then(|| self.sum / self.numeric_count as f64)
    }
}

impl Engine {
    /// Existing cells in the range (with a value or formatting), by row then column.
    pub fn cells_in(&self, range: &CellRange) -> Result<Vec<CellAddr>> {
        let ws = self
            .model()
            .workbook
            .worksheet(range.sheet)
            .map_err(EngineError::Engine)?;
        let first = range.first_row as i32;
        let last = range.last_row as i32;
        let rows: Vec<i32> = ws
            .sheet_data
            .rows()
            .into_iter()
            .filter(|r| (first..=last).contains(r))
            .collect();
        let mut out = Vec::new();
        for row in rows {
            for (col, _) in
                ws.sheet_data
                    .cells_in_row_between(row, range.first_col as i32, range.last_col as i32)
            {
                out.push(CellAddr::new(range.sheet, row as u32, col as u32));
            }
        }
        Ok(out)
    }

    /// Text displayed in the cell (with the cell's number format applied).
    pub fn display_text(&self, addr: CellAddr) -> Result<String> {
        self.model()
            .get_formatted_cell_value(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)
    }

    /// The cell's raw content as the user typed it (formulas with "="), for the formula bar.
    /// A cell spilled by a dynamic array has no input of its own: "" (editing
    /// it starts empty, see `spill_formula`).
    pub fn input_text(&self, addr: CellAddr) -> Result<String> {
        if self.spill_formula(addr).is_some() {
            return Ok(String::new());
        }
        self.model()
            .get_localized_cell_content(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)
    }

    /// Clears the contents (keeping formatting) of the cells in the range.
    pub fn clear_range(&mut self, range: &CellRange) -> Result<()> {
        self.grouped(|e| e.clear_range_inner(range))
    }

    fn clear_range_inner(&mut self, range: &CellRange) -> Result<()> {
        for addr in self.cells_in(range)? {
            let had_formula = self.has_formula(addr);
            let area = Area {
                sheet: addr.sheet,
                row: addr.row as i32,
                column: addr.col as i32,
                width: 1,
                height: 1,
            };
            self.user
                .range_clear_contents(&area)
                .map_err(EngineError::Engine)?;
            self.note_change(addr, had_formula);
        }
        Ok(())
    }

    /// Count, sum and average of the ranges (cells in several ranges are counted once).
    pub fn stats(&self, ranges: &[CellRange]) -> Result<RangeStats> {
        let mut seen = HashSet::new();
        let mut stats = RangeStats::default();
        for range in ranges {
            for addr in self.cells_in(range)? {
                if !seen.insert(addr) {
                    continue;
                }
                match self.value(addr)? {
                    CellValue::Empty => {}
                    CellValue::Text(s) if s.is_empty() => {}
                    CellValue::Number(n) => {
                        stats.count += 1;
                        stats.numeric_count += 1;
                        stats.sum += n;
                    }
                    _ => stats.count += 1,
                }
            }
        }
        Ok(stats)
    }
}
