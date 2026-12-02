//! Tự kiểm khi mở file: so kết quả engine tính lại với giá trị Excel đã lưu
//! trong file, để phát hiện ô engine tính khác Excel mà vẫn ra số.

use bubu_model::{CellAddr, CellValue};

use crate::deps::DepGraph;
use crate::{Engine, Result};

/// Một ô engine tính khác giá trị Excel đã lưu.
#[derive(Debug, Clone, PartialEq)]
pub struct Mismatch {
    pub addr: CellAddr,
    pub excel: CellValue,
    pub engine: CellValue,
}

/// Giá trị Excel đã lưu của các ô công thức, chụp ngay sau khi mở file (trước khi tính lại).
pub struct SavedValues(Vec<(CellAddr, CellValue)>);

impl Engine {
    /// Chụp giá trị hiện tại của mọi ô công thức. Gọi ngay sau `open_xlsx`.
    pub fn saved_formula_values(&self) -> Result<SavedValues> {
        let mut out = Vec::new();
        for addr in self.cells() {
            if self.formula(addr)?.is_some() {
                out.push((addr, self.value(addr)?));
            }
        }
        Ok(SavedValues(out))
    }

    /// Sau khi `recalculate`, liệt kê ô có kết quả khác giá trị Excel đã lưu.
    /// Bỏ qua ô dùng ngày giờ hoặc số ngẫu nhiên (và ô phụ thuộc vào chúng),
    /// và số chỉ lệch do làm tròn.
    pub fn compare_with_saved(&mut self, saved: &SavedValues) -> Result<Vec<Mismatch>> {
        let skip = self
            .graph
            .get_or_insert_with(|| DepGraph::build(&self.model))
            .time_or_random();
        let mut out = Vec::new();
        for (addr, excel) in &saved.0 {
            if skip.contains(&(addr.sheet, addr.row as i32, addr.col as i32)) {
                continue;
            }
            let engine = self.value(*addr)?;
            if !engine.same_as(excel) {
                out.push(Mismatch {
                    addr: *addr,
                    excel: excel.clone(),
                    engine,
                });
            }
        }
        Ok(out)
    }
}
