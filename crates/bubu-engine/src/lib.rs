//! bubu-engine: bọc IronCalc sau một API riêng để có thể thay engine sau này
//! (xem docs/decisions/0002-ironcalc-engine.md).

mod deps;
mod range;
mod verify;

pub use range::RangeStats;
pub use verify::{Mismatch, SavedValues};

use std::path::Path;

use bubu_model::{CellAddr, CellValue, ErrorKind};
use deps::{DepGraph, Pos};
use ironcalc::base::cell::CellValue as IcValue;
use ironcalc::base::expressions::types::CellReferenceIndex;
use ironcalc::base::types::CellType;
use ironcalc::base::Model;

const LOCALE: &str = "en";
const LANGUAGE: &str = "en";
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("không đọc được file: {0}")]
    Load(String),
    #[error("lỗi engine: {0}")]
    Engine(String),
}

pub type Result<T> = std::result::Result<T, EngineError>;

/// Một workbook đang mở trong engine.
pub struct Engine {
    model: Model<'static>,
    /// Đồ thị phụ thuộc; None khi công thức đã đổi và cần dựng lại.
    graph: Option<DepGraph>,
    /// Ô đã sửa từ lần tính lại trước.
    changed: Vec<Pos>,
}

/// Kết quả một lần tính lại.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recalc {
    /// Không có ô nào đổi.
    Nothing,
    /// Chỉ tính lại số ô công thức này.
    Partial(usize),
    /// Đã phải tính lại toàn bộ (ví dụ workbook có mảng động).
    Full,
}

impl Engine {
    pub fn new_empty() -> Result<Self> {
        let model = Model::new_empty("Book1", LOCALE, TIMEZONE, LANGUAGE).map_err(EngineError::Engine)?;
        Ok(Self::wrap(model))
    }

    pub fn open_xlsx(path: &Path) -> Result<Self> {
        let path = path
            .to_str()
            .ok_or_else(|| EngineError::Load("đường dẫn không hợp lệ".into()))?;
        let model = ironcalc::import::load_from_xlsx(path, LOCALE, TIMEZONE, LANGUAGE)
            .map_err(|e| EngineError::Load(e.to_string()))?;
        Ok(Self::wrap(model))
    }

    fn wrap(model: Model<'static>) -> Self {
        Self {
            model,
            graph: None,
            changed: Vec::new(),
        }
    }

    /// Tính lại toàn bộ workbook.
    pub fn recalculate(&mut self) {
        self.model.evaluate();
        self.changed.clear();
    }

    /// Chỉ tính lại các ô bị ảnh hưởng bởi những ô đã sửa từ lần trước.
    pub fn recalculate_changed(&mut self) -> Recalc {
        if self.changed.is_empty() {
            return Recalc::Nothing;
        }
        let graph = self.graph.get_or_insert_with(|| DepGraph::build(&self.model));
        let dirty: Vec<CellReferenceIndex> = graph
            .dirty(&self.changed)
            .into_iter()
            .map(|(sheet, row, column)| CellReferenceIndex { sheet, row, column })
            .collect();
        self.changed.clear();
        if self.model.evaluate_cells(&dirty) {
            Recalc::Partial(dirty.len())
        } else {
            Recalc::Full
        }
    }

    /// Số ô công thức trong đồ thị phụ thuộc (dựng lại nếu cần).
    pub fn formula_count(&mut self) -> usize {
        self.graph
            .get_or_insert_with(|| DepGraph::build(&self.model))
            .formula_count()
    }

    /// Ghi nhận ô vừa đổi; nếu công thức thêm hoặc mất thì phải dựng lại đồ thị.
    pub(crate) fn note_change(&mut self, addr: CellAddr, formula_touched: bool) {
        if formula_touched {
            self.graph = None;
        }
        self.changed.push((addr.sheet, addr.row as i32, addr.col as i32));
    }

    fn has_formula(&self, addr: CellAddr) -> bool {
        matches!(self.formula(addr), Ok(Some(_)))
    }

    pub fn sheet_count(&self) -> usize {
        self.model.get_worksheets_properties().len()
    }

    pub fn sheet_names(&self) -> Vec<String> {
        self.model
            .get_worksheets_properties()
            .into_iter()
            .map(|p| p.name)
            .collect()
    }

    /// Sheet nào đang ẩn (hidden hoặc veryHidden trong xlsx), theo thứ tự sheet.
    pub fn sheet_hidden(&self) -> Vec<bool> {
        self.model
            .get_worksheets_properties()
            .into_iter()
            .map(|p| p.state != "visible")
            .collect()
    }

    /// Mọi ô có dữ liệu hoặc định dạng, theo thứ tự sheet, hàng, cột.
    pub fn cells(&self) -> Vec<CellAddr> {
        self.model
            .get_all_cells()
            .into_iter()
            .filter(|c| c.row > 0 && c.column > 0)
            .map(|c| CellAddr::new(c.index, c.row as u32, c.column as u32))
            .collect()
    }

    /// Nhập như người dùng gõ vào ô (số, chữ hoặc công thức bắt đầu bằng "=").
    pub fn set_input(&mut self, addr: CellAddr, input: &str) -> Result<()> {
        let had_formula = self.has_formula(addr);
        self.model
            .set_user_input(addr.sheet, addr.row as i32, addr.col as i32, input.to_string())
            .map_err(EngineError::Engine)?;
        let touched = had_formula || self.has_formula(addr);
        self.note_change(addr, touched);
        Ok(())
    }

    pub fn value(&self, addr: CellAddr) -> Result<CellValue> {
        let v = self
            .model
            .get_cell_value_by_index(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)?;
        Ok(match v {
            IcValue::None => CellValue::Empty,
            IcValue::Number(n) => CellValue::Number(n),
            IcValue::Boolean(b) => CellValue::Bool(b),
            // IronCalc trả lỗi dưới dạng chuỗi; dựa vào kiểu ô để phân biệt với chữ "#N/A".
            IcValue::String(s) => match (self.is_error_cell(addr)?, ErrorKind::from_code(&s)) {
                (true, Some(kind)) => CellValue::Error(kind),
                (true, None) => CellValue::Error(ErrorKind::Error),
                (false, _) => CellValue::Text(s),
            },
        })
    }

    fn is_error_cell(&self, addr: CellAddr) -> Result<bool> {
        let t = self
            .model
            .get_cell_type(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)?;
        Ok(matches!(t, CellType::ErrorValue))
    }

    /// Công thức của ô (có dấu "=" ở đầu), hoặc None nếu ô không có công thức.
    pub fn formula(&self, addr: CellAddr) -> Result<Option<String>> {
        self.model
            .get_cell_formula(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)
    }

    /// IronCalc có biết hàm `name` không. Hàm lạ cho #NAME?, hàm đã biết thì không.
    pub fn supports_function(name: &str) -> bool {
        let Ok(mut probe) = Engine::new_empty() else {
            return false;
        };
        let addr = CellAddr::new(0, 1, 1);
        if probe.set_input(addr, &format!("={name}()")).is_err() {
            return false;
        }
        probe.recalculate();
        !matches!(probe.value(addr), Ok(CellValue::Error(ErrorKind::Name)))
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_recalc;
