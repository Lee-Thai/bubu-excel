//! bubu-model: kiểu dữ liệu chung của bảng tính (ô, giá trị, lỗi Excel).
//! Không phụ thuộc crate nào khác trong workspace.

mod address;
mod value;

pub use address::{column_to_letters, CellAddr};
pub use value::{CellValue, ErrorKind};
