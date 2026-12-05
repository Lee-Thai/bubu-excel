//! bubu-export: printing and exporting a workbook. PDF pages are drawn here
//! (krilla) from the engine's cells and page setup, with system fonts
//! embedded; CSV is written by hand (see docs/decisions/0018).

mod cells;
mod csv;
mod draw;
mod fonts;
mod grid;
mod hf;
mod paginate;
mod pdf;
mod text;

pub use csv::csv;
pub use grid::SheetDefaults;
pub use pdf::{page_count, page_count_with, pdf, PdfOutput, PdfSheet, PrintSettings};

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("{0}")]
    Engine(String),
    #[error("không có gì để in")]
    NothingToPrint,
    #[error("không tìm thấy font nào trên máy")]
    NoFont,
    #[error("không tạo được PDF: {0}")]
    Pdf(String),
}

impl ExportError {
    pub(crate) fn engine(e: impl std::fmt::Display) -> Self {
        ExportError::Engine(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ExportError>;
