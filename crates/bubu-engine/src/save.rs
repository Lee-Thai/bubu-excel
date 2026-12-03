//! Writing the workbook as xlsx (into memory; bubu-xlsx post-processes the
//! package and writes it to disk safely).

use std::io::Cursor;

use crate::{Engine, EngineError, Result};

impl Engine {
    /// The workbook as an xlsx package.
    pub fn xlsx_bytes(&self) -> Result<Vec<u8>> {
        let writer = ironcalc::export::save_xlsx_to_writer(self.model(), Cursor::new(Vec::new()))
            .map_err(|e| EngineError::Save(e.to_string()))?;
        Ok(writer.into_inner())
    }
}
