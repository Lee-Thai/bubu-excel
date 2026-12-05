//! bubu-model: shared spreadsheet data types (cells, values, Excel errors).
//! Depends on no other crate in the workspace.

mod address;
mod cond;
mod page;
mod range;
mod style;
mod validation;
mod value;

pub use address::{column_to_letters, CellAddr};
pub use cond::{CompareOp, CondFormat, CondHighlight, CondRule, DataBar};
pub use page::{Margins, Orientation, PageSetup, Paper, PrintTitles, Scaling, DEFAULT_FOOTER};
pub use range::CellRange;
pub use style::{BorderLine, Borders, CellStyle, HAlign, LineStyle, StylePatch, VAlign};
pub use validation::{
    format_date_dmy, format_time, list_items, parse_date_dmy, parse_time, value_from_xlsx, value_to_xlsx,
    ErrorStyle, Invalid, Validation, ValidationKind,
};
pub use value::{numbers_close, CellValue, ErrorKind};
