//! bubu-engine: bọc IronCalc sau một API riêng để có thể thay engine sau này
//! (xem docs/decisions/0002-ironcalc-engine.md).

mod range;

pub use range::RangeStats;

use std::path::Path;

use bubu_model::{CellAddr, CellValue, ErrorKind};
use ironcalc::base::cell::CellValue as IcValue;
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
}

impl Engine {
    pub fn new_empty() -> Result<Self> {
        let model = Model::new_empty("Book1", LOCALE, TIMEZONE, LANGUAGE).map_err(EngineError::Engine)?;
        Ok(Self { model })
    }

    pub fn open_xlsx(path: &Path) -> Result<Self> {
        let path = path
            .to_str()
            .ok_or_else(|| EngineError::Load("đường dẫn không hợp lệ".into()))?;
        let model = ironcalc::import::load_from_xlsx(path, LOCALE, TIMEZONE, LANGUAGE)
            .map_err(|e| EngineError::Load(e.to_string()))?;
        Ok(Self { model })
    }

    /// Tính lại toàn bộ workbook.
    pub fn recalculate(&mut self) {
        self.model.evaluate();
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
        self.model
            .set_user_input(addr.sheet, addr.row as i32, addr.col as i32, input.to_string())
            .map_err(EngineError::Engine)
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
