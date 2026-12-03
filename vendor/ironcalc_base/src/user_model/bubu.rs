//! Bubu patch 0003: hooks used by bubu-engine on top of UserModel.
//! - group several edits into one undo step and cap the history;
//! - record a whole cell, row or column style (Bubu edits styles as a whole, not by path);
//! - tell which cells an undo/redo will change, for incremental recalculation;
//! - mutable access to the model for edits that are not part of the history;
//! - copy/paste of an explicit range instead of the UI selection;
//! - deleting rows/columns so that undo also restores formulas that became #REF!;
//! - tags in undo steps, so bubu-engine can undo state it keeps outside the model.

use crate::{expressions::types::Area, model::Model, types::Style};

use super::{
    clipboard::Clipboard,
    common::UserModel,
    history::{Diff, DiffList},
};

/// What applying an undo or redo step changes, as far as values are concerned.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HistoryEffect {
    /// Cells whose content changes: (sheet, row, column).
    pub cells: Vec<(u32, i32, i32)>,
    /// Rows/columns/sheets/names changed: formulas must be re-parsed and everything recalculated.
    pub structural: bool,
    /// Tags pushed with `push_tag` in the step.
    pub tags: Vec<u64>,
}

fn area_cells(out: &mut Vec<(u32, i32, i32)>, sheet: u32, row: i32, column: i32, width: i32, height: i32) {
    for r in row..row + height {
        for c in column..column + width {
            out.push((sheet, r, c));
        }
    }
}

fn effect_of(list: &DiffList) -> HistoryEffect {
    let mut effect = HistoryEffect::default();
    for diff in list {
        match diff {
            Diff::SetCellValue { sheet, row, column, .. } => effect.cells.push((*sheet, *row, *column)),
            Diff::SetArrayValue { sheet, row, column, width, height, .. }
            | Diff::RangeClearContents { sheet, row, column, width, height, .. }
            | Diff::RangeClearAll { sheet, row, column, width, height, .. } => {
                area_cells(&mut effect.cells, *sheet, *row, *column, *width, *height)
            }
            Diff::Tag { id } => effect.tags.push(*id),
            Diff::CellClearFormatting { .. }
            | Diff::SetCellStyle { .. }
            | Diff::ApplyNamedStyle { .. }
            | Diff::SetColumnWidth { .. }
            | Diff::SetColumnHidden { .. }
            | Diff::SetRowHeight { .. }
            | Diff::SetRowHidden { .. }
            | Diff::SetColumnStyle { .. }
            | Diff::SetRowStyle { .. }
            | Diff::DeleteColumnStyle { .. }
            | Diff::DeleteRowStyle { .. }
            | Diff::SetFrozenRowsCount { .. }
            | Diff::SetFrozenColumnsCount { .. }
            | Diff::SetSheetColor { .. }
            | Diff::SetSheetState { .. }
            | Diff::SetShowGridLines { .. }
            | Diff::SetMergedCells { .. }
            | Diff::SetWorkbookName { .. } => {}
            // Anything else may move cells or change what formulas refer to.
            _ => effect.structural = true,
        }
    }
    effect
}

