/// Vùng chữ nhật trong một sheet, hàng và cột tính từ 1, gồm cả hai đầu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellRange {
    pub sheet: u32,
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
}

impl CellRange {
    /// Tạo vùng từ hai góc bất kỳ (tự sắp lại cho đúng thứ tự).
    pub fn new(sheet: u32, row_a: u32, col_a: u32, row_b: u32, col_b: u32) -> Self {
        Self {
            sheet,
            first_row: row_a.min(row_b),
            first_col: col_a.min(col_b),
            last_row: row_a.max(row_b),
            last_col: col_a.max(col_b),
        }
    }

    pub fn contains(&self, row: u32, col: u32) -> bool {
        (self.first_row..=self.last_row).contains(&row) && (self.first_col..=self.last_col).contains(&col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_corners() {
        let r = CellRange::new(0, 5, 4, 2, 1);
        assert_eq!((r.first_row, r.first_col, r.last_row, r.last_col), (2, 1, 5, 4));
        assert!(r.contains(3, 2));
        assert!(!r.contains(6, 2));
    }
}
