//! bubu-model: kiểu dữ liệu chung của bảng tính (ô, giá trị, lỗi Excel).
//! Không phụ thuộc crate nào khác trong workspace.

mod address;
mod range;
mod value;

pub use address::{column_to_letters, CellAddr};
pub use range::CellRange;
pub use value::{numbers_close, CellValue, ErrorKind};
