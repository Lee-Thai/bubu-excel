//! bubu-model: shared spreadsheet data types (cells, values, Excel errors).
//! Depends on no other crate in the workspace.

mod address;
mod range;
mod value;

pub use address::{column_to_letters, CellAddr};
pub use range::CellRange;
pub use value::{numbers_close, CellValue, ErrorKind};
