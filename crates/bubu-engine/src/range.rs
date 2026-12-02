//! Thao tác trên vùng ô: đọc ô có dữ liệu, xoá, thống kê cho thanh trạng thái.
//! Chỉ duyệt các ô đang tồn tại (lưu thưa), không quét từng ô của cả cột.

use std::collections::HashSet;

use bubu_model::{CellAddr, CellRange, CellValue};
use ironcalc::base::expressions::types::Area;

use crate::{Engine, EngineError, Result};

/// Số liệu của vùng đang chọn (như thanh trạng thái Excel).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RangeStats {
    /// Số ô không trống (COUNTA).
    pub count: usize,
    /// Số ô là số.
    pub numeric_count: usize,
    pub sum: f64,
}

impl RangeStats {
    pub fn average(&self) -> Option<f64> {
        (self.numeric_count > 0).then(|| self.sum / self.numeric_count as f64)
    }
}

impl Engine {
    /// Các ô đang tồn tại trong vùng (có giá trị hoặc định dạng), theo hàng rồi cột.
    pub fn cells_in(&self, range: &CellRange) -> Result<Vec<CellAddr>> {
        let ws = self
            .model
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

    /// Chữ hiển thị trong ô (đã áp định dạng số của ô).
    pub fn display_text(&self, addr: CellAddr) -> Result<String> {
        self.model
            .get_formatted_cell_value(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)
    }

    /// Nội dung gốc của ô như người dùng đã gõ (công thức có "="), cho thanh công thức.
    pub fn input_text(&self, addr: CellAddr) -> Result<String> {
        self.model
            .get_localized_cell_content(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)
    }

    /// Xoá nội dung (giữ định dạng) các ô trong vùng.
    pub fn clear_range(&mut self, range: &CellRange) -> Result<()> {
        for addr in self.cells_in(range)? {
            let had_formula = self.has_formula(addr);
            let area = Area {
                sheet: addr.sheet,
                row: addr.row as i32,
                column: addr.col as i32,
                width: 1,
                height: 1,
            };
            self.model
                .range_clear_contents(&area)
                .map_err(EngineError::Engine)?;
            self.note_change(addr, had_formula);
        }
        Ok(())
    }

    /// Đếm, tổng, trung bình của các vùng (ô nằm ở nhiều vùng chỉ tính một lần).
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
