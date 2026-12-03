//! bubu-model: shared spreadsheet data types (cells, values, Excel errors).
//! Depends on no other crate in the workspace.

mod address;
mod range;
mod style;
mod value;

pub use address::{column_to_letters, CellAddr};
pub use range::CellRange;
pub use style::{BorderLine, Borders, CellStyle, HAlign, LineStyle, StylePatch, VAlign};
pub use value::{numbers_close, CellValue, ErrorKind};