impl<'a> UserModel<'a> {
    /// Mutable access to the model. Edits made through it are NOT recorded in the history.
    pub fn get_model_mut(&mut self) -> &mut Model<'a> {
        &mut self.model
    }

    /// Edits until the matching `end_group` become a single undo step.
    pub fn begin_group(&mut self) {
        self.history.begin_group();
    }

    /// Closes a group opened by `begin_group`.
    pub fn end_group(&mut self) {
        self.history.end_group();
    }

    /// Keeps at most `limit` undo steps (0 = no limit).
    pub fn set_history_limit(&mut self, limit: usize) {
        self.history.limit = limit;
    }

    /// Records a marker in the current undo step (see `HistoryEffect::tags`).
    pub fn push_tag(&mut self, id: u64) {
        self.history.push(vec![Diff::Tag { id }]);
    }

    /// Number of steps that can be undone.
    pub fn undo_steps(&self) -> usize {
        self.history.undo_stack.len()
    }

    /// Drops the queue of diffs kept for syncing remote models (Bubu does not sync).
    pub fn clear_send_queue(&mut self) {
        self.send_queue.clear();
    }

    /// What `undo` would change, or None if there is nothing to undo.
    pub fn undo_effect(&self) -> Option<HistoryEffect> {
        self.history.undo_stack.last().map(effect_of)
    }

    /// What `redo` would change, or None if there is nothing to redo.
    pub fn redo_effect(&self) -> Option<HistoryEffect> {
        self.history.redo_stack.last().map(effect_of)
    }

    /// Sets the whole style of each cell, as one undo step.
    pub fn set_cells_style(&mut self, cells: &[(u32, i32, i32, Style)]) -> Result<(), String> {
        let mut diff_list = Vec::with_capacity(cells.len());
        for (sheet, row, column, style) in cells {
            let old_value = self.model.get_cell_style_or_none(*sheet, *row, *column)?;
            self.model.set_cell_style(*sheet, *row, *column, style)?;
            diff_list.push(Diff::SetCellStyle {
                sheet: *sheet,
                row: *row,
                column: *column,
                old_value: Box::new(old_value),
                new_value: Box::new(style.clone()),
            });
        }
        self.push_diff_list(diff_list);
        Ok(())
    }

    /// Sets the style of whole rows (`rows`) or whole columns, as one undo step. Cells
    /// typed there later take it (Excel's row/column formatting).
    pub fn set_lines_style(&mut self, sheet: u32, rows: bool, lines: &[(i32, Style)]) -> Result<(), String> {
        let mut diff_list = Vec::with_capacity(lines.len());
        for (index, style) in lines {
            let (index, new_value) = (*index, Box::new(style.clone()));
            if rows {
                let old_value = Box::new(self.model.get_row_style(sheet, index)?);
                self.model.set_row_style(sheet, index, style)?;
                diff_list.push(Diff::SetRowStyle { sheet, row: index, old_value, new_value });
            } else {
                let old_value = Box::new(self.model.get_column_style(sheet, index)?);
                self.model.set_column_style(sheet, index, style)?;
                diff_list.push(Diff::SetColumnStyle { sheet, column: index, old_value, new_value });
            }
        }
        self.push_diff_list(diff_list);
        Ok(())
    }
}

impl Clipboard {
    /// The copied cells as tab-separated text (formatted values).
    pub fn text(&self) -> &str {
        &self.csv
    }

    /// Sheet the cells were copied from.
    pub fn sheet(&self) -> u32 {
        self.sheet
    }

    /// Copied range (first row, first column, last row, last column), clamped to the used area.
    pub fn range(&self) -> (i32, i32, i32, i32) {
        self.range
    }

    /// Content (formula or input text) and style of a copied cell.
    pub fn cell(&self, row: i32, column: i32) -> Option<(&str, &Style)> {
        self.data
            .get(&row)
            .and_then(|r| r.get(&column))
            .map(|c| (c.text.as_str(), &c.style))
    }
}

impl UserModel<'_> {
    /// Copies `area` (whatever the selection is).
    pub fn copy_area(&mut self, area: &Area) -> Result<Clipboard, String> {
        self.select_area(area)?;
        self.copy_to_clipboard()
    }

    /// Pastes `clipboard` with its top-left cell at (sheet, row, column), as one undo step.
    /// `is_cut` moves the cells instead (the source is cleared).
    pub fn paste_at(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        clipboard: &Clipboard,
        is_cut: bool,
    ) -> Result<(), String> {
        self.select_area(&Area {
            sheet,
            row,
            column,
            width: 1,
            height: 1,
        })?;
        self.paste_from_clipboard(clipboard.sheet, clipboard.range, &clipboard.data, is_cut)
    }

    /// Pastes tab-separated text with its top-left cell at the top-left of `area`.
    pub fn paste_text_at(&mut self, area: &Area, text: &str) -> Result<(), String> {
        self.select_area(area)?;
        self.paste_csv_string(area, text)
    }

    /// A formula copied from `from` moved to `to` with relative references shifted.
    pub fn shift_formula(
        &mut self,
        formula: &str,
        sheet: u32,
        from: (i32, i32),
        to: (i32, i32),
    ) -> Result<String, String> {
        use crate::expressions::types::CellReferenceIndex;
        let source = CellReferenceIndex {
            sheet,
            row: from.0,
            column: from.1,
        };
        let target = CellReferenceIndex {
            sheet,
            row: to.0,
            column: to.1,
        };
        self.model.extend_copied_value(formula, &source, &target)
    }

    fn select_area(&mut self, area: &Area) -> Result<(), String> {
        self.set_selected_sheet(area.sheet)?;
        self.set_selected_cell(area.row, area.column)?;
        self.set_selected_range(
            area.row,
            area.column,
            area.row + area.height - 1,
            area.column + area.width - 1,
        )
    }
}

