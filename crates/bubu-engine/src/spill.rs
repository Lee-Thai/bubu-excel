//! Cells covered by array formulas: spills of dynamic arrays (Excel 365) and
//! legacy Ctrl+Shift+Enter arrays.

use std::borrow::Cow;

use bubu_model::CellAddr;
use ironcalc::base::types::{ArrayKind, Cell};

use crate::Engine;

impl Engine {
    fn cell_at(&self, sheet: u32, row: i32, col: i32) -> Option<Cell> {
        let ws = self.model().workbook.worksheet(sheet).ok()?;
        ws.cell(row, col).map(Cow::into_owned)
    }

    /// The anchor of the array covering `addr` (not the anchor itself), with its kind.
    fn array_anchor(&self, addr: CellAddr) -> Option<(CellAddr, ArrayKind)> {
        let Some(Cell::SpillCell { a: (row, col), .. }) =
            self.cell_at(addr.sheet, addr.row as i32, addr.col as i32)
        else {
            return None;
        };
        match self.cell_at(addr.sheet, row, col)? {
            Cell::ArrayFormula { kind, .. } => {
                Some((CellAddr::new(addr.sheet, row as u32, col as u32), kind))
            }
            _ => None,
        }
    }

    /// The formula of the dynamic array that spilled into `addr`, which Excel
    /// shows greyed in the formula bar. None for any other cell.
    pub fn spill_formula(&self, addr: CellAddr) -> Option<String> {
        match self.array_anchor(addr)? {
            (anchor, ArrayKind::Dynamic) => self.formula(anchor).ok().flatten(),
            _ => None,
        }
    }

    /// Whether `addr` lies in a legacy array formula covering more than one cell,
    /// which Excel only lets you change as a whole. Spilled cells of a dynamic
    /// array may be typed over, as in Excel 365.
    pub(crate) fn in_legacy_array(&self, addr: CellAddr) -> bool {
        if let Some((_, kind)) = self.array_anchor(addr) {
            return kind == ArrayKind::Cse;
        }
        matches!(
            self.cell_at(addr.sheet, addr.row as i32, addr.col as i32),
            Some(Cell::ArrayFormula { r: (w, h), kind: ArrayKind::Cse, .. }) if w * h > 1
        )
    }
}
