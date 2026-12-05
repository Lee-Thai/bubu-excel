//! Inserting, deleting and hiding rows and columns; frozen panes.
//! Inserting or deleting moves cells and rewrites formulas, so the next
//! recalculation is a full one.

use crate::{Engine, EngineError, Result};

/// Rows or columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Rows,
    Columns,
}

impl Engine {
    /// Inserts `count` empty rows/columns before `at` (1-based).
    pub fn insert(&mut self, sheet: u32, axis: Axis, at: u32, count: u32) -> Result<()> {
        self.grouped(|e| {
            let (at, count) = (at as i32, count as i32);
            match axis {
                Axis::Rows => e.user.insert_rows(sheet, at, count),
                Axis::Columns => e.user.insert_columns(sheet, at, count),
            }
            .map_err(EngineError::Engine)?;
            e.structure_changed();
            e.shift_filter(sheet, axis, at as u32, count as i64)?;
            e.shift_validations(sheet, axis, at as u32, count as i64)
        })
    }

    /// Deletes `count` rows/columns starting at `at`.
    pub fn delete(&mut self, sheet: u32, axis: Axis, at: u32, count: u32) -> Result<()> {
        self.grouped(|e| {
            e.user
                .delete_keeping_refs(sheet, axis == Axis::Rows, at as i32, count as i32)
                .map_err(EngineError::Engine)?;
            e.structure_changed();
            e.shift_filter(sheet, axis, at, -(count as i64))?;
            e.shift_validations(sheet, axis, at, -(count as i64))
        })
    }

    /// Hides or shows rows/columns `first..=last`.
    pub fn set_hidden(&mut self, sheet: u32, axis: Axis, first: u32, last: u32, hidden: bool) -> Result<()> {
        let (first, last) = (first as i32, last as i32);
        match axis {
            Axis::Rows => self.user.set_rows_hidden(sheet, first, last, hidden),
            Axis::Columns => self.user.set_columns_hidden(sheet, first, last, hidden),
        }
        .map_err(EngineError::Engine)
    }

    /// Keeps the first `rows` rows and `cols` columns in place while scrolling (0 = none).
    pub fn set_frozen(&mut self, sheet: u32, rows: u32, cols: u32) -> Result<()> {
        self.grouped(|e| {
            e.user
                .set_frozen_rows_count(sheet, rows as i32)
                .map_err(EngineError::Engine)?;
            e.user
                .set_frozen_columns_count(sheet, cols as i32)
                .map_err(EngineError::Engine)
        })
    }

    /// Frozen rows and columns of the sheet.
    pub fn frozen(&self, sheet: u32) -> Result<(u32, u32)> {
        let rows = self
            .user
            .get_frozen_rows_count(sheet)
            .map_err(EngineError::Engine)?;
        let cols = self
            .user
            .get_frozen_columns_count(sheet)
            .map_err(EngineError::Engine)?;
        Ok((rows.max(0) as u32, cols.max(0) as u32))
    }

    pub(crate) fn structure_changed(&mut self) {
        self.full = true;
        self.graph = None;
        self.changed.clear();
    }
}
