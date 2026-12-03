//! Self-check on open: compares the engine's recalculated results with the values Excel
//! saved in the file, to catch cells the engine computes differently but still as a number.

use bubu_model::{CellAddr, CellValue};

use crate::deps::DepGraph;
use crate::{Engine, Result};

/// A cell where the engine differs from the value Excel saved.
#[derive(Debug, Clone, PartialEq)]
pub struct Mismatch {
    pub addr: CellAddr,
    pub excel: CellValue,
    pub engine: CellValue,
}

/// Values Excel saved for formula cells, captured right after opening (before recalculating).
pub struct SavedValues(Vec<(CellAddr, CellValue)>);

impl Engine {
    /// Captures the current value of every formula cell. Call right after `open_xlsx`.
    pub fn saved_formula_values(&self) -> Result<SavedValues> {
        let mut out = Vec::new();
        for addr in self.cells() {
            if self.formula(addr)?.is_some() {
                out.push((addr, self.value(addr)?));
            }
        }
        Ok(SavedValues(out))
    }

    /// After `recalculate`, lists cells whose result differs from the value Excel saved.
    /// Skips cells using date/time or random numbers (and cells depending on them),
    /// and numbers that differ only by rounding noise.
    pub fn compare_with_saved(&mut self, saved: &SavedValues) -> Result<Vec<Mismatch>> {
        let skip = self
            .graph
            .get_or_insert_with(|| DepGraph::build(self.user.get_model()))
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
