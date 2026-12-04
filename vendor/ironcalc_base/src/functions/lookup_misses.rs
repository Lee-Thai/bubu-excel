//! Bubu patch 0009: the formulas whose exact lookup did not find its key.
//!
//! A ledger joins tables with `IFNA(VLOOKUP(code, List!$A:$C, 2, 0), "")`:
//! a code missing from the list shows as an empty cell, not as #N/A, so the
//! result alone cannot tell a missing key. Each exact VLOOKUP, HLOOKUP,
//! MATCH(..., 0) and XLOOKUP that finds nothing puts the formula cell it runs
//! in on record, whatever wraps it. An empty key is not a miss: rows prepared
//! in advance look up an empty code.
//!
//! The record is rebuilt with the values: a full pass starts from nothing, and
//! a formula that runs again (a partial pass, or an unwind) first drops its own
//! entry, like the links of HYPERLINK.

use crate::calc_result::CalcResult;
use crate::expressions::types::CellReferenceIndex;
use crate::model::Model;

impl Model<'_> {
    /// Puts `cell` on record when an exact lookup of `key` found nothing.
    /// Only within a pass: conditional formatting and formula helpers also
    /// run lookups, on behalf of cells that do not hold them.
    pub(crate) fn note_lookup_miss(&mut self, key: &CalcResult, cell: CellReferenceIndex) {
        if !self.evaluation.in_pass {
            return;
        }
        let empty = match key {
            CalcResult::EmptyCell | CalcResult::EmptyArg => true,
            CalcResult::String(s) => s.is_empty(),
            _ => false,
        };
        if !empty {
            self.evaluation
                .lookup_misses
                .insert((cell.sheet, cell.row, cell.column));
        }
    }

    /// The formula cells whose exact lookup missed in the last evaluation,
    /// in sheet, row, column order. A cell whose formula was removed since
    /// may still be listed: callers check that it holds a formula.
    pub fn lookup_misses(&self) -> Vec<CellReferenceIndex> {
        let mut cells: Vec<_> = self
            .evaluation
            .lookup_misses
            .iter()
            .map(|&(sheet, row, column)| CellReferenceIndex { sheet, row, column })
            .collect();
        cells.sort_by_key(|c| (c.sheet, c.row, c.column));
        cells
    }
}