impl UserModel<'_> {
    /// Deletes `count` rows (or columns) at `at` like `delete_rows`/`delete_columns`, but
    /// also records the formulas the deletion turns into #REF!, so undo restores them
    /// (upstream only restores the deleted cells themselves).
    pub fn delete_keeping_refs(&mut self, sheet: u32, rows: bool, at: i32, count: i32) -> Result<(), String> {
        let axis = move |r: i32, c: i32| if rows { r } else { c };
        self.keeping_refs(
            move |s, r, c| s == sheet && axis(r, c) >= at && axis(r, c) < at + count,
            move |s, r, c| match (s == sheet, rows) {
                (true, true) if r >= at + count => (s, r - count, c),
                (true, false) if c >= at + count => (s, r, c - count),
                _ => (s, r, c),
            },
            move |m| {
                if rows {
                    m.delete_rows(sheet, at, count)
                } else {
                    m.delete_columns(sheet, at, count)
                }
            },
        )
    }

    /// Deletes a worksheet; undo also restores formulas of other sheets that pointed to it.
    pub fn delete_sheet_keeping_refs(&mut self, sheet: u32) -> Result<(), String> {
        self.keeping_refs(
            move |s, _, _| s == sheet,
            move |s, r, c| (if s > sheet { s - 1 } else { s }, r, c),
            move |m| m.delete_sheet(sheet),
        )
    }

    /// Runs `op` (a deletion) as one undo step. Formulas that `op` turns into #REF!
    /// get a diff placed before it, so undo puts them back once the deleted part is back.
    /// `gone` tells which cells `op` deletes, `moved` where the other cells end up.
    fn keeping_refs(
        &mut self,
        gone: impl Fn(u32, i32, i32) -> bool,
        moved: impl Fn(u32, i32, i32) -> (u32, i32, i32),
        op: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut formulas = Vec::new();
        for (index, ws) in self.model.workbook.worksheets.iter().enumerate() {
            let index = index as u32;
            for (row, column, cell) in ws.sheet_data.cells() {
                if cell.has_formula() && !gone(index, row, column) {
                    formulas.push((index, row, column, cell.into_owned()));
                }
            }
        }
        let formulas: Vec<_> = formulas
            .into_iter()
            .filter_map(|(s, r, c, cell)| match self.model.get_cell_formula(s, r, c) {
                Ok(Some(f)) if !f.contains("#REF!") => Some((s, r, c, f, cell)),
                _ => None,
            })
            .collect();

        self.history.begin_group();
        let mark = self.history.group.as_ref().map_or(0, |g| g.len());
        let result = op(self);
        if result.is_ok() {
            let mut restore = Vec::new();
            for (s, r, c, f, cell) in formulas {
                let (ns, nr, nc) = moved(s, r, c);
                if let Ok(Some(after)) = self.model.get_cell_formula(ns, nr, nc) {
                    if after.contains("#REF!") {
                        // Redo applies it before the deletion (same formula, harmless);
                        // undo applies it after the deleted part is back.
                        restore.push(Diff::SetCellValue {
                            sheet: s,
                            row: r,
                            column: c,
                            new_value: f,
                            old_value: Box::new(Some(cell)),
                        });
                    }
                }
            }
            if !restore.is_empty() {
                let group = self.history.group.get_or_insert_with(Vec::new);
                let tail = group.split_off(mark);
                group.extend(restore);
                group.extend(tail);
            }
        }
        self.history.end_group();
        result
    }
}
