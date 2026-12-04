//! Rows where an exact VLOOKUP, HLOOKUP, MATCH or XLOOKUP did not find its key,
//! even inside IFNA/IFERROR (vendor patch 0009, docs/decisions/0017).

use bubu_model::CellAddr;

use crate::Engine;

impl Engine {
    /// The formula cells of `sheet` whose exact lookup missed in the last
    /// recalculation, in row then column order.
    pub fn lookup_miss_cells(&self, sheet: u32) -> Vec<CellAddr> {
        self.model()
            .lookup_misses()
            .into_iter()
            .filter(|c| c.sheet == sheet)
            .map(|c| CellAddr::new(c.sheet, c.row as u32, c.column as u32))
            // Recorded by a formula that was deleted or replaced since.
            .filter(|&addr| self.has_formula(addr))
            .collect()
    }

    /// The rows of `sheet` holding at least one lookup that missed, ascending.
    pub fn lookup_miss_rows(&self, sheet: u32) -> Vec<u32> {
        let mut rows: Vec<u32> = self.lookup_miss_cells(sheet).into_iter().map(|a| a.row).collect();
        rows.dedup();
        rows
    }
}
